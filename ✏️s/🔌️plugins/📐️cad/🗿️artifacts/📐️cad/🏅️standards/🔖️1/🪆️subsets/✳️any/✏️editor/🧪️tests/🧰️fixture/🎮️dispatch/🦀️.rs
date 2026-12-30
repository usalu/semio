//! 🎮️ The one cad-app dispatch fixture library: it instantiates `VcsArtifactApp<EditorApp<CadPlayApp>, SemioMembers>` and the generic dispatch laws of `semio_plugin::artifact_app_laws` ONCE, behind non-generic `#[inline(never)]` functions whose futures are boxed trait objects, so that no test executable monomorphises the app again. Every other taxonomy node's tests build on it instead of re-deriving a store/dispatch/render scaffold of their own.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_cad_cad_editor::*;
use semio_s_artifact_cad_cad_kit::{cad_runtime_from, CadDispatchCtx, CadInteractionSnapshot, CadPlayRuntime, CadPlayView};
use semio_s_artifact_cad_cad_model::snapshot::CAD_DIALECT;
use semio_s_artifact_cad_cad_commands::{camera::set_camera, camera::set_projection, camera::set_projection_param};
use semio_s_artifact_cad_cad_commands::contribution::set_contributions;
use semio_s_artifact_cad_cad_commands::{engagement::engagement_abort, engagement::engagement_input, engagement::engagement_possible_select, engagement::engagement_repeat_last, engagement::engagement_submit, engagement::start_tool, engagement::world_pointer_down, engagement::world_pointer_move, engagement::world_pointer_up, engagement::world_tool_pick};
use semio_s_artifact_cad_cad_commands::{io::import_cad_file, io::load_raw_request, io::save_current, io::save_in_play, io::save_selected};
use semio_s_artifact_cad_cad_commands::model_definition::set_active_example;
use semio_s_artifact_cad_cad_commands::preview_result;
use semio_s_artifact_cad_cad_commands::{layer::add_layer, layer::delete_layer, layer::move_layer, layer::rename_layer, layer::set_layer_color, layer::set_layer_hidden, layer::set_layer_locked, layer::set_layer_material};
use semio_s_artifact_cad_cad_commands::{node::add_node, node::rename_node, node::set_node_selection};
use semio_s_artifact_cad_cad_commands::{annotation::delete_annotation, annotation::delete_construction_plane, annotation::drag_annotation, annotation::patch_annotation, annotation::rename_construction_plane, annotation::set_construction_plane};
use semio_s_artifact_cad_cad_commands::{object::add_object, object::delete_object, object::duplicate_object, object::group_selection, object::ungroup_selection, object::patch_object, object::patch_selection};
use semio_s_artifact_cad_cad_commands::{reference::patch_cad_play_reference, reference::reference_hover, reference::set_reference_hidden, reference::set_reference_locked, reference::set_reference_selection};
use semio_s_artifact_cad_cad_commands::{sun::set_sun_azimuth, sun::set_sun_elevation, sun::set_sun_intensity, sun::toggle_sun};
use semio_s_artifact_cad_cad_commands::{transform::apply_transformation, transform::rotate_selection, transform::scale_selection, transform::translate_selection};
use semio_s_artifact_cad_cad_commands::utility::set_dislocate_option;
use semio_s_artifact_cad_cad_commands::view::{end_isolation, isolate_selection, set_display_mode, set_grid_step, set_pick_filter, set_section_plane, set_snap, set_standard_view, zoom_extents, zoom_selection};
use semio_s_artifact_cad_cad_commands::visibility::{hide_others, hide_selection, lock_selection, show_all, unlock_all, unlock_selection};
use semio_s_artifact_cad_cad_config::{cad_sun_config_to_world, CadConfig, CadConfigMutation, CadDislocateOptions, SetEdit, SetContributionsEdit};
use semio_s_artifact_cad_cad_interaction::{self, apply_event, can_commit, keyed_transitions, resolve_interaction_key, start_session, CadEngagementScratch};
use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_transform::{cad_import_objects_emit, CadPaneModels, CadToolEntry, CadToolLeaf, CadTransformRecord};
use semio_s_artifact_cad_cad_modes::window_transient;
use semio_s_artifact_cad_cad_transient::CadWorldWindowTransient;
use semio_s_artifact_cad_cad_modes::{windows::building, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_panels::{catalogue, document, inspection};
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::cad_is_de_locale, editor::cad::terminology::cad_labels};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_model::{geometry::cad_object_from_model_element, geometry::model_element_from_cad_object, geometry::objects_from_model_snapshot, geometry::CadObject, geometry::CAD_OBJECT_PSET};
use semio_s_artifact_cad_cad_io::{export_solids_as, CadSolidExport};
use semio_s_artifact_cad_cad_inferences::{cad_brep_kernel, cad_camera_projection_config, ensure_object_solid_handle, forest_play_scene, next_cad_id, CAD_EXAMPLE_FOREST_LEFT, CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC};
use semio_s_artifact_cad_cad_model::{snapshot::artifact_kind, snapshot::CadCamera, snapshot::CadPaneId, snapshot::CadSnapshot, snapshot::CadWorkingScene, snapshot::CAD_DOCUMENT_SCHEMA};
use semio_s_artifact_cad_cad_play::CadComposedPanes;
use {semio_s_artifact_stdio_semio_model::schema::mutations::remove_element::RemoveElement, semio_s_artifact_stdio_semio_model::schema::mutations::set_element::SetElement, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation};
use semio_s_artifact_stdio_semio_model::schema::mutations::insert_element::InsertElement;
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelElement;
use semio_framework::kernel::Effect;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::tree_item as framework_tree_item;
use semio_plugin::tree_item_with_action;
use semio_plugin::world3d_camera_projection_json;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionKind;
use semio_plugin::AppActionRegistry;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ChildContentView;
use semio_plugin::CommandDefinition;
use semio_plugin::ConfigView;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use semio_plugin::DraftView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::Menu;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::ViewModel;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowMeasure;
use semio_plugin::WorldSunConfig;
use semio_framework_3d_brep_engine::{Brep, GeometryHandle};
use semio_plugin::app::{ArtifactEditor, Dialect, Editor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_pack_json::Value;
use std::collections::HashMap;
use semio_framework_2d_compute::EngineHandles;
use protocol::{ColdMutation, Mutation};
use semio_plugin::{ActionMeta, HistoryView, PluginApp, UiMenuRef, VcsArtifactApp};

pub fn meta(actor: &str) -> ActionMeta {
    semio_plugin::artifact_app_laws::meta(actor)
}

/// ✏️ `CadPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime `ArtifactApp`
/// — `EditorApp<CadPlayApp>` (SDK adapter, contract §2.1) is the real `ArtifactApp` implementor
/// `VcsArtifactApp` wraps, exactly the way `PluginBuilder::editor::<CadPlayApp>` builds it.
///
/// 🧾️ It carries the real `AppActionRegistry`: `with_registry_on_bus` joins
/// `EditorApp<CadPlayApp>`'s `bounded_first_step_tool_proofs!` roster against the registry's
/// `Migrated` tool ids (`AppActionRegistry::validate_tool_job_rows`), so the registry-LESS
/// `artifact_app_laws::new_app` — whose empty registry declares nothing — panics at construction
/// with `interactive-job.catalog-authority` … `generated_migrated=false`, `migrated={}`. A
/// registry-less wrapper could not dispatch anything anyway (`admit_command_wire_with_proof`
/// refuses every verb that has no manifest declaration).
///
/// 🧩️ The roster is `SemioMembers`: `CadPlayApp::genesis_child_pack` derives an
/// `s.stdio.semio@v1/model` child for every composed pane, and a `NoMembers` store can never open
/// that dialect (`derived child dialect … is not declared by this app's member roster`).
///
/// 🪪️ MOUNTED on [`TEST_INSTANCE`] — the same id [`meta`] stamps on every `ActionMeta`. An unbound
/// app refuses every typed command with `interactive-job.live-instance` ("does not belong to the
/// mounted live app instance"), which is what the host would do to a command for a dead window.
/// Every caller must therefore settle each dispatch ([`settle`]) and [`close`] the app before it
/// drops, exactly as the host's own close loop does.
pub fn new_app() -> Erased<'static, CadFixtureApp> {
    Box::pin(new_app_impl())
}

#[inline(never)]
async fn new_app_impl() -> CadFixtureApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(cad_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.ingest.local_member_genesis = <CadPlayApp as semio_plugin::app::ArtifactEditor>::local_member_genesis();
    app.bind_instance_id(TEST_INSTANCE).await;
    CadFixtureApp(app, scope)
}

/// 🪪️ The one live instance id this crate's mounted fixtures run on.
pub const TEST_INSTANCE: u32 = 1;

/// 📐️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the app's paid close.
pub struct CadFixtureApp(pub CadApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

/// 🧱️ The one concrete app type every cad fixture instantiates.
pub type CadApp = VcsArtifactApp<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>;

/// 🫥️ A boxed future: the caller polls through a vtable and never monomorphises the state machine.
pub type Erased<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + 'a>>;

impl std::ops::Deref for CadFixtureApp {
    type Target = CadApp;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for CadFixtureApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// 🔁️ Drives the host's bounded continuation + ACK protocol to quiescence after a dispatch.
pub fn settle(app: &mut CadFixtureApp) -> Erased<'_, ()> {
    Box::pin(settle_impl(app))
}

#[inline(never)]
async fn settle_impl(app: &mut CadFixtureApp) {
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("cad fixture publication: {fault:?}"));
}

/// 🔚️ Runs the exact terminal-empty close loop; a fixture store that drops without it panics with
/// `artifact store reached Drop without its exact terminal-empty shallow-shell witness`.
#[inline(never)]
pub fn close(app: &mut CadFixtureApp) {
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 🪟️ The four cad pane windows as `ShellHost` mounts them. `window_engagements`/`window_measures`
/// project ONLY the window instances the view carries, so a `ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)` yields an empty
/// map however many window kinds the app declares.
pub fn four_pane_view() -> ViewModel {
    ViewModel {
        window_instances: CAD_PANE_WINDOW_KIND_IDS.iter().map(|kind| semio_plugin::ViewWindowInstance { id: (*kind).to_string(), window_kind_id: (*kind).to_string() }).collect(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

/// 🪟️ The four world-window kinds, coarsest pane first.
pub const CAD_PANE_WINDOW_KIND_IDS: [&str; 4] = [shape::WINDOW_KIND_ID, building::WINDOW_KIND_ID, energy::WINDOW_KIND_ID, structure_classic::WINDOW_KIND_ID];

/// ✏️ Adapts `create_cad_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
/// examples }` shape `context::assert_declared_actions_bridge_to_commands` still expects —
/// framework test context gap, not modifiable here (`🧰️framework/**` is outside this packet's lease).
pub fn cad_app_manifest_for_tests() -> semio_plugin::App {
    semio_plugin::App { definition: create_cad_app(), examples: Vec::new() }
}

pub fn empty_history() -> HistoryView {
    HistoryView::empty()
}

/// 🔀️ Keeps the legacy test-harness call shape while exercising the production action bridge —
/// `cad_command_from_action` speaks `DslValue`, so this bridges the `pack::json::Value`-shaped
/// test-harness `args` via `protocol::json::to_dsl_value` right at the call site.
pub fn command_from_action(action: &str, args: Option<&Value>) -> CadCommand {
    <CadPlayApp as semio_plugin::app::ArtifactEditor>::command_from_action(action, &mut args.map(semio_framework_pack_json::to_dsl_value), &mut None).unwrap_or_else(|error| panic!("command_from_action: {error:?}"))
}

/// 🕹️ Drives one action against a bare `CadPlayApp` (unwrapped, config defaulted) so tests can
/// inspect the emitted document/config operations directly.
pub fn drive(app: &CadPlayApp, scene: &CadSnapshot, action: &str, args: Option<Value>) -> Emit<CadMutation, CadConfigMutation> {
    drive_with_config(app, scene, action, args, &CadConfig::default())
}

/// 🧪️ `args` stays owned so every ported test keeps the pre-migration `(action id, json!(..))`
/// call shape verbatim; `command_from_action` only ever reads it.
///
/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): dispatches straight through
/// `CadCommand::dispatch` instead of the `ArtifactApp::handle` trait method — `handle`'s
/// `interaction: &semio_plugin::app::InteractionView<'_>` parameter has `pub(crate)`
/// fields in that crate, so this crate's own tests cannot construct one; `dispatch` only needs
/// the app-owned `CadDispatchCtx` (whose `interaction: CadInteractionSnapshot` field IS plain
/// and cad-owned), so tests build that by hand and skip the adaptation `handle` exists for.
#[allow(clippy::needless_pass_by_value)]
pub fn drive_with_config(app: &CadPlayApp, scene: &CadSnapshot, action: &str, args: Option<Value>, config: &CadConfig) -> Emit<CadMutation, CadConfigMutation> {
    drive_result(app, scene, action, args, config).expect("cad command handled")
}

/// 🪪️ Production-dispatch harness answering the command's own refusal.
#[allow(clippy::needless_pass_by_value)]
pub fn drive_result(app: &CadPlayApp, scene: &CadSnapshot, action: &str, args: Option<Value>, config: &CadConfig) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    drive_engagement(app, scene, action, args, config, &CadWorldWindowTransient::default()).map(|(emit, _)| emit)
}

/// 🫧️ One command over `config` in a world window whose engagement transient is `transient` (design §17.4); answers
/// the emit and the window's engagement state afterwards — unchanged when the command published none.
#[allow(clippy::needless_pass_by_value)]
pub fn drive_engagement(app: &CadPlayApp, scene: &CadSnapshot, action: &str, args: Option<Value>, config: &CadConfig, transient: &CadWorldWindowTransient) -> Result<(Emit<CadMutation, CadConfigMutation>, CadWorldWindowTransient), Fault> {
    let _ = app;
    drive_engagement_in_view(scene, action, args, config, transient, None)
}

/// 🧭️ Dispatches an engagement with its exact host window and returns the resulting transient.
pub fn drive_engagement_in_view(scene: &CadSnapshot, action: &str, args: Option<Value>, config: &CadConfig, transient: &CadWorldWindowTransient, view: Option<ViewModel>) -> Result<(Emit<CadMutation, CadConfigMutation>, CadWorldWindowTransient), Fault> {
    let history = empty_history();
    let doc = ArtifactView::new(scene, &history);
    let cfg = ConfigView { snapshot: config, window: None };
    let command = command_from_action(action, args.as_ref());
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), view, transient.clone());
    let emit = command.dispatch(&doc, &cfg, &mut ctx)?;
    Ok((emit, ctx.next_window_transient.take().unwrap_or_else(|| transient.clone())))
}

/// 🪟️ Dispatches one command with a host-authenticated concrete CAD window instance.
pub fn drive_in_window(app: &CadPlayApp, scene: &CadSnapshot, action: &str, args: Option<Value>, config: &CadConfig, window_id: &str, window_kind_id: &str) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let _ = app;
    drive_in_view(scene, action, args, config, one_window_view(window_id, window_kind_id))
}

/// 🪟️ The host view of one open and addressed CAD window.
fn one_window_view(window_id: &str, window_kind_id: &str) -> ViewModel {
    ViewModel {
        window_id: Some(window_id.into()),
        active_window_kind_id: Some(window_kind_id.into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: window_id.into(), window_kind_id: window_kind_id.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

/// 🎯️ [`drive_in_window`] with `ids` selected.
pub fn drive_selected_in_window(scene: &CadSnapshot, action: &str, window_id: &str, window_kind_id: &str, ids: Vec<String>) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let history = empty_history();
    let doc = ArtifactView::new(scene, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let interaction = CadInteractionSnapshot { ids, ..CadInteractionSnapshot::default() };
    let mut ctx = CadDispatchCtx::new(interaction, Some(one_window_view(window_id, window_kind_id)), CadWorldWindowTransient::default());
    command_from_action(action, None).dispatch(&doc, &cfg, &mut ctx)
}

/// 🪟️ Dispatches a command with the supplied host view, including every open window.
pub fn drive_in_view(scene: &CadSnapshot, action: &str, args: Option<Value>, config: &CadConfig, view_state: ViewModel) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let history = empty_history();
    let doc = ArtifactView::new(scene, &history);
    let cfg = ConfigView { snapshot: config, window: None };
    let command = command_from_action(action, args.as_ref());
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), Some(view_state), CadWorldWindowTransient::default());
    command.dispatch(&doc, &cfg, &mut ctx)
}

/// 🧹️ [`drive_in_window`] under a host view that arms the Dislocate utility in the addressed window, so the dispatch owns a clone whose ordered window map is non-empty: the ordered-map Drop guard fires natively when a command path drops it unretired.
pub fn drive_in_armed_window(scene: &CadSnapshot, action: &str, args: Option<Value>, window_id: &str, window_kind_id: &str) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let history = empty_history();
    let doc = ArtifactView::new(scene, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let command = command_from_action(action, args.as_ref());
    let mut view_state = ViewModel {
        window_id: Some(window_id.into()),
        active_window_kind_id: Some(window_kind_id.into()),
        active_utility_id: Some(semio_s_artifact_cad_cad_kit::CAD_DISLOCATE_UTILITY_ID.into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: window_id.into(), window_kind_id: window_kind_id.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    view_state.active_utility_by_window_id.insert(window_id.into(), Some(semio_s_artifact_cad_cad_kit::CAD_DISLOCATE_UTILITY_ID.into()));
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), Some(view_state), CadWorldWindowTransient::default());
    command.dispatch(&doc, &cfg, &mut ctx)
}

/// 🖼️ The body as the app renders it; of a world window, its surface.
pub fn render_direct(_app: &CadPlayApp, body_key: &str, doc: &ArtifactView<'_, CadSnapshot>, config: &CadConfig, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let cfg = ConfigView { snapshot: config, window: None };
    CadPlayApp::render(body_key, doc, &cfg, view_state).map(|tree| {
        let mut root = tree.root;
        if root.key.as_str().ends_with(".with-progress") { root.children.pop().expect("a world window holds its surface") } else { root }
    })
}

pub fn window_measures_direct(_app: &CadPlayApp, doc: &ArtifactView<'_, CadSnapshot>, config: &CadConfig, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
    let cfg = ConfigView { snapshot: config, window: None };
    CadPlayApp::window_measures(doc, &cfg, view_state)
}

pub fn context_menu_direct(_app: &CadPlayApp, doc: &ArtifactView<'_, CadSnapshot>, config: &CadConfig, view_state: &ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
    let cfg = ConfigView { snapshot: config, window: None };
    let request = ContextMenuRequest { menu: UiMenuRef { id: "world3d".into(), args: None }, surface: None, window_instance_id: None, point: None };
    CadPlayApp::context_menu(&request, doc, &cfg, view_state, registry)
}

/// 🧮️ Folds a list of `CadMutation`s onto a scene via the core `Mutation`/`MutationDiff` impls —
/// mirrors what the wrapping `VcsArtifactApp` store does when it dispatches the emitted operations.
pub fn apply_mutations(scene: &CadSnapshot, operations: &[CadMutation]) -> CadSnapshot {
    let mut next = scene.clone();
    for operation in operations {
        next = protocol::apply_diff_cold(operation.diff(&next).diff(), &next).expect("valid mutation diff");
    }
    next
}

/// 🧮️ `apply_mutations`'s config-targeted twin — folds an `Emit`'s `config_mutations` onto a base
/// `CadConfig` (mirrors what `VcsArtifactApp`'s config store does when it dispatches them).
pub fn config_after(emit: &Emit<CadMutation, CadConfigMutation>, base: &CadConfig) -> CadConfig {
    let mut next = base.clone();
    for operation in &emit.config_mutations {
        next = protocol::apply_diff_cold(operation.diff(&next).diff(), &next).expect("valid config diff");
    }
    next
}

/// 🧮️ `config_after` plus the `CadConfig -> CadPlayRuntime` boundary conversion — the direct
/// replacement for the pre-B1 `app.runtime.borrow()` most tests below inspected after `drive(..)`.
pub fn runtime_after(emit: &Emit<CadMutation, CadConfigMutation>, base: &CadConfig) -> CadPlayRuntime {
    cad_runtime_from(&config_after(emit, base), &CadWorldWindowTransient::default())
}

/// 🎛️ A render view of `scene` with no live child: every pane reads the genesis content its child id names.
pub fn view(scene: CadSnapshot, runtime: CadPlayRuntime) -> CadPlayView {
    CadPlayView::of(&scene, &ChildContentView::EMPTY, runtime, CadInteractionSnapshot::default())
}

/// 🕹️ [`view`] with a live `"cad"` interaction.
pub fn view_with_interaction(scene: CadSnapshot, runtime: CadPlayRuntime, interaction: CadInteractionSnapshot) -> CadPlayView {
    CadPlayView::of(&scene, &ChildContentView::EMPTY, runtime, interaction)
}

/// 🪆️ The render view of the mounted app's document composed with its live children.
pub fn live_view(app: &CadFixtureApp) -> CadPlayView {
    CadPlayView::of(&app.snapshot().expect("snapshot"), &app.test_child_content_view(), CadPlayRuntime::default(), CadInteractionSnapshot::default())
}

/// 🏛️ `pane`'s model as the mounted app's child store holds it now.
pub fn pane_model(app: &CadApp, pane: CadPaneId) -> Erased<'_, semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot> {
    Box::pin(pane_model_impl(app, pane))
}

#[inline(never)]
async fn pane_model_impl(app: &CadApp, pane: CadPaneId) -> semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot {
    use store::{snapshot::ArtifactPack, SpaceMember, ReferenceSpaceMember};
    let parent = app.snapshot().expect("CAD parent snapshot");
    let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&parent, pane).unwrap_or_else(|| panic!("{pane:?} pane composes a model child"));
    let member = app.child_store(semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane), &child.child_id).await.unwrap_or_else(|| panic!("{pane:?} pane model member is live"));
    semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot::decode_pack(&member.document_pack_bytes().await.expect("pane model pack")).expect("pane model snapshot")
}

/// 🧱️ `pane`'s objects as the mounted app's child store holds them now.
pub fn pane_objects(app: &CadApp, pane: CadPaneId) -> Erased<'_, Vec<CadObject>> {
    Box::pin(pane_objects_impl(app, pane))
}

#[inline(never)]
async fn pane_objects_impl(app: &CadApp, pane: CadPaneId) -> Vec<CadObject> {
    objects_from_model_snapshot(&pane_model(app, pane).await)
}

/// 🧩️ Every history row that lists composed-member mutations, oldest first.
pub fn member_rows(app: &mut CadFixtureApp) -> Erased<'_, Vec<semio_framework::kernel::HistoryEntry>> {
    Box::pin(member_rows_impl(app))
}

#[inline(never)]
async fn member_rows_impl(app: &mut CadFixtureApp) -> Vec<semio_framework::kernel::HistoryEntry> {
    let mut rows: Vec<_> = app.history_snapshot().await.expect("history").upserts.into_iter().filter(|entry| entry.mutations.iter().any(|mutation| mutation.store.is_some())).collect();
    rows.sort_by_key(|entry| entry.seq);
    rows
}

/// 🪟️ The action metadata of a command dispatched in the open world window `window_id` of kind `window_kind_id`.
pub fn window_meta(window_id: &str, window_kind_id: &str) -> ActionMeta {
    ActionMeta {
        view_state: Some(std::sync::Arc::new(ViewModel {
            window_id: Some(window_id.into()),
            active_window_kind_id: Some(window_kind_id.into()),
            window_instances: vec![semio_plugin::ViewWindowInstance { id: window_id.into(), window_kind_id: window_kind_id.into() }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        })),
        ..meta("local")
    }
}

/// 🎛️ Publishes a document edit without making the fixture select a window.
pub async fn app_edit(app: &mut CadFixtureApp, id: &str, args: Value) {
    let context = ActionMeta {
        view_state: Some(std::sync::Arc::new(ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))),
        ..meta("local")
    };
    dispatch_edit(app, id, args, context).await;
}

/// 🎮️ Submits a typed edit and settles its retained operation under the supplied scope.
pub async fn dispatch_edit(app: &mut CadFixtureApp, id: &str, args: Value, context: ActionMeta) {
    let command = command_from_action(id, Some(&args));
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    dispatch_original_fixture_command(&mut app.0, &command, &context, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.unwrap_or_else(|fault| panic!("{id}: {fault:?}"));
    settle(app).await;
}

/// 🌲️ The forest document as an interaction-less render view.
pub fn forest_view() -> CadPlayView {
    view(forest_play_scene(), CadPlayRuntime::default())
}

pub fn selecting(ids: &[&str]) -> CadInteractionSnapshot {
    CadInteractionSnapshot { granularity: edit::CAD_WORLD_PICK_GRANULARITY.into(), ids: ids.iter().map(|id| id.to_string()).collect(), anchor_id: ids.first().map(|id| id.to_string()), hovered_ids: Vec::new(), peers: Vec::new() }
}

/// 🚚️ Depth-first concatenation of one paged text carrier — the inverse of `paged_text_carrier`.
fn packed_text(node: &semio_plugin::BuiltNode, payload: &mut String) {
    if let semio_plugin::plugin_app_close_prelude::Component::Text(props) = &node.component {
        payload.push_str(&props.packed_payload());
    }
    for child in node.children.iter() {
        packed_text(child, payload);
    }
}

/// 🚚️ The world-3d `lane` payload a rendered scene surface publishes beside its spine.
pub fn scene_lane(node: &semio_plugin::BuiltNode, lane: &str) -> String {
    let suffix = format!(".{lane}");
    let carrier = node.children.iter().find(|child| child.key.as_str().ends_with(&suffix)).unwrap_or_else(|| panic!("scene surface must publish the {lane} lane"));
    let mut payload = String::new();
    packed_text(carrier, &mut payload);
    payload
}

/// 🫧️ A window whose action line reads `line`.
pub fn typed(line: &str) -> CadWorldWindowTransient {
    CadWorldWindowTransient { engagement_input: line.into(), ..CadWorldWindowTransient::default() }
}

/// ⚖️ One value per `app_commands!` row (plus a `None`-everywhere twin for every row with
/// `Option` fields) — the closed set the wire laws below iterate. Captured from the
/// pre-consolidation `CadCommand` enum, ticket
/// `26/08/05/CAD-PLUGIN-MIGRATION-TO-CRATE-AND-TAXONOMY-CONSOLIDATION`.
pub fn every_command() -> Vec<CadCommand> {
    vec![
        CadCommand::AddLayer(add_layer::AddLayer { name: None }),
        CadCommand::RenameLayer(rename_layer::RenameLayer { layer_id: "layer-1".into(), value: "Walls".into() }),
        CadCommand::SetLayerColor(set_layer_color::SetLayerColor { layer_id: "layer-1".into(), value: "#aa0000".into() }),
        CadCommand::SetLayerMaterial(set_layer_material::SetLayerMaterial { layer_id: "layer-1".into(), value: "concrete".into() }),
        CadCommand::SetLayerHidden(set_layer_hidden::SetLayerHidden { layer_id: "layer-1".into(), hidden: true }),
        CadCommand::SetLayerLocked(set_layer_locked::SetLayerLocked { layer_id: "layer-1".into(), locked: true }),
        CadCommand::MoveLayer(move_layer::MoveLayer { layer_id: "layer-1".into(), offset: 1.0 }),
        CadCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: "layer-1".into() }),
        CadCommand::AddObject(add_object::AddObject { typology: Some("spatial.shape.primitive.box".into()) }),
        CadCommand::AddObject(add_object::AddObject { typology: None }),
        CadCommand::PatchObject(patch_object::PatchObject { object_id: "object-1".into(), field: "origin.x".into(), value: Some("1.5".into()), delta: Some(2.5) }),
        CadCommand::PatchObject(patch_object::PatchObject { object_id: "object-1".into(), field: "origin.x".into(), value: None, delta: None }),
        CadCommand::PatchSelection(patch_selection::PatchSelection { object_ids: vec!["object-1".into(), "object-2".into()], field: "label".into(), value: Some("Renamed".into()), delta: Some(0.25) }),
        CadCommand::PatchSelection(patch_selection::PatchSelection { object_ids: Vec::new(), field: "label".into(), value: None, delta: None }),
        CadCommand::DeleteObject(delete_object::DeleteObject { object_id: "object-1".into() }),
        CadCommand::DuplicateObject(duplicate_object::DuplicateObject { object_id: "object-1".into() }),
        CadCommand::GroupSelection(group_selection::GroupSelection { object_ids: vec!["object-1".into()] }),
        CadCommand::UngroupSelection(ungroup_selection::UngroupSelection { object_ids: Vec::new() }),
        CadCommand::AddNode(add_node::AddNode { kind: "solid".into() }),
        CadCommand::RenameNode(rename_node::RenameNode { node_id: "node-1".into(), value: "Renamed".into() }),
        CadCommand::TranslateSelection(translate_selection::TranslateSelection { object_ids: vec!["object-1".into()], dx: 1.0, dy: -2.0, dz: 3.5 }),
        CadCommand::RotateSelection(rotate_selection::RotateSelection { object_ids: vec!["object-1".into()], ax: 0.0, ay: 0.0, az: 1.0, angle: 1.57 }),
        CadCommand::ScaleSelection(scale_selection::ScaleSelection { object_ids: vec!["object-1".into()], sx: 2.0, sy: 2.0, sz: 2.0 }),
        CadCommand::ApplyTransformation(apply_transformation::ApplyTransformation { qid: "spatial.shape.from_geometry".into() }),
        CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "triangle.obj".into(), payload: "data:model/obj;base64,AAAA".into() }),
        CadCommand::PatchCadPlayReference(patch_cad_play_reference::PatchCadPlayReference { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), field: "widthWorld".into(), value: Some("8".into()), delta: Some(0.5) }),
        CadCommand::PatchCadPlayReference(patch_cad_play_reference::PatchCadPlayReference { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), field: "hidden".into(), value: None, delta: None }),
        CadCommand::SetReferenceHidden(set_reference_hidden::SetReferenceHidden { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), hidden: true }),
        CadCommand::SetReferenceLocked(set_reference_locked::SetReferenceLocked { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), locked: false }),
        CadCommand::EngagementSubmit(engagement_submit::EngagementSubmit { pane: Some("shape".into()), value: None }),
        CadCommand::EngagementSubmit(engagement_submit::EngagementSubmit { pane: None, value: None }),
        CadCommand::EngagementSubmit(engagement_submit::EngagementSubmit { pane: Some("shape".into()), value: Some("d 2.75".into()) }),
        CadCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "hexagonal-cut-concrete-forest-left".into() }),
        CadCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { pane: Some("shape".into()), surface_id: Some("cad.play.scene3d/shape".into()), x: Some(1.0), y: Some(2.0), z: Some(3.0), revision: None, units_per_pixel: Some(0.02), shift_key: Some(true), ctrl_key: Some(false), alt_key: None, meta_key: None, ray_origin: Some([1.0, 2.0, 9.0]), ray_direction: Some([0.0, 0.0, -1.0]) }),
        CadCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { pane: None, surface_id: None, x: None, y: None, z: None, revision: None, units_per_pixel: None, shift_key: None, ctrl_key: None, alt_key: None, meta_key: None, ray_origin: None, ray_direction: None }),
        CadCommand::WorldPointerUp(world_pointer_up::WorldPointerUp { pane: Some("shape".into()), surface_id: None, x: Some(1.0), y: Some(2.0), z: Some(0.0), revision: Some(7.0), units_per_pixel: Some(0.02), shift_key: None, ctrl_key: None, alt_key: Some(true), meta_key: None, ray_origin: Some([1.0, 2.0, 9.0]), ray_direction: Some([0.0, 0.0, -1.0]) }),
        CadCommand::SetCamera(set_camera::SetCamera { pane: Some("cad.play.scene3d/building".into()), camera: CadCamera::default() }),
        CadCommand::SetCamera(set_camera::SetCamera { pane: None, camera: CadCamera { position: [1.0, 2.0, 3.0], target: [4.0, 5.0, 6.0], zoom: 2.0, fov: 60.0, ..CadCamera::default() } }),
        CadCommand::SetProjection(set_projection::SetProjection { pane: Some("cad.play.scene3d/shape".into()), field: Some("orthographicView".into()), value_str: Some("top".into()), value_num: Some(12.5), param: Some("fov".into()) }),
        CadCommand::SetProjection(set_projection::SetProjection { pane: None, field: None, value_str: None, value_num: None, param: None }),
        CadCommand::SetProjectionParam(set_projection_param::SetProjectionParam { pane: Some("cad.play.scene3d/shape".into()), field: Some("fov".into()), value_str: Some("x".into()), value_num: Some(45.0), param: Some("fov".into()) }),
        CadCommand::SetProjectionParam(set_projection_param::SetProjectionParam { pane: None, field: None, value_str: None, value_num: None, param: None }),
        CadCommand::SetDislocateOption(set_dislocate_option::SetDislocateOption { pane: Some("building".into()), option: "rotate".into(), pressed: Some(false) }),
        CadCommand::SetDislocateOption(set_dislocate_option::SetDislocateOption { pane: None, option: "move".into(), pressed: None }),
        CadCommand::SetNodeSelection(set_node_selection::SetNodeSelection { node_ids: vec!["node-1".into(), "node-2".into()] }),
        CadCommand::SetReferenceSelection(set_reference_selection::SetReferenceSelection { pane: Some("shape".into()), model_definition_id: Some("spatial.shape".into()), reference_id: Some("ref-1".into()) }),
        CadCommand::SetReferenceSelection(set_reference_selection::SetReferenceSelection { pane: None, model_definition_id: None, reference_id: None }),
        CadCommand::ReferenceHover(reference_hover::ReferenceHover { reference_id: Some("ref-1".into()) }),
        CadCommand::ReferenceHover(reference_hover::ReferenceHover { reference_id: None }),
        CadCommand::EngagementInput(engagement_input::EngagementInput { value: "SetHeight2.5".into(), pane: Some("shape".into()) }),
        CadCommand::EngagementInput(engagement_input::EngagementInput { value: String::new(), pane: None }),
        CadCommand::EngagementPossibleSelect(engagement_possible_select::EngagementPossibleSelect { pane: Some("shape".into()), possible_id: "primitive.box".into() }),
        CadCommand::EngagementPossibleSelect(engagement_possible_select::EngagementPossibleSelect { pane: None, possible_id: "primitive.box".into() }),
        CadCommand::EngagementRepeatLast(engagement_repeat_last::EngagementRepeatLast { pane: Some("shape".into()) }),
        CadCommand::EngagementRepeatLast(engagement_repeat_last::EngagementRepeatLast { pane: None }),
        CadCommand::EngagementAbort(engagement_abort::EngagementAbort {}),
        CadCommand::StartTool(start_tool::StartTool { tool: "primitive.box".into(), pane: None }),
        CadCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { x: Some(3.0), y: Some(4.0), z: Some(0.0), revision: None, units_per_pixel: None, shift_key: None, ctrl_key: None, alt_key: None, meta_key: None }),
        CadCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { x: None, y: None, z: None, revision: None, units_per_pixel: None, shift_key: None, ctrl_key: None, alt_key: None, meta_key: None }),
        CadCommand::PreviewResult(preview_result::PreviewResult { window_id: "cad-window-shape".into() }),
        CadCommand::ToggleSun(toggle_sun::ToggleSun { pane: None }),
        CadCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { pane: None, value: 45.0 }),
        CadCommand::SetSunElevation(set_sun_elevation::SetSunElevation { pane: None, value: 35.0 }),
        CadCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { pane: None, value: 0.85 }),
        CadCommand::SetContributions(set_contributions::SetContributions { json: "[]".into() }),
        CadCommand::SaveSelected(save_selected::SaveSelected {}),
        CadCommand::SaveInPlay(save_in_play::SaveInPlay {}),
        CadCommand::SaveCurrent(save_current::SaveCurrent { format: Some("step".into()) }),
        CadCommand::SaveCurrent(save_current::SaveCurrent { format: None }),
        CadCommand::LoadRawRequest(load_raw_request::LoadRawRequest {}),
        CadCommand::WorldToolPick(world_tool_pick::WorldToolPick { pane: Some("shape".into()), id: Some("object-1".into()), x: Some(1.0), y: Some(2.0), z: Some(3.0) }),
        CadCommand::WorldToolPick(world_tool_pick::WorldToolPick { pane: None, id: None, x: None, y: None, z: None }),
        CadCommand::SetStandardView(set_standard_view::SetStandardView { view: "front".into() }),
        CadCommand::ZoomExtents(zoom_extents::ZoomExtents {}),
        CadCommand::ZoomSelection(zoom_selection::ZoomSelection {}),
        CadCommand::SetDisplayMode(set_display_mode::SetDisplayMode { mode: "wireframe".into() }),
        CadCommand::SetPickFilter(set_pick_filter::SetPickFilter { filter: "face".into() }),
        CadCommand::SetSectionPlane(set_section_plane::SetSectionPlane { mode: Some("x".into()), value: Some(1.5) }),
        CadCommand::SetSectionPlane(set_section_plane::SetSectionPlane { mode: None, value: None }),
        CadCommand::SetSnap(set_snap::SetSnap { kind: "tangent".into() }),
        CadCommand::SetGridStep(set_grid_step::SetGridStep { step: "0.25".into() }),
        CadCommand::DragAnnotation(drag_annotation::DragAnnotation { pane: None, handle: "cad-handle:annotation-1:line".into(), s: 1.0, origin: 0.0, phase: "commit".into() }),
        CadCommand::PatchAnnotation(patch_annotation::PatchAnnotation { annotation_id: "annotation-1".into(), field: "text".into(), value: Some("note".into()), delta: None }),
        CadCommand::DeleteAnnotation(delete_annotation::DeleteAnnotation { annotation_id: "annotation-1".into() }),
        CadCommand::SetConstructionPlane(set_construction_plane::SetConstructionPlane { pane: None, plane_id: "world.xz".into() }),
        CadCommand::RenameConstructionPlane(rename_construction_plane::RenameConstructionPlane { plane_id: "plane-1".into(), value: "Front".into(), field: None }),
        CadCommand::DeleteConstructionPlane(delete_construction_plane::DeleteConstructionPlane { plane_id: "plane-1".into() }),
        CadCommand::IsolateSelection(isolate_selection::IsolateSelection {}),
        CadCommand::EndIsolation(end_isolation::EndIsolation {}),
        CadCommand::HideSelection(hide_selection::HideSelection {}),
        CadCommand::HideOthers(hide_others::HideOthers {}),
        CadCommand::ShowAll(show_all::ShowAll {}),
        CadCommand::LockSelection(lock_selection::LockSelection {}),
        CadCommand::UnlockSelection(unlock_selection::UnlockSelection {}),
        CadCommand::UnlockAll(unlock_all::UnlockAll {}),
    ]
}

//#region 🔖️Dispatch laws
type Identity<'a> = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'a>;
type Cx<'a> = semio_framework_job::StepContext<'a>;
type Turn<'a> = Erased<'a, Result<semio_framework::kernel::InvocationResult, semio_framework_job::OriginalTurnFailure>>;

impl CadFixtureApp {
    /// 📸️ The mounted app's document snapshot, instantiated once here.
    #[inline(never)]
    pub fn snapshot(&self) -> Result<CadSnapshot, Fault> {
        self.0.snapshot()
    }
}

/// 🚀️ [`semio_plugin::artifact_app_laws::dispatch_original_fixture_command`] for the cad app, instantiated once here.
#[inline(never)]
pub fn dispatch_original_fixture_command<'a>(app: &'a mut CadApp, command: &'a CadCommand, meta: &'a ActionMeta, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Turn<'a> {
    Box::pin(semio_plugin::artifact_app_laws::dispatch_original_fixture_command(app, command, meta, mounted_policy, identity, cx))
}
//#endregion
