//! 🗂️ EN 1999 scenario mutation leaves: insert and remove fire scenario, fatigue detail and cold-formed sheet.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕insert-fire-scenario/🦀️.rs"]
pub mod insert_fire_scenario;
#[path = "../➖remove-fire-scenario/🦀️.rs"]
pub mod remove_fire_scenario;
#[path = "../➕insert-fatigue-detail/🦀️.rs"]
pub mod insert_fatigue_detail;
#[path = "../➖remove-fatigue-detail/🦀️.rs"]
pub mod remove_fatigue_detail;
#[path = "../➕insert-cold-formed-sheet/🦀️.rs"]
pub mod insert_cold_formed_sheet;
#[path = "../➖remove-cold-formed-sheet/🦀️.rs"]
pub mod remove_cold_formed_sheet;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the scenario rows mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ScenarioRowsMutation {
    InsertFireScenario(insert_fire_scenario::InsertFireScenario),
    RemoveFireScenario(remove_fire_scenario::RemoveFireScenario),
    InsertFatigueDetail(insert_fatigue_detail::InsertFatigueDetail),
    RemoveFatigueDetail(remove_fatigue_detail::RemoveFatigueDetail),
    InsertColdFormedSheet(insert_cold_formed_sheet::InsertColdFormedSheet),
    RemoveColdFormedSheet(remove_cold_formed_sheet::RemoveColdFormedSheet),
}
