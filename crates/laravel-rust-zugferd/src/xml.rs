// XML tokenizer adapted from laravel-rust-ubl-invoice (MIT, Bowerbird SI).
use std::sync::Arc;

use quick_xml::events::{BytesPI, BytesStart, Event};
use quick_xml::{Reader as Tokenizer, XmlVersion};
/// Default maximum raw XML input size (10 MiB).
pub const DEFAULT_MAX_XML_BYTES: usize = 10 * 1024 * 1024;
/// Default maximum XML element nesting depth (`64`).
pub const DEFAULT_MAX_DEPTH: usize = 64;
/// Default maximum XML element count (`100_000`).
pub const DEFAULT_MAX_ELEMENTS: usize = 100_000;
/// Default maximum attributes on a single XML element (`64`).
pub const DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT: usize = 64;
/// Default maximum cumulative text/CDATA bytes stored while parsing (10 MiB).
pub const DEFAULT_MAX_TEXT_BYTES: usize = 10 * 1024 * 1024;
/// Maximum namespace declarations in scope at one time (`256`): the declarations of an element and of
/// every element that contains it. A document has a handful in scope, whatever their number in all:
/// some libraries declare a namespace again on every element. The declarations of an element are among
/// its attributes, and this caps the bindings a lookup of a namespace walks, so that the time to read
/// grows with the size of the document only.
pub const MAX_NAMESPACE_DECLARATIONS: usize = 256;

/// Safety limits enforced by [`Document`] on untrusted XML input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReaderLimits {
    /// Maximum input XML size in bytes (default 10 MiB).
    pub max_xml_bytes: usize,
    /// Maximum XML element nesting depth (default `64`).
    pub max_depth: usize,
    /// Maximum total XML elements in a document (default `100_000`).
    pub max_elements: usize,
    /// Maximum attributes allowed on a single XML element (default `64`).
    pub max_attributes_per_element: usize,
    /// Maximum cumulative text and CDATA bytes retained while parsing (default 10 MiB).
    pub max_text_bytes: usize,
}

impl Default for ReaderLimits {
    fn default() -> Self {
        Self::new()
    }
}

impl ReaderLimits {
    /// Creates [`ReaderLimits`] with conservative default bounds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_xml_bytes: DEFAULT_MAX_XML_BYTES,
            max_depth: DEFAULT_MAX_DEPTH,
            max_elements: DEFAULT_MAX_ELEMENTS,
            max_attributes_per_element: DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT,
            max_text_bytes: DEFAULT_MAX_TEXT_BYTES,
        }
    }

    /// Sets the maximum input XML size in bytes.
    #[must_use]
    pub const fn with_max_xml_bytes(mut self, limit: usize) -> Self {
        self.max_xml_bytes = limit;
        self
    }

    /// Sets the maximum XML element nesting depth.
    #[must_use]
    pub const fn with_max_depth(mut self, limit: usize) -> Self {
        self.max_depth = limit;
        self
    }

    /// Sets the maximum total XML element count.
    #[must_use]
    pub const fn with_max_elements(mut self, limit: usize) -> Self {
        self.max_elements = limit;
        self
    }

    /// Sets the maximum attributes allowed on a single XML element.
    #[must_use]
    pub const fn with_max_attributes_per_element(mut self, limit: usize) -> Self {
        self.max_attributes_per_element = limit;
        self
    }

    /// Sets the maximum cumulative text/CDATA bytes retained while parsing.
    #[must_use]
    pub const fn with_max_text_bytes(mut self, limit: usize) -> Self {
        self.max_text_bytes = limit;
        self
    }
}
#[derive(Debug)]
struct XmlNode {
    namespace: NamespaceUri,
    local_name: String,
    attributes: Vec<(String, String)>,
    text: String,
    has_text_or_empty: bool,
    children: Vec<XmlNode>,
}

/// The namespace of an element. No element owns a copy of the URI, whatever its length: the CII
/// namespaces are a kind, and any other is one allocation that every element in it shares.
#[derive(Debug, Clone, PartialEq, Eq)]
enum NamespaceUri {
    None,
    Invoice,
    Aggregate,
    Unqualified,
    Other(Arc<str>),
}

impl NamespaceUri {
    fn as_str(&self) -> &str {
        match self {
            Self::None => "",
            Self::Invoice => RSM,
            Self::Aggregate => RAM,
            Self::Unqualified => UDT,
            Self::Other(uri) => uri,
        }
    }

    /// The namespace of CII that a name is, or none for a name that is no namespace; nothing for
    /// any other name.
    fn of(uri: &str) -> Option<Self> {
        match uri {
            "" => Some(Self::None),
            RSM => Some(Self::Invoice),
            RAM => Some(Self::Aggregate),
            UDT => Some(Self::Unqualified),
            _ => None,
        }
    }

    /// The namespace a declaration binds to. A name that is in scope already is the one it is
    /// there, so that two namespaces are compared by what they are and never by the bytes of their
    /// names: a declaration costs at most one comparison with every binding in scope, for the bytes
    /// the document wrote for it.
    fn declared(uri: &str, in_scope: &[Binding]) -> Self {
        if let Some(known) = Self::of(uri) {
            return known;
        }
        in_scope
            .iter()
            .rev()
            .find(|binding| binding.namespace == uri)
            .map(|binding| binding.namespace.clone())
            .unwrap_or_else(|| Self::Other(Arc::from(uri)))
    }
}

/// Whether two namespaces are one: the kind for a namespace of CII, the one allocation for any
/// other. Two declarations of one name share that allocation while both are in scope.
fn same_namespace(a: &NamespaceUri, b: &NamespaceUri) -> bool {
    match (a, b) {
        (NamespaceUri::Other(a), NamespaceUri::Other(b)) => Arc::ptr_eq(a, b),
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

impl PartialEq<&'_ str> for NamespaceUri {
    fn eq(&self, other: &&'_ str) -> bool {
        self.as_str() == *other
    }
}

impl XmlNode {
    fn child(&self, ns: &str, local: &str) -> Option<&Self> {
        self.children
            .iter()
            .find(|c| c.namespace == ns && c.local_name == local)
    }

    /// The text of the first child `ns:local` when it holds any; an empty element, or one that holds
    /// whitespace only, reads as absent, as in PHP's parser.
    fn child_text(&self, ns: &str, local: &str) -> Option<&str> {
        let node = self.child(ns, local)?;
        node.has_text_or_empty.then_some(node.text.as_str())
    }

    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

const DECLARATION_NOT_FIRST: &str = "an XML declaration must come first in the document";
const UNCLOSED_ELEMENT: &str = "the document ends inside an element";
const CONTENT_OUTSIDE_ROOT: &str = "the document has content outside the root element";
const UNDECLARED_PREFIX: &str = "the document uses a namespace prefix that is not declared";
const NOT_A_NAME: &str = "the document has a name that is not an XML name";
const FORBIDDEN_CHARACTER: &str = "the document holds a character that XML 1.0 does not allow";
const UNKNOWN_ENTITY: &str = "the document holds a reference to an entity that is not defined";
const INVALID_REFERENCE: &str = "the document holds a character reference that is not valid";
const RESERVED_PREFIX: &str = "the document binds a reserved namespace prefix";
fn parse_bounded_tree(xml: &str, limits: ReaderLimits) -> Result<XmlNode, Error> {
    // The parser under the reader only tokenizes: the reader keeps the namespace bindings itself,
    // of the values as it reads them, and counts the declarations.
    let mut reader = Tokenizer::from_str(xml);
    let config = reader.config_mut();
    config.check_end_names = true;
    config.check_comments = true;
    config.expand_empty_elements = false;

    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;
    let mut total_elements: usize = 0;
    let mut remaining_attributes = 200_000usize;
    let mut total_text_bytes: usize = 0;
    let mut first_event = true;
    // The namespace declarations in scope: those of the open elements. A lookup of a name walks all
    // of them.
    let mut in_scope: usize = 0;
    // The declarations of each open element, to take out of the scope when the element closes.
    let mut open_declarations: Vec<usize> = Vec::new();
    // The prefixes in scope and the namespace each is bound to, the latest last.
    let mut bindings: Vec<Binding> = vec![Binding::prebound()];
    // Text and references that follow each other form one text node, as in PHP's parser.
    let mut pending = String::new();

    macro_rules! flush {
        ($offset:expr) => {
            flush_pending(
                &mut stack,
                &mut pending,
                limits,
                &mut total_text_bytes,
                $offset,
            )?
        };
    }

    loop {
        let event = match reader.read_event() {
            Ok(event) => event,
            Err(error) => return Err(xml_error(&reader, error)),
        };
        // Where an error in this event is reported: the end of it.
        let offset = error_offset(&reader);
        let at_start = first_event;
        first_event = false;

        match event {
            Event::Decl(_) => {
                if !at_start {
                    return Err(parse_error(&reader, DECLARATION_NOT_FIRST));
                }
                check_declaration(xml, offset)?;
            }
            Event::DocType(_) => return Err(Error::DisallowedDtd),
            // The declarations are counted before any value is read, so that the cap on the ones in
            // scope holds whatever their length.
            Event::Start(e) => {
                flush!(offset);
                check_declarations(&e, in_scope, limits)?;
                remaining_attributes = remaining_attributes
                    .checked_sub(e.attributes().with_checks(false).count())
                    .ok_or(Error::LimitExceeded {
                        kind: LimitKind::MaxTotalAttributes,
                        limit: 200_000,
                    })?;
                let tag = read_tag(&e, &mut bindings, limits, &mut total_text_bytes, offset)?;
                let node = start_node(
                    tag.namespace,
                    &e,
                    tag.attributes,
                    &stack,
                    &mut total_elements,
                    limits,
                    offset,
                )?;
                stack.push(node);
                in_scope = in_scope.saturating_add(tag.declared);
                open_declarations.push(tag.declared);
            }
            // An empty element declares for itself only.
            Event::Empty(e) => {
                flush!(offset);
                check_declarations(&e, in_scope, limits)?;
                remaining_attributes = remaining_attributes
                    .checked_sub(e.attributes().with_checks(false).count())
                    .ok_or(Error::LimitExceeded {
                        kind: LimitKind::MaxTotalAttributes,
                        limit: 200_000,
                    })?;
                let before = bindings.len();
                let tag = read_tag(&e, &mut bindings, limits, &mut total_text_bytes, offset)?;
                bindings.truncate(before);
                let mut node = start_node(
                    tag.namespace,
                    &e,
                    tag.attributes,
                    &stack,
                    &mut total_elements,
                    limits,
                    offset,
                )?;
                node.has_text_or_empty = false;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else if root.is_none() {
                    root = Some(node);
                } else {
                    return Err(parse_error(&reader, MULTIPLE_ROOTS));
                }
            }
            Event::End(_) => {
                flush!(offset);
                let Some(finished) = stack.pop() else {
                    return Err(parse_error(&reader, CLOSING_TAG_WITHOUT_OPENING));
                };
                let declared = open_declarations.pop().unwrap_or(0);
                in_scope = in_scope.saturating_sub(declared);
                bindings.truncate(bindings.len() - declared);
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(finished);
                } else if root.is_none() {
                    root = Some(finished);
                } else {
                    return Err(parse_error(&reader, MULTIPLE_ROOTS));
                }
            }
            Event::Text(e) => {
                let text = e
                    .xml_content(XmlVersion::Implicit1_0)
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                // Only a carriage return written in the document is a line end; one that comes from a
                // reference (`&#13;`) stays, so `&#13;` followed by a line feed reads as `\r\n`.
                let text = normalize_line_ends(&text);
                // `]]>` written in character data ends a CDATA section in XML; a reference may write it.
                if text.contains("]]>") {
                    return Err(parse_error(&reader, CDATA_END));
                }
                hold_text(
                    &mut stack,
                    &mut pending,
                    &text,
                    limits,
                    &mut total_text_bytes,
                    offset,
                )?;
            }
            Event::GeneralRef(e) => {
                if stack.is_empty() {
                    // A reference outside the root element is markup, which is allowed only inside it.
                    return Err(parse_error(&reader, CONTENT_OUTSIDE_ROOT));
                }
                let name = e
                    .xml_content(XmlVersion::Implicit1_0)
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                let resolved = resolve_xml_entity(&name, offset)?;
                hold_text(
                    &mut stack,
                    &mut pending,
                    &resolved,
                    limits,
                    &mut total_text_bytes,
                    offset,
                )?;
            }
            Event::CData(e) => {
                if stack.is_empty() {
                    // A CDATA section outside the root element is markup too.
                    return Err(parse_error(&reader, CONTENT_OUTSIDE_ROOT));
                }
                flush!(offset);
                let text = e
                    .xml_content(XmlVersion::Implicit1_0)
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                hold_cdata(&mut stack, &text, limits, &mut total_text_bytes, offset)?;
            }
            Event::PI(e) => {
                flush!(offset);
                check_instruction(&e, offset)?;
            }
            Event::Comment(e) => {
                flush!(offset);
                // A comment may hold any character but the ones XML 1.0 forbids everywhere.
                let text = e
                    .decode()
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                check_characters(&text, offset)?;
            }
            Event::Eof => break,
        }
    }

    // What is left is whitespace: anything else outside the root was refused already.
    flush!(reader.buffer_position());
    if !stack.is_empty() {
        return Err(parse_error(&reader, UNCLOSED_ELEMENT));
    }

    root.ok_or_else(|| Error::XmlParse("the document holds no XML element".to_owned()))
}

const MULTIPLE_ROOTS: &str = "the document has more than one root element";
const CLOSING_TAG_WITHOUT_OPENING: &str = "the document has a closing tag without an opening tag";
const CDATA_END: &str = "`]]>` in character data is not well-formed XML";
const MALFORMED_DECLARATION: &str = "malformed XML declaration";
const RESERVED_TARGET: &str = "a processing instruction has the reserved target xml, in another case";
const ATTRIBUTE_WITHOUT_SPACE: &str = "malformed attribute: no whitespace before an attribute";
const LT_IN_ATTRIBUTE: &str = "an attribute value with a < in it";
const RESERVED_PREFIX_IN_USE: &str = "the document uses the namespace prefix xmlns, which is reserved";
const EMPTY_NAMESPACE: &str =
    "the document declares a namespace prefix with an empty namespace name, which XML forbids";
const NOT_A_NAMESPACE_NAME: &str = "the document declares a namespace name that is not a URI";
const ATTRIBUTE_TWICE: &str =
    "the document has two attributes with one name in one namespace, which XML forbids";

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";

/// A parse error with the byte offset of the event it was found in.
fn xml_error_at(reason: &str, offset: u64) -> Error {
    Error::XmlParse(format!("{reason} (byte {offset})"))
}

/// Reads the declaration, which is the first thing in the document, as XML writes it:
///
/// ```text
/// <?xml version="1.0" encoding="utf-8" standalone="yes" ?>
/// ```
///
/// in that order, each part with a quoted value after whitespace, and nothing else. Another version
/// or encoding than XML 1.0 in UTF-8 is refused with its own error; a declaration of another shape is
/// malformed.
fn check_declaration(xml: &str, offset: u64) -> Result<(), Error> {
    let bytes = xml.as_bytes();
    // The declaration ends at the first `?>`, which no value may hold.
    let end = bytes
        .windows(2)
        .position(|pair| pair == b"?>")
        .map_or(bytes.len(), |at| at + 2);
    let raw = xml.get(..end).unwrap_or(xml);
    check_characters(raw, offset)?;
    let malformed = || xml_error_at(MALFORMED_DECLARATION, offset);
    let rest = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let Some(rest) = rest.strip_prefix("<?xml") else {
        return Err(malformed());
    };
    let Some(rest) = rest.strip_suffix("?>") else {
        return Err(malformed());
    };
    // The whitespace after the name, then the parts, each after whitespace.
    let rest = skip_space(rest);
    let Some((version, rest)) = declaration_part(rest, "version") else {
        return Err(malformed());
    };
    let mut encoding: Option<&str> = None;
    let mut rest = rest;
    // A next part follows whitespace; anything else is not of the declaration.
    rest = declaration_next_part(rest).ok_or_else(malformed)?;
    if rest.starts_with("encoding") {
        let Some((value, after)) = declaration_part(rest, "encoding") else {
            return Err(malformed());
        };
        if !is_encoding_name(value) {
            return Err(malformed());
        }
        encoding = Some(value);
        rest = declaration_next_part(after).ok_or_else(malformed)?;
    }
    if rest.starts_with("standalone") {
        let Some((value, after)) = declaration_part(rest, "standalone") else {
            return Err(malformed());
        };
        if value != "yes" && value != "no" {
            return Err(malformed());
        }
        rest = declaration_next_part(after).ok_or_else(malformed)?;
    }
    if !rest.is_empty() {
        return Err(malformed());
    }
    let utf8 = encoding
        .is_none_or(|value| value.eq_ignore_ascii_case("utf-8") || value.eq_ignore_ascii_case("utf8"));
    if !version.eq_ignore_ascii_case("1.0") || !utf8 {
        return Err(Error::UnsupportedXmlDeclaration(
            "only XML 1.0 in UTF-8 is read".to_owned(),
        ));
    }
    Ok(())
}

/// What is left after the whitespace that a next part of the declaration follows; nothing when
/// something else follows the last part.
fn declaration_next_part(rest: &str) -> Option<&str> {
    if rest.is_empty() {
        return Some(rest);
    }
    rest.starts_with([' ', '\t', '\r', '\n'])
        .then(|| skip_space(rest))
}

fn skip_space(rest: &str) -> &str {
    rest.trim_start_matches([' ', '\t', '\r', '\n'])
}

/// Reads `name`, then `=` and a quoted value, in what is left of the declaration, and gives the
/// value and what follows it.
fn declaration_part<'a>(rest: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    let rest = skip_space(rest.strip_prefix(name)?);
    let rest = skip_space(rest.strip_prefix('=')?);
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let after_quote = &rest[quote.len_utf8()..];
    let end = after_quote.find(quote)?;
    Some((&after_quote[..end], &after_quote[end + quote.len_utf8()..]))
}

/// Whether a text is an encoding name as the declaration writes it: a letter, then letters, digits,
/// dots, underscores and dashes.
fn is_encoding_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic() && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

/// Reads a processing instruction: its target is a name without a colon, and it holds no character
/// XML 1.0 forbids.
fn check_instruction(e: &BytesPI<'_>, offset: u64) -> Result<(), Error> {
    let (Ok(target), Ok(content)) = (std::str::from_utf8(e.target()), std::str::from_utf8(e.content()))
    else {
        return Err(xml_error_at(NOT_A_NAME, offset));
    };
    check_characters(target, offset)?;
    check_characters(content, offset)?;
    // The parser gives the declaration its own event: this instruction is named like it, with
    // anything but whitespace after the name.
    if target == "xml" {
        return Err(xml_error_at(MALFORMED_DECLARATION, offset));
    }
    // The name of the declaration is reserved in every spelling: PHP refuses `<?xmL?>`.
    if target.eq_ignore_ascii_case("xml") {
        return Err(xml_error_at(RESERVED_TARGET, offset));
    }
    // The parser reads the target up to the first whitespace: a name that does not end there, as
    // `pi&amp;` in `<?pi&amp; x?>`, is not a name, which is what the grammar requires after a target.
    if !is_ncname(target) {
        return Err(xml_error_at(NOT_A_NAME, offset));
    }
    Ok(())
}

/// Counts the namespace declarations of an element before its name is looked up among them, and
/// gives the count. They are attributes of the element, so there may be no more of them than an
/// element may have attributes. With `in_scope`, the declarations of the open elements, they may not
/// be more than [`MAX_NAMESPACE_DECLARATIONS`]. Only the names are read here: a value may be long.
fn check_declarations(e: &BytesStart<'_>, in_scope: usize, limits: ReaderLimits) -> Result<usize, Error> {
    let mut count: usize = 0;
    for attribute in e.attributes().with_checks(false) {
        // One that does not parse is refused when the tag is read.
        let Ok(attribute) = attribute else {
            break;
        };
        let key = attribute.key.as_ref();
        if key == b"xmlns" || key.starts_with(b"xmlns:") {
            count += 1;
            if in_scope.saturating_add(count) > MAX_NAMESPACE_DECLARATIONS {
                return Err(Error::LimitExceeded {
                    kind: LimitKind::MaxNamespaceDeclarations,
                    limit: MAX_NAMESPACE_DECLARATIONS,
                });
            }
        }
    }
    if count > limits.max_attributes_per_element {
        return Err(Error::LimitExceeded {
            kind: LimitKind::MaxAttributesPerElement,
            limit: limits.max_attributes_per_element,
        });
    }
    Ok(count)
}

/// The prefix bound and the namespace it is bound to, as the element that declares it says once the
/// references in the value are read.
struct Binding {
    prefix: Arc<str>,
    namespace: NamespaceUri,
}

impl Binding {
    /// The prefix `xml`, which every document may use without declaring it.
    fn prebound() -> Self {
        Self {
            prefix: Arc::from("xml"),
            namespace: NamespaceUri::Other(Arc::from(XML_NAMESPACE)),
        }
    }
}

/// The latest declaration of a prefix that is in scope.
fn lookup<'a>(bindings: &'a [Binding], prefix: &str) -> Option<&'a NamespaceUri> {
    bindings
        .iter()
        .rev()
        .find(|binding| &*binding.prefix == prefix)
        .map(|binding| &binding.namespace)
}

/// Binds a prefix to a namespace name that the element declares. The name is read already: a
/// reference in it gives the same result as the character it writes.
fn declare(bindings: &mut Vec<Binding>, prefix: &str, uri: &str, offset: u64) -> Result<(), Error> {
    let reserved = prefix == "xmlns"
        || uri == XMLNS_NAMESPACE
        || (prefix == "xml" && uri != XML_NAMESPACE)
        || (!prefix.is_empty() && prefix != "xml" && uri == XML_NAMESPACE);
    if reserved {
        return Err(xml_error_at(RESERVED_PREFIX, offset));
    }
    if !prefix.is_empty() && uri.is_empty() {
        return Err(xml_error_at(EMPTY_NAMESPACE, offset));
    }
    // A namespace name is a URI, as PHP's parser reads it too: a name with a space in it, which a
    // broken document has, would put every element of that namespace in another one.
    if !is_namespace_name(uri) {
        return Err(xml_error_at(NOT_A_NAMESPACE_NAME, offset));
    }
    bindings.push(Binding {
        prefix: Arc::from(prefix),
        namespace: NamespaceUri::declared(uri, bindings),
    });
    Ok(())
}

/// What a start tag says of its element.
struct StartTag {
    namespace: NamespaceUri,
    /// The attributes without a prefix.
    attributes: Vec<(String, String)>,
    /// How many declarations the tag made, which are bound now.
    declared: usize,
}

/// Whether a namespace name is a URI, by the characters PHP's parser takes in one, libxml: every
/// character is one of `!` to `~`, none is `"` `<` `>` `^` `` ` `` `{` `|` `}` `\`, and a `%`
/// begins an escape of two hexadecimal digits. `[` and `]` are read here: libxml reads them in the
/// host of a URL and refuses them elsewhere.
fn is_namespace_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.iter().enumerate().all(|(at, &byte)| match byte {
        b'%' => {
            let escape = bytes.get(at + 1..at + 3).unwrap_or_default();
            escape.len() == 2 && escape.iter().all(u8::is_ascii_hexdigit)
        }
        b'!'..=b'~' => !matches!(
            byte,
            b'"' | b'<' | b'>' | b'^' | b'`' | b'{' | b'|' | b'}' | b'\\'
        ),
        _ => false,
    })
}

/// Reads a tag as XML writes it: every value is read as an attribute value, a declaration binds a
/// prefix, and an attribute with a prefix needs it declared in the tag or around it, wherever the
/// declaration comes in the tag.
fn read_tag(
    e: &BytesStart<'_>,
    bindings: &mut Vec<Binding>,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<StartTag, Error> {
    check_tag_spacing(e.attributes_raw(), offset)?;
    let raw_name = e.name();
    let name = std::str::from_utf8(raw_name.as_ref()).map_err(|_| xml_error_at(NOT_A_NAME, offset))?;
    if !is_xml_name(name.as_bytes()) {
        return Err(xml_error_at(NOT_A_NAME, offset));
    }
    let (prefix, _) = name.split_once(':').unwrap_or(("", name));
    if prefix == "xmlns" {
        return Err(xml_error_at(RESERVED_PREFIX_IN_USE, offset));
    }

    let mut attributes = Vec::new();
    let mut prefixed: Vec<(String, String)> = Vec::new();
    let mut declared = 0usize;
    let mut count = 0usize;
    for attribute in e.attributes() {
        let attribute = attribute.map_err(|error| xml_error_at_reason(&error.into(), offset))?;
        let key = attribute.key.as_ref();
        if !is_xml_name(key) {
            return Err(xml_error_at(NOT_A_NAME, offset));
        }
        // A namespace declaration is one of the attributes of its element.
        count += 1;
        if count > limits.max_attributes_per_element {
            return Err(Error::LimitExceeded {
                kind: LimitKind::MaxAttributesPerElement,
                limit: limits.max_attributes_per_element,
            });
        }
        // Markup does not start inside a value, whatever the parser reads after it.
        if attribute.value.as_ref().contains(&b'<') {
            return Err(xml_error_at(LT_IN_ATTRIBUTE, offset));
        }
        // The value as XML reads it: references decoded, a whitespace character written in it a space.
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| xml_error_at_reason(&error, offset))?;
        check_characters(&value, offset)?;
        *total_text_bytes = total_text_bytes
            .saturating_add(key.len())
            .saturating_add(value.len());
        if *total_text_bytes > limits.max_text_bytes {
            return Err(Error::LimitExceeded {
                kind: LimitKind::MaxTextBytes,
                limit: limits.max_text_bytes,
            });
        }
        let key = std::str::from_utf8(key).map_err(|_| xml_error_at(NOT_A_NAME, offset))?;
        let (key_prefix, key_local) = key.split_once(':').unwrap_or(("", key));
        match key_prefix {
            // The default namespace.
            "" if key_local == "xmlns" => {
                declare(bindings, "", &value, offset)?;
                declared += 1;
            }
            "xmlns" => {
                declare(bindings, key_local, &value, offset)?;
                declared += 1;
            }
            // An attribute with a prefix is in a namespace. PHP keeps those under a Clark-notation
            // name that no model reads, so they are dropped here; the prefix is resolved when the
            // whole tag is read.
            _ if !key_prefix.is_empty() => {
                prefixed.push((key_prefix.to_owned(), key_local.to_owned()));
            }
            _ => attributes.push((key_local.to_owned(), value.into_owned())),
        }
    }

    // The declarations of an element are in scope over its whole start tag: a declaration may come
    // after an attribute that uses its prefix, as libxml and the namespace recommendation read it.
    // Two attributes may not have one name in one namespace, whatever prefixes write them: PHP's
    // parser refuses that, as the namespace recommendation does. The name is compared first; the
    // namespace then by what it is, never by the bytes of its name, which a document may make long.
    let mut expanded: Vec<(&NamespaceUri, &str)> = Vec::new();
    for (prefix, local) in &prefixed {
        let Some(namespace) = lookup(bindings, prefix) else {
            return Err(xml_error_at(UNDECLARED_PREFIX, offset));
        };
        if expanded
            .iter()
            .any(|(seen, name)| *name == local.as_str() && same_namespace(seen, namespace))
        {
            return Err(xml_error_at(ATTRIBUTE_TWICE, offset));
        }
        expanded.push((namespace, local.as_str()));
    }

    // The declarations of the element are in scope for its own name and its attributes.
    let namespace = match prefix {
        "" => lookup(bindings, "").cloned().unwrap_or(NamespaceUri::None),
        _ => lookup(bindings, prefix)
            .cloned()
            .ok_or_else(|| xml_error_at(UNDECLARED_PREFIX, offset))?,
    };
    Ok(StartTag {
        namespace,
        attributes,
        declared,
    })
}

/// Reads over the text of a tag after the name of its element and refuses what the grammar of XML
/// does not allow: an attribute that does not follow whitespace.
fn check_tag_spacing(raw: &[u8], offset: u64) -> Result<(), Error> {
    let mut i = 0;
    loop {
        let before_space = i;
        while i < raw.len() && is_blank(raw[i]) {
            i += 1;
        }
        // The end of the tag, with the `/` of an empty element.
        if i >= raw.len() || raw[i] == b'/' {
            return Ok(());
        }
        if i == before_space {
            return Err(xml_error_at(ATTRIBUTE_WITHOUT_SPACE, offset));
        }
        let name = i;
        while i < raw.len() && is_name_byte(raw[i]) {
            i += 1;
        }
        if i == name {
            return Err(xml_error_at(NOT_A_NAME, offset));
        }
        while i < raw.len() && is_blank(raw[i]) {
            i += 1;
        }
        if i >= raw.len() || raw[i] != b'=' {
            return Err(xml_error_at("malformed attribute", offset));
        }
        i += 1;
        while i < raw.len() && is_blank(raw[i]) {
            i += 1;
        }
        let Some(&quote) = raw.get(i) else {
            return Err(xml_error_at("ill-formed XML", offset));
        };
        if quote != b'"' && quote != b'\'' {
            return Err(xml_error_at("malformed attribute", offset));
        }
        i += 1;
        while i < raw.len() && raw[i] != quote {
            i += 1;
        }
        if i >= raw.len() {
            return Err(xml_error_at("ill-formed XML", offset));
        }
        i += 1;
    }
}

/// Whether a byte may be in a name as the parser reads it: a letter, a digit, `_`, `.`, `-`, `:`, or
/// a byte of a character outside ASCII, whose validity [`is_xml_name`] checks.
const fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-' | b':') || byte >= 0x80
}

/// Checks the element and depth limits and builds the node for an opening or self-closing tag.
fn start_node(
    namespace: NamespaceUri,
    e: &BytesStart<'_>,
    attributes: Vec<(String, String)>,
    stack: &[XmlNode],
    total_elements: &mut usize,
    limits: ReaderLimits,
    offset: u64,
) -> Result<XmlNode, Error> {
    *total_elements = total_elements.saturating_add(1);
    if *total_elements > limits.max_elements {
        return Err(Error::LimitExceeded {
            kind: LimitKind::MaxElements,
            limit: limits.max_elements,
        });
    }
    if stack.len() >= limits.max_depth {
        return Err(Error::LimitExceeded {
            kind: LimitKind::MaxDepth,
            limit: limits.max_depth,
        });
    }
    let raw_name = e.name();
    let name = std::str::from_utf8(raw_name.as_ref()).map_err(|_| xml_error_at(NOT_A_NAME, offset))?;
    Ok(XmlNode {
        namespace,
        local_name: name.rsplit_once(':').map_or(name, |(_, local)| local).to_owned(),
        attributes,
        text: String::new(),
        has_text_or_empty: false,
        children: Vec::new(),
    })
}

/// Whether `raw` is an XML name, with or without a one-colon prefix. The characters are those of
/// XML 1.0 Fifth Edition, which libxml reads as well.
fn is_xml_name(raw: &[u8]) -> bool {
    let Ok(name) = std::str::from_utf8(raw) else {
        return false;
    };
    match name.split_once(':') {
        None => is_ncname(name),
        Some((prefix, local)) => is_ncname(prefix) && is_ncname(local),
    }
}

fn is_ncname(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(is_name_start_char) && chars.all(is_name_char)
}
/// Turns a parser error into a message with the reason and the byte offset, without what the document
/// holds there (the parser's own text quotes names and entities).
fn xml_error(reader: &Tokenizer<&[u8]>, error: impl Into<quick_xml::Error>) -> Error {
    let error = error.into();
    match error_reason(&error) {
        Ok(reason) => xml_error_at(reason, error_offset(reader)),
        Err(error) => error,
    }
}

/// The reason of a parser error: the parser's own text quotes names and entities of the document,
/// so it is never repeated.
fn error_reason(error: &quick_xml::Error) -> Result<&'static str, Error> {
    use quick_xml::Error;
    Ok(match error {
        Error::Io(_) => "the input could not be read",
        Error::Syntax(_) => "malformed XML",
        Error::IllFormed(_) => "ill-formed XML",
        Error::InvalidAttr(_) => "malformed attribute",
        Error::Encoding(_) => "the input is not UTF-8 text",
        Error::Escape(_) => "malformed entity or character reference",
        Error::Namespace(_) => UNDECLARED_PREFIX,
    })
}

/// The byte offset of an error: where the parser failed when it says so, and otherwise the end of
/// the last event it read, which is the tag that was being checked.
fn error_offset(reader: &Tokenizer<&[u8]>) -> u64 {
    let failed_at = reader.error_position();
    if failed_at == 0 {
        reader.buffer_position()
    } else {
        failed_at
    }
}

/// A parse error with its byte offset.
fn parse_error(reader: &Tokenizer<&[u8]>, reason: &str) -> Error {
    xml_error_at(reason, error_offset(reader))
}

/// A parser error at the offset of the event it was found in.
fn xml_error_at_reason(error: &quick_xml::Error, offset: u64) -> Error {
    match error_reason(error) {
        Ok(reason) => xml_error_at(reason, offset),
        Err(error) => error,
    }
}

/// Adds character data or a resolved reference to the text node being collected. Whitespace outside the
/// root element is allowed; anything else there is an error, as in PHP's parser.
fn hold_text(
    stack: &mut [XmlNode],
    pending: &mut String,
    text: &str,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<(), Error> {
    if stack.is_empty() {
        return if text.bytes().all(is_blank) {
            Ok(())
        } else {
            Err(Error::XmlParse(format!("{CONTENT_OUTSIDE_ROOT} (byte {offset})")))
        };
    }
    if text.is_empty() {
        return Ok(());
    }
    check_characters(text, offset)?;
    *total_text_bytes = total_text_bytes.saturating_add(text.len());
    if *total_text_bytes > limits.max_text_bytes {
        return Err(Error::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    pending.push_str(text);
    Ok(())
}

/// XML's line-end rule for character data written in the document: "\r\n" and "\r" are one "\n".
fn normalize_line_ends(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('\r') {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Ends the text node being collected: PHP's parser keeps it unless it is whitespace only, and then the
/// element reads as empty.
fn flush_pending(
    stack: &mut [XmlNode],
    pending: &mut String,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<(), Error> {
    if pending.is_empty() {
        return Ok(());
    }
    if pending.bytes().all(is_blank) || stack.is_empty() {
        *total_text_bytes = total_text_bytes.saturating_sub(pending.len());
        pending.clear();
        return Ok(());
    }
    let Some(current) = stack.last_mut() else {
        pending.clear();
        return Err(Error::XmlParse(format!("{CONTENT_OUTSIDE_ROOT} (byte {offset})")));
    };
    if current.text.len().saturating_add(pending.len()) > limits.max_text_bytes {
        return Err(Error::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    current.text.push_str(pending);
    current.has_text_or_empty = true;
    pending.clear();
    Ok(())
}

/// Adds a CDATA section; it is its own text node, kept unless it is whitespace only.
fn hold_cdata(
    stack: &mut [XmlNode],
    text: &str,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<(), Error> {
    if stack.is_empty() {
        return Err(Error::XmlParse(format!("{CONTENT_OUTSIDE_ROOT} (byte {offset})")));
    }
    if text.is_empty() || text.bytes().all(is_blank) {
        return Ok(());
    }
    check_characters(text, offset)?;
    *total_text_bytes = total_text_bytes.saturating_add(text.len());
    if *total_text_bytes > limits.max_text_bytes {
        return Err(Error::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    if let Some(current) = stack.last_mut() {
        current.text.push_str(text);
        current.has_text_or_empty = true;
    }
    Ok(())
}

const fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

fn check_characters(text: &str, offset: u64) -> Result<(), Error> {
    if text
        .chars()
        .any(|ch| matches!(u32::from(ch), 0x00..=0x08 | 0x0B | 0x0C | 0x0E..=0x1F | 0xFFFE | 0xFFFF))
    {
        return Err(Error::XmlParse(format!("{FORBIDDEN_CHARACTER} (byte {offset})")));
    }
    Ok(())
}

/// Resolves one of the five entities of XML or a character reference. An error names the byte
/// offset and never the reference: a character reference that is not of the form, as `&#+65;` and
/// `&#xZ;` are, is not an entity either.
fn resolve_xml_entity(name: &str, offset: u64) -> Result<String, Error> {
    let code = match name {
        "amp" => return Ok("&".to_owned()),
        "lt" => return Ok("<".to_owned()),
        "gt" => return Ok(">".to_owned()),
        "quot" => return Ok("\"".to_owned()),
        "apos" => return Ok("'".to_owned()),
        // A decimal reference holds digits only, as `&#65;`: a sign, as in `&#+65;`, is not of the form.
        _ => {
            let Some(digits) = name.strip_prefix('#') else {
                return Err(Error::XmlParse(format!("{UNKNOWN_ENTITY} (byte {offset})")));
            };
            let invalid = || Error::XmlParse(format!("{INVALID_REFERENCE} (byte {offset})"));
            match digits.strip_prefix('x') {
                Some(hex) if !hex.is_empty() && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
                    u32::from_str_radix(hex, 16).map_err(|_| invalid())?
                }
                None if !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) => {
                    digits.parse::<u32>().map_err(|_| invalid())?
                }
                _ => return Err(invalid()),
            }
        }
    };
    let invalid = || Error::XmlParse(format!("{INVALID_REFERENCE} (byte {offset})"));
    // XML 1.0 has no character of these values: a reference may not write one.
    if matches!(code, 0x0B | 0x0C) || (0x0E..=0x1F).contains(&code) {
        return Err(invalid());
    }
    char::from_u32(code).map(|ch| ch.to_string()).ok_or_else(invalid)
}

pub(crate) fn is_name_start_char(ch: char) -> bool {
    matches!(u32::from(ch),
        0x41..=0x5A | 0x5F | 0x61..=0x7A | 0xC0..=0xD6 | 0xD8..=0xF6 | 0xF8..=0x2FF
        | 0x370..=0x37D | 0x37F..=0x1FFF | 0x200C..=0x200D | 0x2070..=0x218F
        | 0x2C00..=0x2FEF | 0x3001..=0xD7FF | 0xF900..=0xFDCF | 0xFDF0..=0xFFFD
        | 0x10000..=0xEFFFF)
}

/// Whether `ch` may follow the first character of an XML name (the `NameChar` production).
pub(crate) fn is_name_char(ch: char) -> bool {
    is_name_start_char(ch)
        || matches!(u32::from(ch), 0x2D | 0x2E | 0x30..=0x39 | 0xB7 | 0x300..=0x36F | 0x203F..=0x2040)
}

use crate::Profile;
pub(crate) const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";
pub(crate) const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";
pub(crate) const UDT: &str = "urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100";

/// Resource counted by the XML reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitKind {
    /// Input size.
    MaxXmlBytes,
    /// Element nesting.
    MaxDepth,
    /// Total elements.
    MaxElements,
    /// Attributes on one element.
    MaxAttributesPerElement,
    /// Total attributes across all tags.
    MaxTotalAttributes,
    /// Total text bytes.
    MaxTextBytes,
    /// Active namespace bindings.
    MaxNamespaceDeclarations,
}

/// A failure to read an invoice. Errors never include the document text.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Error {
    /// Invalid date, argument or XML content in a builder call.
    InvalidField(&'static str),
    /// Invalid fixed-point decimal.
    InvalidDecimal,
    /// A resource limit was exceeded.
    LimitExceeded {
        /// The resource being counted.
        kind: LimitKind,
        /// Largest accepted value.
        limit: usize,
    },
    /// Invalid XML.
    XmlParse(String),
    /// Only UTF-8 XML 1.0 is accepted.
    UnsupportedXmlDeclaration(String),
    /// DTD declarations are prohibited.
    DisallowedDtd,
    /// The CII guideline is missing or unsupported.
    UnknownProfile,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LimitExceeded { kind, limit } => write!(f, "XML exceeds {kind:?} limit of {limit}"),
            Self::XmlParse(reason) | Self::UnsupportedXmlDeclaration(reason) => f.write_str(reason),
            Self::InvalidField(field) => write!(f, "invalid input for {field}"),
            Self::InvalidDecimal => f.write_str("use decimal digits and a point, for example 12.50"),
            Self::DisallowedDtd => f.write_str("DTDs are forbidden"),
            Self::UnknownProfile => f.write_str("missing or unknown CII guideline"),
        }
    }
}
impl std::error::Error for Error {}

/// Borrowed view of one invoice element.
#[derive(Clone, Copy)]
pub struct Element<'a>(&'a XmlNode);
impl<'a> Element<'a> {
    /// Direct text with character references decoded.
    pub fn text(self) -> &'a str {
        &self.0.text
    }
    /// Unqualified attribute such as unitCode.
    pub fn attribute(self, name: &str) -> Option<&'a str> {
        self.0.attr(name)
    }
    /// First child in the reusable aggregate namespace.
    pub fn field(self, name: &str) -> Option<Self> {
        self.0.child(RAM, name).map(Self)
    }
    /// Repeating children in document order.
    pub fn children<'b>(self, name: &'b str) -> impl Iterator<Item = Self> + 'b
    where
        'a: 'b,
    {
        self.0
            .children
            .iter()
            .filter(move |c| c.namespace == RAM && c.local_name == name)
            .map(Self)
    }
}

/// Read-only Cross Industry Invoice, equivalent to ZugferdDocumentReader.
pub struct Document {
    root: XmlNode,
    profile: Profile,
    pub(crate) xml: String,
}
mod paths;
impl Document {
    /// Resolve the guideline and read an invoice as in readAndGuessFromContent.
    pub fn read(xml: &str) -> Result<Self, Error> {
        Self::read_with_limits(xml, ReaderLimits::default())
    }
    /// Use tighter bounds for a specific application. Nesting remains capped at 64.
    pub fn read_with_limits(xml: &str, mut limits: ReaderLimits) -> Result<Self, Error> {
        if xml.len() > limits.max_xml_bytes {
            return Err(Error::LimitExceeded {
                kind: LimitKind::MaxXmlBytes,
                limit: limits.max_xml_bytes,
            });
        }
        limits.max_depth = limits.max_depth.min(DEFAULT_MAX_DEPTH);
        let root = parse_bounded_tree(xml, limits)?;
        if root.namespace != RSM || root.local_name != "CrossIndustryInvoice" {
            return Err(Error::UnknownProfile);
        }
        let profile = root
            .child(RSM, "ExchangedDocumentContext")
            .and_then(|n| n.child(RAM, "GuidelineSpecifiedDocumentContextParameter"))
            .and_then(|n| n.child_text(RAM, "ID"))
            .and_then(Profile::parse)
            .ok_or(Error::UnknownProfile)?;
        Ok(Self {
            root,
            profile,
            xml: xml.to_owned(),
        })
    }
    /// Guideline detected by getProfileId.
    pub fn profile(&self) -> Profile {
        self.profile
    }
    /// Exchanged document containing the ID and type code.
    pub fn header(&self) -> Option<Element<'_>> {
        self.root.child(RSM, "ExchangedDocument").map(Element)
    }
    /// Date text and format from getDocumentInformation.
    pub fn issue_date(&self) -> Option<(&str, Option<&str>)> {
        let date = self
            .header()?
            .field("IssueDateTime")?
            .0
            .child(UDT, "DateTimeString")?;
        Some((&date.text, date.attr("format")))
    }
    /// Supply chain transaction.
    pub fn transaction(&self) -> Option<Element<'_>> {
        self.root.child(RSM, "SupplyChainTradeTransaction").map(Element)
    }
    /// Header trade settlement.
    pub fn settlement(&self) -> Option<Element<'_>> {
        self.transaction()?.field("ApplicableHeaderTradeSettlement")
    }
    /// Items traversed by firstDocumentPosition and nextDocumentPosition.
    pub fn lines(&self) -> impl Iterator<Item = Element<'_>> {
        self.transaction()
            .into_iter()
            .flat_map(|e| e.children("IncludedSupplyChainTradeLineItem"))
    }
    /// Entries read by getDocumentTax.
    pub fn taxes(&self) -> impl Iterator<Item = Element<'_>> {
        self.settlement()
            .into_iter()
            .flat_map(|e| e.children("ApplicableTradeTax"))
    }
    /// Entries read by getDocumentAllowanceCharge.
    pub fn allowances_and_charges(&self) -> impl Iterator<Item = Element<'_>> {
        self.settlement()
            .into_iter()
            .flat_map(|e| e.children("SpecifiedTradeAllowanceCharge"))
    }
    /// Entries read by getDocumentPaymentTerm.
    pub fn payment_terms(&self) -> impl Iterator<Item = Element<'_>> {
        self.settlement()
            .into_iter()
            .flat_map(|e| e.children("SpecifiedTradePaymentTerms"))
    }
    /// Run an external XSD or Schematron validator, preserving its error.
    pub fn validate_with<E>(&self, check: impl FnOnce(Profile, &str) -> Result<(), E>) -> Result<(), E> {
        check(self.profile, &self.xml)
    }
}

mod validate;
pub use validate::Violation;
mod getters;
pub use getters::*;
pub(crate) const QDT: &str = "urn:un:unece:uncefact:data:standard:QualifiedDataType:100";
impl<'a> Element<'a> {
    fn step(self, name: &str) -> Option<Self> {
        match name {
            "ExchangedDocument" | "ExchangedDocumentContext" | "SupplyChainTradeTransaction" => {
                self.0.child(RSM, name).map(Self)
            }
            "DateTimeString" | "DateString" | "Indicator" => self
                .0
                .child(UDT, name)
                .or_else(|| self.0.child(QDT, name))
                .map(Self),
            _ => self.field(name),
        }
    }
    fn scalar(mut self, path: &str) -> &'a str {
        if path.is_empty() {
            return self.text();
        }
        if path == "taxTotal" || path == "foreignTax" {
            let settlement = self
                .step("SupplyChainTradeTransaction")
                .and_then(|e| e.field("ApplicableHeaderTradeSettlement"));
            let Some(settlement) = settlement else { return "" };
            let field = if path == "foreignTax" {
                "TaxCurrencyCode"
            } else {
                "InvoiceCurrencyCode"
            };
            let currency = settlement.scalar(field);
            if path == "foreignTax" && currency.is_empty() {
                return "";
            }
            for tax in settlement.all("SpecifiedTradeSettlementHeaderMonetarySummation/TaxTotalAmount") {
                let code = tax.attribute("currencyID").unwrap_or_default();
                if code == currency || code.is_empty() && path == "taxTotal" {
                    return tax.text();
                }
            }
            return "";
        }
        for name in path.split('/') {
            if let Some(attr) = name.strip_prefix('@') {
                return self.attribute(attr).unwrap_or_default();
            }
            let Some(next) = self.step(name) else { return "" };
            self = next;
        }
        self.text()
    }
    fn all(mut self, path: &str) -> Vec<Self> {
        let mut names = path.split('/').peekable();
        while let Some(name) = names.next() {
            if names.peek().is_none() {
                return self.children(name).collect();
            }
            let Some(next) = self.step(name) else {
                return Vec::new();
            };
            self = next;
        }
        Vec::new()
    }
    fn texts(self, path: &str) -> Vec<&'a str> {
        if let Some((key, field)) = path.split_once('/')
            && matches!(key, "AppliedTradeTax" | "GlobalID")
        {
            return self.children(key).map(|e| e.scalar(field)).collect();
        }
        self.all(path).into_iter().map(Self::text).collect()
    }
}

impl Document {
    /// Borrow the exact source XML.
    pub fn xml(&self) -> &str {
        &self.xml
    }
}
impl Document {
    /// Borrow the root element for generic traversal.
    pub fn root(&self) -> Element<'_> {
        Element(&self.root)
    }
    /// Stream an ordered tree to a writer, retaining repeated elements.
    pub fn json(&self, mut output: impl std::io::Write) -> std::io::Result<()> {
        fn walk(x: &XmlNode, out: &mut dyn std::io::Write) -> std::io::Result<()> {
            out.write_all(br#"{"Name":"#)?;
            serde_json::to_writer(&mut *out, &x.local_name)?;
            out.write_all(br#","Text":"#)?;
            serde_json::to_writer(&mut *out, &x.text)?;
            out.write_all(br#","Attributes":["#)?;
            for (i, (name, value)) in x.attributes.iter().enumerate() {
                if i > 0 {
                    out.write_all(b",")?;
                }
                out.write_all(br#"{"Name":"#)?;
                serde_json::to_writer(&mut *out, name)?;
                out.write_all(br#","Value":"#)?;
                serde_json::to_writer(&mut *out, value)?;
                out.write_all(b"}")?;
            }
            out.write_all(br#"],"Children":["#)?;
            for (i, child) in x.children.iter().enumerate() {
                if i > 0 {
                    out.write_all(b",")?;
                }
                walk(child, out)?;
            }
            out.write_all(b"]}")
        }
        walk(&self.root, &mut output)
    }
    /// Keep only fields available in the target profile. Verify the resulting document separately.
    pub fn convert(&self, target: Profile) -> Result<String, Error> {
        if target == self.profile() {
            return Ok(self.xml.clone());
        }
        let mask = match target {
            Profile::Minimum => 1,
            Profile::BasicWL => 2,
            Profile::Basic => 4,
            Profile::Extended => 16,
            _ => 8,
        };
        let skeleton = crate::Builder::new(target).xml()?;
        let (context, _) = skeleton
            .split_once("  <rsm:ExchangedDocument>")
            .or_else(|| skeleton.split_once("  <rsm:ExchangedDocument/>"))
            .ok_or(Error::InvalidField("context"))?;
        let mut out = context.to_owned();
        fn walk(x: &XmlNode, path: &str, indent: &str, mask: u8, out: &mut String) -> Result<(), Error> {
            if out.len() > DEFAULT_MAX_XML_BYTES {
                return Err(Error::InvalidField("converted XML size"));
            }
            let path = format!("{path}{}", x.local_name);
            if paths::mask(&path) & mask == 0 {
                return Ok(());
            }
            let prefix = match x.namespace.as_str() {
                RAM => "ram",
                RSM => "rsm",
                UDT => "udt",
                QDT => "qdt",
                _ => return Ok(()),
            };
            let tag = format!("{prefix}:{}", x.local_name);
            out.push_str(&format!("{indent}<{tag}"));
            for (n, v) in &x.attributes {
                out.push_str(&format!(" {n}=\"{}\"", quick_xml::escape::escape(v)))
            }
            if x.children.is_empty() && x.text.is_empty() {
                out.push_str("/>\n");
                return Ok(());
            }
            out.push('>');
            if x.children.is_empty() {
                out.push_str(&quick_xml::escape::escape(&x.text))
            } else {
                out.push('\n');
                let path = path + "/";
                let more = format!("{indent}  ");
                for c in &x.children {
                    walk(c, &path, &more, mask, out)?
                }
                out.push_str(indent)
            }
            out.push_str(&format!("</{tag}>\n"));
            Ok(())
        }
        for n in &self.root.children {
            walk(n, "", "  ", mask, &mut out)?
        }
        out.push_str("</rsm:CrossIndustryInvoice>\n");
        if out.len() > DEFAULT_MAX_XML_BYTES {
            return Err(Error::InvalidField("converted XML size"));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(id: &str) -> String {
        format!(
            r#"<CrossIndustryInvoice xmlns="{RSM}" xmlns:a="{RAM}">
<ExchangedDocumentContext><a:GuidelineSpecifiedDocumentContextParameter><a:ID>{id}</a:ID></a:GuidelineSpecifiedDocumentContextParameter></ExchangedDocumentContext>
<ExchangedDocument><a:ID>TEST &amp; 紙</a:ID><a:IssueDateTime><d:DateTimeString xmlns:d="{UDT}" format="102">20240229</d:DateTimeString></a:IssueDateTime></ExchangedDocument>
<SupplyChainTradeTransaction>
<a:IncludedSupplyChainTradeLineItem/><a:IncludedSupplyChainTradeLineItem/>
<a:ApplicableHeaderTradeSettlement><a:ApplicableTradeTax/><a:SpecifiedTradeAllowanceCharge/><a:SpecifiedTradePaymentTerms/></a:ApplicableHeaderTradeSettlement>
</SupplyChainTradeTransaction></CrossIndustryInvoice>"#
        )
    }
    #[test]
    fn profiles() -> Result<(), Error> {
        use Profile::*;
        for p in [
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
            for id in [
                p.guideline().to_string(),
                p.guideline().replace("factur-x.eu:1p0", "zugferd.de:2p0"),
            ] {
                let xml = sample(&id);
                let d = Document::read(&xml)?;
                assert_eq!(d.profile(), p);
                assert_eq!(
                    d.header().and_then(|e| e.field("ID")).map(Element::text),
                    Some("TEST & 紙")
                );
                assert_eq!(d.issue_date(), Some(("20240229", Some("102"))));
                assert_eq!(d.lines().count(), 2);
                assert_eq!(d.taxes().count(), 1);
                assert_eq!(d.allowances_and_charges().count(), 1);
                assert_eq!(d.payment_terms().count(), 1);
                assert_eq!(
                    d.validate_with(|profile, input| {
                        assert_eq!(profile, p);
                        assert_eq!(input, xml);
                        Err(42)
                    }),
                    Err(42)
                );
            }
        }
        Ok(())
    }
    #[test]
    fn fields() -> Result<(), Error> {
        let xml=sample(Profile::Extended.guideline()).replace("<a:ApplicableHeaderTradeSettlement>",r#"
 <a:ApplicableHeaderTradeAgreement><a:SellerTradeParty>
 <a:SpecifiedTaxRegistration><a:ID schemeID="VA">INVALID-TEST</a:ID></a:SpecifiedTaxRegistration>
 </a:SellerTradeParty></a:ApplicableHeaderTradeAgreement>
 <a:ApplicableHeaderTradeSettlement><a:TaxCurrencyCode>USD</a:TaxCurrencyCode><a:InvoiceCurrencyCode>EUR</a:InvoiceCurrencyCode>
 <a:SpecifiedTradeSettlementHeaderMonetarySummation>
 <a:TaxTotalAmount currencyID="USD">2.00</a:TaxTotalAmount>
 <a:TaxTotalAmount currencyID="EUR">1.80</a:TaxTotalAmount>
 </a:SpecifiedTradeSettlementHeaderMonetarySummation>"#);
        let d = Document::read(&xml)?;
        assert_eq!(d.get_document_information().document_date, "20240229");
        assert_eq!(d.get_document_information().document_no, "TEST & 紙");
        assert_eq!(d.get_document_summation().tax_total_amount, "1.80");
        assert_eq!(d.get_document_foreign_currency().foreign_tax_amount, "2.00");
        let ids = d.get_document_seller_tax_registration();
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0].scheme_id, "VA");
        assert_eq!(ids[0].identifier, "INVALID-TEST");
        Ok(())
    }
    #[test]
    fn invalid_input() {
        let xml = sample(Profile::Extended.guideline());
        for input in [
            String::new(),
            sample("unknown"),
            format!("<!DOCTYPE x>{xml}"),
            xml.repeat(2),
            xml.replace(RAM, "urn:foreign"),
            xml.replace("&amp;", "&undefined;"),
            "<a>".repeat(65) + &"</a>".repeat(65),
        ] {
            assert!(Document::read(&input).is_err());
        }
    }
}
