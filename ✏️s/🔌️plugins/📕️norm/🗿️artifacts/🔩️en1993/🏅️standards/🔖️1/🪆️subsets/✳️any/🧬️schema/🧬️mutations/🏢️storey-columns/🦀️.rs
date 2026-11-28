//! 🏢️ EN 1993 storey mutation leaves: columns, plastic analysis, building height and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏢️change-storey-columns/🦀️.rs"]
pub mod change_storey_columns;
#[path = "../🏢️change-storey-plastic-analysis/🦀️.rs"]
pub mod change_storey_plastic_analysis;
#[path = "../🏢️change-storey-building-height/🦀️.rs"]
pub mod change_storey_building_height;
#[path = "../🏢️change-storey-bracing-load/🦀️.rs"]
pub mod change_storey_bracing_load;
#[path = "../🏢️change-storey-bracing-length/🦀️.rs"]
pub mod change_storey_bracing_length;
#[path = "../🏢️change-storey-bracing-deflection/🦀️.rs"]
pub mod change_storey_bracing_deflection;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🏢️storey-columns` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum StoreyColumnsMutation {
    ChangeStoreyColumns(change_storey_columns::ChangeStoreyColumns),
    ChangeStoreyPlasticAnalysis(change_storey_plastic_analysis::ChangeStoreyPlasticAnalysis),
    ChangeStoreyBuildingHeight(change_storey_building_height::ChangeStoreyBuildingHeight),
    ChangeStoreyBracingLoad(change_storey_bracing_load::ChangeStoreyBracingLoad),
    ChangeStoreyBracingLength(change_storey_bracing_length::ChangeStoreyBracingLength),
    ChangeStoreyBracingDeflection(change_storey_bracing_deflection::ChangeStoreyBracingDeflection),
}
//#endregion 🔖️Group
