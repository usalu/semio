//! 🏢️ EN 1993 storey mutation leaves: member id, label, height and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏢️change-storey-member-id/🦀️.rs"]
pub mod change_storey_member_id;
#[path = "../🏢️change-storey-label/🦀️.rs"]
pub mod change_storey_label;
#[path = "../🏢️change-storey-height/🦀️.rs"]
pub mod change_storey_height;
#[path = "../🏢️change-storey-vertical-load/🦀️.rs"]
pub mod change_storey_vertical_load;
#[path = "../🏢️change-storey-horizontal-load/🦀️.rs"]
pub mod change_storey_horizontal_load;
#[path = "../🏢️change-storey-drift/🦀️.rs"]
pub mod change_storey_drift;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🏢️storey` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum StoreyMutation {
    ChangeStoreyMemberId(change_storey_member_id::ChangeStoreyMemberId),
    ChangeStoreyLabel(change_storey_label::ChangeStoreyLabel),
    ChangeStoreyHeight(change_storey_height::ChangeStoreyHeight),
    ChangeStoreyVerticalLoad(change_storey_vertical_load::ChangeStoreyVerticalLoad),
    ChangeStoreyHorizontalLoad(change_storey_horizontal_load::ChangeStoreyHorizontalLoad),
    ChangeStoreyDrift(change_storey_drift::ChangeStoreyDrift),
}
//#endregion 🔖️Group
