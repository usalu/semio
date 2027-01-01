//! 🪟️ Registered Energy editor fixture shared by mounted editor laws.

use semio_os_kernel::{ActorId, LOCAL_ACTOR_ID};
use semio_plugin::{App, EditorApp, PluginApp as _, VcsArtifactApp, artifact_app_laws as laws};
use semio_s_artifact_stdio_semio::SemioMembers;
use super::{EnergyModelEditor, create_energy_model_editor, examples};

type MountedEditor = VcsArtifactApp<EditorApp<EnergyModelEditor>, SemioMembers>;

pub(super) struct EnergyEditorApp(pub(super) MountedEditor, pub(super) laws::OriginalFixtureScope);

impl std::ops::Deref for EnergyEditorApp {
    type Target = MountedEditor;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl std::ops::DerefMut for EnergyEditorApp {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

pub(super) fn energy_model_manifest_for_tests() -> App {
    App { definition: create_energy_model_editor(), examples: examples().into_iter().map(Into::into).collect() }
}

pub(super) async fn mounted_energy_editor(actor: &str) -> EnergyEditorApp {
    let scope = laws::OriginalFixtureScope::admit();
    let mut app = laws::new_app_with_registry_and_members::<EditorApp<EnergyModelEditor>, SemioMembers>(
        energy_model_manifest_for_tests,
        ActorId(actor.into()),
        laws::fixture_mounted_policy(),
        &mut laws::fixture_identity(),
    ).await;
    app.bind_instance_id(laws::meta(actor).instance_id).await;
    EnergyEditorApp(app, scope)
}

pub(super) async fn dispatchable_app() -> EnergyEditorApp {
    mounted_energy_editor(LOCAL_ACTOR_ID).await
}

pub(super) fn close(mut app: EnergyEditorApp) {
    laws::close_registered_fixture_app(&mut app.0, laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}
