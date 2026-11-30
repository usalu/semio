//! 🕳️ EN 1997 ground investigation mutation leaves: position x, position y, ground level and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🕳️change-ground-investigation-position-x/🦀️.rs"]
pub mod change_ground_investigation_position_x;
#[path = "../🕳️change-ground-investigation-position-y/🦀️.rs"]
pub mod change_ground_investigation_position_y;
#[path = "../🕳️change-ground-investigation-level/🦀️.rs"]
pub mod change_ground_investigation_level;
#[path = "../🕳️change-ground-investigation-depth/🦀️.rs"]
pub mod change_ground_investigation_depth;
#[path = "../🕳️change-ground-investigation-kind/🦀️.rs"]
pub mod change_ground_investigation_kind;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🕳️ground-investigation` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum GroundInvestigationMutation {
    ChangeGroundInvestigationPositionX(change_ground_investigation_position_x::ChangeGroundInvestigationPositionX),
    ChangeGroundInvestigationPositionY(change_ground_investigation_position_y::ChangeGroundInvestigationPositionY),
    ChangeGroundInvestigationLevel(change_ground_investigation_level::ChangeGroundInvestigationLevel),
    ChangeGroundInvestigationDepth(change_ground_investigation_depth::ChangeGroundInvestigationDepth),
    ChangeGroundInvestigationKind(change_ground_investigation_kind::ChangeGroundInvestigationKind),
}
//#endregion 🔖️Group
