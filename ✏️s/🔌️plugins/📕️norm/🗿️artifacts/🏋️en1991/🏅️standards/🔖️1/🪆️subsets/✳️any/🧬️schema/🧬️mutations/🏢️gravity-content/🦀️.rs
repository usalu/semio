//! 🏢 EN 1991 gravity content mutation leaves: floor assumed partitions, floor assumed qk conc, floor category and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏢️change-floor-category/🦀️.rs"]
pub mod change_floor_category;
#[path = "../🏢️change-floor-assumed-qk-conc/🦀️.rs"]
pub mod change_floor_assumed_qk_conc;
#[path = "../🏢️change-floor-assumed-partitions/🦀️.rs"]
pub mod change_floor_assumed_partitions;
#[path = "../🧱️change-self-weight-material/🦀️.rs"]
pub mod change_self_weight_material;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the gravity content mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum GravityContentMutation {
    ChangeFloorCategory(change_floor_category::ChangeFloorCategory),
    ChangeFloorAssumedQkConc(change_floor_assumed_qk_conc::ChangeFloorAssumedQkConc),
    ChangeFloorAssumedPartitions(change_floor_assumed_partitions::ChangeFloorAssumedPartitions),
    ChangeSelfWeightMaterial(change_self_weight_material::ChangeSelfWeightMaterial),
}
