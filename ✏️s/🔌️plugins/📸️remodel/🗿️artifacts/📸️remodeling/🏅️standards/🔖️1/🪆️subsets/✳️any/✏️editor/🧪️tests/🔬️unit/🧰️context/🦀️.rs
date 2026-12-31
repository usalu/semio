use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::{analyze, capture, model};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::*;
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, new_app_with_registry, settle_registered_typed_operation, FixtureDownload};
use semio_plugin::{App, Effect, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};

/// ✏️ `RemodelingPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
/// `ArtifactApp` — `EditorApp<RemodelingPlayApp>` (SDK adapter, contract §2.1) is the real
/// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way
/// `PluginBuilder::editor::<RemodelingPlayApp>` builds it. The newtype is self-closing: every
/// registry-backed app owns Stores that must retire through the bounded close protocol before drop
/// (`store drop witness`), so `Drop` runs `close_registered_fixture_app` for every test that returns
/// early — a test that panics leaves the witness alone so the first failure stays the one reported.
/// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
pub struct RemodelingApp(pub VcsArtifactApp<EditorApp<RemodelingPlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for RemodelingApp {
    type Target = VcsArtifactApp<EditorApp<RemodelingPlayApp>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for RemodelingApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for RemodelingApp {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
        }
    }
}

/// ✏️ Adapts `create_remodeling_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
/// examples }` shape `artifact_app_laws::assert_declared_actions_bridge_to_commands`/
/// `context::new_app_with_registry` still expect — framework test context gap, not modifiable here
/// (`🧰️framework/**` is outside this packet's lease).
pub fn remodeling_app_manifest_for_tests() -> App {
    App { definition: create_remodeling_app(), examples: Vec::new() }
}

semio_plugin::history_edit_acceptance_law!("remodel", RemodelingPlayApp, remodeling_app_manifest_for_tests, "../..");

/// 📥️ Imports `n` checker frames as one new image-sequence stream via `ImportFramePayload`, mirroring
/// exactly what a real `importFrames` → `RequestFileOpen.multiple` re-dispatch loop sends. Shared with
/// `🎮️commands/🏗️run-reconstruction`'s own tests, which need real decodable frames to run a pipeline on.
pub async fn verify_import_checker_stream(app: &mut RemodelingApp, n: u32) {
    for index in 0..n {
        dispatch(app, RemodelingCommand::ImportFramePayload(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_frame_payload::ImportFramePayload { payload: semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::checker_data_url(24, 24, 3).await, name: format!("frame-{index}.png"), index, total: n })).await;
    }
}

/// 🧪️ The ONE app shape every test uses: wired to the real manifest registry with a bound instance
/// id, exactly what the plugin host mounts. A registry-less `new_app` cannot admit the bounded tool
/// proofs any more (`interactive-job.catalog-authority … migrated={}`), so there is no "bare" variant.
/// The RUNTIME side stays async (`ArtifactApp`/`VcsArtifactApp` are async traits, unlike the
/// AUTHORING `ArtifactEditor` this crate implements), so every harness entry point awaits.
pub async fn app() -> RemodelingApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = new_app_with_registry::<EditorApp<RemodelingPlayApp>>(remodeling_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(meta("local").instance_id).await;
    RemodelingApp(app, scope)
}

/// 🧪️ Same as [`app`] — kept as the name the older tests spell.
pub async fn app_with_registry() -> RemodelingApp {
    app().await
}

/// 🧾️ A settled dispatch: the immediate answer plus the store lanes the retained publication
/// actually wrote (a mounted app publishes AFTER answering, so `result.mutations` is always empty —
/// read `edited_document()`/`lanes` and the snapshot instead).
pub struct Dispatched {
    pub result: InvocationResult,
    pub lanes: Vec<TypedOperationResultLane>,
    pub downloads: Vec<FixtureDownload>,
}

impl Dispatched {
    /// 📝️ Whether the settled publication wrote the document lane.
    pub fn edited_document(&self) -> bool {
        self.lanes.contains(&TypedOperationResultLane::Artifact)
    }

    /// 👁️ Whether the settled publication wrote exactly one window-config lane and no document lane.
    pub fn edited_only_window_config(&self) -> bool {
        self.lanes.iter().filter(|lane| **lane == TypedOperationResultLane::WindowConfig).count() == 1 && !self.edited_document()
    }
}

impl std::ops::Deref for Dispatched {
    type Target = InvocationResult;
    fn deref(&self) -> &Self::Target {
        &self.result
    }
}

/// 🔁️ A mounted app answers before its retained typed operation has published: drive it home the
/// way the plugin host's continuation does, fold the settled receipt's effects into the answer and
/// apply any `LoadDocument` the way the host would. A faulted publication is a test failure.
/// 🪟️ The one window instance every view verb dispatches from and every window body renders in —
/// window configs are keyed per instance, so a `SetReportTable` dispatched here is only visible to a
/// render addressed at the same instance.
pub fn test_window(window_kind_id: &str) -> ViewModel {
    ViewModel {
        window_id: Some("remodeling-test-window".into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "remodeling-test-window".into(), window_kind_id: window_kind_id.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

pub async fn dispatch(app: &mut RemodelingApp, command: RemodelingCommand) -> Dispatched {
    let window_kind = match &command {
        RemodelingCommand::SetCamera(_) | RemodelingCommand::SetLayerVisibility(_) | RemodelingCommand::SetMeshEdit(_) | RemodelingCommand::FaceSelection(_) | RemodelingCommand::WorldPointerDown(_) | RemodelingCommand::WorldPointerMove(_) | RemodelingCommand::WorldPointerUp(_) | RemodelingCommand::SetDisplayMode(_) | RemodelingCommand::PickCamera(_) | RemodelingCommand::PreviousCamera(_) | RemodelingCommand::NextCamera(_) | RemodelingCommand::ViewCamera(_) | RemodelingCommand::SetInspection(_) | RemodelingCommand::ExportQcReport(_) => Some(model::windows::model::REMODELING_PLAY_WINDOW_MAIN),
        RemodelingCommand::SetFrameCursor(_) | RemodelingCommand::PlayFrames(_) => Some(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES),
        RemodelingCommand::SetReportTable(_) => Some(analyze::windows::report::REMODELING_PLAY_WINDOW_REPORT),
        RemodelingCommand::ImportFramePayload(_) | RemodelingCommand::ImportVideoFramePayload(_) | RemodelingCommand::ImportVideoDone(_) | RemodelingCommand::ImportAbort(_) => Some(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES),
        _ => None,
    };
    let view_state = window_kind.map(|kind| std::sync::Arc::new(test_window(kind)));
    let command_id = command.command_id();
    let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &semio_plugin::ActionMeta { view_state, ..meta("local") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{command_id}: {fault:?}"));
    let settled = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{command_id}: settle: {fault:?}"));
    result.requested_effects.extend(settled.effects);
    semio_plugin::artifact_app_laws::load_published_documents(&mut app.0, &result.requested_effects, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
        .await.expect("test host applies published document loads");
    Dispatched { result, lanes: settled.lanes, downloads: settled.downloads }
}

/// 🖼️ The rendered tree as its JSON projection text (every label, description and surface field) —
/// `ComponentTree`'s own `Debug` prints a `BuiltChildren` as its LENGTH only, so a body assertion
/// against it never sees a nested row (every windowed section's rows are nested).
pub async fn render(app: &mut RemodelingApp, body_key: &str) -> String {
    render_json(app, body_key).await.to_string()
}

/// 🪟️ [`render`] addressed at the test window instance of `window_kind_id` — the render that sees the
/// window config a view verb dispatched through [`dispatch`] wrote.
pub async fn render_in_window(app: &mut RemodelingApp, body_key: &str, window_kind_id: &str) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &test_window(window_kind_id), app.1.cx()).await.unwrap_or_else(|fault| panic!("render {body_key}: {fault:?}"))
}

/// 🪧️ The rendered tree as its JSON projection, with the projected tree retired.
pub async fn render_json(app: &mut RemodelingApp, body_key: &str) -> serde_json::Value {
    serde_json::from_str(&semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.unwrap_or_else(|fault| panic!("render {body_key}: {fault:?}"))).expect("projection parses")
}

/// 👥️ The reconstruction run as the framework ledger summarizes it.
pub fn run_presence(app: &RemodelingApp) -> Option<protocol::PresenceToolRun> {
    app.tool_run_presence()
}

/// ⏯️ Dispatches one framework tool-run action and answers its output.
pub async fn run_action(app: &mut RemodelingApp, action: &str, arguments: Vec<(String, semio_plugin::DslValue)>) -> semio_plugin::DslValue {
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(semio_plugin::DslValue::Object(arguments)), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}")).output
}

/// ▶️ Starts the reconstruction tool run.
pub async fn start_reconstruction(app: &mut RemodelingApp) {
    let output = run_action(app, semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, vec![("toolId".into(), semio_plugin::DslValue::String(model::tools::reconstruction::TOOL_ID.into()))]).await;
    assert_eq!(output.get("toolRun").and_then(semio_plugin::DslValue::as_str), Some("spawnJob"), "the framework starts the reconstruction run");
}

/// 🪪️ The `{runId, generation}` the framework run panel's buttons carry now.
pub async fn run_arguments(app: &mut RemodelingApp) -> Vec<(String, semio_plugin::DslValue)> {
    fn find(value: &serde_json::Value) -> Option<(String, u64)> {
        if let Some(object) = value.as_object() {
            if let (Some(run), Some(generation)) = (object.get("runId"), object.get("generation")) {
                let run = run.as_str().map(str::to_string).or_else(|| run.get("text").and_then(serde_json::Value::as_str).map(str::to_string)).or_else(|| run.as_u64().map(|value| value.to_string()))?;
                let generation = generation.as_u64().or_else(|| generation.as_f64().map(|value| value as u64)).or_else(|| generation.get("number").and_then(serde_json::Value::as_f64).map(|value| value as u64))?;
                return Some((run, generation));
            }
            return object.values().find_map(find);
        }
        value.as_array()?.iter().find_map(find)
    }
    let panel = render_json(app, semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await;
    let (run, generation) = find(&panel).unwrap_or_else(|| panic!("the run panel carries run arguments: {panel}"));
    vec![("runId".into(), semio_plugin::DslValue::String(run)), ("generation".into(), semio_plugin::DslValue::String(generation.to_string()))]
}

/// 🖥️ One plugin-host turn, exactly as the host drives it: one maintenance grant, one publication
/// turn, every presented result page acknowledged, every outbox drained. Every tool-run action the
/// run hands the shell is dispatched back, the way the shell answers its own port.
pub async fn host_turn(app: &mut RemodelingApp) {
    semio_plugin::artifact_app_laws::fixture_next_host_turn(app.1.cx()).expect("fresh original host turn");
    let stock = semio_plugin::artifact_app_laws::OriginalFixtureCaller::event_stock();
    if app.1.cx().original_total_retained_grant().maximum_copy_bytes <= stock.maximum_copy_bytes / 4 {
        semio_plugin::artifact_app_laws::fixture_succeed_event_stock(app.1.cx(), stock).expect("successor host event stock");
        semio_plugin::artifact_app_laws::fixture_next_host_turn(app.1.cx()).expect("funded original host turn");
    }
    let meta = meta("local");
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut receipts = Vec::new();
    semio_plugin::artifact_app_laws::retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("original host receipts");
    app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintenance grant");
    semio_plugin::artifact_app_laws::retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("original maintenance receipts");
    semio_plugin::artifact_app_laws::fixture_next_host_turn(app.1.cx()).expect("fresh original publication grant");
    let publication_grant = app.1.cx().retained_grant().restricted_by(policy.preparation);
    semio_plugin::artifact_app_laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), publication_grant).expect("original publication turn");
    app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("driver turn faulted: {fault:?}"));
    semio_plugin::artifact_app_laws::retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("original publication receipts");
    semio_plugin::artifact_app_laws::fixture_next_host_turn(app.1.cx()).expect("fresh original page turn");
    while let Some(mut page) = semio_plugin::artifact_app_laws::take_fixture_result_page(&mut app.0, meta.instance_id, policy.preparation, app.1.cx()).expect("result page") {
        assert!(page.lane != TypedOperationResultLane::Fault, "typed operation fault: {}", String::from_utf8_lossy(page.bytes()));
        let token = semio_plugin::artifact_app_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("close result page");
        assert!(app.acknowledge_typed_operation_result(token).expect("result ACK"), "the exact result ACK is admitted");
    }
    let mut effects = app.0.pending_effects(None, app.1.cx()).await.expect("pending effects").unwrap_or_default();
    while let Some(effect) = app.take_typed_operation_effect() {
        effects.push(effect);
    }
    while app.take_typed_operation_event().is_some() {}
    while app.take_typed_operation_ui_scope().is_some() {}
    while app.take_typed_operation_completion().await.expect("completion").is_some() {}
    while app.take_local_interaction_query_reply().is_some() {}
    for effect in effects {
        if let Effect::DispatchAction { action, args, .. } = effect {
            if semio_plugin::is_tool_run_action_id(&action) {
                Box::pin(semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, &action, args.clone(), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
            }
        }
    }
}

/// 📥️ Host turns until no typed operation is pending, bounded so a wedged operation fails loudly.
pub async fn settle(app: &mut RemodelingApp, what: &str) {
    for _ in 0..100_000 {
        if !app.has_pending_typed_operations() {
            return;
        }
        host_turn(app).await;
    }
    panic!("{what} never retired its typed operations");
}

/// 🩺️ Which tool-run owner holds the driver: a retirement that releases nothing keeps every run undriven.
fn tool_run_frontier(app: &RemodelingApp) -> String {
    let runs = &app.0.tool_runs;
    let finalize = runs.entries.first().and_then(|entry| entry.finalize.as_ref());
    format!(
        "retirement demand {:?}, jobs {}, publications {}, snapshots {} busy {}, discarded {}, members {}, receipt {}, finalize {:?}, publication {:?}",
        runs.retirement_demands(&app.0.stores.store, 1 << 20),
        runs.retired_jobs.len(),
        runs.retired_publications.len(),
        runs.retired_snapshots.len(),
        runs.snapshot_retirement.is_some(),
        runs.discarded.len(),
        runs.retired_members.len(),
        runs.has_original_receipt(),
        finalize.map(|finalize| finalize.phase),
        finalize.and_then(|finalize| finalize.publication.as_ref()).map(|publication| (publication.phase(), publication.progress(), publication.outbound, publication.fault())),
    )
}

/// 🔁️ Host turns until the run satisfies `done` and rests outside a transitional state.
pub async fn pump_run(app: &mut RemodelingApp, what: &str, mut done: impl FnMut(&protocol::PresenceToolRun) -> bool) -> protocol::PresenceToolRun {
    let idle_limit = semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_idle_turns();
    let trace_stall = std::env::var_os("SEMIO_REMODEL_ORBIT_RECEIVING_TRACE").is_some();
    let mut idle = 0usize;
    let mut idle_work = 0u128;
    let mut midpoint_domain = String::new();
    let mut frontier: Option<Vec<u64>> = None;
    for turn in 0..50_000_000u64 {
        let before = run_presence(app);
        if let Some(run) = before.as_ref().filter(|run| done(run)) {
            if !app.has_pending_typed_operations() || !matches!(run.state.wire_name(), "starting" | "finalizing" | "aborting") {
                return run.clone();
            }
        }
        if idle == 0 { idle_work = app.1.cx().original_work_units_spent(); }
        let trace_turn = trace_stall && idle == idle_limit.saturating_sub(1);
        if trace_turn { semio_framework_job::set_runtime_diagnostics(true); }
        host_turn(app).await;
        if trace_turn { semio_framework_job::set_runtime_diagnostics(false); }
        let after = run_presence(app);
        if before == after {
            idle += 1;
            if turn % 64 == 0 {
                let diagnostic = app.0.typed_operation_diagnostic();
                let next = diagnostic.split("run_frontier=").nth(1).and_then(|part| part.split_whitespace().next()).and_then(|part| part.split(':').map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok()).filter(|parts| parts.len() >= 9);
                if matches!((&frontier, &next), (Some(previous), Some(current)) if current > previous) { idle = 0; frontier = next; }
                else if frontier.is_none() { frontier = next; }
            }
        } else { idle = 0; frontier = None; }
        if idle == idle_limit / 2 { let diagnostic = app.0.typed_operation_diagnostic(); midpoint_domain = diagnostic.split("run_domain=").nth(1).and_then(|part| part.split(" | ").next()).unwrap_or_default().to_owned(); }
        assert!(idle < idle_limit, "{what} made no published progress for {idle} host turns; midpoint domain {midpoint_domain}; run {after:?}; fuel {}; work during idle {}; grant {:?}; stock {:?}; publication branches {:?}; {}; {}", app.1.cx().fuel_remaining(), app.1.cx().original_work_units_spent().saturating_sub(idle_work), app.1.cx().retained_grant(), app.1.cx().original_total_retained_grant(), semio_plugin::artifact_app_laws::take_batch_branch_costs(), tool_run_frontier(app), app.0.typed_operation_diagnostic());
    }
    panic!("{what} never settled; run {:?}", run_presence(app));
}

/// 🚪️ Closes a registry-backed fixture app through its bounded close protocol — `Drop` does the same,
/// this only names the moment a test closes on purpose.
pub fn close(app: RemodelingApp) {
    drop(app);
}

/// 🧾️ Everything durable a run may only change by finalizing: document pack and history.
pub async fn durable(app: &mut RemodelingApp) -> (Vec<u8>, Vec<u8>, String) {
    let pack = app.document_pack().await.expect("document pack");
    (pack.pack, pack.spr, format!("{:?}", app.history_snapshot().await.expect("history")))
}
