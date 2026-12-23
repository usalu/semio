//! 📏️ Stepped plans behind the measure operators. Keys: Volume, Area, Length, CenterOfMass, MassProperties, BoundingBox, ClassifyPoint, ClosestPoint, Distance, Validate.

use super::super::staged::Plan;

/// 🗺️ The stepped plan of `operation`; without one it runs as one announced kernel call.
pub(super) fn plan(_operation: &str) -> Option<Plan> {
    None
}
