mod settings;
pub use settings::Settings;
mod quick;
use crate::{DEFAULT_MAX_XML_BYTES, Error, LimitKind, Profile, format_decimal};
pub use quick::QuickDescriptor;
use std::collections::BTreeMap;
mod layout;
mod state;

// The order prefix sorts siblings. A plus appends one occurrence per call.
struct Binding(u8, &'static str, &'static str);
#[derive(Default)]
struct Node {
    value: String,
    attrs: Vec<(&'static str, String)>,
    children: BTreeMap<&'static str, Vec<Node>>,
    call: usize,
}
impl Node {
    fn put(&mut self, path: &'static str, value: &str, call: usize) {
        let mut current = self;
        for part in path.split('/') {
            if let Some(key) = part.strip_prefix('@') {
                if current.call == call && !current.value.is_empty() {
                    if let Some((_, v)) = current.attrs.iter_mut().find(|(k, _)| *k == key) {
                        value.clone_into(v)
                    } else {
                        current.attrs.push((key, value.into()))
                    }
                }
                return;
            }
            let key = part.strip_prefix('+').unwrap_or(part);
            if path.contains("/@") && !current.children.contains_key(key) {
                return;
            }
            let items = current.children.entry(key).or_default();
            if path.contains("/@") && part.starts_with('+') && items.last().is_none_or(|n| n.call != call) {
                return;
            }
            if items.is_empty() || part.starts_with('+') && items.last().is_some_and(|n| n.call != call) {
                items.push(Node {
                    call,
                    ..Default::default()
                })
            }
            let Some(last) = items.last_mut() else { return };
            current = last;
        }
        current.call = call;
        value.clone_into(&mut current.value);
    }
    fn write(&self, out: &mut String, depth: usize) -> Result<(), Error> {
        let indent = "  ".repeat(depth);
        for (key, nodes) in &self.children {
            let name = &key[2..];
            for n in nodes {
                if out.len() > DEFAULT_MAX_XML_BYTES {
                    return Err(too_large());
                }
                out.push_str(&indent);
                out.push('<');
                out.push_str(name);
                for (key, v) in &n.attrs {
                    out.push(' ');
                    out.push_str(key);
                    out.push_str("=\"");
                    escape(out, v, true);
                    out.push('"');
                }
                if n.value.is_empty() && n.children.is_empty() {
                    out.push_str("/>\n");
                    continue;
                }
                out.push('>');
                if n.children.is_empty() {
                    escape(out, &n.value, false)
                } else {
                    out.push('\n');
                    n.write(out, depth + 1)?;
                    out.push_str(&indent)
                }
                out.push_str("</");
                out.push_str(name);
                out.push_str(">\n");
            }
        }
        Ok(())
    }
}
fn escape(out: &mut String, value: &str, attribute: bool) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            '"' if attribute => out.push_str("&quot;"),
            '\n' if attribute => out.push_str("&#10;"),
            '\t' if attribute => out.push_str("&#9;"),
            _ => out.push(c),
        }
    }
}
fn too_large() -> Error {
    Error::LimitExceeded {
        kind: LimitKind::MaxXmlBytes,
        limit: DEFAULT_MAX_XML_BYTES,
    }
}
pub(crate) fn date(input: &str) -> Result<String, Error> {
    let s = if input.len() == 10 && input.as_bytes()[4] == b'-' && input.as_bytes()[7] == b'-' {
        input.replace('-', "")
    } else {
        input.to_owned()
    };
    if s.len() != 8 || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(Error::InvalidField("date"));
    }
    let year = s[..4].parse::<u32>().unwrap_or_default();
    let month = s[4..6].parse::<u32>().unwrap_or_default();
    let day = s[6..].parse::<u32>().unwrap_or_default();
    let end = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        _ => 0,
    };
    if day == 0 || day > end {
        return Err(Error::InvalidField("date"));
    }
    Ok(s)
}

/// Assemble a CII document in profile order, like ZugferdDocumentBuilder.
pub struct Builder {
    settings: Option<Settings>,
    root: Node,
    mask: u8,
    currency: String,
    tax_amount: String,
    tax_index: BTreeMap<String, usize>,
    calls: usize,
    size: usize,
    error: Option<Error>,
}
impl Builder {
    /// Initialize a profile as in createNew.
    pub fn new(profile: Profile) -> Self {
        let mask = match profile {
            Profile::Minimum => 1,
            Profile::BasicWL => 2,
            Profile::Basic => 4,
            Profile::Extended => 16,
            _ => 8,
        };
        let mut root = Node::default();
        root.put(
            "00rsm:ExchangedDocumentContext/02ram:GuidelineSpecifiedDocumentContextParameter/00ram:ID",
            profile.guideline(),
            0,
        );
        if matches!(profile, Profile::Extended | Profile::XRechnung30) {
            root.put("00rsm:ExchangedDocumentContext/01ram:BusinessProcessSpecifiedDocumentContextParameter/00ram:ID","urn:fdc:peppol.eu:2017:poacc:billing:01:1.0",0);
        }
        for path in [
            "01rsm:ExchangedDocument",
            "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement",
            "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery",
            "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement",
        ] {
            root.put(path, "", 0)
        }
        Self {
            root,
            settings: None,
            mask,
            currency: String::new(),
            tax_amount: String::new(),
            tax_index: BTreeMap::new(),
            calls: 0,
            size: 0,
            error: None,
        }
    }
    fn apply(&mut self, name: &'static str, args: &[&str]) -> &mut Self {
        if self.error.is_none() {
            self.error = self.insert(name, args).err()
        }
        self
    }
    fn settlement(&mut self) -> Option<&mut Node> {
        self.root
            .children
            .get_mut("02rsm:SupplyChainTradeTransaction")?
            .first_mut()?
            .children
            .get_mut("03ram:ApplicableHeaderTradeSettlement")?
            .first_mut()
    }
    fn insert(&mut self, name: &'static str, args: &[&str]) -> Result<(), Error> {
        self.calls += 1;
        if self.calls > 100000 {
            return Err(Error::LimitExceeded {
                kind: LimitKind::MaxElements,
                limit: 100000,
            });
        }
        for arg in args {
            if arg.len() > DEFAULT_MAX_XML_BYTES - self.size {
                return Err(too_large());
            }
            self.size += arg.len();
            if arg.chars().any(|c|!matches!(c,'\t'|'\n'|'\r'|' '..='\u{D7FF}'|'\u{E000}'..='\u{FFFD}'|'\u{10000}'..='\u{10FFFF}')){return Err(Error::InvalidField(name))}
        }
        if (name.ends_with("Address") || name == "addDocumentPaymentTerm")
            && args.iter().all(|v| v.is_empty())
        {
            return Ok(());
        }
        let fields = layout::layout(name);
        if !fields.is_empty()
            && (!fields.iter().any(|field| field.0 & self.mask != 0)
                || !self.root.prepare(name, self.mask, self.calls))
        {
            return Ok(());
        }
        let project;
        let args = if name == "setDocumentProcuringProject" && args[1].is_empty() {
            project = [args[0], "Project Reference"];
            &project[..]
        } else {
            args
        };
        if name == "setDocumentInformation" {
            args.get(3)
                .copied()
                .unwrap_or_default()
                .clone_into(&mut self.currency)
        }
        const SUMMARY: &str = "16ram:SpecifiedTradeSettlementHeaderMonetarySummation";
        if matches!(name, "setDocumentSummation" | "initDocumentSummation") {
            self.settlement()
                .ok_or(Error::InvalidField(name))?
                .children
                .remove(SUMMARY);
            self.tax_index.clear();
            self.tax_index.insert(self.currency.clone(), 0);
        }
        let mut replace_tax = false;
        let rate;
        let converted;
        let args = match name {
            "initDocumentSummation" => {
                self.tax_amount.clear();
                args
            }
            "setDocumentSummation" => {
                args[6].clone_into(&mut self.tax_amount);
                args
            }
            "setForeignCurrency" => {
                if self.currency.is_empty() || self.tax_amount.is_empty() {
                    return Ok(());
                }
                let tax = self
                    .tax_amount
                    .parse::<f64>()
                    .map_err(|_| Error::InvalidDecimal)?;
                if tax == 0.0 {
                    return Ok(());
                }
                if let Some(&index) = self.tax_index.get(args[0]) {
                    let node = self
                        .settlement()
                        .and_then(|n| n.children.get_mut(SUMMARY))
                        .and_then(|v| v.first_mut())
                        .and_then(|n| n.children.get_mut("04ram:TaxTotalAmount"))
                        .and_then(|v| v.get_mut(index))
                        .ok_or(Error::InvalidField(name))?;
                    node.value = format_decimal(args[1])?;
                    replace_tax = true;
                    if self.currency == args[0] {
                        args[1].clone_into(&mut self.tax_amount);
                    }
                } else {
                    self.tax_index.insert(args[0].to_owned(), self.tax_index.len());
                }
                if args[2].is_empty() {
                    let foreign = args[1].parse::<f64>().map_err(|_| Error::InvalidDecimal)?;
                    rate = format!("{:.5}", (foreign / tax * 100000.0).round() / 100000.0);
                    converted = [args[0], args[1], &rate];
                    &converted[..]
                } else {
                    args
                }
            }
            _ => args,
        };
        let mime = special::attachment_type(name, args)?;
        for &Binding(mask, path, source) in layout::layout(name) {
            if self.mask & mask == 0 || replace_tax && path.contains("+04ram:TaxTotalAmount") {
                continue;
            }
            let formatted;
            let value = if source == "mime" {
                mime
            } else if source == "currency" {
                &self.currency[..]
            } else if let Some(literal) = source.strip_prefix('=') {
                literal
            } else {
                let index = source[1..]
                    .parse::<usize>()
                    .map_err(|_| Error::InvalidField(name))?;
                let Some(&v) = args.get(index) else { continue };
                if v.is_empty() {
                    continue;
                }
                match source.as_bytes()[0] {
                    b'n' => {
                        formatted = if name == "setForeignCurrency" && index == 2 {
                            let number = v.parse::<f64>().map_err(|_| Error::InvalidDecimal)?;
                            if !number.is_finite() {
                                return Err(Error::InvalidDecimal);
                            }
                            number.to_string()
                        } else {
                            if let Some(s) = &self.settings {
                                s.number(path, v)?
                            } else {
                                format_decimal(v)?
                            }
                        };
                        &formatted[..]
                    }
                    b'd' => {
                        formatted = date(v)?;
                        &formatted[..]
                    }
                    b'c' if v.len() > 4 => {
                        if !v.is_ascii() {
                            return Err(Error::InvalidField(name));
                        }
                        formatted = format!("{}{}", &v[..v.len().min(6)], &v[v.len() - 4..]);
                        &formatted[..]
                    }
                    _ => v,
                }
            };
            if !value.is_empty() {
                self.root.put(path, value, self.calls)
            }
        }
        if self.mask >= 4 && matches!(name, "addNewPosition" | "addNewTextPosition") {
            if name == "addNewPosition" {
                self.root.put("02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement","",self.calls);
                self.root.put("02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery","",self.calls);
            }
            self.root.put("02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/04ram:SpecifiedLineTradeSettlement","",self.calls);
        }
        Ok(())
    }
    /// Finish the invoice as in getContent, returning the first builder error.
    pub fn xml(&self) -> Result<String, Error> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        let mut out = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<rsm:CrossIndustryInvoice xmlns:rsm="{}" xmlns:qdt="{}" xmlns:ram="{}" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:udt="{}" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
"#,
            crate::xml::RSM,
            crate::xml::QDT,
            crate::xml::RAM,
            crate::xml::UDT
        );
        self.root.write(&mut out, 1)?;
        out.push_str("</rsm:CrossIndustryInvoice>\n");
        if out.len() > DEFAULT_MAX_XML_BYTES {
            return Err(too_large());
        }
        Ok(out)
    }
}

mod special;
pub use special::{Discount, LogisticsTax};
mod setters;
pub use setters::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;
    #[test]
    fn build() -> Result<(), Error> {
        use Profile::*;
        for profile in [
            Minimum,
            BasicWL,
            Basic,
            EN16931,
            Extended,
            XRechnung12,
            XRechnung20,
            XRechnung21,
            XRechnung22,
            XRechnung23,
            XRechnung30,
        ] {
            let mut b = Builder::new(profile);
            b.set_document_information(SetDocumentInformationInput {
                document_no: "TEST-1 & 紙",
                document_type_code: "380",
                document_date: "2024-02-29",
                invoice_currency: "EUR",
                ..Default::default()
            });
            b.set_document_seller(SetDocumentSellerInput {
                name: "Test Seller",
                ..Default::default()
            });
            b.set_document_buyer(SetDocumentBuyerInput {
                name: "Test Buyer",
                ..Default::default()
            });
            for lineid in ["1", "2"] {
                b.add_new_position(AddNewPositionInput {
                    lineid,
                    ..Default::default()
                });
                b.set_document_position_product_details(SetDocumentPositionProductDetailsInput {
                    name: "Paper",
                    ..Default::default()
                });
                b.set_document_position_net_price(SetDocumentPositionNetPriceInput {
                    amount: "2.00",
                    ..Default::default()
                });
                b.set_document_position_quantity(SetDocumentPositionQuantityInput {
                    billed_quantity: "1",
                    billed_quantity_unit_code: "C62",
                    ..Default::default()
                });
                b.add_document_position_tax(AddDocumentPositionTaxInput {
                    category_code: "Z",
                    type_code: "VAT",
                    rate_applicable_percent: "0",
                    ..Default::default()
                });
                b.set_document_position_line_summation("2.00");
            }
            b.set_document_summation(SetDocumentSummationInput {
                grand_total_amount: "4",
                due_payable_amount: "4",
                tax_basis_total_amount: "4",
                line_total_amount: "4",
                tax_total_amount: "0",
                ..Default::default()
            });
            let xml = b.xml()?;
            let d = Document::read(&xml)?;
            assert_eq!(d.profile(), profile);
            assert_eq!(d.get_document_information().document_no, "TEST-1 & 紙");
            assert_eq!(d.get_document_summation().grand_total_amount, "4.00");
            assert_eq!(d.validate(), vec![]);
            assert_eq!(
                d.lines().count(),
                if matches!(profile, Minimum | BasicWL) {
                    0
                } else {
                    2
                }
            );
        }
        Ok(())
    }
    #[test]
    fn builder_failure() -> Result<(), Error> {
        let mut b = Builder::new(Profile::Extended);
        assert_eq!(Document::read(&b.xml()?)?.validate().len(), 7);
        b.set_document_summation(SetDocumentSummationInput {
            grand_total_amount: "abc",
            ..Default::default()
        });
        assert!(matches!(b.xml(), Err(Error::InvalidDecimal)));
        Ok(())
    }
}
