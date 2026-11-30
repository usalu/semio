//! 👁️ The cad view fixture library: the registered-app render driver and the Koordinator pane smoke law, instantiated ONCE for `EditorApp<CadPlayApp>` behind non-generic `#[inline(never)]` functions with boxed futures.

use semio_s_artifact_cad_cad_editor::CadCommand;
use semio_s_artifact_cad_cad_editor_fixture_dispatch::{CadApp, Erased};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

type Identity<'a> = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'a>;
type Cx<'a> = semio_framework_job::StepContext<'a>;

/// 🖼️ [`semio_plugin::artifact_app_laws::render_registered_fixture_app`] for the cad app, instantiated once here.
#[inline(never)]
pub fn render_registered_fixture_app<'a>(app: &'a mut CadApp, body_key: &'a str, view: &'a semio_plugin::ViewModel, cx: &'a mut Cx<'_>) -> Erased<'a, Result<String, semio_framework_job::OriginalTurnFailure>> {
    Box::pin(semio_plugin::artifact_app_laws::render_registered_fixture_app(app, body_key, view, cx))
}

/// 🪧️ [`semio_plugin::artifact_app_laws::assert_pane_smoke_by_example`] for the cad app with a snapshot probe, instantiated once here.
#[inline(never)]
pub fn assert_pane_smoke_by_example<'a>(app: &'a mut CadApp, language: &'a semio_plugin::artifact_app_laws::PaneSmokeLanguage<'_>, example: CadCommand, command: CadCommand, probe: &'a dyn Fn(&CadApp) -> CadSnapshot, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Erased<'a, (CadSnapshot, CadSnapshot)> {
    Box::pin(semio_plugin::artifact_app_laws::assert_pane_smoke_by_example(app, language, example, command, probe, mounted_policy, identity, cx))
}
