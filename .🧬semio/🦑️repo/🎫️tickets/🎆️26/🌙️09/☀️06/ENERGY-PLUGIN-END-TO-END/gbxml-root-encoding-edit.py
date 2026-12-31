from pathlib import Path
import sys
import hashlib

xml, cursor, gbxml, routes, unchanged_unit, fixture, editor_law = map(Path, sys.argv[1:])
paths = [xml, cursor, gbxml, routes, editor_law]
old = {path: path.read_text() for path in paths}
next_source = old.copy()

def change(path, before, after):
    assert next_source[path].count(before) == 1, (path, before[:95])
    next_source[path] = next_source[path].replace(before, after)

change(xml, "    empty: bool,\n}", "    pub(crate) empty: bool,\n}")
change(xml, '''pub fn xml_document_from_bytes(bytes: &[u8]) -> Result<crate::schema::snapshot::XmlDocument, String> {
    use utf16::{utf16_signature, Utf16Decoder, Utf16Signature};''', '''pub fn xml_document_from_bytes(bytes: &[u8]) -> Result<crate::schema::snapshot::XmlDocument, String> {
    xml_document_from_bytes_if_root(bytes, |_, _| true).map(Option::unwrap_or_default)
}

/// 🔎️ Identifies UTF-16 transport for XML without allocating a text buffer.
pub fn is_utf16_xml_document(bytes: &[u8]) -> bool {
    use utf16::{utf16_signature, Utf16Order, Utf16Signature};

    let Utf16Signature::Utf16 { order, bom_bytes } = utf16_signature(&bytes[..bytes.len().min(4)], true) else {
        return false;
    };
    bytes[bom_bytes..].chunks_exact(2)
        .map(|pair| match order {
            Utf16Order::Little => u16::from_le_bytes([pair[0], pair[1]]),
            Utf16Order::Big => u16::from_be_bytes([pair[0], pair[1]]),
        })
        .find(|character| !matches!(character, 0x9 | 0xa | 0xd | 0x20))
        .is_some_and(|character| character == u16::from(b'<'))
}

/// 🔤️ Selects the parsed root from UTF-8 or UTF-16 XML and checks the physical encoding.
pub fn xml_document_from_bytes_if_root(
    bytes: &[u8],
    accept: impl Fn(&str, &[crate::schema::snapshot::XmlAttr]) -> bool,
) -> Result<Option<crate::schema::snapshot::XmlDocument>, String> {
    use utf16::{utf16_signature, Utf16Decoder, Utf16Signature};''')
change(xml, r'''            loop { match cursor.advance(4096)? { XmlCursorStep::More => {}, XmlCursorStep::Complete(document) => return Ok(document) } }
        }
        _ => xml_document_from_text(std::str::from_utf8(bytes).map_err(|_| "not valid UTF-8".to_string())?),''', r'''            loop {
                match cursor.advance_if_root(4096, &accept)? {
                    Some(XmlCursorStep::More) => {}
                    Some(XmlCursorStep::Complete(document)) => return Ok(Some(document)),
                    None => return Ok(None),
                }
            }
        }
        _ => {
            let text = std::str::from_utf8(bytes).map_err(|_| "not valid UTF-8".to_string())?;
            xml_document_from_text_if_root(text.trim_start_matches('\u{feff}'), accept)
        }''')

change(cursor, '''use super::{parse_attrs, parse_misc, parse_name, parse_xml_declaration_prolog, skip_ws, xml_unescape_text};''', '''use super::{parse_attrs, parse_element_head, parse_misc, parse_name, parse_xml_declaration_prolog, skip_ws, xml_unescape_text};''')
change(cursor, '''    pub fn advance(&mut self, budget: usize) -> Result<XmlCursorStep, String> {
        let goal = self.pos.saturating_add(budget.max(1));
        loop {
            match self.phase {
                Phase::Done => return Err("XML document cursor already completed".into()),
                Phase::Prolog => self.prolog_step()?,
                Phase::Content => self.token()?,
                Phase::Epilog => return self.epilog_step().map(XmlCursorStep::Complete),
            }
            if self.pos >= goal {
                return Ok(XmlCursorStep::More);
            }
        }
    }''', '''    pub fn advance(&mut self, budget: usize) -> Result<XmlCursorStep, String> {
        match self.advance_if_root(budget, &|_, _| true)? {
            Some(step) => Ok(step),
            None => unreachable!("ordinary XML parsing accepts every root"),
        }
    }

    pub(super) fn advance_if_root(
        &mut self,
        budget: usize,
        accept: &impl Fn(&str, &[XmlAttr]) -> bool,
    ) -> Result<Option<XmlCursorStep>, String> {
        let goal = self.pos.saturating_add(budget.max(1));
        loop {
            match self.phase {
                Phase::Done => return Err("XML document cursor already completed".into()),
                Phase::Prolog => self.prolog_step()?,
                Phase::Content if self.open.is_empty() => {
                    if !self.open_root(accept)? {
                        self.phase = Phase::Done;
                        return Ok(None);
                    }
                }
                Phase::Content => self.token()?,
                Phase::Epilog => return self.epilog_step().map(|document| Some(XmlCursorStep::Complete(document))),
            }
            if self.pos >= goal {
                return Ok(Some(XmlCursorStep::More));
            }
        }
    }''')
change(cursor, '''    fn token(&mut self) -> Result<(), String> {
        let source = &self.text[self.start..self.end];
        let mut pos = self.pos;
        let Some(parent) = self.open.last_mut() else {
            if pos >= source.len() || !source[pos..].starts_with('<') {
                return Err("expected element start".into());
            }
            if source[pos..].starts_with("</") {
                return Err("unexpected closing tag".into());
            }
            let node = Self::start_tag(source, &mut pos, &mut self.open)?;
            self.pos = pos;
            if let Some(node) = node {
                self.attach(node);
            }
            return Ok(());
        };''', '''    fn open_root(&mut self, accept: &impl Fn(&str, &[XmlAttr]) -> bool) -> Result<bool, String> {
        let source = &self.text[self.start..self.end];
        let head = parse_element_head(source, &mut self.pos)?;
        if !accept(&head.name, &head.attrs) {
            return Ok(false);
        }
        let children = Vec::new();
        if head.empty {
            self.attach(XmlNode::Element { name: head.name, attrs: head.attrs, children });
        } else {
            self.open.push(OpenElement { name: head.name, attrs: head.attrs, children });
        }
        Ok(true)
    }

    fn token(&mut self) -> Result<(), String> {
        let source = &self.text[self.start..self.end];
        let mut pos = self.pos;
        let parent = self.open.last().expect("XML child decoding requires an open element");''')

change(gbxml, '''use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text_if_root;''', '''use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_bytes_if_root, xml_document_from_text_if_root};
pub use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::is_utf16_xml_document;''')
change(gbxml, r'''    let document = xml_document_from_text_if_root(text.trim_start_matches('\u{feff}'), accepts_root)
        .map_err(GbxmlImportError::invalid)?
        .ok_or(GbxmlImportError::NotGbxml)?;
    document.root.as_ref().and_then(Element::of).ok_or(GbxmlImportError::NotGbxml)
}''', r'''    let document = xml_document_from_text_if_root(text.trim_start_matches('\u{feff}'), accepts_root)
        .map_err(GbxmlImportError::invalid)?;
    document_root(document)
}

fn document_root(document: Option<XmlDocument>) -> Result<Element, GbxmlImportError> {
    document.and_then(|document| document.root.as_ref().and_then(Element::of)).ok_or(GbxmlImportError::NotGbxml)
}''')
change(gbxml, '''/// 📦️ The gbXML snapshot and every element skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, GbxmlImportError> {
    let text = std::str::from_utf8(bytes).map_err(|error| GbxmlImportError::invalid(format!("gbXML: invalid UTF-8: {error}")))?;
    let (model, notices) = decode_root(read_root(text)?).map_err(GbxmlImportError::invalid)?;''', '''fn model_from_bytes(bytes: &[u8]) -> Result<(Model, Vec<Notice>), GbxmlImportError> {
    let document = xml_document_from_bytes_if_root(bytes, accepts_root).map_err(GbxmlImportError::invalid)?;
    decode_root(document_root(document)?).map_err(GbxmlImportError::invalid)
}

/// 📦️ The gbXML snapshot and every element skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, GbxmlImportError> {
    let (model, notices) = model_from_bytes(bytes)?;''')
change(routes, '''/// 📥️ The snapshot of a file of any accepted format with every object it skipped or approximated.''', '''fn deserialize_gbxml(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, ImportError> {
    crate::gbxml::deserialize_bytes(bytes).map_err(|error| match error {
        crate::gbxml::GbxmlImportError::NotGbxml => ImportError::NotGbxml,
        crate::gbxml::GbxmlImportError::Invalid(error) => ImportError::Text(error),
    })
}

/// 📥️ The snapshot of a file of any accepted format with every object it skipped or approximated.''')
change(routes, r'''    let text = std::str::from_utf8(bytes).map_err(ImportError::NotUtf8)?;
    match text.trim_start_matches('\u{feff}').trim_start().chars().next() {
        Some('<') => crate::gbxml::deserialize_bytes(bytes).map_err(|error| match error {
            crate::gbxml::GbxmlImportError::NotGbxml => ImportError::NotGbxml,
            crate::gbxml::GbxmlImportError::Invalid(error) => ImportError::Text(error),
        }),''', r'''    if crate::gbxml::is_utf16_xml_document(bytes) {
        return deserialize_gbxml(bytes);
    }
    let text = std::str::from_utf8(bytes).map_err(ImportError::NotUtf8)?;
    match text.trim_start_matches('\u{feff}').trim_start().chars().next() {
        Some('<') => deserialize_gbxml(bytes),''')

next_source[editor_law] += r"""
#[test]
fn utf16_gbxml_opens_the_same_building_in_both_byte_orders() {
    fn encoded(text: &str, little: bool, bom: bool) -> Vec<u8> {
        let units = std::iter::once(0xfeff).take(usize::from(bom)).chain(text.encode_utf16());
        units.flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect()
    }

    let xml = include_str!("../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml")
        .replace("Two rooms", "Räum 🌿");
    let plain = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(xml.as_bytes()).expect("UTF-8");
    let saved = <EnergyModelEditor as ArtifactEditor>::encode_natural_file(&plain).expect("UTF-8 building export");
    for (little, bom, encoding) in [(true, true, "UTF-16"), (false, true, "UTF-16"), (true, false, "UTF-16LE"), (false, false, "UTF-16BE")] {
        let bytes = encoded(&xml.replace("UTF-8", encoding), little, bom);
        let opened = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(&bytes).expect(encoding);
        assert_eq!(<EnergyModelEditor as ArtifactEditor>::encode_natural_file(&opened).unwrap(), saved, "{encoding} LE={little} BOM={bom}");
    }

    let foreign = encoded("<?xml version=\"1.0\" encoding=\"UTF-16\"?><project><unclosed", false, true);
    let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(&foreign).expect_err("foreign root");
    assert!(error.to_string().contains("energy.import.not-gbxml"), "{error}");
    let conflicting = encoded(&xml.replace("UTF-8", "UTF-16BE"), true, true);
    assert!(<EnergyModelEditor as ArtifactEditor>::decode_natural_file(&conflicting).is_err());
    let mut malformed = encoded(&xml.replace("UTF-8", "UTF-16"), true, true);
    malformed.push(0);
    assert!(<EnergyModelEditor as ArtifactEditor>::decode_natural_file(&malformed).is_err());
}
"""
assert fixture.is_file() and unchanged_unit.is_file()
for path in paths:
    assert path.read_text() == old[path], path
for path in paths:
    path.write_text(next_source[path])
    print(hashlib.sha256(path.read_bytes()).hexdigest(), path)
