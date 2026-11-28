pub(crate) mod context {
    //! 👁️ Viewer test harness — the read-only twin of the sibling surface's own test context.
    //!
    //! `ViewerApp<Generation3dViewer>` is the real `ArtifactApp` implementor `VcsArtifactApp` wraps,
    //! exactly the way `PluginBuilder::viewer::<Generation3dViewer>` builds it, so every assertion below
    //! runs against the production adapter rather than a hand-rolled stand-in.
    
    use super::super::*;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};

    /// 🧵️ `tessellate_geometry` and the flow-eval neuron kernel cache behind it are process-wide, so
    /// every viewer test that evaluates a flow fixture or tessellates BRep geometry — directly, or
    /// indirectly through the Preview window's `render()` — acquires the crate's ONE serial lock
    /// first ([`semio_s_artifact_procedural_3d_testkit::test_serial`], not an editor module, so viewer purity is untouched).
    ///
    /// 🐛️ This door used to own a SECOND mutex over that same process-global state, so a viewer law
    /// and an editor law ran at the same time over one kernel cache and one registry
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub(crate) fn lock() -> crate::test_serial::TestSerialGuard {
        crate::test_serial::lock()
    }
    
    use semio_plugin::{InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    pub type Generation3dViewerHarness = VcsArtifactApp<ViewerApp<Generation3dViewer>>;
    
    pub fn generation3d_viewer_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_generation3d_viewer(), examples: Vec::new() }
    }
    
    /// 🧹️ A live viewer fixture that CLOSES itself — the read-only twin of the editor test context's
    /// `Generation3dAppFixture`, and for the same reason: `VcsArtifactApp`'s `ArtifactStore` owns a
    /// disposer whose `Drop` asserts terminal-empty ownership, so a plainly-dropped harness aborts the
    /// whole test binary (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct Generation3dViewerFixture(pub Generation3dViewerHarness, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for Generation3dViewerFixture {
        type Target = Generation3dViewerHarness;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    
    impl std::ops::DerefMut for Generation3dViewerFixture {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }
    
    impl Drop for Generation3dViewerFixture {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    pub async fn app() -> Generation3dViewerFixture {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<ViewerApp<Generation3dViewer>>(generation3d_viewer_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(1).await;
        Generation3dViewerFixture(app, scope)
    }
    
    /// 📸️ Reads the live projection into a self-retiring [`SnapshotRead`] — the read-only
    /// twin of the editor test context's own, and for the same reason (an owned `Generation3dSnapshot`
    /// aborts the binary on a bare drop).
    pub fn snapshot(app: &Generation3dViewerHarness) -> crate::SnapshotRead {
        crate::SnapshotRead::new(app.snapshot().expect("snapshot"))
    }
    
    pub async fn dispatch(app: &mut Generation3dViewerFixture, command: Generation3dViewCommand) -> InvocationResult {
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch")
    }
    
    pub async fn render(app: &mut Generation3dViewerFixture, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render json")
    }
    
    //#region ⏱️FlowEvalChain
    use semio_plugin::app::TypedOperationResultLane;
    use semio_plugin::artifact_app_laws::{settle_registered_typed_operation, TypedOperationFixtureReceipt};
    use semio_plugin::{ActionMeta, Effect, ViewWindowInstance};
    
    /// 🏛️ The SHELL's own roster for the read-only surface. This viewer mounts exactly ONE window, so
    /// the preview window is also the current one — which is precisely why a window-scoped route here
    /// must still find its own window on the roster rather than assume it: the addressing law is the
    /// same law the sibling surface runs with a flow window in front of it.
    pub fn view_shell_view(preview: &str) -> ViewModel {
        let roster = vec![ViewWindowInstance { id: preview.into(), window_kind_id: preview::WINDOW_KIND_ID.into() }];
        ViewModel { window_instances: roster, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance(preview).expect("viewer preview window instance")
    }
    
    /// 🏛️ Redispatches one armed `Effect::DispatchAction` exactly the way `makeEffectDispatchOne`
    /// (`🛠️ShellHelpers/🟦️.tsx`) does: an action id the app declares as a COMMAND re-enters the typed
    /// command channel with the shell's own live view attached, never the scoped action channel.
    pub async fn dispatch_effect_command(app: &mut Generation3dViewerFixture, command_id: &str, args: Option<&semio_framework_value::DslValue>, action_meta: &ActionMeta) -> Result<(), semio_plugin::Fault> {
        crate::brep_extension::dispatch_effect_command(&mut app.0, command_id, args, action_meta, app.1.cx()).await
    }
    
    pub async fn dispatch_with_view(app: &mut Generation3dViewerFixture, command: Generation3dViewCommand, view_state: ViewModel) -> Result<TypedOperationFixtureReceipt, semio_plugin::Fault> {
        let action_meta = ActionMeta { view_state: Some(std::sync::Arc::new(view_state)), ..meta("local") };
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|failure| semio_plugin::Fault::from(format!("{failure:?}")))?;
        settle_registered_typed_operation(&mut app.0, action_meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|failure| semio_plugin::Fault::from(format!("{failure:?}")))
    }
    
    pub use crate::brep_extension::{run_actions, PreviewRunReceipt};

    /// 🚦️ The framework run actions a refresh over `shell_view` owes the `previewEval` run right now.
    pub async fn owed_run_actions(app: &mut Generation3dViewerFixture, shell_view: &ViewModel) -> Vec<String> {
        crate::brep_extension::owed_run_actions(&mut app.0, shell_view).await
    }

    /// 🔁️ The served `previewEval` loop on the read-only surface, answered by the in-process kernel
    /// ([`crate::brep_extension::drive_preview_run`]).
    pub async fn drive_preview_run(app: &mut Generation3dViewerFixture, shell_view: &ViewModel, initial: &[Effect]) -> PreviewRunReceipt {
        crate::brep_extension::drive_preview_run(&mut app.0, shell_view, initial, &mut crate::brep_extension::serve, app.1.cx()).await
    }

    pub async fn drain_armed_flow_eval_ticks(app: &mut Generation3dViewerFixture, shell_view: &ViewModel) -> usize {
        drive_preview_run(app, shell_view, &[]).await.hops
    }

    /// 🔁️ The same loop, started from an effect list a caller already has in hand — the twin of
    /// [`drain_armed_flow_eval_ticks`] for a gesture's own receipt.
    pub async fn drain_armed_flow_eval_ticks_from(app: &mut Generation3dViewerFixture, shell_view: &ViewModel, initial: &[Effect]) -> usize {
        drive_preview_run(app, shell_view, initial).await.hops
    }

    /// 🎯️ The window every `flowEvalTick` in an effect list was addressed to, in order — what a law
    /// asserting "this gesture armed exactly these previews" reads. Pure over the effects, so it says
    /// nothing about how the chain is driven.
    pub fn armed_window_ids(effects: &[Effect]) -> Vec<String> {
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::DispatchAction { action, args, .. } if action == "flowEvalTick" => Some(args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string()),
                _ => None,
            })
            .collect()
    }

    pub async fn render_with_view(app: &mut Generation3dViewerFixture, body_key: &str, view_state: &ViewModel) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, view_state, app.1.cx()).await.expect("render json")
    }
    
    /// 🧊️ The mesh count a rendered viewer preview body actually carries.
    pub fn preview_mesh_count(projection: &str) -> usize {
        let world: semio_ui_declaration::ui::World3dScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(projection).expect("the viewer preview body must decode as an assembled world-3d scene");
        let meshes: serde_json::Value = serde_json::from_str(&world.meshes_json).expect("preview meshes json");
        meshes.as_array().map_or(0, Vec::len)
    }
    //#endregion ⏱️FlowEvalChain
}
