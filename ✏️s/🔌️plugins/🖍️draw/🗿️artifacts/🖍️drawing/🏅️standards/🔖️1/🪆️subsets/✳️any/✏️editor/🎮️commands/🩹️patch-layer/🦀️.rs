//! 🗂️ 🗂️ Drawing play app commands command — `patch-layer`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::{drawing_op_for_layer_field, DrawingMutation};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-layer")]
pub struct PatchLayer {
    pub layer_id: String,
    pub field: String,
    pub value: String,
}

pub fn handle(payload: &PatchLayer, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let document = doc.snapshot;
    if !matches!(payload.field.as_str(), "locked" | "visible") && semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &payload.layer_id) { return Err(Fault::from("drawing.layer.the-selected-layer-is-locked")); }
    let mut accepted=|_|true;let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(64*1024,&mut accepted);
    let json_value = semio_s_artifact_draw_drawing_mutations::text::field_input::parse_layer_field_input(&payload.field,&payload.value,&mut control).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    match drawing_op_for_layer_field(document, &payload.layer_id, &payload.field, &json_value) {
        Some(operation) if changes_layer(document,&operation)? => Ok(Emit::mutations(vec![operation])),
        Some(_) => Ok(Emit::default()),
        None => Err(Fault::from("drawing.layer.field-invalid")),
    }
}

/// 🕳️ A validated field edit equal to its semantic inverse carries no authored change.
pub fn changes_layer(document:&DrawingSnapshot,operation:&DrawingMutation)->Result<bool,Fault> {
    let inverse=semio_s_artifact_draw_drawing_mutations::inverse_drawing_mutation(document,operation).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    if inverse.is_empty(){return if semio_s_artifact_draw_drawing_mutations::drawing_mutation_is_refused(document,operation){Err(Fault::from("drawing.layer.the-layer-field-target-is-missing"))}else{Ok(false)};}
    Ok(inverse.len()!=1||inverse[0]!=*operation)
}

