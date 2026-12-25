//! 🧪️ The registered generation2d editor app fixture every editor route law drives: construction, dispatch, render and the retirement of the owners a law opens.
use semio_s_artifact_procedural_2d_mode_edit::windows::flow as flow_window;
use semio_s_artifact_procedural_2d_mode_edit::windows::preview as edit_preview;
use semio_s_artifact_procedural_2d_mode_edit as edit;
use semio_s_artifact_procedural_2d_mode_generate::windows::{generations, preview as generate_preview};
use semio_s_artifact_procedural_2d_mode_generate as generate;
use semio_s_artifact_procedural_2d_editor_panels::document;
use semio_os_flow::FlowEvalSession;
use semio_plugin::ArtifactView;
use semio_plugin::Effect;
use semio_plugin::Fault;
use semio_s_artifact_procedural_2d_editor::*;
use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
use semio_plugin::{App, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};

/// 🪄️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the app's paid close.
pub struct Generation2dApp(pub VcsArtifactApp<EditorApp<Generation2dPlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for Generation2dApp {
    type Target = VcsArtifactApp<EditorApp<Generation2dPlayApp>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Generation2dApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// 🧪️ The ONE app fixture. This app publishes `bounded_first_step_tool_proofs!` factories, so the
/// registryless `context::new_app` cannot satisfy the framework's tool-proof catalog: `migrated_tool_ids`
/// reads an EMPTY `AppActionRegistry` while the generated catalog lists all 21 rows, and every bounded
/// proof is rejected with `interactive-job.catalog-authority` before the app is even constructed. Every
/// fixture therefore goes through the registry variant, exactly as the `🧊️generation3d` sibling does
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.3).
pub async fn app() -> Generation2dApp {
    app_with_registry().await
}

pub async fn app_with_registry() -> Generation2dApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = new_app_with_registry::<EditorApp<Generation2dPlayApp>>(generation2d_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(1).await;
    Generation2dApp(app, scope)
}

/// 📸️ `PluginApp::snapshot` hands back an OWNED projection whose `fixture.layout` is a live
/// `OrderedMap` root — the bundled 2d default document carries layout entries, so a bare
/// `app.snapshot().expect(..)` temporary panics on drop. Every read goes through this closing read.
pub fn snapshot_read(app: &Generation2dApp) -> semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead {
    snapshot_read_of(&app.0)
}

/// 📸️ The same closing read over the bare registered app a framework law probes.
pub fn snapshot_read_of(app: &VcsArtifactApp<EditorApp<Generation2dPlayApp>>) -> semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead {
    semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead::new(app.snapshot().expect("Generation2d fixture app snapshot"))
}

/// 🕹️ Dispatch AND settle. Every generation2d action is `InteractiveJobClassification::Migrated`, so
/// `dispatch_typed` only ENQUEUES a retained job — the document, config and transient lanes are
/// published when the host drives the ladder. `settle_registered_typed_operation` is that host loop.
pub async fn dispatch(app: &mut Generation2dApp, command: Generation2dCommand) -> InvocationResult {
    let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("Generation2d dispatched operation settles");
    result
}

/// 🧹️ Walks the fixture app to its terminal-empty ownership witness — a registered app owns an
/// `ArtifactStore` and a fixed owner registry, both of which reject a bare drop.
pub fn close(mut app: Generation2dApp) {
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}


/// 🎯️ Selects `ids` in the framework-owned `graph` domain — the twin of generation3d's helper.
/// `interactionSelect` applies in its dispatch turn (no job); the settle only drains any publication
/// the dispatch admitted before a selection-fed read (context menu, delete).
pub async fn select_graph(app: &mut Generation2dApp, granularity: &str, ids: &[&str]) -> InvocationResult {
    let targets: Vec<semio_plugin::InteractionTarget> = ids.iter().map(|id| semio_plugin::InteractionTarget { granularity: granularity.into(), id: (*id).into() }).collect();
    let targets_json = serde_json::to_string(&targets).expect("selection targets");
    let args: semio_framework_value::DslValue = serde_json::json!({ "domainId": semio_s_artifact_procedural_2d_model::GENERATION2D_INTERACTION_DOMAIN, "targets": targets_json, "merge": "replace", "method": "pick" }).into();
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(args.clone()), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("interaction selection admitted");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("interaction selection settles its reserved tool job")
}

pub async fn render(app: &mut Generation2dApp, body_key: &str) -> String {
    render_with_view(app, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await
}

/// 🌍️ The localized twin of [`render`] — labels resolve off `ViewModel::locale`, so a translation
/// law has to hand the renderer the locale it is asserting.
pub async fn render_with_view(app: &mut Generation2dApp, body_key: &str, view_state: &ViewModel) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, view_state, app.1.cx()).await.expect("render json")
}

/// ✏️ Adapts `create_generation2d_app`'s `AppDefinition` (contract §2.4) into the `App {
/// definition, examples }` shape `context::assert_declared_actions_bridge_to_commands` still
/// expects — framework test context gap, not modifiable here (`🧰️framework/**` is outside this
/// packet's lease).
pub fn generation2d_manifest_for_tests() -> App {
    App { definition: create_generation2d_app(), examples: Vec::new() }
}

semio_plugin::history_edit_acceptance_law!("procedural", Generation2dPlayApp, generation2d_manifest_for_tests, "../../..");

/// 🧹️ `FlowEvalSession` rejects a live drop, so a test that owns one must walk it across the close
/// boundary itself — the same `begin_close` + granted `close_step` loop
/// `Generation2dInstanceOperationOwner::maintenance_step` runs in production.
pub fn retire_flow_eval_session(mut session: FlowEvalSession) {
    close_flow_session(&mut session);
}

/// 🏛️ The edit layout's shell roster — flow window current, edit preview attached — and the preview's own view.
pub fn edit_shell_views() -> (ViewModel, ViewModel) {
    let roster = vec![
        semio_framework::ViewWindowInstance { id: "flow-1".into(), window_kind_id: flow_window::GENERATION2D_PLAY_WINDOW_MAIN.into() },
        semio_framework::ViewWindowInstance { id: "preview-1".into(), window_kind_id: edit_preview::GENERATION2D_PLAY_WINDOW_PREVIEW.into() },
    ];
    let view = ViewModel { window_instances: roster, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    (view.for_window_instance("flow-1").expect("flow window instance"), view.for_window_instance("preview-1").expect("preview window instance"))
}

/// 🏛️ The generate layout's shell roster with TWO generate previews — generations window current —
/// and each preview's own view.
pub fn generate_shell_views() -> (ViewModel, Vec<ViewModel>) {
    let roster = vec![
        semio_framework::ViewWindowInstance { id: "generations-1".into(), window_kind_id: generations::GENERATION2D_PLAY_WINDOW_GENERATIONS.into() },
        semio_framework::ViewWindowInstance { id: "preview-a".into(), window_kind_id: generate_preview::GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW.into() },
        semio_framework::ViewWindowInstance { id: "preview-b".into(), window_kind_id: generate_preview::GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW.into() },
    ];
    let view = ViewModel { window_instances: roster, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    (view.for_window_instance("generations-1").expect("generations window instance"), ["preview-a", "preview-b"].iter().map(|id| view.for_window_instance(id).expect("generate preview window instance")).collect())
}

/// 🧾️ What one driven `previewEval` run did: its hops and their windows, the run actions fed back and
/// the state it rests in.
#[derive(Clone, Debug, Default)]
pub struct PreviewRunReceipt {
    pub hops: usize,
    pub hop_windows: Vec<String>,
    pub run_actions: Vec<String>,
    pub state: Option<String>,
}

/// 🚦️ The framework run actions an effect list carries.
pub fn run_actions(effects: &[semio_plugin::Effect]) -> Vec<String> {
    effects.iter().filter_map(|effect| match effect {
        semio_plugin::Effect::DispatchAction { action, .. } if semio_plugin::is_tool_run_action_id(action) => Some(action.clone()),
        _ => None,
    }).collect()
}

/// 🔁️ The served `previewEval` loop, nothing hand-addressed: `pending_effects` off the shell roster,
/// every run action fed back through `PluginApp::handle_action`, every hop the run's port hands the
/// host redispatched as the typed command the shell sends. The demo operators are uncontributed in a
/// test binary, so no hop parks an extension invocation. Stops once nothing is owed or pending and
/// the run rests. `action_meta` names the shell view the roster is read off and the bound instance.
pub async fn drive_preview_run(app: &mut Generation2dApp, action_meta: &semio_plugin::ActionMeta, initial: &[semio_plugin::Effect]) -> PreviewRunReceipt {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
    use semio_plugin::artifact_app_laws::settle_registered_typed_operation;
    let shell_view = action_meta.view_state.as_ref();
    let mut receipt = PreviewRunReceipt::default();
    let mut effects: Vec<semio_plugin::Effect> = initial.to_vec();
    for _ in 0..100_000 {
        let poll = Box::pin(app.0.pending_effects(shell_view.map(|view| &**view), app.1.cx())).await.expect("pending preview effects");
        let poll_ready = poll.is_some();
        effects.extend(poll.unwrap_or_default());
        if app.has_pending_typed_operations() {
            effects.extend(Box::pin(settle_registered_typed_operation(&mut app.0, action_meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).await.expect("the run's driver turns settle").effects);
        }
        let dispatches: Vec<(String, Option<semio_framework_value::DslValue>)> = std::mem::take(&mut effects).into_iter().filter_map(|effect| match effect {
            semio_plugin::Effect::DispatchAction { action, args, .. } => Some((action, args)),
            _ => None,
        }).collect();
        receipt.state = app.tool_run_presence().map(|presence| presence.state.wire_name().to_string());
        if poll_ready && dispatches.is_empty() && !app.has_pending_typed_operations() && receipt.state.as_deref().is_none_or(|state| matches!(state, "complete" | "aborted" | "faulted" | "finalized")) {
            return receipt;
        }
        for (action, args) in dispatches {
            if semio_plugin::is_tool_run_action_id(&action) {
                receipt.run_actions.push(action.clone());
                Box::pin(semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, &action, args.clone(), action_meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).await.unwrap_or_else(|fault| panic!("{action} dispatch: {fault:?}"));
                continue;
            }
            if action == "flowEvalTick" {
                receipt.hops += 1;
                receipt.hop_windows.push(args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string());
            }
            let arguments = match args.as_ref() {
                Some(semio_framework_value::DslValue::Object(entries)) => entries.iter().cloned().collect(),
                _ => std::collections::BTreeMap::new(),
            };
            let app_id = app.app_id().await.to_string();
            let invocation = CommandInvocation { address: CommandAddress { owner: CommandOwnerAddress::App { plugin_id: String::new(), app_id }, command_id: action.clone() }, arguments };
            Box::pin(semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &invocation.address, Some(semio_framework_value::DslValue::object(invocation.arguments.iter().map(|(name, value)| (name.clone(), value.clone())))), None, action_meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).await.unwrap_or_else(|fault| panic!("the shell redispatches the run's {action} hop: {fault:?}"));
            let hop = Box::pin(settle_registered_typed_operation(&mut app.0, action_meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).await.expect("retained publication");
            assert!(!hop.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Fault), "the run's {action} hop faulted: args={args:?}");
            effects.extend(hop.effects);
        }
    }
    panic!("the previewEval run did not settle within 100 000 host turns; last state {:?}", receipt.state);
}

/// 📜️ The empty `HistoryView` a command-handler unit test hands `ArtifactView::new` — built here once
/// because `HistoryView` (`🧰️framework/…/🔌️plugin/🦀️.rs`) derives no `Default`.
pub fn empty_history_view() -> semio_plugin::HistoryView {
    semio_plugin::HistoryView {
        columns: Vec::new(),
        can_undo: false,
        can_redo: false,
        active_alternative_id: None, alternatives: Vec::new(),
        current_checkpoint_id: None,
        commands: Vec::new(),
        command_filter: semio_plugin::app::HistoryCommandFilter::default(),
    }
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<Generation2dPlayApp>>(create_generation2d_app).await;
}
