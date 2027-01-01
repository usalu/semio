use crate::{editor::shooting::commands::camera, editor::shooting::commands::document, editor::shooting::commands::scene};
use crate::{ShootingSnapshot, SHOOTING_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::DslValue;
use semio_plugin::Fault;
use semio_plugin::HierarchyProvider;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::WindowMeasure;
use crate::{editor::shooting::commands::asset::add_asset, editor::shooting::commands::asset::register_source_layers, editor::shooting::commands::asset::import_asset, editor::shooting::commands::asset::import_asset_request, editor::shooting::commands::asset::delete_asset, editor::shooting::commands::asset::replace_asset, editor::shooting::commands::asset::replace_asset_request, editor::shooting::commands::camera::set_shot_view, editor::shooting::commands::camera::set_standard_view, editor::shooting::commands::camera::use_current_view, editor::shooting::commands::camera::view_through_shot, editor::shooting::commands::asset::patch_assets, editor::shooting::commands::asset::set_active_asset};
use crate::{editor::shooting::commands::camera::load_saved_camera, editor::shooting::commands::camera::save_camera, editor::shooting::commands::camera::set_camera, editor::shooting::commands::camera::set_shot_camera};
use crate::{editor::shooting::commands::export::export_active_shot, editor::shooting::commands::export::export_all_shots};
use crate::{editor::shooting::commands::export::copy_active_shot, editor::shooting::commands::export::export_active_shot_pdf, editor::shooting::commands::export::export_all_shots_pdf, editor::shooting::commands::export::export_active_shot_dxf, editor::shooting::commands::export::export_all_shots_dxf};
use crate::{editor::shooting::commands::selection::duplicate_selection, editor::shooting::commands::selection::remove_selection, editor::shooting::commands::shot::drop_shots};
use crate::{editor::shooting::commands::document::import_snapshot_json, editor::shooting::commands::document::reset_snapshot, editor::shooting::commands::document::save_download, editor::shooting::commands::document::set_active_example};
use crate::{editor::shooting::commands::gumball::rotate_selection, editor::shooting::commands::gumball::scale_selection, editor::shooting::commands::gumball::translate_selection};
use crate::{editor::shooting::commands::scene::set_ambient_intensity, editor::shooting::commands::scene::set_material_roughness, editor::shooting::commands::scene::set_shadow_enabled, editor::shooting::commands::scene::set_sun_azimuth, editor::shooting::commands::scene::set_sun_elevation, editor::shooting::commands::scene::set_sun_intensity, editor::shooting::commands::scene::toggle_sun};
use crate::{editor::shooting::commands::selection::set_center_model, editor::shooting::commands::selection::set_shot_selection, editor::shooting::commands::selection::world_pointer_down, editor::shooting::commands::selection::world_pointer_move};
use crate::{editor::shooting::commands::shot::add_shot, editor::shooting::commands::shot::patch_shots, editor::shooting::commands::shot::set_active_shot, editor::shooting::commands::shot::set_active_shot_format, editor::shooting::commands::shot::set_active_shot_label, editor::shooting::commands::shot::set_active_shot_shape};
use semio_framework_test_fixtures::fixture_text;
use crate::{editor::shooting::commands::shot::apply_shot_style, editor::shooting::commands::shot::clear_shot_section, editor::shooting::commands::shot::set_shot_section, editor::shooting::commands::shot::copy_shot_style, editor::shooting::commands::shot::delete_shots, editor::shooting::commands::shot::duplicate_shots, editor::shooting::commands::shot::move_shots, editor::shooting::commands::shot::toggle_shot_selection};
#[allow(unused_imports)]
use crate::{editor::shooting::commands::asset, editor::shooting::commands::export, editor::shooting::commands::gumball, editor::shooting::commands::selection, editor::shooting::commands::shot};
#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::modes::edit;
#[allow(unused_imports)]
use crate::editor::shooting::modes::edit::windows::icon as icon_window;
#[allow(unused_imports)]
use crate::editor::shooting::modes::edit::windows::scene as scene_window;
#[allow(unused_imports)]
use crate::{editor::shooting::panels::catalogue as catalogue_panel, editor::shooting::panels::document as document_panel, editor::shooting::panels::inspection as inspection_panel};
#[allow(unused_imports)]
use crate::{editor::shooting::presence::ShootingPresence, editor::shooting::presence::ShootingPresenceMutation};
#[allow(unused_imports)]
use crate::editor::shooting::terminology::shooting_play_labels;
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::*;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_plugin::{retained_command::ArtifactRetainedCommandJob, retained_command::ArtifactRetainedCommandPayload, retained_command::BoundedArtifactCommandWork};
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionArgOption;
#[allow(unused_imports)]
use semio_plugin::ActionDefinition;
#[allow(unused_imports)]
use semio_plugin::ActionKind;
#[allow(unused_imports)]
use semio_plugin::AppIo;
#[allow(unused_imports)]
use semio_plugin::AppOperationContext;
#[allow(unused_imports)]
use semio_plugin::ArtifactEditor;
#[allow(unused_imports)]
use semio_plugin::ArtifactOwnedToolJobRequest;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolFactoryRegistry;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationContract;
#[allow(unused_imports)]
use semio_plugin::ArtifactView;
#[allow(unused_imports)]
use semio_plugin::ConfigView;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::DraftView;
#[allow(unused_imports)]
use semio_plugin::Editor;
#[allow(unused_imports)]
use semio_plugin::Emit;
#[allow(unused_imports)]
use semio_plugin::FaultCode;
#[allow(unused_imports)]
use semio_plugin::FaultOrigin;
#[allow(unused_imports)]
use semio_plugin::GranularityDefinition;
#[allow(unused_imports)]
use semio_plugin::HoverSpec;
#[allow(unused_imports)]
use semio_plugin::InteractionDefinition;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_plugin::InteractiveJobClassification;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::Media;
#[allow(unused_imports)]
use semio_plugin::MediaError;
#[allow(unused_imports)]
use semio_plugin::MediaType;
#[allow(unused_imports)]
use semio_plugin::MergeMode;
#[allow(unused_imports)]
use semio_plugin::NoDraft;
#[allow(unused_imports)]
use semio_plugin::NoDraftMutation;
#[allow(unused_imports)]
use semio_plugin::OsMediaCapability;
#[allow(unused_imports)]
use semio_plugin::SelectionMethod;
#[allow(unused_imports)]
use semio_plugin::SelectionMode;
#[allow(unused_imports)]
use semio_plugin::SelectionSpec;
#[allow(unused_imports)]
use semio_plugin::UtilityDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowEngagement;
#[allow(unused_imports)]
use std::collections::HashMap;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
pub(crate) mod context {
    use crate::editor::shooting::*;
use crate::{editor::shooting::commands::camera, editor::shooting::commands::document, editor::shooting::commands::scene};
use crate::{ShootingSnapshot, SHOOTING_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::DslValue;
use semio_plugin::Fault;
use semio_plugin::HierarchyProvider;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::WindowMeasure;
use crate::{editor::shooting::commands::asset::add_asset, editor::shooting::commands::asset::register_source_layers, editor::shooting::commands::asset::import_asset, editor::shooting::commands::asset::import_asset_request, editor::shooting::commands::asset::delete_asset, editor::shooting::commands::asset::replace_asset, editor::shooting::commands::asset::replace_asset_request, editor::shooting::commands::camera::set_shot_view, editor::shooting::commands::camera::set_standard_view, editor::shooting::commands::camera::use_current_view, editor::shooting::commands::camera::view_through_shot, editor::shooting::commands::asset::patch_assets, editor::shooting::commands::asset::set_active_asset};
use crate::{editor::shooting::commands::camera::load_saved_camera, editor::shooting::commands::camera::save_camera, editor::shooting::commands::camera::set_camera, editor::shooting::commands::camera::set_shot_camera};
use crate::{editor::shooting::commands::export::export_active_shot, editor::shooting::commands::export::export_all_shots};
use crate::{editor::shooting::commands::export::copy_active_shot, editor::shooting::commands::export::export_active_shot_pdf, editor::shooting::commands::export::export_all_shots_pdf, editor::shooting::commands::export::export_active_shot_dxf, editor::shooting::commands::export::export_all_shots_dxf};
use crate::{editor::shooting::commands::selection::duplicate_selection, editor::shooting::commands::selection::remove_selection, editor::shooting::commands::shot::drop_shots};
use crate::{editor::shooting::commands::document::import_snapshot_json, editor::shooting::commands::document::reset_snapshot, editor::shooting::commands::document::save_download, editor::shooting::commands::document::set_active_example};
use crate::{editor::shooting::commands::gumball::rotate_selection, editor::shooting::commands::gumball::scale_selection, editor::shooting::commands::gumball::translate_selection};
use crate::{editor::shooting::commands::scene::set_ambient_intensity, editor::shooting::commands::scene::set_material_roughness, editor::shooting::commands::scene::set_shadow_enabled, editor::shooting::commands::scene::set_sun_azimuth, editor::shooting::commands::scene::set_sun_elevation, editor::shooting::commands::scene::set_sun_intensity, editor::shooting::commands::scene::toggle_sun};
use crate::{editor::shooting::commands::selection::set_center_model, editor::shooting::commands::selection::set_shot_selection, editor::shooting::commands::selection::world_pointer_down, editor::shooting::commands::selection::world_pointer_move};
use crate::{editor::shooting::commands::shot::add_shot, editor::shooting::commands::shot::patch_shots, editor::shooting::commands::shot::set_active_shot, editor::shooting::commands::shot::set_active_shot_format, editor::shooting::commands::shot::set_active_shot_label, editor::shooting::commands::shot::set_active_shot_shape};
    use semio_plugin::app::EditorApp;
    use semio_plugin::artifact_app_laws::{self, meta};
    use semio_plugin::app::TypedOperationResultLane;
    use semio_plugin::{Effect, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};

    /// 🧪️ The registered, MOUNTED fixture app every editor test drives — bound to
    /// [`SHOOTING_TEST_INSTANCE`] so typed commands reach their retained routes, and retired through the
    /// framework's exact close loop when it goes out of scope (the store's `Drop` demands the
    /// terminal-empty witness). `ShootingPlayApp` implements the AUTHORING trait `ArtifactEditor`;
    /// `EditorApp<ShootingPlayApp>` (SDK adapter, contract §2.1) is the real `ArtifactApp` implementor
    /// `VcsArtifactApp` wraps, exactly the way `PluginBuilder::editor::<ShootingPlayApp>` builds it.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the paid app close. Field `2` holds the UI value arena every render draws from until the scope has retired.
    pub struct ShootingApp(pub Box<VcsArtifactApp<EditorApp<ShootingPlayApp>>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope, semio_plugin::artifact_app_laws::FixtureUiArena);

    impl std::ops::Deref for ShootingApp {
        type Target = VcsArtifactApp<EditorApp<ShootingPlayApp>>;
        fn deref(&self) -> &Self::Target {
            &*self.0
        }
    }

    impl std::ops::DerefMut for ShootingApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut *self.0
        }
    }

    impl Drop for ShootingApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut *self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }

    /// 🧪️ The instance id every `meta("local")` dispatch is stamped with.
    pub const SHOOTING_TEST_INSTANCE: u32 = 1;

    /// ✏️ Adapts `create_shooting_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `new_app_with_registry`/`assert_declared_actions_bridge_to_commands` still
    /// expect — framework test context gap, not modifiable here (`🧰️framework/**` is outside this packet's
    /// lease).
    pub fn shooting_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_shooting_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("shooting", ShootingPlayApp, shooting_app_manifest_for_tests, "../../..");

    /// 🧪️ Registry-backed and bound — the bare `new_app` carries an empty `AppActionRegistry`, and
    /// `tool_job_registration` admits a `bounded_first_step_tool_proofs!` row only when its id is
    /// `Migrated` in the LIVE registry, so a bare instance faults at construction with
    /// `interactive-job.catalog-authority` now that every verb is a bounded tool.
    pub async fn shooting_app() -> ShootingApp {
        let arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = artifact_app_laws::new_app_with_registry_boxed::<EditorApp<ShootingPlayApp>>(shooting_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(SHOOTING_TEST_INSTANCE).await;
        ShootingApp(app, scope, arena)
    }

    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
    pub async fn shooting_app_with_registry() -> ShootingApp {
        shooting_app().await
    }

    /// 🛟️ Restores a document containing the shared occupied identity ranges.
    pub async fn restore_occupied_ids(app: &mut ShootingApp) {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️recovered-identities.json")).unwrap();
        let mut snapshot = crate::empty_shooting_snapshot();
        for id in fixture["first"].as_u64().unwrap()..=fixture["last"].as_u64().unwrap() {
            snapshot.assets.push(crate::ShootingAsset {
                id: format!("{}{id}", fixture["assetPrefix"].as_str().unwrap()),
                name: format!("Asset {id}"),
                url: String::new(),
                format: "glb".into(),
                origin: [0.0; 3],
                orientation: None,
                scale: None,
            });
            snapshot.saved_cameras.push(crate::ShootingSavedCamera { id: format!("{}{id}", fixture["cameraPrefix"].as_str().unwrap()), label: format!("Camera {id}"), camera: crate::ShootingCamera::default() });
        }
        snapshot.active_asset_id = snapshot.assets.first().unwrap().id.clone();
        let files = store::os_store::serialization::ArtifactPackFiles { pack: pack::snapshot::ArtifactPack::encode_pack(&snapshot), spr: Vec::new(), ops: String::new() };
        artifact_app_laws::load_document(&mut *app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("restore occupied identities");
        assert_eq!(app.snapshot().expect("restored snapshot"), snapshot);
    }

    /// 🔁️ A mounted app answers before its retained typed operation has published: drive it home the
    /// way the plugin host's continuation does, fold the settled receipt's effects into the answer and
    /// apply any `LoadDocument` the way the host would.
    pub async fn dispatch(app: &mut ShootingApp, command: ShootingCommand) -> Dispatched {
        let mut identity = artifact_app_laws::fixture_identity();
        let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.expect("dispatch");
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut *app.0, SHOOTING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.expect("settle the typed operation");
        result.requested_effects.extend(settled.effects);
        for effect in &result.requested_effects {
            if let Effect::LoadDocument { pack, spr } = effect {
                let files = store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() };
                semio_plugin::artifact_app_laws::load_document(&mut *app.0, &files, &mut identity, app.1.cx()).await.expect("test host applies load-document effect");
            }
        }
        Dispatched { result, lanes: settled.lanes }
    }

    /// 🚫️ Dispatches a command the app refuses and answers the fault the host would show.
    pub async fn dispatch_refused(app: &mut ShootingApp, command: ShootingCommand) -> String {
        let mut identity = artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.expect("dispatch");
        let refusal = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut *app.0, SHOOTING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await;
        format!("{:?}", refusal.err().expect("the command is refused"))
    }

    /// 🧾️ Dispatches `command` as the host does and drives its retained publication home like [`dispatch`], answering
    /// the applied history rows with document ops that its completions upserted — how a law reads the one history row
    /// a gesture leaves.
    pub async fn dispatch_rows(app: &mut ShootingApp, command: ShootingCommand) -> Vec<semio_framework::kernel::HistoryEntry> {
        let mut identity = artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.expect("dispatch");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let mut rows = Vec::new();
        while app.has_pending_typed_operations() {
            assert!(std::time::Instant::now() < deadline, "the typed operation settles within 30 seconds");
            maintain(app, 65_536);
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("advance the publication");
            let _ = (app.take_constructor_receipt(), app.take_typed_operation_preparation_receipt(), app.take_typed_operation_retirement_receipt(), app.take_history_command_receipt(), app.take_tool_run_receipt());
            while let Some(mut page) = semio_plugin::artifact_app_laws::take_fixture_result_page(&mut *app.0, SHOOTING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance, app.1.cx()).expect("take the result page") {
                assert_ne!(page.lane, TypedOperationResultLane::Fault, "the retained operation faulted: {}", String::from_utf8_lossy(page.bytes()));
                let token = semio_plugin::artifact_app_laws::close_fixture_result_page(&mut page, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance, app.1.cx()).expect("close the result page");
                assert!(app.acknowledge_typed_operation_result(token).expect("acknowledge the result page"), "the app accepts its own result token");
            }
            while app.take_typed_operation_effect().is_some() || app.take_typed_operation_event().is_some() || app.take_typed_operation_ui_scope().is_some() || app.take_typed_operation_composed_result().is_some() {}
            while let Some(completion) = app.take_typed_operation_completion().await.expect("take the completion") {
                rows.extend(completion.history_patch.into_iter().flat_map(|patch| patch.upserts).filter(|row| row.applied && !row.op_lines.is_empty()));
            }
        }
        rows
    }

    /// 🧹️ One cooperative-maintenance unit of `app`: the mounted policy's maintenance grant, widened to the owner's own quote on every axis the way the plugin runtime funds a lifecycle turn.
    pub fn maintain(app: &mut ShootingApp, body: usize) {
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
        let demand = app.maintenance_retirement_demands(body, semio_plugin::artifact_app_laws::FIXTURE_EFFECT_WORK).expect("maintenance quote");
        app.0.maintenance_step(app.1.cx(), semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: policy.maximum_items, maximum_copy_bytes: policy.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: policy.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: policy.maximum_release_bytes.max(demand.release_bytes), maximum_depth: policy.maximum_depth.max(demand.depth) }).expect("maintenance step");
    }

    /// 🧾️ A settled dispatch: the immediate answer plus the store lanes the retained publication
    /// actually wrote (a mounted app publishes AFTER answering, so `result.mutations` is always empty).
    pub struct Dispatched {
        pub result: InvocationResult,
        pub lanes: Vec<TypedOperationResultLane>,
    }

    impl Dispatched {
        /// 📝️ Whether the settled publication wrote the document lane.
        pub fn edited_document(&self) -> bool {
            self.lanes.contains(&TypedOperationResultLane::Artifact)
        }
    }

    impl std::ops::Deref for Dispatched {
        type Target = InvocationResult;
        fn deref(&self) -> &Self::Target {
            &self.result
        }
    }

    /// ↩️ Runs a framework-reserved history verb (`undo`/`redo`) and settles its publication.
    pub async fn history_verb(app: &mut ShootingApp, verb: &str) {
        semio_plugin::artifact_app_laws::settle_history_verb(&mut *app.0, verb, SHOOTING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }

    pub async fn render(app: &mut ShootingApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("project and retire semantic tree")
    }
    
    pub async fn world_scene(app: &mut ShootingApp) -> semio_plugin::World3dScene {
        semio_plugin::artifact_app_laws::observe_registered_fixture_app(&mut *app.0, SHOOTING_PLAY_BODY_SCENE, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx(), |root| semio_plugin::artifact_app_laws::built_surface_scene(root)).await.expect("render scene").expect("assembled 3D scene")
    }
    
    pub async fn icon_scene(app: &mut ShootingApp) -> semio_plugin::IconRenderScene {
        semio_plugin::artifact_app_laws::observe_registered_fixture_app(&mut *app.0, SHOOTING_PLAY_BODY_ICON, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx(), |root| match &root.component {
            semio_plugin::Component::Surface(props) => semio_ui_scene::decode(props),
            _ => panic!("icon surface"),
        }).await.expect("render icon").expect("packed icon scene")
    }
    
    /// 🪟️ The two default-layout panes — window chrome (`window_engagements`/`window_measures`) is keyed
    /// by window INSTANCE and only projected for instances the view state carries.
    pub fn view(locale: semio_ui_locale::Locale) -> ViewModel {
        ViewModel {
            locale,
            window_id: Some(SHOOTING_PLAY_WINDOW_SCENE.into()),
            window_instances: vec![
                ViewWindowInstance { id: SHOOTING_PLAY_WINDOW_SCENE.into(), window_kind_id: SHOOTING_PLAY_WINDOW_SCENE.into() },
                ViewWindowInstance { id: SHOOTING_PLAY_WINDOW_ICON.into(), window_kind_id: SHOOTING_PLAY_WINDOW_ICON.into() },
            ],
            ..ViewModel::new(locale, semio_ui_locale::Terminology::Native)
        }
    }

    pub async fn scene_window_measures(app: &mut ShootingApp) -> Vec<WindowMeasure> {
        app.window_measures(&view(semio_ui_locale::Locale::En)).await.get(SHOOTING_PLAY_WINDOW_SCENE).cloned().expect("scene window measures")
    }
    
    pub async fn icon_window_measures(app: &mut ShootingApp) -> Vec<WindowMeasure> {
        app.window_measures(&view(semio_ui_locale::Locale::En)).await.get(SHOOTING_PLAY_WINDOW_ICON).cloned().expect("icon window measures")
    }
}

use crate::editor::shooting::*;
use crate::editor::shooting::ui_helpers_and_io::*;
use context::{dispatch, shooting_app, shooting_app_with_registry, ShootingApp};
use semio_plugin::app::EditorApp;
use semio_plugin::artifact_app_laws;
use semio_plugin::{Effect, PluginApp};
use serde_json::{json, Value};

fn default_camera(position: [f64; 3]) -> crate::ShootingCamera {
    crate::ShootingCamera { position, target: [0.0, 0.0, 0.0], zoom: 1.0, fov: 50.0, up: None, projection: None }
}

//#region 🧵️RetainedCatalogOracle
#[derive(Debug, PartialEq, Eq)]
struct ShootingRetainedCatalogSummary {
    routes: usize,
    bounded: usize,
    file_import: usize,
    resumable: usize,
    migrated: usize,
    fail_closed: usize,
    unique: bool,
    route_ids: std::collections::BTreeSet<String>,
    bounded_ids: std::collections::BTreeSet<String>,
    file_import_ids: std::collections::BTreeSet<String>,
    host_only_ids: std::collections::BTreeSet<String>,
}

trait ShootingRetainedCatalogOracle {
    fn summarize(&self, fixture: &str) -> ShootingRetainedCatalogSummary;
}

struct SerdeJsonShootingRetainedCatalogOracle;

impl ShootingRetainedCatalogOracle for SerdeJsonShootingRetainedCatalogOracle {
    fn summarize(&self, fixture: &str) -> ShootingRetainedCatalogSummary {
        let document: Value = serde_json::from_str(fixture).expect("language-neutral retained catalog fixture");
        let routes = document.get("routes").and_then(Value::as_array).expect("routes array");
        let bounded = routes.iter().filter(|route| route.get("execution").and_then(Value::as_str) == Some("bounded")).count();
        let resumable = routes.iter().filter(|route| route.get("execution").and_then(Value::as_str) == Some("resumable")).count();
        let migrated = routes.iter().filter(|route| route.get("admission").and_then(Value::as_str) == Some("Migrated")).count();
        let fail_closed = routes.iter().filter(|route| route.get("admission").and_then(Value::as_str) == Some("FailClosed")).count();
        let route_ids = routes.iter().filter_map(|route| route.get("id").and_then(Value::as_str).map(str::to_string)).collect::<std::collections::BTreeSet<_>>();
        let bounded_ids = routes.iter().filter(|route| route.get("execution").and_then(Value::as_str) == Some("bounded")).filter_map(|route| route.get("id").and_then(Value::as_str).map(str::to_string)).collect::<std::collections::BTreeSet<_>>();
        let file_import_ids = routes.iter().filter(|route| route.get("execution").and_then(Value::as_str) == Some("fileImport")).filter_map(|route| route.get("id").and_then(Value::as_str).map(str::to_string)).collect::<std::collections::BTreeSet<_>>();
        let host_only_ids = document
            .get("publicationContracts")
            .and_then(Value::as_array)
            .expect("publication contracts array")
            .iter()
            .filter(|contract| contract.get("lanes").and_then(Value::as_array).is_some_and(|lanes| lanes.as_slice() == [Value::String("HostOnly".into())]))
            .filter_map(|contract| contract.get("toolId").and_then(Value::as_str).map(str::to_string))
            .collect::<std::collections::BTreeSet<_>>();
        ShootingRetainedCatalogSummary { routes: routes.len(), bounded, file_import: file_import_ids.len(), resumable, migrated, fail_closed, unique: route_ids.len() == routes.len(), route_ids, bounded_ids, file_import_ids, host_only_ids }
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_command_catalog_matches_the_serde_json_oracle() {
    let oracle = SerdeJsonShootingRetainedCatalogOracle.summarize(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json"));
    let mut command_ids = every_command().iter().map(|command| command.command_id().to_string()).collect::<std::collections::BTreeSet<_>>();
    command_ids.insert("setActiveUtility".to_string());
    let bounded_ids = SHOOTING_BOUNDED_TOOL_IDS.iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    let file_import_ids = SHOOTING_FILE_IMPORT_TOOL_IDS.iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    let owned_ids = bounded_ids.union(&file_import_ids).cloned().chain(SHOOTING_BREP_PICKER_TOOL_IDS.iter().map(|id| (*id).into())).collect::<std::collections::BTreeSet<_>>();
    let host_only_ids = <ShootingCommandJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS
        .iter()
        .chain(<ShootingFileImportJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS)
        .chain(<ShootingBrepPickerJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS)
        .filter(|contract| contract.lanes == [ArtifactToolPublicationLane::HostOnly])
        .map(|contract| contract.tool_id.to_string())
        .collect::<std::collections::BTreeSet<_>>();
    let subject = ShootingRetainedCatalogSummary {
        routes: command_ids.len(),
        bounded: bounded_ids.len(),
        file_import: file_import_ids.len(),
        resumable: command_ids.difference(&owned_ids).count() + SHOOTING_BREP_PICKER_TOOL_IDS.len(),
        migrated: owned_ids.len(),
        fail_closed: command_ids.difference(&owned_ids).count(),
        unique: owned_ids.len() == SHOOTING_BOUNDED_TOOL_IDS.len() + SHOOTING_FILE_IMPORT_TOOL_IDS.len() + SHOOTING_BREP_PICKER_TOOL_IDS.len() && owned_ids.is_subset(&command_ids),
        route_ids: command_ids.clone(),
        bounded_ids: bounded_ids.clone(),
        file_import_ids: file_import_ids.clone(),
        host_only_ids: host_only_ids.clone(),
    };
    assert_eq!(oracle, ShootingRetainedCatalogSummary { routes: 61, bounded: 56, file_import: 3, resumable: 2, migrated: 60, fail_closed: 1, unique: true, route_ids: command_ids, bounded_ids, file_import_ids, host_only_ids });
    assert_eq!(subject, oracle);
}

#[semio_framework_async_macros::async_test]
async fn every_retained_contract_equals_its_declared_limits() {
    use semio_framework::ToolJobFactory;
    use semio_plugin::ArtifactEditor;
    let fixture: Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json")).expect("language-neutral retained catalog fixture");
    for (class, contract, tools) in [
        ("bounded", ShootingCommandJobFactory::new("fixture").execution_contract(), SHOOTING_BOUNDED_TOOL_IDS),
        ("fileImport", ShootingFileImportJobFactory::new("fixture").execution_contract(), SHOOTING_FILE_IMPORT_TOOL_IDS),
        ("brepPicker", ShootingBrepPickerJobFactory::new("fixture").execution_contract(), SHOOTING_BREP_PICKER_TOOL_IDS),
    ] {
        let limits = &fixture["limits"][class];
        assert_eq!(json!([contract.max_raw_wire_bytes, contract.max_decoded_items, contract.max_work_units_per_step, contract.max_output_bytes, contract.max_step_micros]), json!([limits["maxRawBytes"], limits["maxDecodedItems"], limits["maxWorkUnitsPerStep"], limits["maxOutputBytes"], limits["maxStepMicros"]]), "{class}");
        let proofs = ShootingPlayApp::bounded_first_step_tool_proofs();
        assert!(tools.iter().all(|tool| shooting_tool_raw_bytes(tool) == Some(contract.max_raw_wire_bytes) && proofs.iter().any(|proof| proof.tool_id == *tool && proof.contract.max_raw_wire_bytes == contract.max_raw_wire_bytes)), "{class}");
    }
}

#[test]
fn file_drops_select_the_declared_import_route() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json")).expect("language-neutral retained catalog fixture");
    let definition = create_shooting_app();
    for vector in fixture["modelDrops"].as_array().expect("model drop cases") {
        let file = vector["file"].as_str().expect("filename");
        let port = definition.file_drop_port(file, "");
        assert_eq!(port.as_ref().map(|port| port.action.as_str()), vector["action"].as_str(), "{file}");
        assert_eq!(port.as_ref().map(|port| port.pick), vector["pick"].as_bool(), "{file}");
        assert_eq!(port.as_ref().map(|port| u64::from(port.maximum_bytes)), vector["maximumBytes"].as_u64(), "{file}");
    }
}

/// 📦️ The largest file that travels as a data URL stays inside the staging run and the import command's own wire ceiling.
#[semio_framework_async_macros::async_test]
async fn the_largest_picked_model_fits_its_import_command() {
    use protocol::OpBinary;
    let fixture: Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json")).expect("language-neutral retained catalog fixture");
    assert_eq!(Some(u64::from(SHOOTING_ASSET_FILE_BYTES)), fixture["limits"]["fileImport"]["maxFileBytes"].as_u64());
    let file_bytes = fixture["limits"]["fileImport"]["maxInlineFileBytes"].as_u64().expect("inline ceiling") as usize;
    assert_eq!(SHOOTING_ASSET_INLINE_BYTES as usize, file_bytes);
    let payload = format!("data:model/gltf-binary;base64,{}", "A".repeat(file_bytes.div_ceil(3) * 4));
    assert!(payload.len() <= semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES);
    let command = ShootingCommand::ImportAsset(import_asset::ImportAsset { payload, name: Some("large.glb".into()) });
    let encoded = command.encode_op().expect("import command encodes").len();
    assert!(encoded > SHOOTING_BOUNDED_RAW_BYTES && encoded <= SHOOTING_FILE_IMPORT_RAW_BYTES);
}

#[test]
fn action_bridge_uses_the_declared_import_limit() {
    use protocol::OpBinary;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json")).unwrap();
    let model_bytes = fixture["limits"]["fileImport"]["bundledModelBytes"].as_u64().unwrap() as usize;
    let model = ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: format!("data:model/gltf-binary;base64,{}", semio_framework_value::bytes::encode_base64(&vec![0; model_bytes])), name: Some("hexagonal-cut-concrete-forest-left.glb".into()) });
    let maximum = shooting_command_maximum_raw_bytes(&model);
    let wire = model.encode_op().unwrap().len();
    assert!(wire > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM && wire <= maximum);
    assert_eq!(maximum, SHOOTING_FILE_IMPORT_RAW_BYTES);
    let oversized = ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: "x".repeat(maximum), name: Some("large.glb".into()) });
    assert!(oversized.encode_op().unwrap().len() > shooting_command_maximum_raw_bytes(&oversized));
    let ordinary = ShootingCommand::SetActiveShotLabel(set_active_shot_label::SetActiveShotLabel { value: "x".repeat(semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM) });
    assert_eq!(shooting_command_maximum_raw_bytes(&ordinary), semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM);
    assert!(ordinary.encode_op().unwrap().len() > shooting_command_maximum_raw_bytes(&ordinary));
}

#[semio_framework_async_macros::async_test]
async fn retained_publication_oracle_rejects_hostile_tool_and_lane_fixtures() {
    let fixture = fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json");
    let expected = ["importSnapshotJson", "setActiveExample", "addAsset", "resetSnapshot", "worldPointerDown", "worldPointerMove", "saveDownload", "importAssetRequest", "openBrepPicker", "exportActiveShot", "exportAllShots", "replaceAssetRequest", "exportActiveShotPdf", "exportAllShotsPdf", "exportActiveShotDxf", "exportAllShotsDxf", "copyActiveShot"].iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(SerdeJsonShootingRetainedCatalogOracle.summarize(fixture).host_only_ids, expected);
    let wrong_lane = fixture.replacen("\"HostOnly\"", "\"Artifact\"", 1);
    let wrong_tool = fixture.replacen("\"importAssetRequest\"", "\"forgedRequest\"", 1);
    assert_ne!(SerdeJsonShootingRetainedCatalogOracle.summarize(&wrong_lane).host_only_ids, expected);
    assert_ne!(SerdeJsonShootingRetainedCatalogOracle.summarize(&wrong_tool).host_only_ids, expected);
}
//#endregion 🧵️RetainedCatalogOracle

/// 🔺️ The smallest GLB with something to draw.
const TRIANGLE_GLB: &str = "data:model/gltf-binary;base64,Z2xURgIAAABIAQAACAEAAEpTT057ImFzc2V0Ijp7InZlcnNpb24iOiIyLjAifSwibWVzaGVzIjpbeyJwcmltaXRpdmVzIjpbeyJhdHRyaWJ1dGVzIjp7IlBPU0lUSU9OIjowfX1dfV0sImFjY2Vzc29ycyI6W3siYnVmZmVyVmlldyI6MCwiY29tcG9uZW50VHlwZSI6NTEyNiwiY291bnQiOjMsInR5cGUiOiJWRUMzIiwibWluIjpbMCwwLDBdLCJtYXgiOlsxLDEsMF19XSwiYnVmZmVyVmlld3MiOlt7ImJ1ZmZlciI6MCwiYnl0ZUxlbmd0aCI6MzZ9XSwiYnVmZmVycyI6W3siYnl0ZUxlbmd0aCI6MzZ9XX0kAAAAQklOAAAAAAAAAAAAAAAAAAAAgD8AAAAAAAAAAAAAAAAAAIA/AAAAAA==";

//#region 🔖️CommandSurface
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every
/// row's wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to
/// hold.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_across_every_row() {
    let ids: Vec<&str> = every_command().iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 60, "every ShootingCommand row must be covered by every_command()");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(crate) fn every_command() -> Vec<ShootingCommand> {
    vec![
        ShootingCommand::ImportSnapshotJson(import_snapshot_json::ImportSnapshotJson { json: "{\"schema\":\"shooting.shooting\"}".into() }),
        ShootingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "base-icon".into() }),
        ShootingCommand::SetActiveShot(set_active_shot::SetActiveShot { shot_id: Some("s1".into()) }),
        ShootingCommand::SetActiveAsset(set_active_asset::SetActiveAsset { asset_id: Some("a1".into()) }),
        ShootingCommand::SetShotCamera(set_shot_camera::SetShotCamera { shot_id: "s1".into(), camera: default_camera([1.0, 2.0, 3.0]) }),
        ShootingCommand::SaveCamera(save_camera::SaveCamera { label: "Hero".into() }),
        ShootingCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 45.0 }),
        ShootingCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: 35.0 }),
        ShootingCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: 2.4 }),
        ShootingCommand::SetAmbientIntensity(set_ambient_intensity::SetAmbientIntensity { value: 1.15 }),
        ShootingCommand::SetMaterialRoughness(set_material_roughness::SetMaterialRoughness { value: 0.5 }),
        ShootingCommand::SetShadowEnabled(set_shadow_enabled::SetShadowEnabled { value: true }),
        ShootingCommand::ToggleSun(toggle_sun::ToggleSun { value: false }),
        ShootingCommand::SetActiveShotLabel(set_active_shot_label::SetActiveShotLabel { value: "Overview".into() }),
        ShootingCommand::SetActiveShotFormat(set_active_shot_format::SetActiveShotFormat { value: "png".into() }),
        ShootingCommand::SetActiveShotShape(set_active_shot_shape::SetActiveShotShape { value: "ellipse".into() }),
        ShootingCommand::PatchShots(patch_shots::PatchShots { shot_ids: vec!["s1".into(), "s2".into()], field: "label".into(), value: "Hero".into() }),
        ShootingCommand::PatchAssets(patch_assets::PatchAssets { asset_ids: vec!["a1".into()], field: "name".into(), value: "Renamed".into() }),
        ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: None }),
        ShootingCommand::AddAsset(add_asset::AddAsset {}),
        ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: TRIANGLE_GLB.into(), name: Some("Imported".into()) }),
        ShootingCommand::ResetSnapshot(reset_snapshot::ResetSnapshot {}),
        ShootingCommand::TranslateSelection(translate_selection::TranslateSelection { asset_ids: vec!["a1".into(), "a2".into()], dx: 1.0, dy: -2.0, dz: 3.5 }),
        ShootingCommand::RotateSelection(rotate_selection::RotateSelection { asset_ids: vec!["a1".into()], ax: 0.0, ay: 0.0, az: 1.0, angle: 1.5 }),
        ShootingCommand::ScaleSelection(scale_selection::ScaleSelection { asset_ids: vec!["a1".into()], sx: 2.0, sy: 2.0, sz: 2.0 }),
        ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera([9.0, 9.0, 9.0]), viewport: Vec::new(), resized: false, synchronized: false }),
        ShootingCommand::LoadSavedCamera(load_saved_camera::LoadSavedCamera { id: "cam1".into() }),
        ShootingCommand::SetCenterModel(set_center_model::SetCenterModel { pressed: Some(true) }),
        ShootingCommand::SetShotSelection(set_shot_selection::SetShotSelection { shot_ids: vec!["s1".into()] }),
        ShootingCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {}),
        ShootingCommand::WorldPointerMove(world_pointer_move::WorldPointerMove {}),
        ShootingCommand::SaveDownload(save_download::SaveDownload {}),
        ShootingCommand::ImportAssetRequest(import_asset_request::ImportAssetRequest {}),
        ShootingCommand::OpenBrepPicker(open_brep_picker::OpenBrepPicker { asset_id: Some("fixture-asset".into()) }),
        ShootingCommand::ExportActiveShot(export_active_shot::ExportActiveShot {}),
        ShootingCommand::ExportAllShots(export_all_shots::ExportAllShots {}),
        ShootingCommand::RegisterSourceLayers(register_source_layers::RegisterSourceLayers { token: "cbf29ce484222325".into(), layers: vec!["Walls".into(), String::new()], truncated: false, bounds: vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0] }),
        ShootingCommand::SetStandardView(set_standard_view::SetStandardView { view: "top".into() }),
        ShootingCommand::SetShotView(set_shot_view::SetShotView { shot_ids: vec!["s1".into()], view: "isometric".into() }),
        ShootingCommand::UseCurrentView(use_current_view::UseCurrentView { shot_ids: vec!["s1".into()] }),
        ShootingCommand::ViewThroughShot(view_through_shot::ViewThroughShot { shot_id: Some("s1".into()) }),
        ShootingCommand::ReplaceAssetRequest(replace_asset_request::ReplaceAssetRequest { asset_id: "a1".into() }),
        ShootingCommand::ReplaceAsset(replace_asset::ReplaceAsset { asset_id: "a1".into(), payload: TRIANGLE_GLB.into(), name: Some("Imported".into()) }),
        ShootingCommand::DeleteAsset(delete_asset::DeleteAsset { asset_id: "a1".into() }),
        ShootingCommand::DuplicateShots(duplicate_shots::DuplicateShots { shot_ids: vec!["s1".into()] }),
        ShootingCommand::DeleteShots(delete_shots::DeleteShots { shot_ids: vec!["s1".into()] }),
        ShootingCommand::MoveShots(move_shots::MoveShots { shot_ids: vec!["s1".into()], direction: "up".into() }),
        ShootingCommand::ToggleShotSelection(toggle_shot_selection::ToggleShotSelection { shot_ids: vec!["s1".into()] }),
        ShootingCommand::ApplyShotStyle(apply_shot_style::ApplyShotStyle { shot_ids: vec!["s1".into()], preset: "tones".into() }),
        ShootingCommand::CopyShotStyle(copy_shot_style::CopyShotStyle { from_shot_id: "s1".into(), shot_ids: vec!["s2".into()] }),
        ShootingCommand::SetShotSection(set_shot_section::SetShotSection { shot_ids: vec!["s1".into()], preset: "horizontal".into(), height: Some(1.5) }),
        ShootingCommand::ClearShotSection(clear_shot_section::ClearShotSection { shot_ids: vec!["s1".into()] }),
        ShootingCommand::ExportActiveShotPdf(export_active_shot_pdf::ExportActiveShotPdf {}),
        ShootingCommand::ExportAllShotsPdf(export_all_shots_pdf::ExportAllShotsPdf {}),
        ShootingCommand::ExportActiveShotDxf(export_active_shot_dxf::ExportActiveShotDxf {}),
        ShootingCommand::ExportAllShotsDxf(export_all_shots_dxf::ExportAllShotsDxf {}),
        ShootingCommand::CopyActiveShot(copy_active_shot::CopyActiveShot {}),
        ShootingCommand::RemoveSelection(remove_selection::RemoveSelection {}),
        ShootingCommand::DuplicateSelection(duplicate_selection::DuplicateSelection {}),
        ShootingCommand::DropShots(drop_shots::DropShots { shot_ids: vec!["s1".into()], target_id: "s2".into(), drop_position: "after".into() }),
    ]
}
//#endregion 🔖️CommandSurface

//#region 🔖️ActionBridge
fn action_args(value: &Value) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"))
}

/// 🐫️ The shell's spelling of the payload keys.
fn camel_case_keys(value: &DslValue) -> DslValue {
    match value {
        DslValue::Object(entries) => DslValue::Object(
            entries
                .iter()
                .map(|(key, value)| {
                    let mut camel = String::new();
                    let mut upper = false;
                    for ch in key.chars() {
                        if ch == '_' { upper = true; } else if upper { camel.push(ch.to_ascii_uppercase()); upper = false; } else { camel.push(ch); }
                    }
                    (camel, value.clone())
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// 🌉️ Every command row the shells reach by action id must decode through `command_from_action`
/// (camelCase host keys → the payloads' own snake_case `FromValue` names), and its `command_id` must
/// round-trip — the boundary that was missing entirely before ticket 26/09/16/SHOOTING-PLUGIN-END-TO-END
/// (every shell action was refused as "not framework-reserved").
#[test]
fn command_from_action_round_trips_every_command_id() {
    for command in every_command() {
        let id = command.command_id();
        let args = semio_framework_value::ToValue::to_value(&command);
        let payload = match &args {
            DslValue::Object(entries) if entries.len() == 1 => entries[0].1.clone(),
            other => other.clone(),
        };
        let bridged = ShootingPlayApp::command_from_action(id, &mut Some((camel_case_keys(&payload)).clone()), &mut None).unwrap_or_else(|error| panic!("action {id} failed to bridge: {}", error.message));
        assert_eq!(bridged.command_id(), id, "command_id mismatch for action {id}");
    }
    assert!(ShootingPlayApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}

/// 🎛️ The host control contracts (`value`/`pressed`/gumball `ids`/viewport `camera`) reach the rows.
#[test]
fn command_from_action_bridges_host_control_contracts() {
    let args = |json: Value| action_args(&json);
    assert_eq!(ShootingPlayApp::command_from_action("setActiveShot", &mut Some((args(json!({ "value": "s2" }))).clone()), &mut None).expect("select bridge"), ShootingCommand::SetActiveShot(set_active_shot::SetActiveShot { shot_id: Some("s2".into()) }));
    assert_eq!(ShootingPlayApp::command_from_action("toggleSun", &mut Some((args(json!({ "pressed": true }))).clone()), &mut None).expect("toggle bridge"), ShootingCommand::ToggleSun(toggle_sun::ToggleSun { value: true }));
    assert_eq!(ShootingPlayApp::command_from_action("setCenterModel", &mut Some((args(json!({ "pressed": false }))).clone()), &mut None).expect("toggle bridge"), ShootingCommand::SetCenterModel(set_center_model::SetCenterModel { pressed: Some(false) }));
    assert_eq!(ShootingPlayApp::command_from_action("setSunAzimuth", &mut Some((args(json!({ "value": 90 }))).clone()), &mut None).expect("slider bridge"), ShootingCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 90.0 }));
    assert_eq!(
        ShootingPlayApp::command_from_action("patchShots", &mut Some((args(json!({ "field": "width", "shotIds": ["s1"], "value": 512 }))).clone()), &mut None).expect("inspector bridge"),
        ShootingCommand::PatchShots(patch_shots::PatchShots { shot_ids: vec!["s1".into()], field: "width".into(), value: "512".into() })
    );
    assert_eq!(ShootingPlayApp::command_from_action("addShot", &mut Some((args(json!({ "format": "svg", "shape": "ellipse" }))).clone()), &mut None).expect("catalogue bridge"), ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "ellipse".into(), sheet: None }));
    assert_eq!(ShootingPlayApp::command_from_action("addShot", &mut None, &mut None).expect("defaults bridge"), ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: None }));
    assert_eq!(ShootingPlayApp::command_from_action("addShot", &mut Some((args(json!({ "sheet": "a4-landscape" }))).clone()), &mut None).expect("sheet bridge"), ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: Some("a4-landscape".into()) }));
    assert_eq!(
        ShootingPlayApp::command_from_action("translateSelection", &mut Some((args(json!({ "mode": "object", "ids": ["a1"], "dx": 1, "dy": 0, "dz": -2.5 }))).clone()), &mut None).expect("gumball bridge"),
        ShootingCommand::TranslateSelection(translate_selection::TranslateSelection { asset_ids: vec!["a1".into()], dx: 1.0, dy: 0.0, dz: -2.5 })
    );
    let ShootingCommand::SetCamera(set_camera::SetCamera { camera, synchronized, .. }) = ShootingPlayApp::command_from_action("setCamera", &mut Some((args(json!({ "windowId": "w1", "synchronized": true, "camera": { "position": [1, 2, 3], "target": [0, 0, 0], "zoom": 2 } }))).clone()), &mut None).expect("viewport bridge") else {
        panic!("setCamera must bridge to SetCamera");
    };
    assert!(synchronized);
    assert_eq!(camera.position, [1.0, 2.0, 3.0]);
    assert_eq!(camera.zoom, 2.0);
    assert_eq!(camera.fov, crate::default_fov());
    assert_eq!(ShootingPlayApp::command_from_action("loadSavedCamera", &mut Some((args(json!({ "id": "cam1" }))).clone()), &mut None).expect("possible engagement bridge"), ShootingCommand::LoadSavedCamera(load_saved_camera::LoadSavedCamera { id: "cam1".into() }));
    assert_eq!(ShootingPlayApp::command_from_action("setShotSelection", &mut Some((args(json!({ "shotIds": ["s1", "s2"] }))).clone()), &mut None).expect("tree bridge"), ShootingCommand::SetShotSelection(set_shot_selection::SetShotSelection { shot_ids: vec!["s1".into(), "s2".into()] }));
    assert_eq!(ShootingPlayApp::command_from_action("exportAllShots", &mut None, &mut None).expect("export bridge"), ShootingCommand::ExportAllShots(export_all_shots::ExportAllShots {}));
}
//#endregion 🔖️ActionBridge

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = serde_json::to_string(&create_shooting_app()).expect("app definition json");
    for id in [SHOOTING_PLAY_WINDOW_SCENE, SHOOTING_PLAY_WINDOW_ICON] {
        assert!(json.contains(id), "window kind {id} missing from the manifest: {json}");
    }
    for body in [SHOOTING_PLAY_BODY_ARTIFACT, SHOOTING_PLAY_BODY_CATALOGUE, SHOOTING_PLAY_BODY_INSPECTION] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("2d.shooting"), "artifact kind missing from the manifest");
}

#[semio_framework_async_macros::async_test]
async fn utility_registry_scopes_transform_gumball_and_actions_are_declared() {
    let definition = create_shooting_app();
    let utility_ids: Vec<&str> = definition.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(utility_ids, ["move", "rotate", "scale"], "gumball utilities declared in registry order");
    assert!(definition.utilities.iter().all(|utility| utility.group.as_deref() == Some("transform")), "one exclusive transform group");
    let scene = definition.window_kinds.iter().find(|window| window.id == SHOOTING_PLAY_WINDOW_SCENE).expect("scene window");
    let scoped: Vec<&str> = scene.utilities.iter().map(|utility| utility.as_str()).collect();
    assert_eq!(scoped, ["move", "rotate", "scale"], "utilities scoped to the scene window kind");
    for command in ["importAssetRequest", "saveDownload", "exportActiveShot", "exportAllShots", "resetSnapshot", "saveCamera"] {
        assert!(
            definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter())).any(|action| action.id == command) || definition.commands.iter().any(|declared| declared.id == command),
            "registry declares {command}"
        );
    }
    let mut app = shooting_app().await;
    let engagements = app.window_engagements(&context::view(semio_ui_locale::Locale::En)).await;
    assert!(engagements[SHOOTING_PLAY_WINDOW_SCENE].options.is_none(), "the gumball selector moved to the host-derived utility bar");
    assert!(engagements[SHOOTING_PLAY_WINDOW_SCENE].status.as_ref().unwrap()[0].text.contains("assets"));
    assert!(engagements[SHOOTING_PLAY_WINDOW_ICON].status.as_ref().unwrap()[0].text.contains("256×256"));
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: replaces the deleted
/// `world_pick_is_declared_as_a_view_action_and_emits_no_operations` test — asset pick/select is the
/// framework-injected `interactionSelect` verb now (no app-declared action id), asserted here
/// instead of a bespoke `worldPick` action.
#[semio_framework_async_macros::async_test]
async fn interaction_select_is_reachable_as_a_framework_injected_action_under_registry_enforcement() {
    let mut app = shooting_app_with_registry().await;
    let asset_id = app.snapshot().expect("snapshot").assets[0].id.clone();
    let targets = serde_json::to_string(&serde_json::json!([{ "granularity": "asset", "id": asset_id }])).unwrap();
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut *app.0, "interactionSelect", Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": SHOOTING_INTERACTION_DOMAIN, "targets": targets.as_str(), "merge": "replace" }))), &artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("interactionSelect");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut *app.0, admitted, app.1.cx()).await.expect("the selection admission settles");
}

#[semio_framework_async_macros::async_test]
async fn assets_interaction_domain_is_declared_and_scoped_to_the_scene_window() {
    let definition = create_shooting_app();
    let domain = definition.interactions.iter().find(|interaction| interaction.id == SHOOTING_INTERACTION_DOMAIN).expect("assets interaction domain declared");
    assert_eq!(domain.granularities.len(), 1);
    assert_eq!(domain.granularities[0].id, "asset");
    assert!(matches!(domain.hierarchy, HierarchyProvider::Flat));
    let scene = definition.window_kinds.iter().find(|window| window.id == SHOOTING_PLAY_WINDOW_SCENE).expect("scene window");
    assert!(scene.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == SHOOTING_INTERACTION_DOMAIN));
}

/// ⌨️ Every standard view has its own key and label in both languages, and no key of the editor meets another; the twin `🧭️standard-views/🟦️.ts` adds the shell's keys.
#[test]
fn standard_view_keys_follow_the_shared_fixture_without_conflicts() {
    use semio_framework::manifest::shortcuts::{app_shortcut_rows, shortcut_conflicts};
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️standard-views/🔣️.json")).unwrap();
    let rows = app_shortcut_rows(&create_shooting_app());
    for view in fixture["views"].as_array().unwrap().iter().chain([&fixture["perspective"]]) {
        let id = format!("setStandardView:view={}", view["view"].as_str().unwrap());
        let row = rows.iter().find(|row| row.control_id == id).unwrap_or_else(|| panic!("{id} has a key"));
        assert_eq!(row.keys, view["keys"].as_str().unwrap(), "{id}");
        for (locale, name) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, locale), format!("{}: {}", fixture["actionLabel"][name].as_str().unwrap(), view["label"][name].as_str().unwrap()));
        }
    }
    for keys in fixture["otherKeys"].as_array().unwrap() {
        assert!(rows.iter().any(|row| Some(row.keys.as_str()) == keys.as_str()), "{keys}");
    }
    for apple in [false, true] {
        assert_eq!(shortcut_conflicts(&rows, apple), [], "apple {apple}");
    }
}

/// 🖱️ The scene menu lists the views in key order in both languages; other surfaces keep the shell's own menu.
#[semio_framework_async_macros::async_test]
async fn the_scene_menu_lists_the_standard_views() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️standard-views/🔣️.json")).unwrap();
    let mut app = shooting_app_with_registry().await;
    let request = |kind: &str| semio_plugin::ContextMenuRequest {
        menu: semio_plugin::UiMenuRef { id: kind.into(), args: None },
        surface: Some(semio_plugin::ContextMenuSurfaceTarget { surface_id: SHOOTING_PLAY_BODY_SCENE.into(), kind: kind.into(), hits: vec![], selection: vec![], text: None }),
        window_instance_id: None,
        point: None,
    };
    for (locale, name) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let menu = app.context_menu(&request("world3d"), &context::view(locale)).await;
        let brep = menu.iter().find(|item| item.action.as_deref() == Some("openBrepPicker")).expect("BRep import menu");
        assert_eq!(brep.label.as_deref(), fixture["importBrepLabel"][name].as_str());
        assert!(brep.args.is_none());
        let views = menu.iter().find(|item| item.id == "shooting.menu.views").and_then(|item| item.children.as_ref()).expect("camera views submenu");
        let listed: Vec<_> = views.iter().filter(|item| item.action.as_deref() == Some("setStandardView")).map(|item| (item.args.as_ref().and_then(|args| args.get("view")).and_then(|view| view.as_str()).unwrap(), item.label.as_deref().unwrap())).collect();
        let expected: Vec<_> = fixture["views"].as_array().unwrap().iter().chain([&fixture["perspective"]]).map(|view| (view["view"].as_str().unwrap(), view["label"][name].as_str().unwrap())).collect();
        assert_eq!(listed, expected, "{name}");
        assert_eq!(views.len(), expected.len(), "{name}: nothing folds away");
        for action in ["useCurrentView", "viewThroughShot"] {
            assert!(menu.iter().any(|item| item.action.as_deref() == Some(action)), "{name}: {action}");
        }
    }
    assert!(app.context_menu(&request("iconRender"), &context::view(semio_ui_locale::Locale::En)).await.is_empty());
}
#[test]
fn only_hand_usable_verbs_are_offered_each_with_a_section_and_its_own_icon() {
    let cases: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🧫️offered-verbs/🔣️.json")).expect("neutral offered verbs");
    let definition = serde_json::to_value(create_shooting_app()).expect("independent manifest oracle");
    let verbs: Vec<&serde_json::Value> = definition["actions"].as_array().expect("actions").iter().chain(definition["commands"].as_array().expect("commands")).collect();
    let verb = |id: &str| verbs.iter().copied().find(|verb| verb["id"] == id);
    let mut icons = std::collections::BTreeSet::new();
    for (category, ids) in cases["offered"].as_object().expect("sections") {
        for id in ids.as_array().expect("ids").iter().filter_map(|id| id.as_str()) {
            let offered = verb(id).unwrap_or_else(|| panic!("{id} is declared"));
            assert_eq!((offered["inPalette"].as_bool(), offered["category"].as_str()), (Some(true), Some(category.as_str())), "{id}");
            assert!(icons.insert(offered["iconId"].as_str().expect("icon").to_owned()), "{id} shares its icon");
        }
    }
    for id in cases["unoffered"].as_array().expect("unoffered").iter().filter_map(|id| id.as_str()) {
        assert!(verb(id).is_none_or(|unoffered| unoffered["inPalette"] == false), "{id} is offered");
    }
}

//#endregion 🔖️ManifestSanity

//#region 🔖️Locale
#[semio_framework_async_macros::async_test]
async fn shooting_labels_resolve_native_english_by_default() {
    let mut app = shooting_app().await;
    let document_json = context::render(&mut app, SHOOTING_PLAY_BODY_ARTIFACT).await;
    assert!(document_json.contains("Shots"));
    assert!(document_json.contains("Assets"));
    let catalogue_json = context::render(&mut app, SHOOTING_PLAY_BODY_CATALOGUE).await;
    assert!(catalogue_json.contains("Add Shot"));
    assert!(catalogue_json.contains("SVG Rectangle"));
    let engagements = app.window_engagements(&context::view(semio_ui_locale::Locale::En)).await;
    assert_eq!(engagements[SHOOTING_PLAY_WINDOW_SCENE].input.as_ref().unwrap().placeholder.as_deref(), Some("Camera label"));
    assert_eq!(engagements[SHOOTING_PLAY_WINDOW_ICON].input.as_ref().unwrap().placeholder.as_deref(), Some("Shot label"));
}

#[semio_framework_async_macros::async_test]
async fn shooting_labels_resolve_native_german() {
    let mut app = shooting_app().await;
    let view_state = context::view(semio_ui_locale::Locale::De);
    let document_json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app.0, SHOOTING_PLAY_BODY_ARTIFACT, &view_state, app.1.cx()).await.expect("retire document tree");
    assert!(document_json.contains("Aufnahmen"));
    assert!(document_json.contains("Objekte"));
    let engagements = app.window_engagements(&view_state).await;
    assert_eq!(engagements[SHOOTING_PLAY_WINDOW_SCENE].input.as_ref().unwrap().placeholder.as_deref(), Some("Kamera-Bezeichnung"));
    assert_eq!(engagements[SHOOTING_PLAY_WINDOW_ICON].input.as_ref().unwrap().placeholder.as_deref(), Some("Aufnahme-Bezeichnung"));
}
//#endregion 🔖️Locale

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trip_through_the_wrapper() {
    let mut app = shooting_app().await;
    artifact_app_laws::assert_undo_redo_round_trip(&mut *app.0, ShootingCommand::AddShot(add_shot::AddShot { format: "png".into(), shape: "rectangle".into(), sheet: None }), |app| app.snapshot().expect("snapshot").shots.len(), 2, 3, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🎥️ `SetCamera` is config-only — dragging the viewport camera through several ticks must never
/// create a VCS edit/undo step on the DOCUMENT store at all.
#[semio_framework_async_macros::async_test]
async fn camera_drag_never_creates_a_document_undo_step() {
    let mut app = shooting_app().await;
    for position in [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]] {
        dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera(position), viewport: Vec::new(), resized: false, synchronized: false })).await;
    }
    async fn camera_position(app: &mut ShootingApp) -> Value {
        let scene = context::world_scene(app).await;
        let camera: Value = serde_json::from_str(&scene.camera_json).unwrap();
        camera["position"].clone()
    }
    assert_eq!(camera_position(&mut app).await, json!([3.0, 0.0, 0.0]), "config camera reflects the last drag tick");
    context::history_verb(&mut app, "undo").await;
    assert_eq!(camera_position(&mut app).await, json!([3.0, 0.0, 0.0]), "document undo has nothing to revert — the drag never touched the document");
}

/// 🧪️ The definitional regression proof: two independent instances start from the same fixture,
/// apply DISJOINT edits, and exchanging operations over a `MemoryBackbone` converges both sides to
/// contain BOTH edits.
///
/// 🧹️ The REGISTERED pair: shooting publishes bounded tool proofs, so a registry-less `paired_apps`
/// instance faults in the `interactive-job.catalog-authority` proof join (`generated_migrated=false`,
/// `migrated={}`) while it is constructed, before any edit lands.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_edits_via_backbone() {
    artifact_app_laws::assert_two_registered_instances_converge::<EditorApp<ShootingPlayApp>, (String, [f64; 3]), _, _>(
        "mem://shooting-convergence",
        || async { context::shooting_app_manifest_for_tests() },
        ShootingCommand::SetActiveShotLabel(set_active_shot_label::SetActiveShotLabel { value: "Renamed By A".into() }),
        ShootingCommand::TranslateSelection(translate_selection::TranslateSelection { asset_ids: vec!["base".into()], dx: 5.0, dy: 6.0, dz: 7.0 }),
        |app| {
            let snapshot = app.snapshot().expect("snapshot");
            (crate::active_shot(&snapshot).unwrap().label.clone(), snapshot.assets[0].origin)
        },semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()
    )
    .await;
}

#[semio_framework_async_macros::async_test]
async fn ingest_operations_is_idempotent_for_shooting() {
    artifact_app_laws::assert_registered_ingest_idempotent::<EditorApp<ShootingPlayApp>, String, _, _>(
        || async { context::shooting_app_manifest_for_tests() },
        ShootingCommand::SetActiveShotLabel(set_active_shot_label::SetActiveShotLabel { value: "Hero".into() }),
        |app| crate::active_shot(&app.snapshot().expect("snapshot")).unwrap().label.clone(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()
    )
    .await;
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    let mut app = shooting_app().await;
    assert!(context::render(&mut app, "shooting.play.nope").await.contains("Unknown body"));
}
//#endregion 🔖️CrossCutting

//#region 🔖️Io
#[semio_framework_async_macros::async_test]
async fn shooting_io_mirrors_the_declared_artifact_kind() {
    let io = shooting_io();
    assert_eq!(io.artifact_schema, crate::SHOOTING_DOCUMENT_SCHEMA);
    assert_eq!(io.artifact.id, "2d.shooting");
    assert_eq!(io.export_formats.len(), 0);
    assert_eq!(io.import_formats.len(), 0);
    let kind = crate::artifact_kind();
    assert_eq!(kind.export_stdio_kinds, kind.import_stdio_kinds);
    assert_eq!(kind.export_stdio_kinds, vec!["stdio.json".to_string()], "rendered shots leave through `photos:out`; a scene document is not an image file");
}

/// 🔌️ WORKFLOWS-END-TO-END-TYPED-PORTS-REAL-SCHEMA-FLOW-CONFIG-ON-NODE Wave 2 port recipe:
/// `photos:out` is declared, optional/`Many`, and pinned to the `2d.image` kind.
#[semio_framework_async_macros::async_test]
async fn shooting_io_declares_the_photos_out_port() {
    let io = shooting_io();
    let port = io.ports.iter().find(|port| port.id == "photos:out").expect("photos:out declared");
    assert_eq!(port.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(port.kind_id.as_deref(), Some("2d.image"));
    assert!(!port.required);
    assert_eq!(port.multiplicity, semio_framework::PortMultiplicity::Many);
    assert_eq!(port.media_type.class, MediaClass::TwoD);
    assert_eq!(port.media_type.form, MediaForm::Raster);
}

/// 🖼️ `shooting_photo_media` renders the same scene as `exportActiveShot`'s PNG (base64, non-empty).
#[semio_framework_async_macros::async_test]
async fn shooting_photo_media_exports_a_raster_2d_image() {
    let snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let media = shooting_photo_media(&snapshot).expect("photo export succeeds");
    assert_eq!(media.media_type.class, MediaClass::TwoD);
    assert_eq!(media.media_type.form, MediaForm::Raster);
    match media.payload {
        MediaPayload::Structured { schema, json } => {
            assert_eq!(schema, "2d.image");
            assert!(!json.is_empty());
        }
        MediaPayload::Binary { .. } | MediaPayload::Intrinsic { .. } => panic!("expected a Structured payload"),
    }
}
//#endregion 🔖️Io

//#region 🔖️Export
#[semio_framework_async_macros::async_test]
async fn export_import_and_download_operations() {
    let mut app = shooting_app().await;
    let result = dispatch(&mut app, ShootingCommand::SaveDownload(save_download::SaveDownload {})).await;
    match &result.requested_effects[0] {
        Effect::DownloadMediaExport { filename, data, .. } => {
            assert_eq!(filename, "shooting.snapshot.json");
            let round_trip: ShootingSnapshot = semio_framework_pack_json::from_json_str(data, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            assert_eq!(round_trip.schema, SHOOTING_DOCUMENT_SCHEMA);
        }
        other => panic!("expected DownloadMediaExport, got {other:?}"),
    }
}
//#endregion 🔖️Export

//#region 🔖️ExampleLoad
/// 🚪️ The browser host answers `setActiveExample` by handing the published `LoadOperationDocument` back through
/// the document archive door. Without a retained initialization job the store refused the envelope with
/// `artifact-store.persisted-initializer-refused`; every offered example must settle `Ready` and become
/// the live document.
#[semio_framework_async_macros::async_test]
async fn every_example_load_settles_through_the_host_document_archive_door() {
    use set_active_example::{SetActiveExample, SHOOTING_EXAMPLE_DEFAULT_ID, SHOOTING_EXAMPLE_HEXAGONAL_CUT_CONCRETE_FOREST_LEFT};
    for (archive_id, example_id) in [(91_u64, SHOOTING_EXAMPLE_HEXAGONAL_CUT_CONCRETE_FOREST_LEFT), (92, SHOOTING_EXAMPLE_DEFAULT_ID)] {
        let mut app = shooting_app().await;
        let admitted = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app.0, &ShootingCommand::SetActiveExample(SetActiveExample { example_id: example_id.into() }), &artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("setActiveExample is admitted");
        let settled = artifact_app_laws::settle_registered_typed_operation(&mut *app.0, context::SHOOTING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the example settles");
        let mut loads = admitted.requested_effects.into_iter().chain(settled.effects).filter_map(|effect| {
            if let Effect::LoadOperationDocument { pack, spr, origin } = effect { Some((pack, spr, origin)) } else { None }
        });
        let (parent_pack, parent_spr, origin) = loads.next().expect("an example publishes one typed whole-document load");
        assert!(loads.next().is_none(), "an example publishes its load only once");
        assert_eq!(origin.receiver, context::SHOOTING_TEST_INSTANCE);
        let expected = <ShootingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&parent_pack).expect("the load carries a shooting document");
        artifact_app_laws::admit_document_archive_load(&mut *app.0, archive_id, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
        let mut status = None;
        for _ in 0..1_000_000 {
            let polled = PluginApp::poll_document_archive_load(&mut *app.0, archive_id, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("archive status");
            if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
                status = Some(polled);
                break;
            }
            context::maintain(&mut app, 4_096);
            std::thread::yield_now();
        }
        let status = status.expect("archive load reaches a terminal state");
        assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{example_id}: {}", String::from_utf8_lossy(&status.fault));
        PluginApp::acknowledge_document_archive_load(&mut *app.0, archive_id).expect("archive acknowledgement");
        assert_eq!(app.snapshot().expect("loaded snapshot"), expected, "{example_id} became the live document");
    }
}
//#endregion 🔖️ExampleLoad

#[semio_framework_async_macros::async_test]
async fn new_shot_keeps_captured_camera_after_viewport_navigation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📷️shot-camera/🔣️.json")).expect("camera fixture");
    let captured: [f64; 3] = serde_json::from_value(fixture["captured"].clone()).expect("captured position");
    let navigated: [f64; 3] = serde_json::from_value(fixture["navigated"].clone()).expect("navigated position");
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera(captured), viewport: Vec::new(), resized: false, synchronized: false })).await;
    dispatch(&mut app, ShootingCommand::AddShot(add_shot::AddShot { format: "png".into(), shape: "rectangle".into(), sheet: None })).await;
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera(navigated), viewport: Vec::new(), resized: false, synchronized: false })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let shot = crate::active_shot(&snapshot).expect("new shot");
    let camera = semio_s_artifact_shooting_shooting_inferences::shooting_resolve_shot_camera(&snapshot, shot, &default_camera(navigated));
    let expected: [f64; 3] = serde_json::from_value(fixture["expected"].clone()).expect("expected position");
    assert_eq!(camera.position, expected);
    assert!(shot.camera_id.is_some());
}

#[semio_framework_async_macros::async_test]
async fn retained_camera_and_selection_publish_presence_and_preserve_each_other() {
    let expected: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👥️presence/🔣️.json")).expect("presence fixture");
    let selected: Vec<String> = serde_json::from_value(expected["selectedShotIds"].clone()).expect("selection oracle");
    let position: [f64; 3] = serde_json::from_value(expected["cameraPosition"].clone()).expect("camera oracle");
    let mut app = shooting_app().await;
    let initial = app.snapshot().expect("initial document");
    dispatch(&mut app, ShootingCommand::SetShotSelection(set_shot_selection::SetShotSelection { shot_ids: selected.clone() })).await;
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera(position), viewport: Vec::new(), resized: false, synchronized: false })).await;
    let local = app.stores.presence_store.local();
    assert_eq!(serde_json::json!({"selectedShotIds": local.selected_shot_ids, "cameraPosition": local.camera.position}), expected);
    dispatch(&mut app, ShootingCommand::SetShotSelection(set_shot_selection::SetShotSelection { shot_ids: Vec::new() })).await;
    assert!(app.stores.presence_store.local().selected_shot_ids.is_empty());
    assert_eq!(app.stores.presence_store.local().camera.position, position);
    let lane = semio_plugin::PluginApp::ephemeral_snapshot(&*app.0).await;
    assert!(lane.presence_generation > 0);
    assert!(!lane.presence.is_empty());
    assert_eq!(app.snapshot().expect("document after presence"), initial);
    let mut peer = shooting_app().await;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant {
        maximum_items: policy.maximum_items,
        maximum_copy_bytes: policy.maximum_copy_bytes,
        maximum_capacity_bytes: policy.maximum_capacity_bytes,
        maximum_release_bytes: policy.maximum_release_bytes,
        maximum_depth: policy.maximum_depth,
    };
    semio_plugin::artifact_app_laws::assert_presence_round_trip(&*app.0, &mut *peer.0, "shooting-presence-source", |presence| (presence.selected_shot_ids.clone(), presence.camera.position), (Vec::<String>::new(), position), peer.1.cx(), grant).await;
}

#[semio_framework_async_macros::async_test]
async fn saved_camera_load_and_new_shot_publish_the_same_ephemeral_presence() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👥️presence/🔣️.json")).expect("presence fixture");
    let position: [f64; 3] = serde_json::from_value(fixture["cameraPosition"].clone()).expect("camera oracle");
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera(position), viewport: Vec::new(), resized: false, synchronized: false })).await;
    dispatch(&mut app, ShootingCommand::SaveCamera(save_camera::SaveCamera { label: "Presence Camera".into() })).await;
    let camera_id = app.snapshot().expect("saved camera document").saved_cameras.last().expect("saved camera").id.clone();
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: default_camera([9.0, 8.0, 7.0]), viewport: Vec::new(), resized: false, synchronized: false })).await;
    dispatch(&mut app, ShootingCommand::AddShot(add_shot::AddShot { format: "png".into(), shape: "rectangle".into(), sheet: None })).await;
    let selected = app.stores.presence_store.local().selected_shot_ids.clone();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0], crate::active_shot(&app.snapshot().expect("new shot document")).expect("new active shot").id);
    dispatch(&mut app, ShootingCommand::LoadSavedCamera(load_saved_camera::LoadSavedCamera { id: camera_id })).await;
    assert_eq!(app.stores.presence_store.local().camera.position, position);
    assert_eq!(app.stores.presence_store.local().selected_shot_ids, selected);
}
