//! 🪜️ EN 1993 built-up member mutation leaves: member id, label, kind and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪜️change-built-up-member-id/🦀️.rs"]
pub mod change_built_up_member_id;
#[path = "../🪜️change-built-up-label/🦀️.rs"]
pub mod change_built_up_label;
#[path = "../🪜️change-built-up-kind/🦀️.rs"]
pub mod change_built_up_kind;
#[path = "../🪜️change-built-up-chord-area/🦀️.rs"]
pub mod change_built_up_chord_area;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_built_up_more::{change_built_up_chord_inertia, change_built_up_chord_distance, change_built_up_panel_spacing, change_built_up_planes};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪜️built-up` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum BuiltUpMutation {
    ChangeBuiltUpMemberId(change_built_up_member_id::ChangeBuiltUpMemberId),
    ChangeBuiltUpLabel(change_built_up_label::ChangeBuiltUpLabel),
    ChangeBuiltUpKind(change_built_up_kind::ChangeBuiltUpKind),
    ChangeBuiltUpChordArea(change_built_up_chord_area::ChangeBuiltUpChordArea),
}
//#endregion 🔖️Group
