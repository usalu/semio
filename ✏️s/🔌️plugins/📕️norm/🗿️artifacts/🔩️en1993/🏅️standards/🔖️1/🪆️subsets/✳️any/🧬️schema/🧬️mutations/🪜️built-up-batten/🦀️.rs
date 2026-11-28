//! 🪜️ EN 1993 built-up member mutation leaves: batten inertia, diagonal area, diagonal length and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪜️change-built-up-batten-inertia/🦀️.rs"]
pub mod change_built_up_batten_inertia;
#[path = "../🪜️change-built-up-diagonal-area/🦀️.rs"]
pub mod change_built_up_diagonal_area;
#[path = "../🪜️change-built-up-diagonal-length/🦀️.rs"]
pub mod change_built_up_diagonal_length;
#[path = "../🪜️change-built-up-design-axial/🦀️.rs"]
pub mod change_built_up_design_axial;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_built_up_batten_more::{change_built_up_design_moment, change_built_up_back_to_back, change_built_up_min_radius, change_built_up_chain_spacing};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪜️built-up-batten` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum BuiltUpBattenMutation {
    ChangeBuiltUpBattenInertia(change_built_up_batten_inertia::ChangeBuiltUpBattenInertia),
    ChangeBuiltUpDiagonalArea(change_built_up_diagonal_area::ChangeBuiltUpDiagonalArea),
    ChangeBuiltUpDiagonalLength(change_built_up_diagonal_length::ChangeBuiltUpDiagonalLength),
    ChangeBuiltUpDesignAxial(change_built_up_design_axial::ChangeBuiltUpDesignAxial),
}
//#endregion 🔖️Group
