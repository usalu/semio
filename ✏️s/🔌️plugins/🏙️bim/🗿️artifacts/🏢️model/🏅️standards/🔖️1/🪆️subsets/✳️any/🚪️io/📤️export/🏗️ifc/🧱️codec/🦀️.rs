//! 🧱️ The IFC interchange contract of the `s.bim.model` artifact: Part-21 documents in and out of file bytes, validated against the schema header. IFC4 is read and written here through the generic Part-21 reader and writer; IFC2X3 is the narrow [`Ifc2x3Documents`] surface whose catalog-backed provider is composed once by the application (`semio-s-artifact-bim-model-ifc-2x3-stdio`), so no BIM model or UI crate links the IFC2X3 entity catalog.

use semio_s_artifact_stdio_contract::part21::{parse_part21, write_part21, Part21Document};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// 🔌️ The IFC2X3 byte codec a provider supplies: CRLF layout, validated header and unique instance ids on the way out, the Part-21 document of an IFC2X3 file on the way in.
pub trait Ifc2x3Documents: Send + Sync {
    /// 📤️ The file bytes of an IFC 2x3 document.
    fn encode(&self, document: Part21Document) -> Result<Vec<u8>, String>;
    /// 📥️ The Part-21 document of IFC 2x3 file bytes.
    fn decode(&self, bytes: &[u8]) -> Result<Part21Document, String>;
}

static PROVIDER: OnceLock<&'static dyn Ifc2x3Documents> = OnceLock::new();

/// 🧩️ Composes the IFC2X3 provider; the first one wins and a repeated call with the same provider is a no-op.
pub fn compose_ifc2x3(provider: &'static dyn Ifc2x3Documents) {
    let _ = PROVIDER.set(provider);
}

fn ifc2x3() -> Result<&'static dyn Ifc2x3Documents, String> {
    PROVIDER.get().copied().ok_or_else(|| "ifc2x3: no IFC2X3 provider is composed".to_string())
}

/// 📤️ The file bytes of an IFC 2x3 document (CRLF layout, validated header and unique instance ids).
pub fn encode_document(document: Part21Document) -> Result<Vec<u8>, String> {
    ifc2x3()?.encode(document)
}

/// 📥️ The Part-21 document of IFC 2x3 file bytes.
pub fn decode_document(bytes: &[u8]) -> Result<Part21Document, String> {
    ifc2x3()?.decode(bytes)
}

fn declares_ifc4(document: &Part21Document) -> bool {
    document.header.file_schema.iter().any(|value| value.as_list().is_some_and(|items| items.iter().any(|item| matches!(item.as_str(), Some("IFC4" | "IFC4X3_ADD2")))))
}

/// 📤️ The file bytes of an IFC4 or IFC 4.3 document: the header must declare `IFC4` or `IFC4X3_ADD2` and the instance ids must be unique.
pub fn encode_ifc4(document: &Part21Document) -> Result<Vec<u8>, String> {
    if !declares_ifc4(document) {
        return Err("ifc4: FILE_SCHEMA does not declare IFC4".to_string());
    }
    let mut ids = BTreeSet::new();
    if let Some(instance) = document.instances.iter().find(|instance| !ids.insert(instance.id)) {
        return Err(format!("ifc4: the instance #{} is written twice", instance.id));
    }
    Ok(write_part21(document).into_bytes())
}

/// 📥️ The Part-21 document of IFC4 or IFC 4.3 file bytes; a file that declares neither is refused.
pub fn decode_ifc4(bytes: &[u8]) -> Result<Part21Document, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| format!("ifc4: not valid utf-8: {error}"))?;
    let document = parse_part21(text).map_err(|error| format!("ifc4 parse: {error}"))?;
    if !declares_ifc4(&document) {
        return Err("ifc4: FILE_SCHEMA does not declare IFC4".to_string());
    }
    Ok(document)
}
