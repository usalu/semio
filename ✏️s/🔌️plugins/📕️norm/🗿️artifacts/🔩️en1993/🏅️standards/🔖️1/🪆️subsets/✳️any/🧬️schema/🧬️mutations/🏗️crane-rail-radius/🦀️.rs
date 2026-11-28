//! 🏗️ EN 1993 crane runway mutation leaves: rail radius, rail contact width, crane nu and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-crane-rail-radius/🦀️.rs"]
pub mod change_crane_rail_radius;
#[path = "../🏗️change-crane-rail-contact-width/🦀️.rs"]
pub mod change_crane_rail_contact_width;
#[path = "../🏗️change-crane-crane-nu/🦀️.rs"]
pub mod change_crane_crane_nu;
#[path = "../🏗️change-crane-crane-kq/🦀️.rs"]
pub mod change_crane_crane_kq;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_crane_rail_radius_more::{change_crane_damage_exponent, change_crane_stress_range, change_crane_detail_cat_stress, change_crane_fatigue_phi};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🏗️crane-rail-radius` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum CraneRailRadiusMutation {
    ChangeCraneRailRadius(change_crane_rail_radius::ChangeCraneRailRadius),
    ChangeCraneRailContactWidth(change_crane_rail_contact_width::ChangeCraneRailContactWidth),
    ChangeCraneCraneNu(change_crane_crane_nu::ChangeCraneCraneNu),
    ChangeCraneCraneKq(change_crane_crane_kq::ChangeCraneCraneKq),
}
//#endregion 🔖️Group
