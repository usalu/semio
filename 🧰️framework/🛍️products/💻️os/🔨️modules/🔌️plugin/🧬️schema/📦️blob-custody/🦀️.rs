//! 🧬️ Typed blob custody messages; `🧬️schema/🔣️.json` owns wire validation and bounds.

/// 📏️ The largest supported page before retained receipt accounting.
pub const BLOB_CUSTODY_PAGE_BYTES: usize = 8192;

/// 📩️ A lease or capture is an opaque host-issued token, never authorization by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobCustodyRequest {
    Open { document: String, revision: String, link: String, address: String },
    Verify { lease: String, limit: u16 },
    Read { lease: String, offset: u64, limit: u16 },
    Close { lease: String },
    Cancel { lease: String },
    BeginWrite { capture: String },
    Write { lease: String, offset: u64, limit: u16 },
    Commit { lease: String },
}

/// 📤️ Page bytes remain private until the originating operation accepts their receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobCustodyResponse {
    Opened { lease: String },
    Pending { scanned: u64, total: u64 },
    Ready { address: String, length: u64 },
    Stored { address: String, length: u64 },
    Page { offset: u64, bytes: Vec<u8>, end: bool },
    Accepted { offset: u64 },
    Closed,
    Missing,
    Cancelled,
    Fault { code: BlobCustodyFault },
}

/// ⚠️ Failure does not silently convert an unavailable source into an empty blob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobCustodyFault { StaleSource, StaleLease, InvalidRange, HashMismatch, Permission, Io, Capacity, Deadline }
