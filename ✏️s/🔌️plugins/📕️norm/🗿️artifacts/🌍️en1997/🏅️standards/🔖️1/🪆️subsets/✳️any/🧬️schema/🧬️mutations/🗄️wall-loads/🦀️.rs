//! 🗄️ EN 1997 retaining wall mutation leaves: wall movement, ocr, concrete gamma and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗄️change-wall-wall-movement/🦀️.rs"]
pub mod change_wall_wall_movement;
#[path = "../🗄️change-wall-ocr/🦀️.rs"]
pub mod change_wall_ocr;
#[path = "../🗄️change-wall-concrete-gamma/🦀️.rs"]
pub mod change_wall_concrete_gamma;
#[path = "../🗄️change-wall-surcharge/🦀️.rs"]
pub mod change_wall_surcharge;
#[path = "../🗄️change-wall-vertical-permanent/🦀️.rs"]
pub mod change_wall_vertical_permanent;
#[path = "../🗄️change-wall-horizontal-permanent/🦀️.rs"]
pub mod change_wall_horizontal_permanent;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🗄️wall-loads` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum WallLoadsMutation {
    ChangeWallWallMovement(change_wall_wall_movement::ChangeWallWallMovement),
    ChangeWallOcr(change_wall_ocr::ChangeWallOcr),
    ChangeWallConcreteGamma(change_wall_concrete_gamma::ChangeWallConcreteGamma),
    ChangeWallSurcharge(change_wall_surcharge::ChangeWallSurcharge),
    ChangeWallVerticalPermanent(change_wall_vertical_permanent::ChangeWallVerticalPermanent),
    ChangeWallHorizontalPermanent(change_wall_horizontal_permanent::ChangeWallHorizontalPermanent),
}
//#endregion 🔖️Group
