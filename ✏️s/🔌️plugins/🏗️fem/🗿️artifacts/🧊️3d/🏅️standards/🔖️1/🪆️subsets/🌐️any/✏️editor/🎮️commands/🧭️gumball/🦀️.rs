//! 📡️ (`🕹️interaction/🧭️gumball`): one dispatch without a `phase` is ONE tool transaction; a host streaming a gesture
//! 🧭️ Fem3d transform gumball commands — translate, rotate and scale the selection through the gumball TOOL
//! (the fem3d selection record keeps `gumballLiveDispatch` off: the host previews the drag itself and the release is ONE
//! one-shot dispatch; a host that streams a gesture sends `phase: "stream"` ticks that
//! accumulate in the window's ONE open transaction (previewed by both windows — the results window re-solves the
//! moved structure while the drag goes on — never history) until `phase: "commit"` commits the net `move-selection`
//! leaf as one edit or `phase: "abort"` (with a `reason`) drops it with zero trace — plus the per-window handle flags
//! the Transform utility's options rail toggles.

use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::fem3d_gumball_tick;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::Fem3dGumballMotion;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::Fem3dGumballTool;
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model as model_window;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results as results_window;
use crate::editor::fem3d::Fem3dPlayApp;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::retained_command::ArtifactCommandWorkStep;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::EphemeralEmit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::ViewModel;
use semio_framework_tool_machine::GesturePhase;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::fem_gumball_drive;
use semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransientMutation;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

/// 🪟️ The dirty scope every transform dispatch declares: both world bodies (the model shows the moved
/// geometry, the results window re-solves it) and the panels that read the moved entity.
pub fn fem3d_transform_dirty_scope() -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: vec![model_window::FEM3D_BODY_MODEL.into(), results_window::FEM3D_BODY_RESULTS.into()],
        panel_bodies: vec![semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::artifact::BODY_KEY.into(), semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::inspection::BODY_KEY.into()],
        utilities: false,
        tools: false,
        engagements: false,
        measures: false,
        labels: false,
    }
}

/// 🛠️ The retained route of every gumball verb: builds the dispatch's relative tick on the committed `snapshot`
/// (an id-less payload moves the live `fem3d` selection), drives the dispatching window's gumball tool through its
/// phase against the gesture the FEM gumball transient holds for that window, and publishes the committed
/// transaction as ONE edit stamped with its ref plus the window's next transient.
#[expect(clippy::too_many_arguments, reason = "One retained gumball dispatch: verb, motion, payload ids and phase, plus the retained inputs it reads.")]
pub fn gumball_step(
    verb: &str,
    motion: Fem3dGumballMotion,
    ids: &[String],
    phase: Option<&str>,
    reason: Option<&str>,
    snapshot: &Fem3dSnapshot,
    selected: &[String],
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Fem3dPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<ArtifactCommandWorkStep<EditorApp<Fem3dPlayApp>>, Fault> {
    let phase = GesturePhase::parse(phase, reason).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.gumball.phase-unknown"), "unknown gumball phase or abort reason"))?;
    let targets = if ids.is_empty() { selected } else { ids };
    if targets.iter().any(|id| semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_id(id).is_none()) { return Err(Fault::from("fem3d.gumball.identity-refused")); }
    let tick = fem3d_gumball_tick(snapshot, targets, motion);
    if tick.is_none() && matches!(phase, GesturePhase::Once) {
        return Err(semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::empty_selection_fault());
    }
    let window = context.and_then(|context| context.view_state.as_deref()).and_then(|view| view.window_id.clone()).unwrap_or_default();
    let transient = context.map(|context| context.transient.as_ref().clone()).unwrap_or_default();
    let base_revision: String = operation.canonical_base_revision.iter().map(|byte| format!("{byte:02x}")).collect();
    let drive = fem_gumball_drive::<Fem3dGumballTool>(&transient, &window, verb, phase, tick, &operation.authoring_seed, &base_revision)?;
    let emit = match drive.committed {
        Some((reference, mutations)) if !operation.authoring_seed.is_empty() => Emit { ui_scope: fem3d_transform_dirty_scope(), ..Emit::commit_transaction(reference, mutations) },
        Some((_, mutations)) => Emit { ui_scope: fem3d_transform_dirty_scope(), ..Emit::mutations(mutations) },
        None => Emit { ui_scope: if drive.transient.is_some() { fem3d_transform_dirty_scope() } else { UiDirtyScope::None }, ..Emit::default() },
    };
    Ok(match drive.transient {
        Some(transient) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient: vec![FemGumballTransientMutation::Snapshot { transient }], window_transient: Vec::new() } },
        None => ArtifactCommandWorkStep::Complete(emit),
    })
}

/// 🛠️ The unmounted route of a gumball verb (no retained context, so no persisted gesture): a one-shot or a commit at
/// rest is ONE tool transaction; a streamed phase needs the retained route's transient.
fn gumball_once(verb: &str, motion: Fem3dGumballMotion, ids: &[String], phase: Option<&str>, reason: Option<&str>, doc: &ArtifactView<'_, Fem3dSnapshot>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    if !matches!(GesturePhase::parse(phase, reason), Some(GesturePhase::Once | GesturePhase::Commit)) {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.gumball.transient-context-required"), "a streamed gumball phase needs the retained route's transient"));
    }
    let seed = doc.operation_optional().map(|operation| operation.authoring_seed.clone()).unwrap_or_default();
    if ids.iter().any(|id| semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_id(id).is_none()) { return Err(Fault::from("fem3d.gumball.identity-refused")); }
    let tick = fem3d_gumball_tick(doc.snapshot, ids, motion);
    if tick.is_none() {
        return Err(semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::empty_selection_fault());
    }
    let drive = fem_gumball_drive::<Fem3dGumballTool>(&Default::default(), "", verb, GesturePhase::Once, tick, &seed, "")?;
    Ok(match drive.committed {
        Some((reference, mutations)) if !seed.is_empty() => Emit { ui_scope: fem3d_transform_dirty_scope(), ..Emit::commit_transaction(reference, mutations) },
        Some((_, mutations)) => Emit { ui_scope: fem3d_transform_dirty_scope(), ..Emit::mutations(mutations) },
        None => Emit::default(),
    })
}

//#region 🔖️TranslateSelection
pub mod translate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "translate-selection")]
    pub struct TranslateSelection {
        pub ids: Vec<String>,
        pub dx: f64,
        pub dy: f64,
        pub dz: f64,
        pub phase: Option<String>,
        pub reason: Option<String>,
    }

    pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
        gumball_once("translateSelection", Fem3dGumballMotion::Translate { dx: payload.dx, dy: payload.dy, dz: payload.dz }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), doc)
    }
}
//#endregion 🔖️TranslateSelection

//#region 🔖️RotateSelection
pub mod rotate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rotate-selection")]
    pub struct RotateSelection {
        pub ids: Vec<String>,
        pub ax: f64,
        pub ay: f64,
        pub az: f64,
        pub angle: f64,
        pub phase: Option<String>,
        pub reason: Option<String>,
    }

    pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
        gumball_once("rotateSelection", Fem3dGumballMotion::Rotate { axis: [payload.ax, payload.ay, payload.az], angle: payload.angle }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), doc)
    }
}
//#endregion 🔖️RotateSelection

//#region 🔖️ScaleSelection
pub mod scale_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "scale-selection")]
    pub struct ScaleSelection {
        pub ids: Vec<String>,
        pub sx: f64,
        pub sy: f64,
        pub sz: f64,
        pub phase: Option<String>,
        pub reason: Option<String>,
    }

    pub fn handle(payload: &ScaleSelection, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
        gumball_once("scaleSelection", Fem3dGumballMotion::Scale { sx: payload.sx, sy: payload.sy, sz: payload.sz }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), doc)
    }
}
//#endregion 🔖️ScaleSelection

//#region 🔖️SetTransformGumballFlag
pub mod set_transform_gumball_flag {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-transform-gumball-flag")]
    pub struct SetTransformGumballFlag {
        pub flag: String,
        pub pressed: Option<bool>,
    }

    pub fn handle(_payload: &SetTransformGumballFlag, _doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
        Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.gumball-flag.window-context-required"), "the gumball flag toggle needs a window context"))
    }

    /// 🎚️ Toggles one handle flag of the addressed MODEL window's gumball — window config, so the
    /// choice survives a refresh and a split layout keeps one gumball per pane.
    pub fn handle_window(payload: &SetTransformGumballFlag, cfg: &ConfigView<'_, NoConfig>, view: &ViewModel) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
        let window_id = view.window_id.as_deref().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.gumball-flag.window-required"), "the gumball flag toggle names no window"))?;
        let kind = view.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.gumball-flag.window-stale"), "the gumball flag toggle names a closed window"))?;
        if kind != model_window::FEM3D_WINDOW_MODEL {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.gumball-flag.window-kind"), "the transform gumball lives on the model window"));
        }
        let mut next = model_window::config::current(cfg);
        next.gumball.set_flag(&payload.flag, payload.pressed)?;
        Ok(Emit {
            window_config_mutations: vec![model_window::config::addressed_to(window_id, next)],
            ui_scope: UiDirtyScope::Partial { window_bodies: vec![model_window::FEM3D_BODY_MODEL.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: true, labels: false },
            ..Default::default()
        })
    }
}
//#endregion 🔖️SetTransformGumballFlag

//#region 🧪️Tests
//#endregion 🧪️Tests
