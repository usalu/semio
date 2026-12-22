//! 💰️ Server budgets of inference: every default and cap the gateway funds an inference run with, and the freshness data it derives from the artifact's content stamp. See [`super`].

use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_os_mcp_schema::schema::SnapshotContentStamp;

/// 🔢️ The largest integer every JSON reader keeps exact.
pub const INFERENCE_MAXIMUM_EXACT_INTEGER: u64 = 9_007_199_254_740_991;

/// 🧮️ Guest logical work units of a run that names none. A guest spends one unit per checkpoint, so work grows with the
/// document: a run that names no limit is bounded by elapsed time and cancellation, never by work.
pub const INFERENCE_DEFAULT_WORK_UNITS: u64 = INFERENCE_MAXIMUM_EXACT_INTEGER;

/// 🧱️ The most guest logical work units a caller may request.
pub const INFERENCE_MAXIMUM_WORK_UNITS: u64 = INFERENCE_MAXIMUM_EXACT_INTEGER;

/// ⏰️ No fixed end: without a caller deadline a run goes on while it moves. The value is the largest exact integer,
/// which the host clamps to its own operation lifetime; a caller's `maximumElapsedMilliseconds` is its deadline.
pub const INFERENCE_DEFAULT_ELAPSED_MILLISECONDS: u64 = INFERENCE_MAXIMUM_EXACT_INTEGER;
pub const INFERENCE_MAXIMUM_ELAPSED_MILLISECONDS: u64 = INFERENCE_MAXIMUM_EXACT_INTEGER;

/// 🪫️ A run in which no host turn, intermediate result or progress report happens for this long is stopped. Long
/// enough for a first compilation of a large component.
pub const INFERENCE_STALL_MILLISECONDS: u64 = 300_000;

/// 🫀️ How often a running inference is looked at.
pub const INFERENCE_WATCH_TICK_MILLISECONDS: u64 = 100;

/// 🪣️ The most one retained axis can say on every platform, the 32-bit guest included.
const RETAINED_MAXIMUM: usize = u32::MAX as usize;

/// 🎟️ The retained limits of a run that names none. They are totals over the whole run, so they are as large as they can be:
/// a run that is still moving must not end on a total, and every host turn keeps its own limits.
pub const INFERENCE_DEFAULT_RETAINED_POLICY: RetainedCloneGrant = RetainedCloneGrant { maximum_items: RETAINED_MAXIMUM, maximum_copy_bytes: RETAINED_MAXIMUM, maximum_capacity_bytes: RETAINED_MAXIMUM, maximum_release_bytes: RETAINED_MAXIMUM, maximum_depth: 64 };

/// 🚧️ The largest retained limits a caller may request, axis by axis.
pub const INFERENCE_MAXIMUM_RETAINED_POLICY: RetainedCloneGrant = RetainedCloneGrant { maximum_items: RETAINED_MAXIMUM, maximum_copy_bytes: RETAINED_MAXIMUM, maximum_capacity_bytes: RETAINED_MAXIMUM, maximum_release_bytes: RETAINED_MAXIMUM, maximum_depth: 128 };

/// ⏳️ How long `inference_run` and a computing read wait before they answer with the job handle instead.
pub const INFERENCE_SHORT_WAIT_MILLISECONDS: u64 = 2_000;

/// 🔢️ The leading hex digits of a content digest that fit an exact JSON integer.
const REVISION_HEX_DIGITS: usize = 13;

/// 🪙️ What the gateway supplies for every field a caller leaves out. The revision and the document generation are
/// freshness identities the router compares only with themselves, so they name the exact source that was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InferenceRequestDefaults<'a> {
    pub revision: u64,
    pub document_generation: u64,
    pub cancellation_id: &'a str,
}

impl<'a> InferenceRequestDefaults<'a> {
    /// 🧭️ The defaults of one run of the job `cancellation_id` over the source `stamp` names; a run bound to no document has revision 0.
    pub fn derived(stamp: Option<&SnapshotContentStamp>, cancellation_id: &'a str) -> Self {
        Self { revision: stamp.map_or(0, |stamp| inference_source_revision(&stamp.content_sha256)), document_generation: 0, cancellation_id }
    }
}

/// 🔖️ The revision identity of one content digest.
pub fn inference_source_revision(content_sha256: &str) -> u64 {
    content_sha256.get(..REVISION_HEX_DIGITS).and_then(|prefix| u64::from_str_radix(prefix, 16).ok()).unwrap_or(0)
}
