//! 🎟️ Registered GIS2D fixture shared by its runtime laws.
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::{create_gis2d_app,Gis2dCommand,Gis2dPlayApp};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::map_composition::GisMapMembers;
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::artifact_app_laws::{close_registered_fixture_app,meta,new_app_with_registry_and_members};
use semio_plugin::{EditorApp,Effect,PluginApp,VcsArtifactApp,ViewModel,ViewWindowInstance};

pub type Gis2dApp = VcsArtifactApp<EditorApp<Gis2dPlayApp>, GisMapMembers>;

/// 🧹️ Owning guard that drains the exact close ladder before `ArtifactStore` drop asserts.
/// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
pub struct Gis2dTestApp(pub Gis2dApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for Gis2dTestApp {
    type Target = Gis2dApp;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Gis2dTestApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for Gis2dTestApp {
    fn drop(&mut self) {
        if std::thread::panicking() || self.0.close_terminal_is_empty() {
            return;
        }
        close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
        assert!(self.0.close_terminal_is_empty(), "GIS map test app must reach terminal-empty close");
    }
}

/// 🧬️ Builds the real registered fixture and binds the instance addressed by [`meta`].
pub async fn app() -> Gis2dTestApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = new_app_with_registry_and_members::<EditorApp<Gis2dPlayApp>, GisMapMembers>(gis2d_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(meta("local").instance_id).await;
    Gis2dTestApp(app, scope)
}

/// ✏️ Adapts `create_gis2d_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
/// examples }` shape `context::assert_declared_actions_bridge_to_commands` still expects —
/// framework test context gap, not modifiable here.
pub fn gis2d_app_manifest_for_tests() -> semio_plugin::App {
    semio_plugin::App { definition: create_gis2d_app(), examples: Vec::new() }
}

/// 🪟️ Targets the real GIS Map window instance for render, config, and measure authority.
pub fn main_window_view() -> ViewModel {
    ViewModel { window_id: Some("gis-map-main-test".into()), window_instances: vec![ViewWindowInstance { id: "gis-map-main-test".into(), window_kind_id: map::GIS2D_PLAY_WINDOW_MAIN.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// 🧹️ Drives a GIS Map fixture to its exact terminal-empty ownership witness.
pub fn close(app: &mut Gis2dTestApp) {
    close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 📬️ Host-visible publication collected after one GIS Map command reaches quiescence.
pub struct Gis2dDispatchReceipt(semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt);

impl Gis2dDispatchReceipt {
    pub fn artifact_publication_count(&self) -> usize {
        self.0.lanes.iter().filter(|lane| **lane == TypedOperationResultLane::Artifact).count()
    }

    pub fn effects(&self) -> &[Effect] {
        &self.0.effects
    }
}

/// 🎯️ Dispatches a typed GIS Map command, drives its retained publication to exact ACK and, as the host does, loads every document the command published.
pub async fn dispatch(app: &mut Gis2dTestApp, command: Gis2dCommand) -> Gis2dDispatchReceipt {
    let command_id = command.command_id();
    let command_context = match &command { Gis2dCommand::SetActiveExample(payload) => format!("{command_id} exampleId={:?}", payload.example_id), _ => command_id.to_string() };
    let mut action_meta = meta("local");
    action_meta.view_state = Some(semio_plugin::artifact_app_laws::receive_view_fixture(main_window_view(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock()));
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|error| panic!("{command_context} dispatch: {error:?}"));
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, action_meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|error| panic!("{command_context} settlement: {error:?}"));
    if let Err(error) = semio_plugin::artifact_app_laws::load_published_documents(&mut app.0, &receipt.effects, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await {
        panic!("{command_context} document load: {error:?}; {}", semio_plugin::artifact_app_laws::fixture_document_load_diagnostic(&app.0, app.1.cx()));
    }
    Gis2dDispatchReceipt(receipt)
}

