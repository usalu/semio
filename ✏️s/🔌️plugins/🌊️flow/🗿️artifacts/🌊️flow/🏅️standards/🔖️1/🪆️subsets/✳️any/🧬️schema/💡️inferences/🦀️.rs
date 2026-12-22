//! 💡️ Flow inference schema — the fourth schema family alongside snapshot/diff/mutations (ticket
//! 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory shape
//! mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the slug
//! dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `🧭topology/`).

use crate::FlowSnapshot;
use framework_schema::ArtifactSchema;

use super::topology::compute_flow_topology;
//#region 🔖️Inference
/// 💡️ Everything inferable from a flow snapshot. One field per named inference under
/// `💡️inferences/` (currently: `topology`, backed by the `🧭topology/` slug dir).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.flow.flow.inference")]
pub struct FlowInference {
    #[derived]
    pub topology: FlowTopology,
}

impl protocol::Inference<FlowSnapshot> for FlowInference {
    fn infer(snapshot: &FlowSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        let fixture = snapshot.to_host_snapshot();
        let topology = compute_flow_topology(&fixture.widgets, &fixture.synapses);
        fixture.retire_cold();
        Ok(Self { topology })
    }
}

/// 🌱 Hand-fixed to agree with `infer(&FlowSnapshot::default())` rather than a naive
/// `#[derive(Default)]` — `FlowSnapshot`'s own `Default` bridges `semio_framework_artifact_flow_flow::FlowHostSnapshot::default()`,
/// which ships a non-empty three-widget starter graph, the same "match `infer` of the real
/// default, don't derive structurally" trick as `AddInference`'s hand-written `Default` in
/// `📡️spr/🎮️command/🦀️.rs`.
impl Default for FlowInference {
    fn default() -> Self {
        let snapshot = &FlowSnapshot::default();

        let fixture = snapshot.to_host_snapshot();
        let topology = compute_flow_topology(&fixture.widgets, &fixture.synapses);
        fixture.retire_cold();
        Self { topology }
    }
}

impl protocol::InferenceSpec<FlowSnapshot> for FlowInference {
    fn inference_schema_id() -> &'static str {
        "s.flow.flow.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.flow.flow.inference.topology", reads: &["content"] }]
    }
    fn infer_composed(snapshot: &FlowSnapshot, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        let content: semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot = protocol::inference_child(children, "content", &snapshot.content.child_id)?;
        checkpoint()?;
        let (widgets, synapses, layout) = semio_s_artifact_flow_flow_schema::working_from_flow_content_snapshot(&content);
        let host = semio_framework_artifact_flow_flow::FlowHostSnapshot { schema: snapshot.schema.clone(), camera: semio_s_artifact_flow_flow_schema::schema::snapshot::default_window_camera(), widgets, synapses, layout };
        let topology = compute_flow_topology(&host.widgets, &host.synapses);
        host.retire_cold();
        Ok(Self { topology })
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.flow.flow.inference`'s facet leaves into the OS-wide inference catalog — call
/// once at plugin init, alongside `flow_artifact_schema_descriptor`'s registration.
pub fn flow_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.flow.flow.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor


//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use super::topology::FlowTopology;
//#endregion 🔁️Re-exports
