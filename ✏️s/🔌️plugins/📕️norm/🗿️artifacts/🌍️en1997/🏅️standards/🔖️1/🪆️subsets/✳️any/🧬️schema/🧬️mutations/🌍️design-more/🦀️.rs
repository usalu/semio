//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗂️change-geotechnical-category/🦀️.rs"]
pub mod change_geotechnical_category;
#[path = "../💧change-groundwater-level/🦀️.rs"]
pub mod change_groundwater_level;
#[path = "../🔎️change-investigation-depth/🦀️.rs"]
pub mod change_investigation_depth;
#[path = "../🏗️change-structure-id/🦀️.rs"]
pub mod change_structure_id;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🌍️design-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum DesignMoreMutation {
    ChangeGeotechnicalCategory(change_geotechnical_category::ChangeGeotechnicalCategory),
    ChangeGroundwaterLevel(change_groundwater_level::ChangeGroundwaterLevel),
    ChangeInvestigationDepth(change_investigation_depth::ChangeInvestigationDepth),
    ChangeStructureId(change_structure_id::ChangeStructureId),
}
//#endregion 🔖️Group
