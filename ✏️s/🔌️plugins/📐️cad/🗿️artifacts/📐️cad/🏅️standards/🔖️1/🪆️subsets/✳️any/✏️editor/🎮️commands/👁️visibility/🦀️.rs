//! 👁️ CAD object visibility and lock commands. Both are properties of the object in the shared document, so each command is
//! one undoable edit of the pane models; isolation, which is window-local, lives in [`super::view`].

use super::view::invoking_pane;
use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_kit::{patch_objects_leaves, CadDispatchCtx, CAD_INTERACTION_DOMAIN};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_s_artifact_cad_cad_modes::windows::config as window_config;
use semio_s_artifact_cad_cad_modes::CAD_WORLD_PICK_GRANULARITY;
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_transform::{cad_child_leaves_emit, cad_pane_models, CadPaneModels};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, InteractionWrite};
use semio_framework_value_derive::{FromValue, ToValue};

fn state_emit(models: &CadPaneModels, ids: &[String], field: &str, value: bool) -> Emit<CadMutation, CadConfigMutation> {
    let leaves = patch_objects_leaves(models, ids, field, Some(&semio_framework_value::DslValue::Bool(value)), None);
    cad_child_leaves_emit(models, None, leaves)
}

fn selection_required() -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("cad.view.selection-required"), "nothing is selected")
}

fn selection(ctx: &CadDispatchCtx) -> Result<&[String], Fault> {
    if ctx.interaction.ids.is_empty() { Err(selection_required()) } else { Ok(&ctx.interaction.ids) }
}

fn pane_ids(models: &CadPaneModels, ctx: &CadDispatchCtx) -> Result<Vec<String>, Fault> {
    Ok(models.model(invoking_pane(ctx)?).map(|model| model.elements.iter().map(|element| element.id.clone()).collect()).unwrap_or_default())
}

macro_rules! state_command {
    ($module:ident, $name:ident, $keyword:tt, |$doc:ident, $cfg:pat_param, $ctx:ident| $body:block) => {
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name {}

            pub fn handle(_payload: &$name, $doc: &ArtifactView<'_, CadSnapshot>, $cfg: &ConfigView<'_, CadConfig>, $ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> $body
        }
    };
}

state_command!(hide_selection, HideSelection, "hide-selection", |doc, _cfg, ctx| {
    let ids = selection(ctx)?.to_vec();
    let mut emit = state_emit(&cad_pane_models(doc.snapshot, &doc.children), &ids, "visible", false);
    let granularity = if ctx.interaction.granularity.is_empty() { CAD_WORLD_PICK_GRANULARITY } else { ctx.interaction.granularity.as_str() };
    emit.interaction_writes.push(InteractionWrite {
        domain: CAD_INTERACTION_DOMAIN.into(),
        targets: ids.into_iter().map(|id| protocol::InteractionTarget { granularity: granularity.to_string(), id }).collect(),
        merge: protocol::MergeMode::Subtractive,
    });
    Ok(emit)
});

state_command!(hide_others, HideOthers, "hide-others", |doc, _cfg, ctx| {
    let models = cad_pane_models(doc.snapshot, &doc.children);
    let ids = pane_ids(&models, ctx)?;
    if !ids.iter().any(|id| ctx.interaction.is_selected(id)) {
        return Err(selection_required());
    }
    let others: Vec<String> = ids.into_iter().filter(|id| !ctx.interaction.is_selected(id)).collect();
    Ok(state_emit(&models, &others, "visible", false))
});

state_command!(show_all, ShowAll, "show-all", |doc, cfg, ctx| {
    let models = cad_pane_models(doc.snapshot, &doc.children);
    let mut emit = state_emit(&models, &pane_ids(&models, ctx)?, "visible", true);
    let mut config = window_config::current(cfg);
    if !config.view.isolation_hidden_ids.is_empty() {
        config.view.isolation_hidden_ids.clear();
        emit.window_config_mutations.push(window_config::addressed_from_context(ctx, config)?);
    }
    Ok(emit)
});

state_command!(lock_selection, LockSelection, "lock-selection", |doc, _cfg, ctx| {
    Ok(state_emit(&cad_pane_models(doc.snapshot, &doc.children), selection(ctx)?, "locked", true))
});

state_command!(unlock_selection, UnlockSelection, "unlock-selection", |doc, _cfg, ctx| {
    Ok(state_emit(&cad_pane_models(doc.snapshot, &doc.children), selection(ctx)?, "locked", false))
});

state_command!(unlock_all, UnlockAll, "unlock-all", |doc, _cfg, ctx| {
    let models = cad_pane_models(doc.snapshot, &doc.children);
    let ids = pane_ids(&models, ctx)?;
    Ok(state_emit(&models, &ids, "locked", false))
});
