//! 🧬️ Process3d artifact schema — every field of the artifact with its state class.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

//#region 🧩️Modules
#[path = "📋️clipboard/🦀️.rs"]
pub mod clipboard;
#[path = "."]
pub mod snapshot {
    #[path = "📸️snapshot/🦀️.rs"]
    mod component;
    pub use component::*;
}
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod component {
                        #[path = "../🚪️io/🪶️sqlite/🦀️.rs"]
                        pub mod sqlite;
                        #[path = "."]
                        pub mod binary {
                            #[path = "../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
                            pub mod snapshot;
                        }
                        #[path = "."]
                        pub mod text {
                            #[path = "../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
                            pub mod snapshot;
                        }
                    }
                    pub use component::*;
                }
            }
        }
    }
}
//#endregion 🧩️Modules

use crate::{snapshot::CatalogText, snapshot::MachineCatalog, snapshot::Pose, snapshot::ProcessStep, snapshot::Stock, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;


//#region 🔖️Artifact
/// 🧬️ process3d document artifact state.
/// 🌉️ Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 4: mirrors `Process3dSnapshot`'s
/// flattened `stock_*`/composed-child field shape exactly, so `to_snapshot`/`from_snapshot` stay a
/// plain field-for-field copy.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.process.process3d")]
pub struct Process3dArtifact {
    #[state(artifact)]
    pub workshop: Workshop,
    #[state(artifact)]
    pub stock_id: String,
    #[state(artifact)]
    pub stock_label: String,
    #[state(artifact)]
    pub stock_pose: Pose,
    #[state(artifact)]
    pub stock_payload: Stock,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub stock_solid: store::os_store::artifact_child::ArtifactChild<SemioBrepSnapshot>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub steps: store::os_store::artifact_child::ArtifactChild<SemioFlowSnapshot>,
    #[state(artifact)]
    pub step_payloads: Vec<ProcessStep>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub tool_solids: Vec<store::os_store::artifact_child::ArtifactChild<SemioBrepSnapshot>>,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions
impl Default for Process3dArtifact {
    fn default() -> Self {
        let base = crate::snapshot::empty_process3d_snapshot();
        Self {
            workshop: base.workshop,
            stock_id: base.stock_id,
            stock_label: base.stock_label,
            stock_pose: base.stock_pose,
            stock_payload: base.stock_payload,
            stock_solid: base.stock_solid,
            steps: base.steps,
            step_payloads: base.step_payloads,
            tool_solids: base.tool_solids,
        }
    }
}

impl Process3dArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> crate::snapshot::Process3dSnapshot {
        crate::snapshot::Process3dSnapshot {
            workshop: self.workshop.clone(),
            stock_id: self.stock_id.clone(),
            stock_label: self.stock_label.clone(),
            stock_pose: self.stock_pose.clone(),
            stock_payload: self.stock_payload.clone(),
            stock_solid: self.stock_solid.clone(),
            steps: self.steps.clone(),
            step_payloads: self.step_payloads.clone(),
            tool_solids: self.tool_solids.clone(),
        }
    }

    /// 🧬️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: crate::snapshot::Process3dSnapshot) -> Self {
        Self {
            workshop: snapshot.workshop,
            stock_id: snapshot.stock_id,
            stock_label: snapshot.stock_label,
            stock_pose: snapshot.stock_pose,
            stock_payload: snapshot.stock_payload,
            stock_solid: snapshot.stock_solid,
            steps: snapshot.steps,
            step_payloads: snapshot.step_payloads,
            tool_solids: snapshot.tool_solids,
        }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: crate::snapshot::Process3dSnapshot) {
        *self = Self::from_snapshot(snapshot);
    }
}
//#endregion 🔖️Conversions

//#region 🔖️Descriptor

//#endregion 🔖️Descriptor




//#region 🔖️Catalog
const GENERIC_CATALOG_JSON: &str = include_str!("📸️snapshot/🪚️machines-and-catalogs/🧰️generic-catalog/🔣️.json");

/// 📦️ The wire shape of the generic catalog data file.
#[derive(FromValue)]
#[value(rename_all = "camelCase")]
struct CatalogData {
    catalog_id: String,
    label: CatalogText,
    icon_id: String,
    machines: Vec<WorkshopMachine>,
}

fn generic_catalog_data() -> &'static CatalogData {
    static DATA: std::sync::OnceLock<CatalogData> = std::sync::OnceLock::new();
    DATA.get_or_init(|| semio_framework_pack_json::from_json_str::<CatalogData>(GENERIC_CATALOG_JSON, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the bundled generic catalog data decodes"))
}

/// 📦️ The built-in generic geometry catalog (saw, drill, attacher): schema-first JSON data decoded into the catalog types, installable like any contributed catalog; a document's default workshop stays empty.
pub struct GenericCatalog;

impl MachineCatalog for GenericCatalog {
    fn catalog_id(&self) -> &str {
        &generic_catalog_data().catalog_id
    }

    fn label(&self) -> &CatalogText {
        &generic_catalog_data().label
    }

    fn icon_id(&self) -> &str {
        &generic_catalog_data().icon_id
    }

    fn machines(&self) -> Vec<WorkshopMachine> {
        generic_catalog_data().machines.clone()
    }
}
//#endregion 🔖️Catalog

//#region 🔖️DocumentHelpers
/// 🪪️ A replay-stable step identity scoped to the admitted author and command.
pub fn next_step_id(operation: &semio_plugin::AppOperationContext, local_key: &str) -> Result<String, semio_plugin::Fault> {
    operation.entity_id("step", local_key)
}

#[cfg(test)]
mod step_identity_tests {
    #[test]
    fn admitted_seeds_and_batch_keys_are_replay_stable_and_distinct() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️step-identities/🔣️.json")).unwrap();
        let mut ids = Vec::new();
        for case in cases.as_array().unwrap() {
            let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: case["seed"].as_str().unwrap().into() };
            let id = super::next_step_id(&operation, case["key"].as_str().unwrap()).unwrap();
            assert_eq!(id, case["id"].as_str().unwrap());
            assert_eq!(id, super::next_step_id(&operation, case["key"].as_str().unwrap()).unwrap());
            assert!(!ids.contains(&id));
            ids.push(id);
        }
        let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: String::new() };
        assert!(super::next_step_id(&operation, "0").is_err());
    }
}

/// 📋️ The wire schema of a copied process-step fragment: the JSON array of the copied `ProcessStep`s in document order.
pub const PROCESS3D_CLIPBOARD_SCHEMA: &str = "process.3d.clipboard.v1";

/// ⏩️ The viewer's cursor after a step was inserted at it on `snapshot`: one past the inserted step, so the new step
/// is shown; an unset cursor (show everything) stays unset.
pub fn process3d_cursor_after_insert(snapshot: &crate::snapshot::Process3dSnapshot, cursor: Option<usize>) -> Option<usize> {
    cursor.map(|cursor| cursor.min(snapshot.step_payloads.len()) + 1)
}

/// ⏪️ The viewer's cursor after the step `id` was removed from `snapshot`: pulled back by one when it sat past the
/// removed step, unchanged otherwise.
pub fn process3d_cursor_after_remove(snapshot: &crate::snapshot::Process3dSnapshot, id: &str, cursor: Option<usize>) -> Option<usize> {
    let removed = snapshot.step_payloads.iter().position(|step| step.id == id);
    match (cursor, removed) {
        (Some(cursor), Some(removed)) if cursor > removed => Some(cursor - 1),
        (cursor, _) => cursor,
    }
}
//#endregion 🔖️DocumentHelpers

//#region 🧪️Tests
//#endregion 🧪️Tests

/// 🧬️ The artifact facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub const ARTIFACT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
