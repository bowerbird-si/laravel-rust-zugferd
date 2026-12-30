use crate::{Document, Profile};
use laravel_rust_pdf_merge_core::{
    filters::decode_ascii_hex,
    parser::PdfParser,
    reader::PdfReader,
    types::{
        PdfDictionary as Dict, PdfValue as V, escape_pdf_name, escape_pdf_string, unescape_pdf_name,
        unescape_pdf_string,
    },
};
use md5::{Digest, Md5};
use std::{collections::HashSet, fmt::Write as _, io::Write};
/// A parser, structure, limit or invoice error.
pub type PdfResult<T> = Result<T, Box<dyn std::error::Error>>;
const BAD: &str = "unsupported PDF structure or attachment limit exceeded";
/// One in-memory attachment. Never use an untrusted name as a path.
#[derive(Default, Debug)]
pub struct Attachment {
    /// Display filename.
    pub name: String,
    /// Media type.
    pub mime: String,
    /// Associated file relationship.
    pub relationship: String,
    /// Original bytes.
    pub data: Vec<u8>,
}
impl Attachment {
    /// Conservative ASCII basename for a download. Use a header encoder.
    pub fn safe_name(&self) -> String {
        let name: String = self
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let name = name.trim_matches('.');
        if name.is_empty() {
            "attachment".into()
        } else {
            name[..name.len().min(128)].into()
        }
    }
}
/// Override metadata before template substitution.
pub type MetadataCallback<'a> = dyn Fn(&str, &Document, &str) -> String + 'a;
/// PDF/A-3 identification and attachment options.
#[derive(Default)]
pub struct PdfOptions<'a> {
    /// Permit dropping signatures, forms and optional content settings.
    pub allow_catalog_loss: bool,
    /// Data, Alternative or Source.
    pub relationship: &'a str,
    /// B by default. A and U require an appropriate source.
    pub conformance: &'a str,
    /// Open the attachment pane.
    pub show_attachments: bool,
    /// Title template.
    pub title: &'a str,
    /// Author template.
    pub author: &'a str,
    /// Keywords template.
    pub keywords: &'a str,
    /// Subject template.
    pub subject: &'a str,
    /// Callback with field, invoice and default.
    pub metadata: Option<&'a MetadataCallback<'a>>,
    /// Additional associated files.
    pub extra: Vec<Attachment>,
}
/// A parsed invoice and its supporting files.
pub struct InvoicePdf {
    /// Invoice parsed from the embedded XML.
    pub document: Document,
    /// All additional attachments.
    pub files: Vec<Attachment>,
}
fn invoice_name(n: &str) -> bool {
    matches!(
        n.to_ascii_lowercase().as_str(),
        "factur-x.xml" | "zugferd-invoice.xml" | "xrechnung.xml" | "zugferd.xml"
    )
}
fn open(src: &[u8]) -> PdfResult<PdfParser> {
    if src.len() > 64 << 20 {
        return Err(BAD.into());
    }
    Ok(PdfParser::from_bytes(src.to_vec())?)
}
fn filename(v: &V) -> PdfResult<String> {
    let b = match v {
        V::LiteralString(x) => unescape_pdf_string(x),
        V::HexString(x) => decode_ascii_hex(x.as_bytes(), 1024)?,
        _ => return Err(BAD.into()),
    };
    if b.len() > 1024 {
        return Err(BAD.into());
    }
    if let Some(raw) = b.strip_prefix(&[254, 255]) {
        return Ok(String::from_utf16(
            &raw.as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_be_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        )?);
    }
    Ok(String::from_utf8_lossy(&b).into_owned())
}
struct Walker<'a> {
    p: &'a PdfParser,
    seen: HashSet<u32>,
    streams: HashSet<u32>,
    raw_left: usize,
    budget: usize,
    left: usize,
    doc: Option<Document>,
    files: Vec<Attachment>,
}
impl Walker<'_> {
    fn visit(&mut self, v: &V, depth: usize, spec: bool) -> PdfResult<()> {
        if depth > 12 || self.budget == 0 {
            return Err(BAD.into());
        }
        self.budget -= 1;
        if let V::IndirectRef(r) = v
            && !self.seen.insert(r.object_number)
        {
            return Ok(());
        }
        let obj = self.p.resolve(v)?;
        if let V::Array(_) = obj {
            for item in obj.as_array()? {
                self.visit(item, depth + 1, spec)?
            }
            return Ok(());
        }
        let d = obj.as_dict()?;
        if !spec {
            if let Some(k) = d.get("Kids") {
                self.visit(k, depth + 1, false)?
            }
            if let Some(n) = d.get("Names") {
                let a = self.p.resolve(n)?;
                let items = a.as_array()?;
                if items.len() % 2 != 0 {
                    return Err(BAD.into());
                }
                for pair in items.as_chunks::<2>().0 {
                    self.visit(&pair[1], depth + 1, true)?
                }
            }
            return Ok(());
        }
        if self.files.len() >= 64 {
            return Err(BAD.into());
        }
        let name_for = |v: &V| filename(&self.p.resolve(v)?);
        let f = d.get("F").map(name_for).transpose()?;
        let uf = d.get("UF").map(name_for).transpose()?;
        if let (Some(a), Some(b)) = (&f, &uf)
            && invoice_name(a) != invoice_name(b)
        {
            return Err(BAD.into());
        }
        let name = uf.or(f).ok_or(BAD)?;
        if name.is_empty() || name.len() > 512 {
            return Err(BAD.into());
        }
        let ef = self.p.resolve(d.get("EF").ok_or(BAD)?)?;
        let e = ef.as_dict()?;
        if let (Some(a), Some(b)) = (e.get("F"), e.get("UF"))
            && a.as_indirect_ref()? != b.as_indirect_ref()?
        {
            return Err(BAD.into());
        }
        let reference = e.get("F").or_else(|| e.get("UF")).ok_or(BAD)?;
        if !self.streams.insert(reference.as_indirect_ref()?.object_number) {
            return Err(BAD.into());
        }
        let value = self
            .p
            .get_indirect_object(reference.as_indirect_ref()?.object_number)?
            .value;
        let stream = value.as_stream()?;
        self.raw_left = self.raw_left.checked_sub(stream.data.len()).ok_or(BAD)?;
        let data = self.p.unfilter_stream(stream)?;
        self.left = self.left.checked_sub(data.len()).ok_or(BAD)?;
        if invoice_name(&name) {
            if self.doc.is_some() {
                return Err(BAD.into());
            }
            self.doc = Some(Document::read(std::str::from_utf8(&data)?)?)
        } else {
            let key = |d: &Dict, k: &str| {
                d.get(k)
                    .and_then(|v| v.as_name().ok())
                    .map(unescape_pdf_name)
                    .unwrap_or_default()
            };
            let mime = key(&stream.dict, "Subtype");
            let relationship = key(d, "AFRelationship");
            if mime.len() > 128 || relationship.len() > 128 {
                return Err(BAD.into());
            }
            self.files.push(Attachment {
                name,
                mime,
                relationship,
                data,
            })
        }
        Ok(())
    }
}
/// Read the embedded invoice and other associated files.
pub fn read_pdf(src: &[u8]) -> PdfResult<InvoicePdf> {
    let p = open(src)?;
    let c = p.catalog()?;
    let mut w = Walker {
        p: &p,
        seen: HashSet::new(),
        streams: HashSet::new(),
        raw_left: src.len() * 2,
        budget: 256,
        left: 32 << 20,
        doc: None,
        files: Vec::new(),
    };
    if let Some(n) = c.get("Names")
        && let Some(v) = p.resolve(n)?.as_dict()?.get("EmbeddedFiles")
    {
        w.visit(v, 0, false)?
    }
    if let Some(v) = c.get("AF") {
        w.visit(v, 0, true)?
    }
    Ok(InvoicePdf {
        document: w.doc.ok_or("no embedded invoice XML")?,
        files: w.files,
    })
}
pub(crate) fn info(p: Profile) -> (&'static str, &'static str, &'static str) {
    let i = p as usize;
    let label = [
        "BASIC",
        "BASIC WL",
        "EN 16931",
        "EXTENDED",
        "XRECHNUNG",
        "XRECHNUNG",
        "XRECHNUNG",
        "XRECHNUNG",
        "MINIMUM",
        "XRECHNUNG",
        "XRECHNUNG",
    ][i];
    (
        if label == "XRECHNUNG" {
            "xrechnung.xml"
        } else {
            "factur-x.xml"
        },
        label,
        [
            "1.0", "1.0", "1.0", "1.0", "1.2", "2.0", "2.1", "2.2", "1.0", "2.3", "3.0",
        ][i],
    )
}
fn text(s: &str) -> String {
    let mut b = String::from("<FEFF");
    for u in s.encode_utf16() {
        let _ = write!(b, "{u:04X}");
    }
    b.push('>');
    b
}
fn template(mut s: &str, args: [&str; 4]) -> PdfResult<String> {
    let mut out = String::new();
    let mut i = 0;
    while let Some((head, tail)) = s.split_once('%') {
        out.push_str(head);
        if let Some(t) = tail.strip_prefix('%') {
            out.push('%');
            s = t
        } else if let Some(t) = tail.strip_prefix('s') {
            out.push_str(args.get(i).ok_or(BAD)?);
            i += 1;
            s = t
        } else if let [n @ b'1'..=b'4', b'$', b's', ..] = tail.as_bytes() {
            out.push_str(args[usize::from(n - b'1')]);
            s = &tail[3..]
        } else {
            return Err("unsupported metadata template".into());
        }
        if out.len() > 4096 {
            return Err(BAD.into());
        }
    }
    out.push_str(s);
    Ok(out)
}
struct Writer {
    buf: Vec<u8>,
    size: usize,
    offsets: Vec<usize>,
}
impl Writer {
    fn object(&mut self, body: &str, data: Option<&[u8]>) -> PdfResult<usize> {
        let n = self.size + self.offsets.len();
        self.offsets.push(self.buf.len());
        write!(self.buf, "{n} 0 obj\n{body}")?;
        if let Some(b) = data {
            writeln!(self.buf, " /Length {} >>\nstream", b.len())?;
            self.buf.extend(b);
            self.buf.extend(b"\nendstream")
        }
        self.buf.extend(b"\nendobj\n");
        Ok(n)
    }
}
fn page_count(parser: PdfParser) -> PdfResult<usize> {
    let c = parser.catalog()?;
    let pages = parser.resolve(c.get("Pages").ok_or(BAD)?)?;
    if pages.as_dict()?.get("Type").ok_or(BAD)?.as_name()? != "Pages" {
        return Err(BAD.into());
    }
    let reader = PdfReader::new(parser);
    let count = reader.page_count()?;
    if count == 0 {
        return Err(BAD.into());
    }
    reader.page(count)?;
    Ok(count)
}
// Include unresolved references, so an incremental update cannot give them a new meaning.
fn highest_reference(v: &V) -> u32 {
    match v {
        V::IndirectRef(r) => r.object_number,
        V::IndirectObject(obj) => obj.object_number.max(highest_reference(&obj.value)),
        V::Dictionary(d) => highest_in_dict(d),
        V::Stream(s) => highest_in_dict(&s.dict),
        V::Array(a) => a.iter().map(highest_reference).max().unwrap_or_default(),
        _ => 0,
    }
}
fn highest_in_dict(d: &Dict) -> u32 {
    d.iter()
        .map(|(_, v)| highest_reference(v))
        .max()
        .unwrap_or_default()
}
fn file_id(v: &V) -> Option<Vec<u8>> {
    let bytes = match v {
        V::LiteralString(x) => unescape_pdf_string(x),
        V::HexString(x) => decode_ascii_hex(x.as_bytes(), 1024).ok()?,
        _ => return None,
    };
    (1..=1024).contains(&bytes.len()).then_some(bytes)
}
impl Document {
    /// Append a new catalog and files, preserving the original page tree. Validate the output independently.
    pub fn attach_pdf(&self, src: &[u8], o: PdfOptions<'_>) -> PdfResult<Vec<u8>> {
        let p = open(src)?;
        let c = p.catalog()?;
        let pages = c.get("Pages").ok_or(BAD)?.as_indirect_ref()?;
        let table = p.cross_reference()?;
        let size = table.size()?;
        if !src.starts_with(b"%PDF-")
            || (!o.allow_catalog_loss
                && ["AcroForm", "Perms", "OCProperties"]
                    .iter()
                    .any(|k| c.contains_key(k)))
        {
            return Err(BAD.into());
        }
        if !(1..=500000).contains(&size)
            || c.contains_key("AF")
            || c.contains_key("Names")
            || o.extra.len() > 63
        {
            return Err(BAD.into());
        }
        let mut highest = highest_in_dict(table.trailer()).max(u32::try_from(size - 1)?);
        for n in table.object_numbers() {
            if n as usize >= size {
                return Err(BAD.into());
            }
            highest = highest.max(highest_reference(&p.get_indirect_object(n)?.value));
        }
        if highest >= 500000 {
            return Err(BAD.into());
        }
        let size = highest as usize + 1;
        let count = page_count(p)?;
        let pos = src.windows(9).rposition(|w| w == b"startxref").ok_or(BAD)?;
        let prev = std::str::from_utf8(&src[pos + 9..])?
            .split_whitespace()
            .next()
            .ok_or(BAD)?
            .parse::<usize>()?;
        if prev >= pos {
            return Err(BAD.into());
        }
        let (name, label, version) = info(self.profile());
        let rel = match o.relationship {
            "" if matches!(self.profile(), Profile::Minimum | Profile::BasicWL) => "Data",
            "" => "Alternative",
            "Data" | "Source" | "Alternative" => o.relationship,
            _ => return Err(BAD.into()),
        };
        let level = match o.conformance {
            "" => "B",
            "A" | "B" | "U" => o.conformance,
            _ => return Err(BAD.into()),
        };
        let header = self.get_document_information();
        let id = header.document_no;
        let seller = self.get_document_seller().name;
        if id.len() + seller.len() > 4096 {
            return Err(BAD.into());
        }
        let kind = if header.document_type_code == "381" {
            "Credit Note"
        } else {
            "Invoice"
        };
        let (date, Some("102")) = self.issue_date().ok_or(BAD)? else {
            return Err(BAD.into());
        };
        if date.len() != 8 {
            return Err(BAD.into());
        }
        crate::builder::date(date)?;
        let iso = format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..]);
        let mut values = vec![
            ("level", level.to_string()),
            ("filename", name.to_string()),
            ("profile", label.to_string()),
            ("version", version.to_string()),
        ];
        let mut dict = String::from("<<");
        for (key, t, default) in [
            ("Author", o.author, seller.to_string()),
            ("Keywords", o.keywords, format!("{kind}, FacturX/ZUGFeRD")),
            ("Title", o.title, format!("{seller} : {kind} {id}")),
            (
                "Subject",
                o.subject,
                format!("FacturX/ZUGFeRD {kind} {id} dated {iso} issued by {seller}"),
            ),
        ] {
            let mut value = o
                .metadata
                .map(|f| f(&key.to_lowercase(), self, &default))
                .unwrap_or_default();
            if value.is_empty() {
                value = template(t, [id, kind, seller, &format!("{iso}T00:00:00+00:00")])?
            }
            if value.is_empty() {
                value = default
            }
            if value.len() > 4096
                || value.chars().any(
                    |c| matches!(c,'\0'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{fffe}'|'\u{ffff}'),
                )
            {
                return Err(BAD.into());
            }
            write!(dict, " /{key} {}", text(&value))?;
            values.push((key, quick_xml::escape::escape(&value).into_owned()));
        }
        let mut packet = String::new();
        for part in include_str!("assets/invoice.xmp").split('{') {
            if let Some((k, tail)) = part.split_once('}') {
                packet.push_str(
                    &values
                        .iter()
                        .find(|(key, _)| key.eq_ignore_ascii_case(k))
                        .ok_or(BAD)?
                        .1,
                );
                packet.push_str(tail)
            } else {
                packet.push_str(part)
            }
        }
        let mut w = Writer {
            buf: src.to_vec(),
            size,
            offsets: vec![],
        };
        w.buf.push(10);
        let inf = w.object(&(dict + " >>"), None)?;
        let meta = w.object("<< /Type /Metadata /Subtype /XML", Some(packet.as_bytes()))?;
        let icc = w.object("<< /N 3", Some(include_bytes!("assets/srgb.icc")))?;
        let mut files = o.extra;
        let mut left = (32usize << 20).checked_sub(self.xml.len()).ok_or(BAD)?;
        for a in &files {
            if a.name.is_empty()
                || a.name.len() > 255
                || a.name.contains(['/', '\\', '\0'])
                || a.mime.len() > 128
                || a.data.is_empty()
                || invoice_name(&a.name)
            {
                return Err(BAD.into());
            }
            left = left.checked_sub(a.data.len()).ok_or(BAD)?
        }
        files.push(Attachment {
            name: name.into(),
            mime: "text/xml".into(),
            relationship: rel.into(),
            data: self.xml.as_bytes().to_vec(),
        });
        files.sort_by(|a, b| a.name.cmp(&b.name));
        let mut names = String::new();
        let mut af = String::new();
        for (i, a) in files.iter().enumerate() {
            if i > 0 && files[i - 1].name == a.name {
                return Err(BAD.into());
            }
            let rel = match a.relationship.as_str() {
                "" => "Supplement",
                s @ ("Data" | "Alternative" | "Source" | "Supplement" | "Unspecified") => s,
                _ => return Err(BAD.into()),
            };
            let mime = if a.mime.is_empty() {
                "application/octet-stream"
            } else {
                &a.mime
            };
            let obj=w.object(&format!("<< /Type /EmbeddedFile /Subtype /{} /Params << /Size {} /CreationDate (D:{date}000000Z) /ModDate (D:{date}000000Z) /CheckSum <{:x}> >>",escape_pdf_name(mime),a.data.len(),Md5::digest(&a.data)),Some(&a.data))?;
            let fname = format!("({})", String::from_utf8(escape_pdf_string(a.name.as_bytes()))?);
            let spec=w.object(&format!("<< /Type /Filespec /F {fname} /UF {} /Desc {fname} /AFRelationship /{rel} /EF << /F {obj} 0 R /UF {obj} 0 R >> >>",text(&a.name)),None)?;
            write!(names, "{fname} {spec} 0 R ")?;
            write!(af, "{spec} 0 R ")?;
        }
        let mode = if o.show_attachments {
            "UseAttachments"
        } else {
            "UseNone"
        };
        let root=w.object(&format!("<< /Type /Catalog /Version /1.7 /Pages {} {} R /Metadata {meta} 0 R /PageMode /{mode} /OutputIntents [<< /Type /OutputIntent /S /GTS_PDFA1 /OutputConditionIdentifier (sRGB) /DestOutputProfile {icc} 0 R >>] /Names << /EmbeddedFiles << /Names [{names}] >> >> /AF [{af}] >>",pages.object_number,pages.generation),None)?;
        let start = w.buf.len();
        writeln!(w.buf, "xref\n{size} {}", w.offsets.len())?;
        for offset in w.offsets {
            writeln!(w.buf, "{offset:010} 00000 n ")?
        }
        let hash = Md5::digest(&w.buf);
        let mut first = String::new();
        if let Some([id, other]) = table.trailer().get("ID").and_then(|v| v.as_array().ok())
            && let Some(bytes) = file_id(id)
            && file_id(other).is_some()
        {
            for byte in bytes {
                write!(first, "{byte:02x}")?
            }
        } else {
            write!(first, "{hash:x}")?
        }

        writeln!(
            w.buf,
            "trailer\n<< /Size {} /Prev {prev} /Root {root} 0 R /Info {inf} 0 R /ID [<{first}><{hash:x}>] >>\nstartxref\n{start}\n%%EOF",
            root + 1
        )?;
        if page_count(open(&w.buf)?)? != count || read_pdf(&w.buf)?.document.xml() != self.xml() {
            return Err(BAD.into());
        }
        Ok(w.buf)
    }
}
