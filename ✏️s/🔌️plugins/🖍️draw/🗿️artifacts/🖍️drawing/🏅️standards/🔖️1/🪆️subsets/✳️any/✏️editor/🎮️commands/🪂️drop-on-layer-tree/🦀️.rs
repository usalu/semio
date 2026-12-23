//! 🪂️ Drawing play app commands command — `drop-on-layer-tree`: the layer tree's ONE drop verb, whose arguments are the union of a reorder `{layerId, targetId, dropPosition}` and a catalogue drop `{kind, targetId, dropPosition}`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "drop-on-layer-tree")]
pub struct DropOnLayerTree {
    pub layer_id: String,
    pub kind: String,
    pub target_id: String,
    pub drop_position: String,
}

/// 🧭️ Exactly one of `layer_id` (move) and `kind` (create) is non-empty; the existing handlers do the work.
pub fn handle(payload: &DropOnLayerTree, doc: &ArtifactView<'_, DrawingSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    match (payload.layer_id.is_empty(), payload.kind.is_empty()) {
        (false, true) if session.interaction.ids.len() > 1 && session.interaction.ids.contains(&payload.layer_id) => super::move_layer::plan_many(doc.snapshot, &session.interaction.ids, &payload.target_id, &payload.drop_position).map(Emit::mutations),
        (false, true) => super::move_layer::handle(&super::move_layer::MoveLayer { layer_id: payload.layer_id.clone(), target_id: payload.target_id.clone(), drop_position: payload.drop_position.clone() }, doc, cfg, session),
        (true, false) => super::drop_layer_kind::handle(&super::drop_layer_kind::DropLayerKind { kind: payload.kind.clone(), target_id: payload.target_id.clone(), drop_position: payload.drop_position.clone() }, doc, cfg, session),
        _ => Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), "A layer tree drop names exactly one of layerId and kind")),
    }
}
