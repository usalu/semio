//! 🗂️ 🗂️ Drawing play app commands command — `duplicate-layer`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicate-layer")]
pub struct DuplicateLayer {
    pub layer_id: String,
}

pub fn handle(payload: &DuplicateLayer, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    if payload.layer_id.is_empty() {
        return Ok(Emit::default());
    }
    let admission=doc.operation()?;
    let copy_suffix=session.labels.copy_suffix.as_str();
    let mutations=session.with_identity_control(|control|crate::edit_selection::plan_named(doc.snapshot,&[payload.layer_id.clone()],"duplicate",admission,control,copy_suffix))?;
    let copies=crate::edit_selection::duplicate_selection(&mutations,std::slice::from_ref(&payload.layer_id))?;
    let mut emit=Emit::mutations(mutations);
    if !copies.is_empty() {emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&copies,"replace"));}
    Ok(emit)
}
