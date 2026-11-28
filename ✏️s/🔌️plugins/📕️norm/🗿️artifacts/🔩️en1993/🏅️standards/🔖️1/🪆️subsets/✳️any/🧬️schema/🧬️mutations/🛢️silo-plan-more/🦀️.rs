//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛢️change-silo-course-elevation/🦀️.rs"]
pub mod change_silo_course_elevation;
#[path = "../🛢️change-silo-internal-pressure/🦀️.rs"]
pub mod change_silo_internal_pressure;
#[path = "../🛢️change-silo-external-pressure/🦀️.rs"]
pub mod change_silo_external_pressure;
#[path = "../🛢️change-silo-temperature-change/🦀️.rs"]
pub mod change_silo_temperature_change;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🛢️silo-plan-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum SiloPlanMoreMutation {
    ChangeSiloCourseElevation(change_silo_course_elevation::ChangeSiloCourseElevation),
    ChangeSiloInternalPressure(change_silo_internal_pressure::ChangeSiloInternalPressure),
    ChangeSiloExternalPressure(change_silo_external_pressure::ChangeSiloExternalPressure),
    ChangeSiloTemperatureChange(change_silo_temperature_change::ChangeSiloTemperatureChange),
}
//#endregion 🔖️Group
