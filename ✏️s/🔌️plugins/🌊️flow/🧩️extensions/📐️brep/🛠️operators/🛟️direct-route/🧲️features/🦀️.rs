//! 🧲️ Stepped plans behind the fillet, chamfer, shell, offset, draft and defeature operators. Keys: FilletAll, ChamferAll, FilletEdges, ChamferEdges, ChamferAsymmetric, FilletVariableSelected, Shell, OffsetSolid, OffsetFace, Draft, Defeature.

use super::super::staged::Plan;

/// 🗺️ The stepped plan of `operation`; without one it runs as one announced kernel call.
pub(super) fn plan(_operation: &str) -> Option<Plan> {
    None
}
