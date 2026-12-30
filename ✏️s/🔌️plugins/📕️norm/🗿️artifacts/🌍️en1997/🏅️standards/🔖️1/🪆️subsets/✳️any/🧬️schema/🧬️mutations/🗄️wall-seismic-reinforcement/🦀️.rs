//! 🗄️ EN 1997 retaining wall mutation leaves: earth pressure mode, seismic coefficients and reinforcement.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗄️change-wall-earth-pressure-mode/🦀️.rs"]
pub mod change_wall_earth_pressure_mode;
#[path = "../🗄️change-wall-seismic-kh/🦀️.rs"]
pub mod change_wall_seismic_kh;
#[path = "../🗄️change-wall-seismic-kv/🦀️.rs"]
pub mod change_wall_seismic_kv;
#[path = "../🗄️change-wall-reinforcement-spacing/🦀️.rs"]
pub mod change_wall_reinforcement_spacing;
#[path = "../🗄️change-wall-reinforcement-width/🦀️.rs"]
pub mod change_wall_reinforcement_width;
#[path = "../🗄️change-wall-rebar-friction/🦀️.rs"]
pub mod change_wall_rebar_friction;
#[path = "../🗄️change-wall-ground/🦀️.rs"]
pub mod change_wall_ground;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🗄️wall-seismic-reinforcement` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum WallReinforcementMutation {
    ChangeWallEarthPressureMode(change_wall_earth_pressure_mode::ChangeWallEarthPressureMode),
    ChangeWallSeismicKh(change_wall_seismic_kh::ChangeWallSeismicKh),
    ChangeWallSeismicKv(change_wall_seismic_kv::ChangeWallSeismicKv),
    ChangeWallReinforcementSpacing(change_wall_reinforcement_spacing::ChangeWallReinforcementSpacing),
    ChangeWallReinforcementWidth(change_wall_reinforcement_width::ChangeWallReinforcementWidth),
    ChangeWallRebarFriction(change_wall_rebar_friction::ChangeWallRebarFriction),
    ChangeWallGround(change_wall_ground::ChangeWallGround),
}
//#endregion 🔖️Group
