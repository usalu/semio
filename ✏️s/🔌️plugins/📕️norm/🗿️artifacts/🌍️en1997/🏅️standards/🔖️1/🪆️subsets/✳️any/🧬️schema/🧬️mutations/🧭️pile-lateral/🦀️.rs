//! 🧭️ EN 1997 pile action and lateral-response mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔄️change-pile-compression-permanent/🦀️.rs"]
pub mod change_pile_compression_permanent;
#[path = "../🔄️change-pile-action-category/🦀️.rs"]
pub mod change_pile_action_category;
#[path = "../🔄️change-pile-action-compression/🦀️.rs"]
pub mod change_pile_action_compression;
#[path = "../🔄️change-pile-bending-stiffness-ei/🦀️.rs"]
pub mod change_pile_bending_stiffness_ei;
#[path = "../🔄️change-pile-horiz-bed-modulus/🦀️.rs"]
pub mod change_pile_horiz_bed_modulus;
#[path = "../🔄️change-pile-lateral-head-load/🦀️.rs"]
pub mod change_pile_lateral_head_load;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🧭️pile-lateral` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PileLateralMutation {
    ChangePileCompressionPermanent(change_pile_compression_permanent::ChangePileCompressionPermanent),
    ChangePileActionCategory(change_pile_action_category::ChangePileActionCategory),
    ChangePileActionCompression(change_pile_action_compression::ChangePileActionCompression),
    ChangePileBendingStiffnessEi(change_pile_bending_stiffness_ei::ChangePileBendingStiffnessEi),
    ChangePileHorizBedModulus(change_pile_horiz_bed_modulus::ChangePileHorizBedModulus),
    ChangePileLateralHeadLoad(change_pile_lateral_head_load::ChangePileLateralHeadLoad),
}
//#endregion 🔖️Group
