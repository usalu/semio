//! 🧹️ Stepped plans behind the extrude, revolve, sweep, pipe, loft, helical sweep and thicken operators. Keys: ExtrudeWire, ExtrudeFace, Revolve, Sweep, Pipe, Loft, HelicalSweep, Thicken.

use super::super::staged::Plan;

/// 🗺️ The stepped plan of `operation`; without one it runs as one announced kernel call.
pub(super) fn plan(_operation: &str) -> Option<Plan> {
    None
}
