//! 🔗️ Reborrow the selected row through the operation’s captured pane child.

use super::selection::CadBrepSelection;
use crate::{edit, CadPlayApp};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_plugin::{EditorApp, Fault, retained_command::ArtifactCommandInputs};
use semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN;
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, cad_pane_model_slot};
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;

/// 🪟️ Resolves the selected child on the exact addressed pane and captured model revision.
pub fn advance<R>(input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, selection: &mut CadBrepSelection, cx: &mut StepContext<'_>, use_child: impl FnOnce(&str, &mut StepContext<'_>) -> Result<R, OriginalTurnFailure>) -> Result<Option<R>, OriginalTurnFailure> {
    let context = input.context.ok_or_else(|| Fault::from("cad.export.brep-selection-context"))?;
    let view = context.view_state.as_deref().ok_or_else(|| Fault::from("cad.export.brep-selection-window"))?;
    let pane = edit::windows::config::cad_pane_from_view(view)?;
    let branch = cad_pane_model(input.snapshot, pane).ok_or_else(|| Fault::from("cad.export.brep-selection-model"))?;
    let slot = cad_pane_model_slot(pane);
    let children = &context.children;
    let dialect = children.reference_fields(slot, &branch.child_id).ok_or_else(|| Fault::from("cad.export.brep-selection-model"))?;
    if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "model" { return Err(Fault::from("cad.export.brep-selection-model").into()); }
    let revision = children.revision(slot, &branch.child_id)?;
    let model = children.typed_read::<SemioModelSnapshot>(slot, &branch.child_id)?;
    let selected = input.interaction.selection.get(CAD_INTERACTION_DOMAIN).ok_or_else(|| Fault::from("cad.export.brep-select-one-object"))?;
    match selection.advance(&model, revision, slot, &branch.child_id, &selected.granularity, &selected.ids, cx)? {
        None => Ok(None),
        Some(child_id) => use_child(child_id, cx).map(Some),
    }
}
