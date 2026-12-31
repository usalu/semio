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

/// 🪪️ Maximum encoded extent of an archive member identity field.
pub const DOCUMENT_ARCHIVE_MEMBER_IDENTITY_MAXIMUM_BYTES: usize = {
    let digits = include_bytes!("../../../../🏪️store/🧩️composition/🚪️open/📏️identity-bytes.json").trim_ascii_end();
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

pub const DOCUMENT_ARCHIVE_MAXIMUM_BYTES: usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES + 64 * 1_024 * 1_024;
/// 🔰️ The leading byte of every encoded document archive (a snapshot pack starts with its magic `0x89` instead), so a reader tells
/// a composed carrier from a plain pack by its first byte.
pub const DOCUMENT_ARCHIVE_VERSION: u8 = 1;

thread_local! { static DOCUMENT_ARCHIVE_EXTENT: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) }; }

/// 📏️ Keeps the pack bytes of the archive this program last wrote or loaded, so an editor can refuse an edit that
/// would no longer be loadable.
pub fn record_document_archive_extent(bytes: usize) {
    DOCUMENT_ARCHIVE_EXTENT.with(|extent| extent.set((bytes, 0)));
}

/// 📈️ Adds what an admitted edit will put into the archive until its next length is recorded.
pub fn grow_document_archive_extent(bytes: usize) {
    DOCUMENT_ARCHIVE_EXTENT.with(|extent| {
        let (saved, pending) = extent.get();
        extent.set((saved, pending.saturating_add(bytes)));
    });
}

/// 📏️ The pack bytes of the archive this program last wrote or loaded, plus what edits admitted since will add.
pub fn document_archive_extent() -> usize {
    DOCUMENT_ARCHIVE_EXTENT.with(|extent| extent.get().0.saturating_add(extent.get().1))
}

/// 🧯️ The share of the archive limit held back from ordinary edits, so a full document can still be trimmed, undone and saved.
pub const DOCUMENT_ARCHIVE_RESERVE_SHARE: usize = 8;
/// 🤏️ An edit up to this many history bytes (a deletion, a rename) may use half of the reserve.
pub const DOCUMENT_ARCHIVE_SMALL_EDIT_BYTES: usize = 4_096;

thread_local! {
    static DOCUMENT_ARCHIVE_LIMIT: std::cell::Cell<usize> = const { std::cell::Cell::new(DOCUMENT_ARCHIVE_MAXIMUM_BYTES) };
    static DOCUMENT_ARCHIVE_COUNTED: std::cell::Cell<u64> = const { std::cell::Cell::new(u64::MAX) };
}

/// 🎚️ Lowers the archive limit edits are admitted against.
pub fn limit_document_archive_extent(bytes: usize) {
    DOCUMENT_ARCHIVE_LIMIT.with(|limit| limit.set(bytes.min(DOCUMENT_ARCHIVE_MAXIMUM_BYTES)));
}

/// 📊️ How much of the room for ordinary edits the archive holds, in percent.
pub fn document_archive_full_percent() -> u32 {
    let limit = DOCUMENT_ARCHIVE_LIMIT.with(std::cell::Cell::get);
    let room = (limit - limit / DOCUMENT_ARCHIVE_RESERVE_SHARE).max(1);
    u32::try_from((document_archive_extent() as u128 * 100 / room as u128).min(100)).unwrap_or(100)
}

/// 🚪️ Counts the history bytes of the edit of `operation` once, or refuses it when the archive could then no longer be opened
/// again with room left to work in. A later turn of an admitted operation stays admitted.
pub fn admit_document_archive_growth(operation: u64, bytes: usize) -> bool {
    if DOCUMENT_ARCHIVE_COUNTED.with(std::cell::Cell::get) == operation {
        return true;
    }
    let limit = DOCUMENT_ARCHIVE_LIMIT.with(std::cell::Cell::get);
    let reserve = limit / DOCUMENT_ARCHIVE_RESERVE_SHARE;
    let ceiling = if bytes <= DOCUMENT_ARCHIVE_SMALL_EDIT_BYTES { limit - reserve / 2 } else { limit - reserve };
    if document_archive_extent().saturating_add(bytes) > ceiling {
        return false;
    }
    grow_document_archive_extent(bytes);
    DOCUMENT_ARCHIVE_COUNTED.with(|counted| counted.set(operation));
    true
}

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
