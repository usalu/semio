//! 🏢️ EN 1998 buildings nonstructural mutation leaves: nonstructural weight n, nonstructural height m, nonstructural period s.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-building-ns-weight-n/🦀️.rs"]
pub mod change_building_ns_weight_n;
#[path = "../✏️change-building-ns-height-m/🦀️.rs"]
pub mod change_building_ns_height_m;
#[path = "../✏️change-building-ns-period-s/🦀️.rs"]
pub mod change_building_ns_period_s;
#[path = "../✏️change-building-ns-q/🦀️.rs"]
pub mod change_building_ns_q;
#[path = "../✏️change-building-ns-gamma-a/🦀️.rs"]
pub mod change_building_ns_gamma_a;
#[path = "../✏️change-building-ns-resistance-n/🦀️.rs"]
pub mod change_building_ns_resistance_n;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings nonstructural mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsNonstructuralMutation {
    ChangeBuildingNsWeightN(change_building_ns_weight_n::ChangeBuildingNsWeightN),
    ChangeBuildingNsHeightM(change_building_ns_height_m::ChangeBuildingNsHeightM),
    ChangeBuildingNsPeriodS(change_building_ns_period_s::ChangeBuildingNsPeriodS),
    ChangeBuildingNsQ(change_building_ns_q::ChangeBuildingNsQ),
    ChangeBuildingNsGammaA(change_building_ns_gamma_a::ChangeBuildingNsGammaA),
    ChangeBuildingNsResistanceN(change_building_ns_resistance_n::ChangeBuildingNsResistanceN),
}
