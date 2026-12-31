from pathlib import Path
import sys
import hashlib

xml, importer, tests, fixture, any_import, natural, io, editor_law = map(Path, sys.argv[1:])
paths = [xml, importer, tests, any_import, natural, io, editor_law]
old = {path: path.read_text() for path in paths}
next_source = old.copy()

def change(path, before, after):
    assert next_source[path].count(before) == 1, (path, before[:95])
    next_source[path] = next_source[path].replace(before, after)

change(xml, """pub(crate) fn parse_node(s: &str, pos: &mut usize) -> Result<XmlNode, String> {
    if *pos >= s.len() || !s[*pos..].starts_with('<') {""", """pub(crate) fn parse_node(s: &str, pos: &mut usize) -> Result<XmlNode, String> {
    let head = parse_element_head(s, pos)?;
    parse_element_body(s, pos, head)
}

pub(crate) struct ElementHead {
    pub(crate) name: String,
    pub(crate) attrs: Vec<XmlAttr>,
    empty: bool,
}

pub(crate) fn parse_element_head(s: &str, pos: &mut usize) -> Result<ElementHead, String> {
    if *pos >= s.len() || !s[*pos..].starts_with('<') {""")
change(xml, """    if s[*pos..].starts_with("/>") {
        *pos += 2;
        return Ok(XmlNode::Element { name, attrs, children: vec![] });
    }
    if !s[*pos..].starts_with('>') {
        return Err("expected > or />".into());
    }
    *pos += 1;
    let mut children = Vec::new();""", """    let empty = s[*pos..].starts_with("/>");
    if !empty && !s[*pos..].starts_with('>') {
        return Err("expected > or />".into());
    }
    *pos += if empty { 2 } else { 1 };
    Ok(ElementHead { name, attrs, empty })
}

pub(crate) fn parse_element_body(s: &str, pos: &mut usize, head: ElementHead) -> Result<XmlNode, String> {
    let ElementHead { name, attrs, empty } = head;
    if empty {
        return Ok(XmlNode::Element { name, attrs, children: Vec::new() });
    }
    let mut children = Vec::new();""")
change(xml, """pub fn xml_document_from_text(text: &str) -> Result<XmlDocument, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(XmlDocument::default());
    }
    let mut pos = 0;
    let declaration = crate::standards::v1_0::subsets::base::io::text::snapshot::parse_xml_declaration_prolog(trimmed, &mut pos)?;
    let (doctype, prolog) = crate::standards::v1_0::subsets::base::io::text::snapshot::parse_misc(trimmed, &mut pos, true)?;
    let root = crate::standards::v1_0::subsets::base::io::text::snapshot::parse_node(trimmed, &mut pos)?;""", """pub fn xml_document_from_text(text: &str) -> Result<XmlDocument, String> {
    xml_document_from_text_if_root(text, |_, _| true).map(Option::unwrap_or_default)
}

/// 🧭️ Reads an XML document only when its parsed root name and attributes are accepted.
pub fn xml_document_from_text_if_root(
    text: &str,
    accept: impl FnOnce(&str, &[crate::schema::snapshot::XmlAttr]) -> bool,
) -> Result<Option<XmlDocument>, String> {
    use super::{parse_element_body, parse_element_head, parse_misc, parse_xml_declaration_prolog};

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let mut pos = 0;
    let declaration = parse_xml_declaration_prolog(trimmed, &mut pos)?;
    let (doctype, prolog) = parse_misc(trimmed, &mut pos, true)?;
    let head = parse_element_head(trimmed, &mut pos)?;
    if !accept(&head.name, &head.attrs) {
        return Ok(None);
    }
    let root = parse_element_body(trimmed, &mut pos, head)?;""")
change(xml, """    validate_xml_document_boundaries(&document)?;
    Ok(document)
}






















//#endregion 🔖️XmlTextCodec""", """    validate_xml_document_boundaries(&document)?;
    Ok(Some(document))
}

//#endregion 🔖️XmlTextCodec""")

change(importer, """use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;""", """use semio_framework_diagnostic::{TextError, TextSpan, notice::{Notice, Noticed}};
use semio_framework_value::ValueRefusalKind;
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text_if_root;""")
change(importer, r"""/// 📥️ Decodes gbXML text into the engine model and the notices of everything it could not carry.
pub fn decode_model(text: &str) -> Result<(Model, Vec<Notice>), String> {
    let document = xml_document_from_text(text.trim_start_matches('\u{feff}'))?;
    let root = document.root.as_ref().and_then(Element::of).filter(|root| root.name == "gbXML").ok_or("gbXML: the root element is not gbXML")?;""", r"""const GBXML_NAMESPACE: &str = "http://www.gbxml.org/schema";

fn accepts_root(name: &str, attrs: &[XmlAttr]) -> bool {
    if let Some((prefix, local)) = name.split_once(':') {
        return !prefix.is_empty() && local == "gbXML" && attrs.iter().any(|attr|
            attr.name.strip_prefix("xmlns:") == Some(prefix) && attr.value == GBXML_NAMESPACE);
    }
    name == "gbXML" && attrs.iter().find(|attr| attr.name == "xmlns")
        .is_none_or(|attr| attr.value.is_empty() || attr.value == GBXML_NAMESPACE)
}

fn read_root(text: &str) -> Result<Element, GbxmlImportError> {
    let document = xml_document_from_text_if_root(text.trim_start_matches('\u{feff}'), accepts_root)
        .map_err(GbxmlImportError::invalid)?
        .ok_or(GbxmlImportError::NotGbxml)?;
    document.root.as_ref().and_then(Element::of).ok_or(GbxmlImportError::NotGbxml)
}

/// 📥️ Decodes gbXML text into the engine model and the notices of everything it could not carry.
pub fn decode_model(text: &str) -> Result<(Model, Vec<Notice>), String> {
    decode_root(read_root(text).map_err(|error| error.to_string())?)
}

fn decode_root(root: Element) -> Result<(Model, Vec<Notice>), String> {""")
change(importer, r"""/// 📥️ The io-leaf entry point: gbXML bytes as this artifact's snapshot with every element it skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, semio_framework_diagnostic::TextError> {
    let refused = |message: String| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message, semio_framework_diagnostic::TextSpan::at(1, 1));
    let text = std::str::from_utf8(bytes).map_err(|error| refused(format!("gbXML: invalid UTF-8: {error}")))?;
    let (model, notices) = decode_model(text).map_err(refused)?;
    let value = EnergyModelSnapshot::from_model(&model).map_err(|error| refused(format!("gbXML: {error}")))?;
    Ok(Noticed { value, notices })
}

/// 🔎️ Whether a text is a gbXML document rather than another XML format.
pub fn is_gbxml(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').trim_start().starts_with('<') && text.contains("<gbXML")
}""", """/// 🛂️ Distinguishes a foreign root from an invalid gbXML document.
#[derive(Debug)]
pub enum GbxmlImportError {
    NotGbxml,
    Invalid(TextError),
}

impl GbxmlImportError {
    fn invalid(message: String) -> Self {
        Self::Invalid(TextError::new(ValueRefusalKind::InvalidValue, message, TextSpan::at(1, 1)))
    }
}

impl std::fmt::Display for GbxmlImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotGbxml => formatter.write_str("gbXML: the root element is not gbXML"),
            Self::Invalid(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for GbxmlImportError {}

/// 📦️ The gbXML snapshot and every element skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, GbxmlImportError> {
    let text = std::str::from_utf8(bytes).map_err(|error| GbxmlImportError::invalid(format!("gbXML: invalid UTF-8: {error}")))?;
    let (model, notices) = decode_root(read_root(text)?).map_err(GbxmlImportError::invalid)?;
    let value = EnergyModelSnapshot::from_model(&model).map_err(|error| GbxmlImportError::invalid(format!("gbXML: {error}")))?;
    Ok(Noticed { value, notices })
}""")

change(any_import, """    NotUtf8(std::str::Utf8Error),
    Idf""", """    NotUtf8(std::str::Utf8Error),
    NotGbxml,
    Idf""")
change(any_import, """            Self::Idf(error) => write!(formatter, "{error}"),""", """            Self::NotGbxml => formatter.write_str("the XML root element is not gbXML"),
            Self::Idf(error) => write!(formatter, "{error}"),""")
change(any_import, """        Some('<') => crate::gbxml::deserialize_bytes(bytes).map_err(ImportError::Text),""", """        Some('<') => crate::gbxml::deserialize_bytes(bytes).map_err(|error| match error {
            crate::gbxml::GbxmlImportError::NotGbxml => ImportError::NotGbxml,
            crate::gbxml::GbxmlImportError::Invalid(error) => ImportError::Text(error),
        }),""")
change(natural, r"""    if let Ok(text) = std::str::from_utf8(bytes) {
        if text.trim_start_matches('\u{feff}').trim_start().starts_with('<') && !semio_s_artifact_energy_model_import::gbxml::is_gbxml(text) {
            return Err((refused(NOT_GBXML_CODE), NaturalFileNotice::of(NOT_GBXML_CODE)));
        }
    }
    let imported = deserialize_bytes(bytes).map_err(|error| {
        let media = refused(&error);
        let notice = match error {
            ImportError::NotUtf8(_) => NaturalFileNotice::of(NOT_UTF8_CODE),""", """    let imported = deserialize_bytes(bytes).map_err(|error| {
        let media = if matches!(error, ImportError::NotGbxml) { refused(NOT_GBXML_CODE) } else { refused(&error) };
        let notice = match error {
            ImportError::NotGbxml => NaturalFileNotice::of(NOT_GBXML_CODE),
            ImportError::NotUtf8(_) => NaturalFileNotice::of(NOT_UTF8_CODE),""")
change(io, """                    let read = if source.dialect == DEP_EPJSON { crate::import::epjson::deserialize_bytes(bytes) } else { crate::import::gbxml::deserialize_bytes(bytes) };
                    return read.map(composed).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() });""", """                    let read = if source.dialect == DEP_EPJSON {
                        crate::import::epjson::deserialize_bytes(bytes).map_err(|error| error.to_string())
                    } else {
                        crate::import::gbxml::deserialize_bytes(bytes).map_err(|error| error.to_string())
                    };
                    return read.map(composed).map_err(|message| ComposeError { message, diagnostics: Vec::new() });""")

next_source[tests] += r"""
#[test]
fn routes_xml_by_its_parsed_root() {
    let cases = parse(include_str!("../🧫️fixtures/root-route.json"), JsonMemberPolicy::Reject).expect("root route fixture");
    for row in cases.as_array().expect("root cases") {
        let name = row.get("kind").and_then(Value::as_str).expect("case name");
        let text = row.get("xml").and_then(Value::as_str).expect("case XML");
        let accepted = row.get("accepted").and_then(Value::as_bool).expect("case disposition");
        let outcome = read_root(text);
        if accepted {
            assert!(outcome.is_ok(), "{name}: {outcome:?}");
        } else {
            assert!(matches!(outcome, Err(GbxmlImportError::NotGbxml)), "{name}: {outcome:?}");
        }
    }

    assert!(matches!(read_root("<project><unclosed"), Err(GbxmlImportError::NotGbxml)));
    assert!(matches!(read_root("<gbXML><unclosed"), Err(GbxmlImportError::Invalid(_))));
}
"""

next_source[editor_law] += r"""
#[test]
fn natural_gbxml_recognizes_the_qualified_root_and_refuses_foreign_xml() {
    let xml = include_str!("../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml");
    let plain = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(xml.as_bytes()).expect("unprefixed");
    let prefixed = xml.replace("<gbXML ", "<gb:gbXML xmlns:gb=\"http://www.gbxml.org/schema\" ").replace("</gbXML>", "</gb:gbXML>");
    let qualified = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(prefixed.as_bytes()).expect("namespace-qualified");
    assert_eq!(<EnergyModelEditor as ArtifactEditor>::encode_natural_file(&plain).unwrap(),
        <EnergyModelEditor as ArtifactEditor>::encode_natural_file(&qualified).unwrap());
    for foreign in ["<project><gbXML/></project>", "<gbXML xmlns=\"urn:foreign\"/>", "<!--<gbXML>--><project/>"] {
        let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(foreign.as_bytes()).expect_err(foreign);
        assert!(error.to_string().contains("energy.import.not-gbxml"), "{error}");
    }
}
"""

assert fixture.is_file()
for path in paths:
    assert path.read_text() == old[path], path
for path in paths:
    path.write_text(next_source[path])
    print(hashlib.sha256(path.read_bytes()).hexdigest(), path)
