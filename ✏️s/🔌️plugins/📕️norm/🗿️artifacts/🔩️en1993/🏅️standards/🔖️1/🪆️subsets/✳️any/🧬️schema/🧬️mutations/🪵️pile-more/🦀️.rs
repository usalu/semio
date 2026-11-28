//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪵️change-pile-shaft-perimeter/🦀️.rs"]
pub mod change_pile_shaft_perimeter;
#[path = "../🪵️change-pile-environment/🦀️.rs"]
pub mod change_pile_environment;
#[path = "../🪵️change-pile-design-life/🦀️.rs"]
pub mod change_pile_design_life;
#[path = "../🪵️change-pile-wall-thickness/🦀️.rs"]
pub mod change_pile_wall_thickness;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪵️pile-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PileMoreMutation {
    ChangePileShaftPerimeter(change_pile_shaft_perimeter::ChangePileShaftPerimeter),
    ChangePileEnvironment(change_pile_environment::ChangePileEnvironment),
    ChangePileDesignLife(change_pile_design_life::ChangePileDesignLife),
    ChangePileWallThickness(change_pile_wall_thickness::ChangePileWallThickness),
}
//#endregion 🔖️Group
