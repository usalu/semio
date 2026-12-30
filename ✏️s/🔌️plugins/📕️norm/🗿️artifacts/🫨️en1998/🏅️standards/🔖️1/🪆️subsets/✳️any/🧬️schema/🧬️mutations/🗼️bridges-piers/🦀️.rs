//! 🗼️ EN 1998 bridges piers mutation leaves: bridge id, x m, height m.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-pier-bridge-id/🦀️.rs"]
pub mod change_pier_bridge_id;
#[path = "../✏️change-pier-stiffness-basis/🦀️.rs"]
pub mod change_pier_stiffness_basis;
#[path = "../✏️change-pier-xm/🦀️.rs"]
pub mod change_pier_x_m;
#[path = "../✏️change-pier-height-m/🦀️.rs"]
pub mod change_pier_height_m;
#[path = "../✏️change-pier-section-bm/🦀️.rs"]
pub mod change_pier_section_b_m;
#[path = "../✏️change-pier-section-hm/🦀️.rs"]
pub mod change_pier_section_h_m;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_bridges_piers_more::{change_pier_modulus_mpa, change_pier_moment_rd_nm, change_pier_shear_rd_n, insert_pier, remove_pier, change_pier_reinforcement_ratio, change_pier_cover_m, change_pier_concrete_fck_mpa, change_pier_steel_fyk_mpa, change_pier_axial_load_n};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges piers mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesPiersMutation {
    ChangePierBridgeId(change_pier_bridge_id::ChangePierBridgeId),
    ChangePierStiffnessBasis(change_pier_stiffness_basis::ChangePierStiffnessBasis),
    ChangePierXM(change_pier_x_m::ChangePierXM),
    ChangePierHeightM(change_pier_height_m::ChangePierHeightM),
    ChangePierSectionBM(change_pier_section_b_m::ChangePierSectionBM),
    ChangePierSectionHM(change_pier_section_h_m::ChangePierSectionHM),
}
