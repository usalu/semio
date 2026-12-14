//! 🧵️ Resumable session cursors over a live [`Brep`](semio_framework_3d_brep_engine::Brep): the retention sweep, the preview topology reach and the funded validation report. They read and settle the session only through its native registry, so they live above the engine.

#[path="♻️retention/🦀️.rs"]
mod retention;
pub use retention::BrepRetentionJob;
#[path="🧭️topology-reach/🦀️.rs"]
mod topology_reach;
pub use topology_reach::{NativeTopologyReach,PreviewReach,ReachedTopology};
#[path="🩺️validation-report/🦀️.rs"]
mod validation_report;
pub use validation_report::NativeValidationReport;

#[cfg(test)]
#[path="🧪️tests/♻️retention/🦀️.rs"]
mod retention_tests;
