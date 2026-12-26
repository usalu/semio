//! 🤝️ CAD play app commands — the engagement REPL: input, submit, keyed transitions, abort, and the two world-pointer events
//! that drive a live construction interaction. Every step is per-frame state of the addressed world window — its transient,
//! never config, never history (design §17.4 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING); only a commit lands, as
//! ONE transform-tool transaction of child-lane leaves on the panes' composed model children (design §20.15).

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_interaction::{accepts_selection, apply_event, inject_selection, is_dormant, is_transition_event, outdated_pointer, pick_for_tool, picks_operands, point_on_ray, press, release, result, CadEngagementScratch, Pointer};
use crate::preview_result;
use semio_s_artifact_cad_cad_kit::CadDispatchCtx;
use semio_s_artifact_cad_cad_interaction::interaction_by_id;
use semio_s_artifact_cad_cad_interaction::work_plane::WorkPlane;
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::{cad_labels, object_name};
use semio_s_artifact_cad_cad_kit::{cad_pane_offers_tool, CadComposedPanes};
use semio_s_artifact_cad_cad_transform::{cad_pane_models, cad_tool_entries_emit, CadToolEntry};
use semio_s_artifact_cad_cad_kit::{apply_engagement_transition, cad_active_plane, cad_attach_scene_on, cad_commit_scene_on, cad_resolve_primitive_moves, engagement_submit_entries, publish_engagement, publish_pointer, cancel_tool, CAD_INTERACTION_DOMAIN, result_slot, start_interaction_session, try_commit_session_entries, CadPlayRuntime};
use semio_s_artifact_cad_cad_modes::windows::{building, config::{self as window_config, cad_pane_for_command, runtime_of}, energy, shape, structure_classic};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_model::snapshot::{CadCamera, CadPaneId};
use semio_s_artifact_cad_cad_kit::cad_pane_camera_runtime;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_plugin::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, InteractionWrite};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧵️ The emit every engagement command ends with: the step publishes the runtime's engagement state to the addressed
/// window's transient, and a commit is ONE transform-tool transaction — the interaction's child leaves as one composite
/// group stamped with its `TransactionRef` (tool `<appId>#<interaction id>`).
fn engagement_emit(doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, runtime: &CadPlayRuntime, entries: Vec<CadToolEntry>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    publish_engagement(runtime, ctx);
    let mut emit = if entries.is_empty() {
        Emit { effects: notice_effects(doc, runtime, ctx), ..Default::default() }
    } else {
        let (entries, notices) = cad_resolve_primitive_moves(doc.snapshot, &doc.children, entries)?;
        let mut emit = cad_tool_entries_emit(doc, runtime.last_finalized_interaction_id.as_deref().unwrap_or("engagement"), entries)?;
        emit.events.extend(notices);
        let mut window = window_config::current(cfg);
        if window.active_plane_id != runtime.active_plane_id && ctx.view_state.as_ref().is_some_and(|view| view.window_id.is_some()) {
            window.active_plane_id = runtime.active_plane_id.clone();
            emit.window_config_mutations.push(window_config::addressed_from_context(ctx, window)?);
        }
        emit
    };
    emit.effects.extend(result_hop(doc, runtime, ctx));
    Ok(emit)
}

/// 🔮️ Tells the addressed window what its tool wants to see now, and answers the hop that computes it.
fn result_hop(doc: &ArtifactView<'_, CadSnapshot>, runtime: &CadPlayRuntime, ctx: &CadDispatchCtx) -> Option<Effect> {
    let window = window_of(ctx)?;
    let slot = result_slot(doc.snapshot, &window);
    preview_result::want_result(&slot, doc, runtime.engagement_session.clone(), cad_active_plane(runtime, doc.snapshot));
    preview_result::hop(&slot, &window)
}

/// 🪟️ The window a command was sent from.
fn window_of(ctx: &CadDispatchCtx) -> Option<String> {
    ctx.view_state.as_ref().and_then(|view| view.window_id.clone())
}

/// 🧷️ Gives the session what window state does not carry: its scene index and what its window computed of its result.
fn attach_scene_and_result(session: &mut CadEngagementScratch, doc: &ArtifactView<'_, CadSnapshot>, window: Option<&str>, plane: WorkPlane) {
    cad_attach_scene_on(session, doc.snapshot, &doc.children, plane);
    if let Some(window) = window {
        result::attach(session, &result_slot(doc.snapshot, window));
    }
}

/// 🧯️ The notice a refused step raises, worded for the addressed view, so that it is seen and announced at once.
fn notice_effects(doc: &ArtifactView<'_, CadSnapshot>, runtime: &CadPlayRuntime, ctx: &CadDispatchCtx) -> Vec<Effect> {
    let (Some(step), Some(view)) = (runtime.notice.as_ref(), ctx.view_state.as_ref()) else { return Vec::new() };
    let composed = CadComposedPanes::compose(doc.snapshot, &doc.children);
    let name = |id: &str| CadPaneId::all().into_iter().find_map(|pane| composed.pane(pane).objects.iter().find(|object| object.id == id).map(|object| object_name(object, Some((view.terminology, view.locale)))));
    vec![Effect::Notify { message: step.words_naming(cad_labels(view), view.terminology, view.locale, name) }]
}

/// 🎯️ Readies the session for an event: its scene index and the window's selection, reading the pane's scene only when
/// the state takes a selection.
fn inject(session: &mut CadEngagementScratch, doc: &ArtifactView<'_, CadSnapshot>, pane: CadPaneId, window: Option<&str>, ids: &[String], plane: WorkPlane) {
    attach_scene_and_result(session, doc, window, plane);
    if !ids.is_empty() && accepts_selection(session) && !picks_operands(session) {
        inject_selection(session, &cad_commit_scene_on(doc.snapshot, &doc.children, pane, plane), ids);
    }
}

/// 🖱️ The pointer event a world-pointer payload describes, in the frame of the plane the window draws on; without
/// coordinates it names no point.
macro_rules! pointer_of {
    ($payload:expr, $plane:expr) => {
        Pointer {
            point: ($payload.x.is_some() || $payload.y.is_some() || $payload.z.is_some()).then(|| $plane.to_local([$payload.x.unwrap_or(0.0), $payload.y.unwrap_or(0.0), $payload.z.unwrap_or(0.0)])),
            units_per_pixel: $payload.units_per_pixel,
            shift: $payload.shift_key == Some(true),
            ctrl: $payload.ctrl_key == Some(true),
            alt: $payload.alt_key == Some(true),
            meta: $payload.meta_key == Some(true),
        }
    };
}

/// 🖱️ The pointer of a click that may not be dropped: as sent, or — when it was measured on a preview the session has
/// moved past (two clicks faster than the view redrew) — resolved again from the click's own ray onto what the current step
/// draws on. A host that sends no `ray` is answered with the one the window's camera casts through the sent point.
fn current_pointer(session: &CadEngagementScratch, mut pointer: Pointer, revision: Option<f64>, ray: Option<([f64; 3], [f64; 3])>, sent: Option<[f64; 3]>, camera: &CadCamera, plane: &WorkPlane) -> Pointer {
    if outdated_pointer(session, revision) {
        let cast = ray.or_else(|| {
            sent.map(|sent| {
                if matches!(camera.projection.kind.as_str(), "orthographic" | "axonometric" | "oblique") {
                    let towards: [f64; 3] = std::array::from_fn(|axis| camera.target[axis] - camera.position[axis]);
                    (std::array::from_fn(|axis| sent[axis] - towards[axis]), towards)
                } else {
                    (camera.position, std::array::from_fn(|axis| sent[axis] - camera.position[axis]))
                }
            })
        });
        pointer.point = cast.and_then(|(eye, towards)| {
            let origin = plane.to_local(eye);
            let ahead = plane.to_local(std::array::from_fn(|axis| eye[axis] + towards[axis]));
            point_on_ray(session, origin, std::array::from_fn(|axis| ahead[axis] - origin[axis]))
        });
    }
    pointer
}

//#region 🔖️EngagementSubmit
pub mod engagement_submit {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-submit")]
    pub struct EngagementSubmit {
        pub pane: Option<String>,
        pub value: Option<String>,
    }

    pub fn handle(payload: &EngagementSubmit, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        if let Some(value) = &payload.value {
            runtime.engagement_input.clone_from(value);
            runtime.engagement_pane.clone_from(&payload.pane);
        }
        let plane = cad_active_plane(&runtime, doc.snapshot);
        if let Some(session) = runtime.engagement_session.as_mut() {
            inject(session, doc, pane_id, window_of(ctx).as_deref(), &ctx.interaction.ids, plane);
        }
        let entries = engagement_submit_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene_on(doc.snapshot, &doc.children, pane_id, plane), &mut runtime, pane_id);
        engagement_emit(doc, cfg, &runtime, entries, ctx)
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
        engagement_emit(doc, cfg, &runtime, Vec::new(), ctx)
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
        let plane = cad_active_plane(&runtime, doc.snapshot);
        if let Some(session) = runtime.engagement_session.as_mut() {
            inject(session, doc, pane_id, window_of(ctx).as_deref(), &ctx.interaction.ids, plane);
        }
        if let Some(entries) = apply_engagement_transition(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene_on(doc.snapshot, &doc.children, pane_id, plane), &mut runtime, pane_id, &payload.possible_id) {
            return engagement_emit(doc, cfg, &runtime, entries, ctx);
        }
        if start_interaction_session(&mut runtime, pane_id, &payload.possible_id) {
            if let Some(session) = runtime.engagement_session.as_mut() {
                inject(session, doc, pane_id, window_of(ctx).as_deref(), &ctx.interaction.ids, plane);
                runtime.engagement_step = session.state.clone();
            }
        } else if !is_transition_event(&payload.possible_id) {
            runtime.engagement_input = payload.possible_id.clone();
        }
        engagement_emit(doc, cfg, &runtime, Vec::new(), ctx)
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
                return engagement_emit(doc, cfg, &runtime, Vec::new(), ctx);
            }
        }
        runtime.engagement_step = "Idle".into();
        engagement_emit(doc, cfg, &runtime, Vec::new(), ctx)
    }
}
//#endregion 🔖️EngagementRepeatLast

//#region 🔖️EngagementAbort
pub mod engagement_abort {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-abort")]
    pub struct EngagementAbort {}

    /// 🚪️ Escape, one layer at a time: a running tool ends and the selection stays; without a tool the selection clears.
    pub fn handle(_payload: &EngagementAbort, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let running = runtime.engagement_session.as_ref().is_some_and(|session| !is_dormant(session));
        cancel_tool(&mut runtime);
        let mut emit = engagement_emit(doc, cfg, &runtime, Vec::new(), ctx)?;
        if !running && !ctx.interaction.ids.is_empty() {
            emit.interaction_writes.push(InteractionWrite { domain: CAD_INTERACTION_DOMAIN.into(), targets: Vec::new(), merge: protocol::MergeMode::Replace });
        }
        Ok(emit)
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
        pub units_per_pixel: Option<f64>,
        pub shift_key: Option<bool>,
        pub ctrl_key: Option<bool>,
        pub alt_key: Option<bool>,
        pub meta_key: Option<bool>,
        #[dsl(coord)]
        pub ray_origin: Option<[f64; 3]>,
        #[dsl(coord)]
        pub ray_direction: Option<[f64; 3]>,
    }

    pub fn handle(payload: &WorldPointerDown, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref().or(payload.surface_id.as_deref()))?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let plane = cad_active_plane(&runtime, doc.snapshot);
        let mut pointer = pointer_of!(payload, plane);
        if let Some(session) = runtime.engagement_session.as_ref() {
            let sent = payload.x.zip(payload.y).zip(payload.z).map(|((x, y), z)| [x, y, z]);
            pointer = current_pointer(session, pointer, payload.revision, payload.ray_origin.zip(payload.ray_direction), sent, cad_pane_camera_runtime(&runtime, pane_id), &plane);
        }
        let commit = runtime.engagement_session.as_mut().and_then(|session| {
            inject(session, doc, pane_id, window_of(ctx).as_deref(), &ctx.interaction.ids, plane);
            press(session, &pointer).then(|| (session.state.clone(), session.clone()))
        });
        if let Some((step, snapshot)) = commit {
            runtime.engagement_step = step;
            let entries = try_commit_session_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene_on(doc.snapshot, &doc.children, pane_id, plane), &mut runtime, pane_id, &snapshot);
            return engagement_emit(doc, cfg, &runtime, entries, ctx);
        }
        Ok(Emit { ui_scope: UiDirtyScope::None, ..Default::default() })
    }
}
//#endregion 🔖️WorldPointerDown

//#region 🔖️WorldPointerUp
pub mod world_pointer_up {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-up")]
    pub struct WorldPointerUp {
        pub pane: Option<String>,
        pub surface_id: Option<String>,
        pub x: Option<f64>,
        pub y: Option<f64>,
        pub z: Option<f64>,
        pub revision: Option<f64>,
        pub units_per_pixel: Option<f64>,
        pub shift_key: Option<bool>,
        pub ctrl_key: Option<bool>,
        pub alt_key: Option<bool>,
        pub meta_key: Option<bool>,
        #[dsl(coord)]
        pub ray_origin: Option<[f64; 3]>,
        #[dsl(coord)]
        pub ray_direction: Option<[f64; 3]>,
    }

    pub fn handle(payload: &WorldPointerUp, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref().or(payload.surface_id.as_deref()))?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let plane = cad_active_plane(&runtime, doc.snapshot);
        let mut pointer = pointer_of!(payload, plane);
        if let Some(session) = runtime.engagement_session.as_ref() {
            let sent = payload.x.zip(payload.y).zip(payload.z).map(|((x, y), z)| [x, y, z]);
            pointer = current_pointer(session, pointer, payload.revision, payload.ray_origin.zip(payload.ray_direction), sent, cad_pane_camera_runtime(&runtime, pane_id), &plane);
        }
        let Some(session) = runtime.engagement_session.as_mut() else { return Ok(Emit { ui_scope: UiDirtyScope::None, ..Default::default() }) };
        attach_scene_and_result(session, doc, window_of(ctx).as_deref(), plane);
        if !release(session, &pointer) {
            return engagement_emit(doc, cfg, &runtime, Vec::new(), ctx);
        }
        let session = session.clone();
        runtime.engagement_step.clone_from(&session.state);
        let entries = try_commit_session_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene_on(doc.snapshot, &doc.children, pane_id, plane), &mut runtime, pane_id, &session);
        engagement_emit(doc, cfg, &runtime, entries, ctx)
    }
}
//#endregion 🔖️WorldPointerUp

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
        let plane = cad_active_plane(&runtime, doc.snapshot);
        let point = payload.x.zip(payload.y).zip(payload.z).map(|((x, y), z)| plane.to_local([x, y, z]));
        let (Some(id), Some(session)) = (payload.id.as_deref(), runtime.engagement_session.as_mut()) else { return Ok(Emit::default()) };
        attach_scene_and_result(session, doc, window_of(ctx).as_deref(), plane);
        pick_for_tool(session, &cad_commit_scene_on(doc.snapshot, &doc.children, pane_id, plane), id, point);
        let snapshot = session.clone();
        runtime.engagement_step = snapshot.state.clone();
        let entries = try_commit_session_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene_on(doc.snapshot, &doc.children, pane_id, plane), &mut runtime, pane_id, &snapshot);
        engagement_emit(doc, cfg, &runtime, entries, ctx)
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
        pub units_per_pixel: Option<f64>,
        pub shift_key: Option<bool>,
        pub ctrl_key: Option<bool>,
        pub alt_key: Option<bool>,
        pub meta_key: Option<bool>,
    }

    pub fn handle(payload: &WorldPointerMove, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let plane = cad_active_plane(&runtime, doc.snapshot);
        let pointer = pointer_of!(payload, plane);
        let Some(session) = runtime.engagement_session.as_mut().filter(|session| !outdated_pointer(session, payload.revision)) else { return Ok(Emit { ui_scope: UiDirtyScope::None, ..Default::default() }) };
        attach_scene_and_result(session, doc, window_of(ctx).as_deref(), plane);
        apply_event(session, "pointer.move", pointer.payload().as_ref());
        let body = match session.pane {
            CadPaneId::Shape => shape::BODY_KEY,
            CadPaneId::Building => building::BODY_KEY,
            CadPaneId::Energy => energy::BODY_KEY,
            CadPaneId::StructureClassic => structure_classic::BODY_KEY,
        };
        publish_pointer(&runtime, ctx);
        let effects = result_hop(doc, &runtime, ctx).into_iter().collect();
        let ui_scope = match ctx.next_window_transient {
            Some(_) => UiDirtyScope::Partial { window_bodies: vec![body.to_string()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: false, labels: false },
            None => UiDirtyScope::None,
        };
        Ok(Emit { effects, ui_scope, ..Default::default() })
    }
}
//#endregion 🔖️WorldPointerMove

//#region 🔖️StartTool
pub mod start_tool {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "start-tool")]
    pub struct StartTool {
        pub tool: String,
        pub pane: Option<String>,
    }

    /// 🧰️ Starts a tool by name, from the palette or a shortcut, in the addressed view. A tool that view does not offer
    /// is answered with the reason instead of being started where it cannot be seen.
    pub fn handle(payload: &StartTool, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let Some(entry) = interaction_by_id(&payload.tool) else { return Err(Fault::from(format!("cad.tool.unknown: `{}` names no drawing tool", payload.tool))) };
        if !cad_pane_offers_tool(pane_id, &entry.id) {
            let Some(view) = ctx.view_state.as_ref() else { return Ok(Emit::default()) };
            let message = format!("{}: {}", entry.label.resolve(view.terminology, view.locale), cad_labels(view).tool_other_window.as_str());
            return Ok(Emit { effects: vec![Effect::Notify { message }], ..Default::default() });
        }
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let plane = cad_active_plane(&runtime, doc.snapshot);
        start_interaction_session(&mut runtime, pane_id, &entry.id);
        if let Some(session) = runtime.engagement_session.as_mut() {
            inject(session, doc, pane_id, window_of(ctx).as_deref(), &ctx.interaction.ids, plane);
            runtime.engagement_step = session.state.clone();
        }
        engagement_emit(doc, cfg, &runtime, Vec::new(), ctx)
    }
}
//#endregion 🔖️StartTool
