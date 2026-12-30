//! 🧰️ The one shared app test harness — every test target of the family mounts it as `context`.

use semio_s_artifact_lowpoly_lowpoly_editor::{create_lowpoly_app, LowpolyCommand, LowpolyPlayApp};
use semio_s_artifact_lowpoly_lowpoly_modes as edit;
use semio_s_artifact_lowpoly_lowpoly_view::MESH_INTERACTION_DOMAIN;
use semio_plugin::artifact_app_laws::{close_fixture_result_page, take_fixture_result_page, close_registered_fixture_app, dispatch_fixture_action, meta, new_app_with_registry, render_registered_fixture_app, OriginalFixtureScope};
use semio_plugin::{App, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};

/// 🪪️ The one live instance every fixture app binds — a registry-backed app refuses typed
/// commands until it knows its instance (`interactive-job.live-instance`).
pub const INSTANCE: u32 = 1;

/// 🧪️ A registry-backed, instance-bound app that closes its stores on drop (the store drop witness
/// panics otherwise). Derefs to the framework app, so every `PluginApp` call reads as before.
/// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the paid app close.
pub struct LowpolyApp(pub VcsArtifactApp<EditorApp<LowpolyPlayApp>>, pub OriginalFixtureScope);

impl LowpolyApp {
    /// 🧹️ Closes the registered app through its exact retained close state machine under the scope's original caller; closing a closed app is a no-op.
    pub fn close_fixture(&mut self) {
        close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
    }
}

impl std::ops::Deref for LowpolyApp {
    type Target = VcsArtifactApp<EditorApp<LowpolyPlayApp>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for LowpolyApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for LowpolyApp {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.close_fixture();
        }
    }
}

/// 🧪️ `new_app_with_registry`/`assert_declared_actions_bridge_to_commands` (framework test context,
/// unchanged for this ticket) still take `fn() -> App` — `create_lowpoly_app` now returns
/// `AppDefinition` (contract §2.4). This tiny local wrapper is the documented bridge (pilot report
/// `📓️w2-cad-report.md` recipe step 7), not a framework fix owed by this packet.
pub fn lowpoly_manifest_for_tests() -> App {
    App { definition: create_lowpoly_app(), examples: Vec::new() }
}

semio_plugin::history_edit_acceptance_law!("lowpoly", LowpolyPlayApp, lowpoly_manifest_for_tests, "../..");

/// 🧪️ The registry-backed app every unit test builds on. It used to be the registry-less
/// `new_app`, which fails closed since lowpoly's 47 tools became `Migrated` with exact factories: an
/// empty registry has no migrated ids, so the tool-proof catalog rejects the first factory
/// (`interactive-job.catalog-authority`, 25 tests, ticket 26/08/29/LOWPOLY-END-TO-END, 2026-09-17).
pub async fn app() -> LowpolyApp {
    app_with_registry().await
}

/// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
pub async fn app_with_registry() -> LowpolyApp {
    let scope = OriginalFixtureScope::admit();
    let mut app = new_app_with_registry::<EditorApp<LowpolyPlayApp>>(lowpoly_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(INSTANCE).await;
    LowpolyApp(app, scope)
}

/// 🪟️ The Model window's view state — what the React shell stamps on every dispatch, and what the
/// window-scoped verbs (`setCamera`, the select toggles) key their config mutations off.
pub fn action_meta() -> semio_plugin::ActionMeta {
    let id = edit::windows::model::LOWPOLY_PLAY_WINDOW_MAIN;
    let mut action = meta("local");
    action.view_state = Some(std::sync::Arc::new(ViewModel { window_id: Some(id.into()), window_instances: vec![ViewWindowInstance { id: id.into(), window_kind_id: id.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }));
    action
}

/// 🎯️ Dispatches one typed command through the retained route and settles its typed operation, so
/// the snapshot a test reads next is the committed one.
pub async fn dispatch(app: &mut LowpolyApp, command: LowpolyCommand) -> InvocationResult {
    let verb = command.command_id().to_string();
    let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{verb} refused: {fault:?}"));
    settle(app, &verb).await;
    result
}

/// 🛠️ Dispatches an editor gesture using its app-wide active tool.
pub async fn dispatch_with_tool(app: &mut LowpolyApp, command: LowpolyCommand, tool: &str) -> InvocationResult {
    let verb = command.command_id().to_string();
    let mut meta = action_meta();
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_tool_id = Some(tool.into());
    let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{verb} refused: {fault:?}"));
    settle(app, &verb).await;
    result
}

/// 📥️ Decodes a named app command without submitting a window action.
pub fn decode_command(id: &str, args: &semio_framework_value::DslValue) -> LowpolyCommand {
    semio_s_artifact_lowpoly_lowpoly_commands_dispatch::args_bridge::command_from_action(id, Some(args)).unwrap_or_else(|fault| panic!("{id} decode refused: {fault:?}"))
}

/// 🎯️ Dispatches a public command through the mounted app registry and settles its operation.
pub async fn command(app: &mut LowpolyApp, id: &str, args: serde_json::Value) {
    let args = semio_framework_value::DslValue::from(&args);
    semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, id, Some(args), &action_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{id} refused: {fault:?}"));
    settle(app, id).await;
}

/// 🕹️ Dispatches one string action exactly as the React shell does (`handle_action` →
/// `command_from_action` → retained job → settle). Framework-reserved verbs (`interactionSelect`,
/// `undo`, `redo`) return an admission receipt; their tool job only lands through the reserved settle.
pub async fn act(app: &mut LowpolyApp, action: &str, args: serde_json::Value) {
    act_in_view(app, action, args, &action_meta()).await;
}

/// 🪟️ Routes a window action using the caller's current app tool and addressed view.
pub async fn act_in_view(app: &mut LowpolyApp, action: &str, args: serde_json::Value, meta: &semio_plugin::ActionMeta) {
    let args = semio_framework_value::DslValue::from(&args);
    let result = dispatch_fixture_action(&mut app.0, action, Some(args), meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action} refused: {fault:?}"));
    if matches!(action, "interactionSelect" | "interactionHover" | "undo" | "redo") {
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, result, app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} did not settle its reserved job: {fault:?}"));
    }
    settle(app, action).await;
}

/// 🚫️ Dispatches a command the app must REFUSE and returns the refusal's text — either the dispatch
/// itself faults, or the retained reducer publishes a fault page while the operation settles.
pub async fn dispatch_refused(app: &mut LowpolyApp, command: LowpolyCommand) -> String {
    let verb = command.command_id().to_string();
    if let Err(fault) = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await {
        return fault.primary.message().to_string();
    }
    settle_faults(app, &verb).await.into_iter().next().unwrap_or_else(|| panic!("{verb} was admitted and settled without a refusal"))
}

/// 📃️ Takes one published result page through the fixture's original caller, closes it and acknowledges its token.
pub fn take_result_page(app: &mut LowpolyApp) -> Option<(semio_plugin::app::TypedOperationResultLane, Vec<u8>)> {
    let grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
    let mut page = take_fixture_result_page(&mut app.0, INSTANCE, grant, app.1.cx()).expect("original result page turn")?;
    let taken = (page.lane, page.bytes().to_vec());
    let token = close_fixture_result_page(&mut page, grant, app.1.cx()).expect("close result page");
    assert!(app.acknowledge_typed_operation_result(token).expect("result ACK"), "result ACK rejected");
    Some(taken)
}

/// 🔁️ Settles an operation and returns its refusal, if any.
async fn settle_faults(app: &mut LowpolyApp, _action: &str) -> Vec<String> {
    match semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await {
        Ok(_) => Vec::new(),
        Err(fault) => vec![format!("{fault:?}")],
    }
}

/// 🔁️ Drives the shared mounted lifecycle and returns the number of published result pages.
pub async fn settle(app: &mut LowpolyApp, action: &str) -> usize {
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} settlement: {fault:?}"));
    receipt.lanes.len()
}

/// 🧾️ How many document mutations the session command log has recorded — the retained route
/// commits through the typed operation, so an `InvocationResult` no longer carries the mutation
/// and the log is what a test counts.
pub async fn committed_edits(app: &mut LowpolyApp) -> usize {
    app.0.history_snapshot().await.expect("history snapshot").upserts.iter().filter(|entry| entry.kind == "mutation" && entry.applied).count()
}

/// 🖼️ Renders one body and projects it to JSON through the fixture observer, which also retires the
/// paged children a serde projection cannot carry (`BuiltChildren requires retained page transport`).
pub async fn render(app: &mut LowpolyApp, body_key: &str) -> String {
    render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("rendered fixture observation and retirement")
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: picking is now the framework's
/// injected `interactionSelect` verb, dispatched against the "mesh" domain declared on this app.
/// `object_id`/`face_id` address the same row id the Document panel tree renders (see
/// `🧭️view/🦀️.rs`'s `🔖️MeshDomain` region).
pub async fn select_face(app: &mut LowpolyApp, object_id: &str, face_id: u32) {
    select(app, &[("face", &semio_s_artifact_lowpoly_lowpoly_view::document_target_row_id(object_id, "face", face_id))]).await;
}

/// 🕹️ A replace-merge pick of `targets` (`(granularity, row id)`) in the mesh domain.
pub async fn select(app: &mut LowpolyApp, targets: &[(&str, &str)]) {
    let targets: Vec<serde_json::Value> = targets.iter().map(|(granularity, id)| serde_json::json!({ "granularity": granularity, "id": id })).collect();
    act(app, "interactionSelect", serde_json::json!({ "domainId": MESH_INTERACTION_DOMAIN, "targets": serde_json::to_string(&targets).expect("targets"), "merge": "replace", "method": "pick" })).await;
}
