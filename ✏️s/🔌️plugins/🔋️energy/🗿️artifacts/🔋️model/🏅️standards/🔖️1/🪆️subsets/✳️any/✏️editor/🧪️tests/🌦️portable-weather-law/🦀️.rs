//! 🌦️ Portable weather publication through the real Energy editor and shared Store.
extern crate semio_os_kernel as store;
extern crate semio_s_artifact_energy_model_editor_commands as editor_commands;
use semio_plugin::{EditorApp, PluginApp as _};
use semio_s_artifact_energy_model_editor::{EnergyModelEditor, create_energy_model_editor, examples};

struct EnergyEditorApp(semio_plugin::VcsArtifactApp<EditorApp<EnergyModelEditor>, semio_s_artifact_stdio_semio::SemioMembers>, semio_plugin::artifact_app_laws::OriginalFixtureScope);
impl std::ops::Deref for EnergyEditorApp {
    type Target = semio_plugin::VcsArtifactApp<EditorApp<EnergyModelEditor>, semio_s_artifact_stdio_semio::SemioMembers>;
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl std::ops::DerefMut for EnergyEditorApp {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}
fn manifest() -> semio_plugin::App {
    semio_plugin::App { definition: create_energy_model_editor(), examples: examples().into_iter().map(Into::into).collect() }
}
async fn dispatchable_app() -> EnergyEditorApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry_and_members::<EditorApp<EnergyModelEditor>, semio_s_artifact_stdio_semio::SemioMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    EnergyEditorApp(app, scope)
}
fn close(mut app: EnergyEditorApp) {
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}
include!("../🔬️unit/🌧️capture-epw-laws/🦀️.rs");
