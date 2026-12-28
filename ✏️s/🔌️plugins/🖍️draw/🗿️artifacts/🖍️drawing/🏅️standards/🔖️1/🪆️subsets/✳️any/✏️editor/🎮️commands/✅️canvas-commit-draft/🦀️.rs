//! 🖱️ 🖱️ Drawing play app commands command — `canvas-commit-draft`.

use crate::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-commit-draft")]
pub struct CanvasCommitDraft {}

/// ✅️ Commits the open pen or polygon draft as one canvas tool transaction; under a shape tool without a draft, Enter
/// places that shape at its default size in the middle of the artboard and selects it.
pub fn handle(_payload: &CanvasCommitDraft, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    if let Some(emit) = default_shape(doc, session)? { return Ok(emit); }
    let base = session.tool_base(doc);
    session.finish_draft_or_edit_text(base)
}

fn default_shape(doc: &ArtifactView<'_, DrawingSnapshot>, session: &mut DrawingSession) -> Result<Option<Emit<DrawingMutation, NoConfigMutation>>, Fault> {
    let utility = session.active_utility_id.clone();
    if session.drafting() || !(utility.starts_with("shape") && utility != "shapePolygon") { return Ok(None); }
    let operation = doc.operation()?;
    let kind = match utility.as_str() { "shapeRect" => "shape:rect", "shapeEllipse" => "shape:ellipse", "shapeLine" => "shape:line", _ => "path" };
    let identity = session.with_identity_control(|control| crate::prepare_identity(doc.snapshot, kind, operation, control))?;
    let id = identity.key().to_string();
    let centre = doc.snapshot.artboard.as_ref().map_or([512.0, 512.0], |artboard| [artboard.width / 2.0, artboard.height / 2.0]);
    let options = session.window_config.generator_options();
    let Some(mutation) = crate::default_shape_layer(doc.snapshot, &utility, centre, options, identity) else { return Ok(None) };
    let mut emit = Emit::mutations(vec![mutation]);
    crate::place_in_entered_group(doc.snapshot, &session.interaction.ids, &mut emit);
    emit.effects.push(crate::interaction_select_effect(&[id], "replace"));
    Ok(Some(emit))
}
