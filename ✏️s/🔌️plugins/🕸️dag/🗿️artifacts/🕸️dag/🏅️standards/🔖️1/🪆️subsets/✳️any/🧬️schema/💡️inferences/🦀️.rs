//! 💡️ Dag inference schema — the fourth schema family alongside snapshot/diff/mutations (ticket
//! 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory shape
//! mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the slug
//! dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `🧭topology/`).

use crate::DagSnapshot;
use framework_schema::ArtifactSchema;

use super::topology::compute_dag_topology;
//#region 🔖️Inference
/// 💡️ Everything inferable from a dag snapshot. One field per named inference under
/// `💡️inferences/` (currently: `topology`, backed by the `🧭topology/` slug dir).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.dag.dag.inference")]
pub struct DagInference {
    #[derived]
    pub topology: DagTopology,
}

impl protocol::Inference<DagSnapshot> for DagInference {
    fn infer(snapshot: &DagSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        let scene = crate::dag_derivable_scene(snapshot).unwrap_or_default();
        Ok(Self { topology: compute_dag_topology(&scene.nodes, &scene.edges) })
    }
}

/// 🌱 Hand-fixed to agree with `infer(&DagSnapshot::default())` rather than a naive
/// `#[derive(Default)]` — `DagSnapshot`'s own `Default` parses the bundled example document
/// (non-empty), the same "match `infer` of the real default, don't derive structurally" trick as
/// `AddInference`'s hand-written `Default` in `📡️spr/🎮️command/🦀️.rs`.
impl Default for DagInference {
    fn default() -> Self {
        let scene = crate::dag_derivable_scene(&DagSnapshot::default()).unwrap_or_default();
        Self { topology: compute_dag_topology(&scene.nodes, &scene.edges) }
    }
}

impl protocol::InferenceSpec<DagSnapshot> for DagInference {
    fn inference_schema_id() -> &'static str {
        "s.dag.dag.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.dag.dag.inference.topology", reads: &["content"] }]
    }
    fn infer_composed(snapshot: &DagSnapshot, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        let content: semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot = protocol::inference_child(children, "content", &snapshot.content.child_id)?;
        checkpoint()?;
        let scene = crate::dag_scene_of_content(&content);
        Ok(Self { topology: compute_dag_topology(&scene.nodes, &scene.edges) })
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.dag.dag.inference`'s facet leaves into the OS-wide inference catalog — call
/// once at plugin init, alongside `dag_artifact_schema_descriptor`'s registration.
pub fn dag_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    ::semio_framework_schema_registry::register_schema_leaf_documents(&[
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.dag.dag.inference", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.dag.dag.inference", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.dag.dag.inference", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.dag.dag.inference", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛰️.proto" },
    ]);
    semio_framework_schema_registry::install_default_schema_leaf_reader(semio_plugin::reactor::package_asset);
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.dag.dag.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: include_str!("🔣️.json"), proto: "" },
    }
}
//#endregion 🔖️Descriptor


//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use super::topology::DagTopology;
//#endregion 🔁️Re-exports
