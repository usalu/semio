//! 🏗️ EN 1997 pile group mutation leaves: pile id, rows, columns and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-pile-group-pile-id/🦀️.rs"]
pub mod change_pile_group_pile_id;
#[path = "../🏗️change-pile-group-rows/🦀️.rs"]
pub mod change_pile_group_rows;
#[path = "../🏗️change-pile-group-columns/🦀️.rs"]
pub mod change_pile_group_columns;
#[path = "../🏗️change-pile-group-spacing/🦀️.rs"]
pub mod change_pile_group_spacing;
#[path = "../🏗️change-pile-group-cap-vertical/🦀️.rs"]
pub mod change_pile_group_cap_vertical;
#[path = "../🏗️change-pile-group-cap-moment-x/🦀️.rs"]
pub mod change_pile_group_cap_moment_x;
#[path = "../🏗️change-pile-group-cap-moment-y/🦀️.rs"]
pub mod change_pile_group_cap_moment_y;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🏗️pile-group` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PileGroupMutation {
    ChangePileGroupPileId(change_pile_group_pile_id::ChangePileGroupPileId),
    ChangePileGroupRows(change_pile_group_rows::ChangePileGroupRows),
    ChangePileGroupColumns(change_pile_group_columns::ChangePileGroupColumns),
    ChangePileGroupSpacing(change_pile_group_spacing::ChangePileGroupSpacing),
    ChangePileGroupCapVertical(change_pile_group_cap_vertical::ChangePileGroupCapVertical),
    ChangePileGroupCapMomentX(change_pile_group_cap_moment_x::ChangePileGroupCapMomentX),
    ChangePileGroupCapMomentY(change_pile_group_cap_moment_y::ChangePileGroupCapMomentY),
}
//#endregion 🔖️Group
