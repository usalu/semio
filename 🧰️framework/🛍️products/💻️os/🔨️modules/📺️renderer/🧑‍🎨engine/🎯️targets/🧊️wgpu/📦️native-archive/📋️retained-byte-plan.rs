//! 📋️ Validates an exact retained byte-range terminal before native delivery.

use semio_framework_replication_mutation::{address_text, parse_address_text, parse_byte_file_url, ByteReference};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WirePlan { version: u8, revision: String, url: String, offset: String, length: String }

/// 📄️ A bounded byte interval whose root still requires current-document authorization.
pub struct RetainedBytePlan { filename: String, revision: [u8; 32], url: String, root: ByteReference, offset: u64, length: u64 }

impl RetainedBytePlan {
    /// 📥️ Accepts only the exact terminal descriptor and canonical byte interval.
    pub fn parse(page: &[u8]) -> Result<Self, &'static str> {
        const INVALID: &str = "retained-byte-range.invalid-plan";
        if page.len() > 4096 { return Err(INVALID); }
        let (filename, mime, encoding, plan): (String, String, String, String) = serde_json::from_slice(page).map_err(|_| INVALID)?;
        if filename.len() <= 6 || filename.len() > 255 || !filename.to_ascii_lowercase().ends_with(".sbrep")
            || filename.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
            || mime != "application/octet-stream" || encoding != "retained-byte-range-v1" { return Err(INVALID); }
        let wire: WirePlan = serde_json::from_str(&plan).map_err(|_| INVALID)?;
        let revision = parse_address_text(&wire.revision).ok_or(INVALID)?;
        let root = parse_byte_file_url(&wire.url).ok_or(INVALID)?;
        let decimal = |text: &str| text.parse::<u64>().ok().filter(|value| value.to_string() == text);
        let offset = decimal(&wire.offset).ok_or(INVALID)?;
        let length = decimal(&wire.length).filter(|length| *length > 0).ok_or(INVALID)?;
        if wire.version != 1 || wire.revision != address_text(&revision)
            || wire.url != format!("semio-blob:{}:{}b", address_text(&root.root), root.byte_size)
            || offset.checked_add(length).is_none_or(|end| end > root.byte_size) { return Err(INVALID); }
        Ok(Self { filename, revision, url: wire.url, root, offset, length })
    }

    /// 🏷️ The selected file name suggested to the native save dialog.
    pub fn filename(&self) -> &str { &self.filename }
    /// 📸 The exact committed revision claimed by the descriptor.
    pub fn revision(&self) -> [u8; 32] { self.revision }
    /// 🔗️ The canonical root URL to reauthorize against the current actor.
    pub fn url(&self) -> &str { &self.url }
    /// 🌳️ The byte-tree root to use only after current-document authorization.
    pub fn root(&self) -> ByteReference { self.root }
    /// 📏️ The exact output interval.
    pub fn range(&self) -> (u64, u64) { (self.offset, self.length) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_retained_range_fixture_enforces_exact_schema_and_bounds() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️retained-byte-range.json")).unwrap();
        let page = |plan: &serde_json::Value| serde_json::to_vec(&("Panel.sbrep", "application/octet-stream", "retained-byte-range-v1", plan.to_string())).unwrap();
        let valid = &fixture["plan"];
        let plan = RetainedBytePlan::parse(&page(valid)).unwrap();
        assert_eq!(plan.range(), (fixture["expected"]["from"].as_u64().unwrap(), fixture["expected"]["to"].as_u64().unwrap() - fixture["expected"]["from"].as_u64().unwrap()));
        for invalid in fixture["invalid"].as_array().unwrap() {
            let mut changed = valid.clone();
            for (key, value) in invalid.as_object().unwrap() { changed[key.as_str()] = value.clone(); }
            assert!(RetainedBytePlan::parse(&page(&changed)).is_err());
        }
        let mut extra = valid.clone(); extra["extra"] = true.into();
        assert!(RetainedBytePlan::parse(&page(&extra)).is_err());
    }
}
