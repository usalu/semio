//! 🧬️ Flat recursive-document carrier identity and owned member contract.
pub const DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS: usize = 1_024;

/// 📏️ The encoded extent of one member admitted before any native archive transfer.
pub const DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES: usize = {
    let digits = include_bytes!("📏️member-bytes.json").trim_ascii_end();
    let mut index = 0;
    let mut limit = 0usize;
    while index < digits.len() {
        let digit = digits[index];
        assert!(digit.is_ascii_digit());
        limit = limit * 10 + (digit - b'0') as usize;
        index += 1;
    }
    assert!(limit > 0);
    limit
};

/// 🪆️ Checks the persisted member extent without consuming native opening capacity.
pub const fn document_archive_member_extent_allowed(bytes: usize) -> bool {
    bytes <= DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES
}

pub const DOCUMENT_ARCHIVE_MAXIMUM_BYTES: usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES + 16 * 1_024 * 1_024;
/// 🔰️ The leading byte of every encoded document archive (a snapshot pack starts with its magic `0x89` instead), so a reader tells
/// a composed carrier from a plain pack by its first byte.
pub const DOCUMENT_ARCHIVE_VERSION: u8 = 1;

/// 🪪️ Full artifact identity carried by a recursive document archive without depending on a
/// concrete store implementation.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DocumentArchiveArtifactRef {
    pub artifact_id: String,
    pub artifact_kind: String,
    pub standard: String,
    pub subset: String,
}

/// 🪆️ Exact ownership edge for one archived member, including the parent's complete dialect.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DocumentArchiveOwnerRef {
    pub parent: DocumentArchiveArtifactRef,
    pub slot: String,
    pub child_id: String,
}

/// 📦️ One member of a complete recursive owned-document closure.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct OwnedDocumentMemberPackEntry {
    pub ordinal: u32,
    pub reference: DocumentArchiveArtifactRef,
    pub owner: DocumentArchiveOwnerRef,
    pub envelope_pack: Vec<u8>,
}

/// 🗃️ One root document envelope and its complete, bounded recursive owned-member closure.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DocumentArchivePack {
    pub parent_pack: Vec<u8>,
    pub parent_spr: Vec<u8>,
    pub members: Vec<OwnedDocumentMemberPackEntry>,
}


#[cfg(test)]
mod member_extent {
    use super::*;

    #[test]
    fn accepts_the_neutral_member_extent_boundary() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/📏️member-bytes.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let bytes = case["bytes"].as_u64().unwrap() as usize;
            assert_eq!(document_archive_member_extent_allowed(bytes), case["allowed"].as_bool().unwrap(), "{bytes} bytes");
        }
    }
}
