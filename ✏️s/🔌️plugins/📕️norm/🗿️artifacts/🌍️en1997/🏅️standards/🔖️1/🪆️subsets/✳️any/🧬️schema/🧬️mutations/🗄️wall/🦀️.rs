//! 🗄️ EN 1997 retaining wall mutation leaves: height, embedment, stem thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗄️change-wall-height/🦀️.rs"]
pub mod change_wall_height;
#[path = "../🗄️change-wall-embedment/🦀️.rs"]
pub mod change_wall_embedment;
#[path = "../🗄️change-wall-stem-thickness/🦀️.rs"]
pub mod change_wall_stem_thickness;
#[path = "../🗄️change-wall-backfill-phi-deg/🦀️.rs"]
pub mod change_wall_backfill_phi_deg;
#[path = "../🗄️change-wall-backfill-gamma/🦀️.rs"]
pub mod change_wall_backfill_gamma;
#[path = "../🗄️change-wall-wall-friction-deg/🦀️.rs"]
pub mod change_wall_wall_friction_deg;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_wall_reinforcement::{change_wall_earth_pressure_mode, change_wall_seismic_kh, change_wall_seismic_kv, change_wall_reinforcement_spacing, change_wall_reinforcement_width, change_wall_rebar_friction};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🗄️wall` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum WallMutation {
    ChangeWallHeight(change_wall_height::ChangeWallHeight),
    ChangeWallEmbedment(change_wall_embedment::ChangeWallEmbedment),
    ChangeWallStemThickness(change_wall_stem_thickness::ChangeWallStemThickness),
    ChangeWallBackfillPhiDeg(change_wall_backfill_phi_deg::ChangeWallBackfillPhiDeg),
    ChangeWallBackfillGamma(change_wall_backfill_gamma::ChangeWallBackfillGamma),
    ChangeWallWallFrictionDeg(change_wall_wall_friction_deg::ChangeWallWallFrictionDeg),
}
//#endregion 🔖️Group
