//! 🧯️ Canonical bounded cold-pair refusals for existing fixed diagnostic conditions.
/// 🧠️ The guest refused further work at its linear-memory ceiling.
pub const GUEST_MEMORY: &[u8] = br#"{"code":"plugin.cold-pair.guest-memory-ceiling","message":"the guest's linear memory passed its refusal ceiling, so the document load is refused instead of allocated into an abort","origin":"plugin","retainedProgress":{"copiedBytes":0,"copiedItems":0,"releasedBytes":0,"retainedCapacityBytes":0},"retryable":false,"scope":{},"severity":"error"}"#;
/// ⏳️ The retained archive exceeded its idle-poll ceiling.
pub const LOAD_STALLED: &[u8] = br#"{"code":"plugin.cold-pair.load-stalled","message":"the archive load made no progress across its idle-poll ceiling","origin":"plugin","retainedProgress":{"copiedBytes":0,"copiedItems":0,"releasedBytes":0,"retainedCapacityBytes":0},"retryable":false,"scope":{},"severity":"error"}"#;
/// 🚫️ The exact activation is no longer live.
pub const NOT_LIVE: &[u8] = b"cold-pair.not-live";
/// 🛑️ The original pair was cancelled.
pub const CANCELLED: &[u8] = b"cold-pair.load-cancelled";
