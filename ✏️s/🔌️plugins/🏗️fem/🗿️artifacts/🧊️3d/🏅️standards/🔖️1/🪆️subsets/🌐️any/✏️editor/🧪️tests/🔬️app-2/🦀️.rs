//! 🧪️ Integration tests of the `s.fem.fem3d` play app editor that drive the whole mounted app through the shared `context` harness.

#![recursion_limit = "256"]

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

#[path = "../🚀️initialized-manifest/🦀️.rs"]
mod initialized_manifest;

pub mod context {
    use semio_s_artifact_fem_3d_editor::editor::fem3d::{create_fem3d_app, Fem3dCommand, Fem3dPlayApp};
    use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example;
    pub mod edit {
        pub mod windows {
            pub use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model;
            pub use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results;
        }
    }
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{App, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};

    /// 🧪️ The registered, MOUNTED fixture app every editor test drives — bound to
    /// [`FEM3D_TEST_INSTANCE`] so typed commands reach their retained routes, and retired through the
    /// framework's exact close loop when it goes out of scope (the store's `Drop` demands the
    /// terminal-empty witness; a test that already called [`close`] drops a closed shell, a no-op).
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    /// Field `2` holds the thread's UI value arena for the app's whole life, so every render joins it instead of paying one arena birth and close of about a second in a debug build.
    pub struct Fem3dApp(pub VcsArtifactApp<EditorApp<Fem3dPlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope, pub semio_plugin::artifact_app_laws::FixtureUiArena);

    impl std::ops::Deref for Fem3dApp {
        type Target = VcsArtifactApp<EditorApp<Fem3dPlayApp>>;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for Fem3dApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for Fem3dApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), self.1.cx()).expect("original caller paid app close");
            }
        }
    }

    /// ♻️ Retires one original value (a snapshot a test births or replays itself) through a funded original fixture, because the sealed storage refuses a plain drop of its last owner.
    pub fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
        let mut fixture = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
        fixture.retire_owned(value, semio_plugin::artifact_app_laws::OriginalWorkFixture::stock());
        fixture.finish();
    }

    /// 🧷️ An original value that retires itself when the test scope ends, holding the UI value arena for the tree it builds.
    pub struct Retiring<T: semio_framework_value::retirement::RetireOwned>(Option<T>, semio_plugin::artifact_app_laws::FixtureUiArena);

    impl<T: semio_framework_value::retirement::RetireOwned> Retiring<T> {
        pub fn new(value: T) -> Self { Self(Some(value), semio_plugin::artifact_app_laws::FixtureUiArena::admit()) }
    }

    impl<T: semio_framework_value::retirement::RetireOwned> std::ops::Deref for Retiring<T> {
        type Target = T;
        fn deref(&self) -> &T { self.0.as_ref().expect("retiring value is live") }
    }

    impl<T: semio_framework_value::retirement::RetireOwned> std::ops::DerefMut for Retiring<T> {
        fn deref_mut(&mut self) -> &mut T { self.0.as_mut().expect("retiring value is live") }
    }

    impl<T: semio_framework_value::retirement::RetireOwned> Drop for Retiring<T> {
        fn drop(&mut self) {
            if let Some(value) = self.0.take() {
                if std::thread::panicking() { std::mem::forget(value); } else { retire(value); }
            }
        }
    }

    /// 🪟️ A one-window view model addressing the named window kind.
    pub fn view(kind: &str) -> ViewModel {
        let id = if kind == edit::windows::model::FEM3D_WINDOW_MODEL { "model-left" } else { "results-left" };
        ViewModel { window_id: Some(id.into()), window_instances: vec![ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
    }

    pub(super) use crate::initialized_manifest::manifest;

    semio_plugin::history_edit_acceptance_law!("fem", Fem3dPlayApp, manifest, "../../../../../../..");

    /// 🧪️ The instance id every `meta("local")` dispatch is stamped with.
    pub const FEM3D_TEST_INSTANCE: u32 = 1;

    /// 🧪️ A MOUNTED app: bound to [`FEM3D_TEST_INSTANCE`], so a typed command reaches its retained
    /// route instead of being refused with `interactive-job.live-instance`, and its publication
    /// actually settles into the stores. It boots on whatever `Fem3dPlayApp::initial_snapshot`
    /// boots on (the `concrete-forest` example); [`fem3d_demo_app`] loads the `demo` fixture.
    pub fn fem3d_app() -> Fem3dApp { fem3d_peer_app(semio_os_kernel::LOCAL_ACTOR_ID) }

    /// 👥️ The mounted peer keeps its own original caller through every app operation.
    pub fn fem3d_peer_app(actor: &str) -> Fem3dApp {
        let arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = ::semio_framework_async::poll::resolve_ready(new_app_with_registry::<EditorApp<Fem3dPlayApp>>(manifest, semio_os_kernel::ActorId(actor.into()), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity()));
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(FEM3D_TEST_INSTANCE));
        Fem3dApp(app, scope, arena)
    }

    /// 🧪️ A mounted app on the bundled `demo` document — the app boots on `concrete-forest` (frames
    /// only), so every law stated over the demo's solids, supports and load cases (`sol1`, `ss_0`,
    /// `l2`, `hea200`, …) loads that fixture through the real `setActiveExample` door first.
    pub async fn fem3d_demo_app() -> Fem3dApp {
        let mut app = fem3d_app();
        dispatch(&mut app, Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
        assert!(!app.snapshot().expect("snapshot").solids.is_empty(), "the demo example must load the document carrying the meshed slab");
        app
    }

    /// 🧪️ A mounted app on the EMPTY document — the app boots on a bundled example, so a test that
    /// counts what it adds itself starts from nothing instead (any unknown example id loads the
    /// empty snapshot).
    pub async fn fem3d_empty_app() -> Fem3dApp {
        let mut app = fem3d_app();
        dispatch(&mut app, Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "empty".into() })).await;
        assert!(app.snapshot().expect("snapshot").nodes.is_empty(), "the empty example must load an empty document");
        app
    }

    /// 🧹️ Retires a mounted app the way the plugin host retires a closing instance.
    pub fn close(app: &mut Fem3dApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
    }

    /// 🪟️ The window kind a command is addressed to when the test names none.
    pub fn window_kind_for(command: &Fem3dCommand) -> &'static str {
        match command {
            Fem3dCommand::SetResultDisplay(_) | Fem3dCommand::SetResultAnimation(_) | Fem3dCommand::ResultAnimationTick(_) => edit::windows::results::FEM3D_WINDOW_RESULTS,
            _ => edit::windows::model::FEM3D_WINDOW_MODEL,
        }
    }

    pub async fn dispatch(app: &mut Fem3dApp, command: Fem3dCommand) -> InvocationResult {
        let kind = window_kind_for(&command);
        dispatch_in(app, command, view(kind)).await
    }

    /// 🧪️ Dispatches under an explicit view model (a chosen window, a selection-bearing interaction).
    pub async fn dispatch_in(app: &mut Fem3dApp, command: Fem3dCommand, view_state: ViewModel) -> InvocationResult {
        let mut action = meta("local");
        action.view_state = Some(std::sync::Arc::new(view_state));
        let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
        result.requested_effects.extend(settled.effects);
        for effect in &result.requested_effects {
            if let semio_plugin::Effect::LoadDocument { pack, spr } | semio_plugin::Effect::LoadOperationDocument { pack, spr, .. } = effect {
                let files = store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() };
                semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("test host applies load-document effect");
            }
        }
        result
    }

    /// 🚫️ Dispatches one typed command whose retained operation the app refuses and returns the refusal's debug text, so a law can pin the fault code and then the unchanged document.
    pub async fn dispatch_refused(app: &mut Fem3dApp, command: Fem3dCommand) -> String {
        let view_state = view(window_kind_for(&command));
        dispatch_refused_in(app, command, view_state).await
    }

    /// 🪟️ A split layout of one model and one results window with `focused` ("model-left" or "results-left") holding focus — the roster a chord or a panel control dispatches under.
    pub fn split_view(focused: &str) -> ViewModel {
        ViewModel {
            window_id: Some(focused.into()),
            window_instances: vec![
                ViewWindowInstance { id: "model-left".into(), window_kind_id: edit::windows::model::FEM3D_WINDOW_MODEL.into() },
                ViewWindowInstance { id: "results-left".into(), window_kind_id: edit::windows::results::FEM3D_WINDOW_RESULTS.into() },
            ],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        }
    }

    /// 🚫️ [`dispatch_refused`] under an explicit view model.
    pub async fn dispatch_refused_in(app: &mut Fem3dApp, command: Fem3dCommand, view_state: ViewModel) -> String {
        let mut action = meta("local");
        action.view_state = Some(std::sync::Arc::new(view_state));
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        format!("{:?}", settled.err().expect("the operation is refused"))
    }

    /// 🧪️ Dispatches one typed command and settles it: the refusal's debug text when the operation is refused, `Ok` when it settled.
    pub async fn dispatch_outcome(app: &mut Fem3dApp, command: Fem3dCommand) -> Result<(), String> {
        let mut action = meta("local");
        action.view_state = Some(std::sync::Arc::new(view(window_kind_for(&command))));
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map(|_| ()).map_err(|refusal| format!("{refusal:?}"))
    }

    /// 🧾️ Dispatches one typed command from the model window and drives its retained operation home, returning the
    /// history rows its completions upserted — the rows a gumball gesture's transaction landed as.
    pub async fn dispatch_rows(app: &mut Fem3dApp, command: Fem3dCommand) -> Vec<semio_framework::kernel::HistoryEntry> {
        let mut action = meta("local");
        action.view_state = Some(std::sync::Arc::new(view(edit::windows::model::FEM3D_WINDOW_MODEL)));
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
        settled.history_patches.into_iter().flat_map(|patch| patch.upserts).filter(|row| row.applied && !row.op_lines.is_empty()).collect()
    }

    /// ↩️ Runs a framework-reserved history verb (`undo`/`redo`) and settles its publication.
    pub async fn history_verb(app: &mut Fem3dApp, verb: &str) {
        semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, verb, FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }

    /// 🚫️ Runs a framework-reserved history verb and answers the fault code its commit refused with, if any.
    pub async fn try_history_verb(app: &mut Fem3dApp, verb: &str) -> Result<(), semio_framework::FaultCode> {
        semio_plugin::artifact_app_laws::try_settle_history_verb(&mut app.0, verb, FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await
    }

    pub fn render(app: &mut Fem3dApp, body_key: &str) -> String {
        let kind = if body_key == edit::windows::model::FEM3D_BODY_MODEL { edit::windows::model::FEM3D_WINDOW_MODEL } else { edit::windows::results::FEM3D_WINDOW_RESULTS };
        ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &view(kind), app.1.cx())).expect("fixture projection")
    }
}

#[path = "../../📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"]
mod artifact_panel;
#[path = "../../🎭️modes/✏️edit/🪟️windows/🧱️model/🧪️tests/🔬️unit/🦀️.rs"]
mod model_window;
#[path = "../../🎮️commands/🩹️patch-node/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_node;
#[path = "../../🎮️commands/🩹️patch-section/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_section;
#[path = "../../🎮️commands/🩹️patch-solid/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_solid;
#[path = "../../🎮️commands/🩹️patch-support/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_support;
#[path = "../../🎮️commands/🗂️remove-selection/🧪️tests/🔬️unit/🦀️.rs"]
mod remove_selection;
#[path = "../../🎮️commands/⏱️result-animation-tick/🧪️tests/🔬️unit/🦀️.rs"]
mod result_animation_tick;
#[path = "../../🎭️modes/✏️edit/🪟️windows/📊️results/🧪️tests/🔬️unit/🦀️.rs"]
mod results_window;
#[path = "../../🎮️commands/📚️set-active-example/🧪️tests/🔬️unit/🦀️.rs"]
mod set_active_example;
#[path = "../../🎮️commands/🧮️set-analysis-settings/🧪️tests/🔬️unit/🦀️.rs"]
mod set_analysis_settings;
#[path = "../../🎮️commands/🎥️set-camera/🧪️tests/🔬️unit/🦀️.rs"]
mod set_camera;
#[path = "../../🎮️commands/⏯️set-result-animation/🧪️tests/🔬️unit/🦀️.rs"]
mod set_result_animation;
#[path = "../../🎮️commands/👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs"]
mod set_result_display;
#[path = "../../🕹️interaction/🧪️tests/🛡️refused-verbs/🦀️.rs"]
mod refused_verbs;
#[path = "../🕰️history-undo-and-alternatives/🦀️.rs"]
mod history_undo_and_alternatives;
#[path = "../🖱️pointer-stall/🦀️.rs"]
mod pointer_stall;
