//! 🤝️ CAD play app commands — the engagement REPL: input, submit, keyed transitions, abort, and the two world-pointer events
//! that drive a live construction interaction. Every step is per-frame state of the addressed world window — its transient,
//! never config, never history (design §17.4 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING); only a commit lands, as
//! ONE transform-tool transaction of child-lane leaves on the panes' composed model children (design §20.15).

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_interaction::{accepts_selection, apply_event, click, inject_selection, outdated_pointer, pick_for_tool, picks_operands, CadEngagementScratch};
use semio_s_artifact_cad_cad_kit::CadDispatchCtx;
use semio_s_artifact_cad_cad_transform::{cad_pane_models, cad_tool_entries_emit, CadToolEntry};
use semio_s_artifact_cad_cad_kit::{apply_engagement_transition, cad_attach_scene, cad_commit_scene, cad_resolve_primitive_moves, engagement_submit_entries, publish_engagement, start_interaction_session, try_commit_session_entries, CadPlayRuntime};
use semio_s_artifact_cad_cad_modes::windows::config::{cad_pane_for_command, runtime_of};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧵️ The emit every engagement command ends with: the step publishes the runtime's engagement state to the addressed
/// window's transient, and a commit is ONE transform-tool transaction — the interaction's child leaves as one composite
/// group stamped with its `TransactionRef` (tool `<appId>#<interaction id>`).
fn engagement_emit(doc: &ArtifactView<'_, CadSnapshot>, runtime: &CadPlayRuntime, entries: Vec<CadToolEntry>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    publish_engagement(runtime, ctx);
    if entries.is_empty() {
        return Ok(Emit::default());
    }
    let (entries, notices) = cad_resolve_primitive_moves(doc.snapshot, &doc.children, entries)?;
    let mut emit = cad_tool_entries_emit(doc, runtime.last_finalized_interaction_id.as_deref().unwrap_or("engagement"), entries)?;
    emit.events.extend(notices);
    Ok(emit)
}

/// 🎯️ Readies the session for an event: its scene index and the window's selection, reading the pane's scene only when
/// the state takes a selection.
fn inject(session: &mut CadEngagementScratch, doc: &ArtifactView<'_, CadSnapshot>, pane: CadPaneId, ids: &[String]) {
    cad_attach_scene(session, doc.snapshot, &doc.children);
    if !ids.is_empty() && accepts_selection(session) && !picks_operands(session) {
        inject_selection(session, &cad_commit_scene(doc.snapshot, &doc.children, pane), ids);
    }
}

//#region 🔖️EngagementSubmit
pub mod engagement_submit {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-submit")]
    pub struct EngagementSubmit {
        pub pane: Option<String>,
    }

    pub fn handle(payload: &EngagementSubmit, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        if let Some(session) = runtime.engagement_session.as_mut() {
            inject(session, doc, pane_id, &ctx.interaction.ids);
        }
        let entries = engagement_submit_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene(doc.snapshot, &doc.children, pane_id), &mut runtime, pane_id);
        engagement_emit(doc, &runtime, entries, ctx)
    }
}
//#endregion 🔖️EngagementSubmit

//#region 🔖️EngagementInput
pub mod engagement_input {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-input")]
    pub struct EngagementInput {
        pub value: String,
        pub pane: Option<String>,
    }

    pub fn handle(payload: &EngagementInput, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        runtime.engagement_input = payload.value.clone();
        runtime.engagement_pane = payload.pane.clone();
        engagement_emit(doc, &runtime, Vec::new(), ctx)
    }
}
//#endregion 🔖️EngagementInput

//#region 🔖️EngagementPossibleSelect
pub mod engagement_possible_select {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-possible-select")]
    pub struct EngagementPossibleSelect {
        pub pane: Option<String>,
        pub possible_id: String,
    }

    pub fn handle(payload: &EngagementPossibleSelect, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        if let Some(session) = runtime.engagement_session.as_mut() {
            inject(session, doc, pane_id, &ctx.interaction.ids);
        }
        if let Some(entries) = apply_engagement_transition(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene(doc.snapshot, &doc.children, pane_id), &mut runtime, pane_id, &payload.possible_id) {
            return engagement_emit(doc, &runtime, entries, ctx);
        }
        if start_interaction_session(&mut runtime, pane_id, &payload.possible_id) {
            if let Some(session) = runtime.engagement_session.as_mut() {
                inject(session, doc, pane_id, &ctx.interaction.ids);
                runtime.engagement_step = session.state.clone();
            }
        } else {
            runtime.engagement_input = payload.possible_id.clone();
        }
        engagement_emit(doc, &runtime, Vec::new(), ctx)
    }
}
//#endregion 🔖️EngagementPossibleSelect

//#region 🔖️EngagementRepeatLast
pub mod engagement_repeat_last {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-repeat-last")]
    pub struct EngagementRepeatLast {
        pub pane: Option<String>,
    }

    pub fn handle(payload: &EngagementRepeatLast, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        if runtime.engagement_session.is_none() {
            if let Some(interaction_id) = runtime.last_finalized_interaction_id.clone() {
                start_interaction_session(&mut runtime, pane_id, &interaction_id);
                return engagement_emit(doc, &runtime, Vec::new(), ctx);
            }
        }
        runtime.engagement_step = "Idle".into();
        engagement_emit(doc, &runtime, Vec::new(), ctx)
    }
}
//#endregion 🔖️EngagementRepeatLast

//#region 🔖️EngagementAbort
pub mod engagement_abort {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-abort")]
    pub struct EngagementAbort {}

    pub fn handle(_payload: &EngagementAbort, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        runtime.engagement_input.clear();
        runtime.engagement_session = None;
        runtime.engagement_step = "Idle".into();
        engagement_emit(doc, &runtime, Vec::new(), ctx)
    }
}
//#endregion 🔖️EngagementAbort

//#region 🔖️WorldPointerDown
pub mod world_pointer_down {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-down")]
    pub struct WorldPointerDown {
        pub pane: Option<String>,
        pub surface_id: Option<String>,
        pub x: Option<f64>,
        pub y: Option<f64>,
        pub z: Option<f64>,
        pub revision: Option<f64>,
    }

    pub fn handle(payload: &WorldPointerDown, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref().or(payload.surface_id.as_deref()))?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let point_value =
            (payload.x.is_some() || payload.y.is_some() || payload.z.is_some()).then(|| DslValue::Array(vec![DslValue::float(payload.x.unwrap_or(0.0)), DslValue::float(payload.y.unwrap_or(0.0)), DslValue::float(payload.z.unwrap_or(0.0))]));
        let commit = runtime.engagement_session.as_mut().filter(|session| !outdated_pointer(session, payload.revision)).and_then(|session| {
            inject(session, doc, pane_id, &ctx.interaction.ids);
            click(session, point_value.as_ref()).then(|| (session.state.clone(), session.clone()))
        });
        if let Some((step, snapshot)) = commit {
            runtime.engagement_step = step;
            let entries = try_commit_session_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene(doc.snapshot, &doc.children, pane_id), &mut runtime, pane_id, &snapshot);
            return engagement_emit(doc, &runtime, entries, ctx);
        }
        Ok(Emit::default())
    }
}
//#endregion 🔖️WorldPointerDown

//#region 🔖️WorldToolPick
pub mod world_tool_pick {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-tool-pick")]
    pub struct WorldToolPick {
        pub pane: Option<String>,
        pub id: Option<String>,
        pub x: Option<f64>,
        pub y: Option<f64>,
        pub z: Option<f64>,
    }

    pub fn handle(payload: &WorldToolPick, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let point = payload.x.zip(payload.y).zip(payload.z).map(|((x, y), z)| [x, y, z]);
        let (Some(id), Some(session)) = (payload.id.as_deref(), runtime.engagement_session.as_mut()) else { return Ok(Emit::default()) };
        cad_attach_scene(session, doc.snapshot, &doc.children);
        pick_for_tool(session, &cad_commit_scene(doc.snapshot, &doc.children, pane_id), id, point);
        let snapshot = session.clone();
        runtime.engagement_step = snapshot.state.clone();
        let entries = try_commit_session_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene(doc.snapshot, &doc.children, pane_id), &mut runtime, pane_id, &snapshot);
        engagement_emit(doc, &runtime, entries, ctx)
    }
}
//#endregion 🔖️WorldToolPick

//#region 🔖️WorldPointerMove
pub mod world_pointer_move {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-move")]
    pub struct WorldPointerMove {
        pub x: Option<f64>,
        pub y: Option<f64>,
        pub z: Option<f64>,
        pub revision: Option<f64>,
    }

    pub fn handle(payload: &WorldPointerMove, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let point_value =
            (payload.x.is_some() || payload.y.is_some() || payload.z.is_some()).then(|| DslValue::Array(vec![DslValue::float(payload.x.unwrap_or(0.0)), DslValue::float(payload.y.unwrap_or(0.0)), DslValue::float(payload.z.unwrap_or(0.0))]));
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        if let Some(session) = runtime.engagement_session.as_mut().filter(|session| !outdated_pointer(session, payload.revision)) {
            cad_attach_scene(session, doc.snapshot, &doc.children);
            apply_event(session, "pointer.move", point_value.as_ref());
            engagement_emit(doc, &runtime, Vec::new(), ctx)
        } else {
            Ok(Emit::default())
        }
    }
}
//#endregion 🔖️WorldPointerMove
