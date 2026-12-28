//! 🧩️ SpreadsheetML package decoding and byte-shape sniffing.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::refusal::XlsxError;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{expanded_element_name, namespace_scope, workbook_media_type_matches, REL_TYPE_OFFICE_DOCUMENT_STRICT, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::xlsx_part_is_xml;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_bytes, xml_document_from_text, utf16::{utf16_signature, Utf16Decoder, Utf16Signature}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{self, REL_TYPE_OFFICE_DOCUMENT};

/// 📥️ Reads either an internal XLSX snapshot or the original physical workbook.
pub fn decode_xlsx_source(data: &[u8]) -> Result<XlsxSnapshot, store::PackError> {
    if data.starts_with(&store::semio_format::BINARY_MAGIC) {
        return <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(data);
    }
    decode_xlsx(data).map_err(|error| store::PackError::from(semio_framework_value::ValueError::from(error)))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_xlsx(data: &[u8]) -> Result<XlsxSnapshot, XlsxError> {
    let mut opc = opc::decode_opc(data)?;
    let mut xml_parts = Vec::new();
    let mut binary_parts = Vec::new();
    for part in std::mem::take(&mut opc.parts) {
        if xlsx_part_is_xml(&part.content_type) {
            let document = xml_document_from_bytes(&part.bytes).map_err(|detail| XlsxError::Xml { part: part.path.clone(), detail })?;
            xml_parts.push(XlsxXmlPart { path: part.path, content_type: part.content_type, document });
        } else {
            binary_parts.push(part);
        }
    }
    opc.parts = binary_parts;
    let snapshot = XlsxSnapshot::from_parts(opc, xml_parts);
    snapshot.validate_authority()?;
    Ok(snapshot)
}
//#endregion 🔖️Codec

//#region 🔖️Sniff
/// 🕵️ Real xlsx sniff: OPC-shaped bytes whose root officeDocument relationship resolves to a
/// SpreadsheetML workbook content type, independent from the package author's chosen part path.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn sniff_xlsx_bytes(data: &[u8]) -> bool {
    let Ok(opc) = opc::decode_opc(data) else { return false };
    let path = opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT).or_else(|| opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT_STRICT));
    path.and_then(|path| opc.content_types.resolve(&path)).is_some_and(workbook_media_type_matches)
}
/// 🧭️ Names the ECMA-376 subset a physical workbook is written in, from the namespace of its main workbook part (`None` for bytes that are no OPC package, have no workbook part or declare neither namespace).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn sniff_xlsx_subset(data: &[u8]) -> Option<&'static str> {
    let opc = opc::decode_opc(data).ok()?;
    let path = opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT).or_else(|| opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT_STRICT))?;
    let part = opc.parts.iter().find(|part| part.path.trim_start_matches('/') == path.trim_start_matches('/'))?;
    let transcoded;
    let tag = match utf16_signature(&part.bytes[..part.bytes.len().min(4)], true) {
        Utf16Signature::Utf16 { order, bom_bytes } => {
            transcoded = utf16_root_start_tag(&part.bytes[bom_bytes..], order)?;
            transcoded.as_str()
        }
        _ => std::str::from_utf8(root_start_tag(&part.bytes)).ok()?,
    };
    let tag = tag.strip_suffix('>')?.trim_end();
    let document = xml_document_from_text(&format!("{}/>", tag.strip_suffix('/').unwrap_or(tag))).ok()?;
    let root = document.root?;
    let XmlNode::Element { name, .. } = &root else { return None };
    let (namespace, local) = expanded_element_name(name, &namespace_scope(&[], &root)).ok()?;
    match (namespace.as_str(), local.as_str()) {
        (SML_NS_STRICT, "workbook") => Some("strict"),
        (SML_NS, "workbook") => Some("transitional"),
        _ => None,
    }
}

fn utf16_root_start_tag(bytes: &[u8], order: semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::utf16::Utf16Order) -> Option<String> {
    let mut decoder = Utf16Decoder::new(order);
    let mut prefix = String::new();
    for byte in bytes {
        decoder.push(*byte).ok()?;
        let Some(character) = decoder.pop() else { continue };
        prefix.push(character);
        if character != '>' { continue; }
        let candidate = root_start_tag(prefix.as_bytes());
        if candidate.is_empty() { prefix.clear(); continue; }
        if candidate.starts_with(b"<?") || candidate.starts_with(b"<!") { continue; }
        let mut quote = None;
        for byte in candidate.iter().copied() {
            match (quote, byte) {
                (Some(open), value) if open == value => quote = None,
                (Some(_), _) => {},
                (None, b'\'' | b'"') => quote = Some(byte),
                (None, b'>') => return String::from_utf8(candidate.to_vec()).ok(),
                _ => {},
            }
        }
    }
    None
}

/// 🏷️ The whole start tag of the root element, wherever the declarations sit inside it: the prolog, comments and processing instructions before it are skipped and quoted attribute values may contain `>`. The root element's own namespace can only be declared there, so no fixed byte window is needed.
fn root_start_tag(bytes: &[u8]) -> &[u8] {
    let mut at = 0;
    while let Some(offset) = bytes[at..].iter().position(|byte| *byte == b'<') {
        let start = at + offset;
        let skip = match bytes.get(start + 1) {
            Some(b'?') => Some(&b"?>"[..]),
            Some(b'!') if bytes[start..].starts_with(b"<!--") => Some(&b"-->"[..]),
            Some(b'!') => Some(&b">"[..]),
            _ => None,
        };
        if let Some(terminator) = skip {
            match bytes[start..].windows(terminator.len()).position(|window| window == terminator) {
                Some(end) => at = start + end + terminator.len(),
                None => return &bytes[start..],
            }
            continue;
        }
        let mut quote = None;
        for (index, byte) in bytes[start..].iter().enumerate() {
            match (quote, *byte) {
                (Some(open), byte) if byte == open => quote = None,
                (Some(_), _) => {}
                (None, b'"' | b'\'') => quote = Some(*byte),
                (None, b'>') => return &bytes[start..=start + index],
                (None, _) => {}
            }
        }
        return &bytes[start..];
    }
    &[]
}
//#endregion 🔖️Sniff
