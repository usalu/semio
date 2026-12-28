//! 🖱️ 🖱️ Drawing play app commands command — `canvas-escape`.

use crate::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-escape")]
pub struct CanvasEscape {}

/// 🚪️ Escape drops a path-operation preview. A pen or polygon draft of two or more points ends there and is kept; a single point
/// is dropped. Else it cancels a running trace and the canvas tool's gesture — a drag aborts with zero trace. At rest it selects the enclosing group, else clears the selection, which gives Tab back to the page.
pub fn handle(_payload: &CanvasEscape, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let operation = doc.operation()?;
    if crate::region_preview::cancel(operation.app_instance_id) { return Ok(Emit::default()); }
    if session.drafting() && session.tool.context().points.len() >= 2 {
        let base = session.tool_base(doc);
        return session.finish_draft(base);
    }
    let generation = session.window_transient.trace_pointer_generation;
    session.cancel_trace_pointer(operation.app_instance_id, &operation.parent_document_id, generation);
    let resting = generation == 0 && session.tool.at_rest() && session.node_marquee.is_none() && !session.drafting() && session.held_nudge.is_none();
    let mut emit = session.escape()?;
    if resting {
        let chain = session.interaction.ids.first().map(|id| crate::layer_chain(doc.snapshot, id)).unwrap_or_default();
        if let Some(group) = chain.len().checked_sub(2).map(|at| chain[at].clone()) { emit.effects.push(crate::interaction_select_effect(&[group], "replace")); }
        else if !session.interaction.ids.is_empty() { emit.effects.push(crate::interaction_select_effect(&[], "replace")); }
    }
    if generation != 0 {
        session.window_transient.trace_pointer_generation = 0;
        session.window_transient.trace_pointer_completed_work = 0;
        session.window_transient.trace_pointer_pending_work = 0;
    }
    Ok(emit)
}
