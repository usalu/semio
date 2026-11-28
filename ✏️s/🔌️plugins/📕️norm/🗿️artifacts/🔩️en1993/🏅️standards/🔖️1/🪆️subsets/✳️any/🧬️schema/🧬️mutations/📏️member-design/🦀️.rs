//! 📏️ EN 1993 member mutation leaves: design temperature, toughness stress ratio, radiation shift and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-member-design-temperature/🦀️.rs"]
pub mod change_member_design_temperature;
#[path = "../📏️change-member-tough-stress-ratio/🦀️.rs"]
pub mod change_member_tough_stress_ratio;
#[path = "../📏️change-member-radiation-shift/🦀️.rs"]
pub mod change_member_radiation_shift;
#[path = "../📏️change-member-stress-shift/🦀️.rs"]
pub mod change_member_stress_shift;
#[path = "../📏️change-member-margin-shift/🦀️.rs"]
pub mod change_member_margin_shift;
#[path = "../📏️change-member-strain-rate-shift/🦀️.rs"]
pub mod change_member_strain_rate_shift;
#[path = "../📏️change-member-cold-forming-radius/🦀️.rs"]
pub mod change_member_cold_forming_radius;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📏️member-design` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MemberDesignMutation {
    ChangeMemberDesignTemperature(change_member_design_temperature::ChangeMemberDesignTemperature),
    ChangeMemberToughStressRatio(change_member_tough_stress_ratio::ChangeMemberToughStressRatio),
    ChangeMemberRadiationShift(change_member_radiation_shift::ChangeMemberRadiationShift),
    ChangeMemberStressShift(change_member_stress_shift::ChangeMemberStressShift),
    ChangeMemberMarginShift(change_member_margin_shift::ChangeMemberMarginShift),
    ChangeMemberStrainRateShift(change_member_strain_rate_shift::ChangeMemberStrainRateShift),
    ChangeMemberColdFormingRadius(change_member_cold_forming_radius::ChangeMemberColdFormingRadius),
}
//#endregion 🔖️Group
