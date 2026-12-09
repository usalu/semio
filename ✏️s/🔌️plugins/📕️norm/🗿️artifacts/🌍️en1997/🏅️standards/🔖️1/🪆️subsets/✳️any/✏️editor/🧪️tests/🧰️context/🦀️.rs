//! 🧰️ The fixture app of the editor suites: the real registry, one original caller scope, dispatch, settle, render and close.

#![allow(dead_code)]

use crate::*;
use semio_s_artifact_norm_en1997_editor::modes::edit::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_plugin::artifact_app_laws::{meta, new_app_with_registry_and_members};
use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};

/// ✏️ Adapts `create_en1997_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
/// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
/// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
pub fn en1997_manifest_for_tests() -> semio_plugin::App {
    semio_plugin::App { definition: create_en1997_app(), examples: Vec::new() }
}

/// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the app's paid close.
pub struct NormApp(pub VcsArtifactApp<EditorApp<En1997PlayApp>, <En1997PlayApp as semio_plugin::ArtifactEditor>::Members>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for NormApp {
    type Target = VcsArtifactApp<EditorApp<En1997PlayApp>, <En1997PlayApp as semio_plugin::ArtifactEditor>::Members>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for NormApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// 🧬️ A wrapper carrying the real registry so kind discipline (View-emits-operations rejection) runs, over the stdio semio
/// member roster.
pub async fn app_with_registry() -> NormApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = new_app_with_registry_and_members::<EditorApp<En1997PlayApp>, <En1997PlayApp as semio_plugin::ArtifactEditor>::Members>(en1997_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta("local").instance_id));
    NormApp(app, scope)
}

/// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it was
/// driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
pub fn close(app: &mut NormApp) {
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

pub async fn dispatch(app: &mut NormApp, command: En1997Command) -> InvocationResult {
    let mut action_meta = meta("local");
    if command.command_id() == "setSelectedCheckId" {
        action_meta.view_state = Some(ViewModel {
            window_id: Some(standard().window_id(StandardWindow::Checks).into()),
            focused_window_id: Some(standard().window_id(StandardWindow::Checks).into()),
            window_instances: vec![ViewWindowInstance { id: standard().window_id(StandardWindow::Checks).into(), window_kind_id: standard().window_id(StandardWindow::Checks).into() }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        }.into());
    }
    let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    settle(app).await;
    result
}

/// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does, draining
/// EVERY result page: a bare `maintenance_step` loop retires nothing and turns a publication fault
/// into a silent timeout, which is exactly how ticket 26/09/18 slice B2b lost the real cause.
pub async fn settle(app: &mut NormApp) {
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
}

pub async fn render(app: &mut NormApp, body_key: &str) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &semio_s_plugin_norm_app_surface::headless_view(body_key), app.1.cx()).await.expect("render projection")
}

/// ⏳️ Whether a rendered checks tree still shows the pending evaluation row.
pub fn is_pending(rendered: &str) -> bool {
    rendered.contains("norm-checks.summary.pending") || rendered.contains("Evaluating…") || rendered.contains("Berechnung läuft…")
}

/// ⏳️ Repaints `body_key` the way the host does, until the live evaluation behind it has settled: a paint waits only [`semio_s_plugin_norm_app_surface::PAINT_BUDGET`] for the retained session, so the first paint of a heavy document shows the pending state and a later one the finished checks. Bounded, so a stuck evaluation fails the caller instead of hanging it.
pub async fn render_settled(app: &mut NormApp, body_key: &str) -> String {
    let mut rendered = render(app, body_key).await;
    for _ in 0..600 {
        if !is_pending(&rendered) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        rendered = render(app, body_key).await;
    }
    rendered
}
