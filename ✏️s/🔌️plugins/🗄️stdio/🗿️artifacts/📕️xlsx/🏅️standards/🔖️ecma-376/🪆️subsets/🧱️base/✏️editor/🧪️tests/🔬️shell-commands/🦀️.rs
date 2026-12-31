//! 🧪️ The Base XLSX editor completes its worksheet lifecycle commands through the real plugin runtime exactly as the browser shell drives them.

use semio_plugin::{artifact_app_laws as laws, kernel::{self, CommandBatch, CommandBatchDriver, CommandBatchProgress, CommandEnvelope, CommandEnvelopeSet, Effect, Event, MessageEndpoint, PluginInstanceId}, PluginApp as _};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{create_xlsx_editor, XlsxEditor, XLSX_CONTROLLER_ID};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;

type ShardApp = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<XlsxEditor>>;
type Runtime = semio_plugin::plugin_runtime::PluginRuntime<ShardApp>;

/// ⛽️ The fuel one shard turn grants in the browser.
const SHARD_TURN_FUEL: u64 = 50_000_000;
/// 🔢️ Host turns one shell command may spend until its ingress completed and its typed operation settled.
const COMMAND_TURN_LIMIT: usize = 256;
/// 🔢️ Host turns one pressed control may spend: its intent is captured and converted one retained step per turn before its operation starts.
const INTENT_TURN_LIMIT: usize = 8_192;

/// 🔄️ One reactor turn exactly as a shard grants it: the caller's context renewed with the shard's fuel and the interactive grant, one optional event and one optional command page.
async fn shard_turn(runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut laws::OriginalFixtureScope, event: &mut Option<Event>, page: &mut Option<(kernel::CommandPageCursor, kernel::FixedCommandPage)>) -> kernel::TurnResult {
    let grant = scope.cx().original_turn_ceiling().0;
    shard_turn_with_grant(runtime, turn_state, scope, event, page, grant).await
}

/// 🎟️ Renews the original caller stock independently of the mounted owner's phase budget.
async fn shard_turn_with_grant(
    runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>,
    scope: &mut laws::OriginalFixtureScope, event: &mut Option<Event>,
    page: &mut Option<(kernel::CommandPageCursor, kernel::FixedCommandPage)>,
    grant: semio_plugin::app::RetainedCloneGrant,
) -> kernel::TurnResult {
    laws::fixture_renew_turn(scope.cx(), SHARD_TURN_FUEL, grant).expect("the turn renews");
    let input = kernel::RetainedTurnInput { operation: scope.cx().operation().0, generation: scope.cx().generation().0, epoch: 1, work: kernel::OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: u64::MAX, fuel: SHARD_TURN_FUEL }, grant: scope.cx().retained_grant() };
    let budget = kernel::Budget::from_retained(input, 64, 64, 1 << 20, 8);
    semio_plugin::reactor_turn_laws::poll_kernel(runtime, turn_state, event, page, None, budget, &mut laws::fixture_identity(), scope.cx()).await.unwrap_or_else(|failure| panic!("shard reactor turn: {failure:?}"))
}

/// 🐚️ The acknowledgement the shell posts back for one typed-operation result page: the ack magic followed by the page's own token, `None` for any other message.
fn shell_ack_of(payload: &[u8]) -> Option<Vec<u8>> {
    const PAGE: &[u8] = b"semio.typed-operation-page.v1\0";
    const ACK: &[u8] = b"semio.typed-operation-ack.v1\0";
    let token = payload.strip_prefix(PAGE)?.get(..25)?;
    Some([ACK, token].concat())
}

/// 🚪️ Opens one instance through the real lifecycle (`InstanceOpen`, `Captured`, acknowledgement) like the shell's `createApp`.
async fn shard_open_instance(runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut laws::OriginalFixtureScope, instance: u32, app_id: &str) -> kernel::ActorInstanceLifetime {
    use kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, ActorInstanceOpenPurpose, ActorInstanceOpenRequest, AppInstanceId};
    let mut event = Some(Event::InstanceOpen { purpose: ActorInstanceOpenPurpose::Ordinary, request: ActorInstanceOpenRequest { activation_generation: 41, instance_id: instance, request_sequence: 8 }, app_id: AppInstanceId(app_id.into()), actor: semio_os_kernel::LOCAL_ACTOR_ID.into(), config: Vec::new(), assets: Vec::new(), capabilities: Vec::new(), quotas: Default::default() });
    let mut captured = None;
    for _ in 0..4_096 {
        let result = shard_turn(runtime, turn_state, scope, &mut event, &mut None).await;
        if let Some(receipt) = result.lifecycle_receipt { captured = Some(receipt); break }
    }
    let receipt = captured.expect("the instance publishes its Captured receipt");
    let Receipt::Captured { lifetime, .. } = receipt else { panic!("open must publish Captured, got {receipt:?}") };
    let mut ack = Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt }));
    shard_turn(runtime, turn_state, scope, &mut ack, &mut None).await;
    lifetime
}

/// 🧹️ Closes the instance through the lifecycle until the owner is gone.
async fn shard_close_instance(
    runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>,
    scope: &mut laws::OriginalFixtureScope, lifetime: kernel::ActorInstanceLifetime, source_release: Option<usize>,
) {
    use kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt};
    let mut grant = scope.cx().original_turn_ceiling().0;
    let _source_limit = source_release.map(|release| {
        grant.maximum_release_bytes = release;
        laws::arm_host_turn_grant(grant)
    });
    let mut pending = std::collections::VecDeque::from([Event::InstanceClose(ActorInstanceCloseRequest { lifetime, request_sequence: 9 })]);
    let mut retired = None;
    for _ in 0..16_384 {
        let mut event = pending.pop_front();
        let result = shard_turn_with_grant(runtime, turn_state, scope, &mut event, &mut None, grant).await;
        if let Some(unconsumed) = event { pending.push_front(unconsumed) }
        if let Some(receipt) = result.ui_patch_receipt { for patch in result.ui_patches.iter() { pending.push_back(Event::PatchAck { receipt, surface: patch.surface.as_ref().to_string(), revision: patch.revision.0 }) } }
        match result.lifecycle_receipt {
            Some(receipt @ Receipt::Retired { .. }) => { retired = Some(receipt); break }
            Some(receipt) => pending.push_back(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt })),
            None => {}
        }
    }
    let retired = retired.expect("the instance retires");
    for _ in 0..8 {
        let mut event = Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: retired }));
        shard_turn_with_grant(runtime, turn_state, scope, &mut event, &mut None, grant).await;
        if runtime.guest_lifetimes.borrow().get(lifetime.instance_id).is_none() { return }
    }
    panic!("the shell's retirement acknowledgement must remove the instance lifetime");
}

/// 🐚️ The shell's side of one instance: the events it posts back (acknowledgements of pages and patches) and the effects it received.
struct Shell { instance: u32, events: std::collections::VecDeque<Event>, effects: Vec<Effect>, last: String, published: Vec<String>, revisions: std::collections::BTreeMap<String, u64>, idle: bool }

impl Shell {
    async fn turn(&mut self, runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut laws::OriginalFixtureScope, page: &mut Option<(kernel::CommandPageCursor, kernel::FixedCommandPage)>) -> kernel::CommandIngressStatus {
        let mut event = self.events.pop_front();
        let mut result = shard_turn(runtime, turn_state, scope, &mut event, page).await;
        if let Some(event) = event { self.events.push_front(event) }
        if let Some(receipt) = result.ui_patch_receipt { for patch in result.ui_patches.iter() { self.published.push(patch.surface.as_ref().to_string()); self.revisions.insert(patch.surface.as_ref().to_string(), patch.revision.0); self.events.push_back(Event::PatchAck { receipt, surface: patch.surface.as_ref().to_string(), revision: patch.revision.0 }) } }
        for effect in std::mem::take(&mut result.effects) {
            match effect {
                Effect::SendMessage { target: MessageEndpoint::Shell { .. }, ref payload  , .. } if shell_ack_of(payload).is_some() => {
                    let payload = shell_ack_of(payload).expect("typed-operation page");
                    self.events.push_back(Event::Message { source: MessageEndpoint::Shell { instance: PluginInstanceId(self.instance.to_string()) }, payload });
                }
                Effect::SpawnJob { job, kind, input, .. } if kind == kernel::FRAMEWORK_RESERVED_JOB_KIND => {
                    let (output, _) = semio_plugin_reactor_jobs::reserved::drive_framework_reserved_registry_job(job, input, scope.cx(), &mut |_| Ok(())).expect("the host drives the reserved job to its output");
                    self.events.push_back(Event::JobCompleted { job, result: kernel::RequestOutcome::Ok(output) });
                }
                effect => { eprintln!("[shell-effect] {}", format!("{effect:?}").chars().take(200).collect::<String>()); self.effects.push(effect) }
            }
        }
        self.idle = matches!(result.status, kernel::TurnStatus::Idle);
        self.last = format!("{:?} {:?}", result.status, semio_plugin::reactor_turn_laws::last_turn_more_work_sources().names());
        std::mem::replace(&mut result.command_ingress, kernel::CommandIngressStatus::Idle)
    }
}

fn host<T>(runtime: &Runtime, instance: u32, read: impl FnOnce(&mut ShardApp) -> T) -> T {
    let cell = runtime.instances.borrow().get(instance).cloned().expect("the live instance");
    let mut host = cell.host_instance().expect("the instance is not held by a turn");
    read(&mut host.app)
}

fn sheet_names(runtime: &Runtime, instance: u32) -> Vec<String> {
    host(runtime, instance, |app| project_worksheet_index(&app.snapshot().expect("the workbook is open")).expect("worksheet index").into_iter().map(|(_, title)| title).collect())
}


/// 🪟️ The declared windows of an app in the order its default layout shows them, then every declared window the layout leaves out, each as (window kind id, body key).
fn declared_windows(definition: &serde_json::Value) -> Vec<(String, String)> {
    fn leaves(node: &serde_json::Value, out: &mut Vec<String>) {
        match node {
            serde_json::Value::Object(map) => {
                if let Some(kind) = map.get("windowKindId").and_then(serde_json::Value::as_str) { if !out.iter().any(|known| known == kind) { out.push(kind.into()) } }
                map.values().for_each(|value| leaves(value, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|item| leaves(item, out)),
            _ => {}
        }
    }
    let kinds = definition["windowKinds"].as_array().expect("the descriptor lists its window kinds");
    let mut order = Vec::new();
    leaves(&definition["defaultLayout"], &mut order);
    for kind in kinds { let id = kind["id"].as_str().expect("a window kind id"); if !order.iter().any(|known| known == id) { order.push(id.into()) } }
    order.into_iter().map(|id| { let key = kinds.iter().find(|kind| kind["id"] == id).and_then(|kind| kind["bodyKey"].as_str()).expect("a declared body key").to_string(); (id, key) }).collect()
}

/// 🪟️ The packed view of the window `kind` among `windows`, as the shell sends it with surface requests and commands.
fn window_view(windows: &[(String, String)], kind: &str, mode: &str) -> semio_plugin::ViewModel {
    semio_plugin::ViewModel { active_mode_id: Some(mode.into()), active_window_kind_id: Some(kind.into()), window_id: Some(kind.into()), focused_window_id: Some(kind.into()), window_instances: windows.iter().map(|(kind, _)| semio_plugin::ViewWindowInstance { id: kind.clone(), window_kind_id: kind.clone() }).collect(), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// 🪟️ Requests the surface of one window the way the shell's refresh does (`Event::SurfaceVisible`, then turns acknowledging every published patch) until its first patch is published and acknowledged.
async fn request_surface(shell: &mut Shell, runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut laws::OriginalFixtureScope, windows: &[(String, String)], index: usize, mode: &str) {
    let (kind, body_key) = &windows[index];
    let surface = format!("{}:{kind}", shell.instance);
    shell.events.push_back(Event::SurfaceVisible { surface: surface.clone(), body_key: body_key.clone(), view_state: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&window_view(windows, kind, mode))) });
    for _ in 0..COMMAND_TURN_LIMIT {
        shell.turn(runtime, turn_state, scope, &mut None).await;
        if shell.events.is_empty() && shell.published.iter().any(|published| *published == surface) { return }
    }
    panic!("{surface} published nothing");
}

/// ⌨️ Sends one `AppCommand::Command` exactly as the shell does (one page per turn), then turns until its typed operation settles and every acknowledgement is delivered; answers the turns it took or the census of a command that never settled.
async fn shell_command(shell: &mut Shell, runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut laws::OriginalFixtureScope, seq: u64, wire: semio_framework_value::DslValue, view: &semio_plugin::ViewModel) -> Result<usize, String> {
    let command = semio_os_kernel::AppCommand::Command { seq, command: semio_os_kernel::pack_rt::encode_wire_value(&wire), view_state: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(view)) };
    let turns = shell_ingress(shell, runtime, turn_state, scope, seq, &command, COMMAND_TURN_LIMIT).await?;
    let mut turns = turns;
    while shell.events.front().is_some() || host(runtime, shell.instance, |app| app.has_pending_typed_operations() || app.store_constructor_is_pending()) {
        if turns >= COMMAND_TURN_LIMIT {
            return Err(format!("operation did not settle in {turns} turns: {}", host(runtime, shell.instance, |app| app.typed_operation_diagnostic())));
        }
        shell.turn(runtime, turn_state, scope, &mut None).await;
        turns += 1;
    }
    Ok(turns)
}

async fn shell_ingress(
    shell: &mut Shell, runtime: &Runtime,
    turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>,
    scope: &mut laws::OriginalFixtureScope, seq: u64,
    command: &semio_os_kernel::AppCommand, turn_limit: usize,
) -> Result<usize, String> {
    let encoded = semio_os_kernel::encode_app_command(command).await.expect("the command encodes");
    let mut envelopes = CommandEnvelopeSet::try_new().expect("fixed command batch authority");
    envelopes.try_push(CommandEnvelope { instance: shell.instance, seq, command: encoded }).unwrap_or_else(|(fault, _)| panic!("admit command: {fault:?}"));
    let batch = CommandBatch::try_new(seq, envelopes).unwrap_or_else(|(fault, _)| panic!("admit command batch: {fault:?}"));
    let mut driver = CommandBatchDriver::new(seq, batch);
    let mut census = std::collections::BTreeMap::<String, usize>::new();
    let mut turns = 0;
    loop {
        let mut page = driver.next_page().map_err(|fault| format!("{fault:?}"))?;
        let status = shell.turn(runtime, turn_state, scope, &mut page).await;
        turns += 1;
        *census.entry(format!("{} / {}", format!("{status:?}").chars().take(24).collect::<String>(), shell.last)).or_default() += 1;
        match driver.observe(&status, kernel::COMMAND_PAGE_MAXIMUM_BYTES).map_err(|fault| format!("{fault:?}"))? {
            CommandBatchProgress::Complete => break,
            CommandBatchProgress::Faulted => return Err(format!("faulted after {turns} turns: {census:?}")),
            _ => {}
        }
        if turns >= turn_limit { return Err(format!("ingress did not complete in {turns} turns: {census:?} live={} diagnostic: {}", host(runtime, shell.instance, |app| app.live_typed_operation_slots()), host(runtime, shell.instance, |app| app.typed_operation_diagnostic()))) }
    }
    Ok(turns)
}


/// 🖱️ Presses one control the way the browser shell does: a `UiIntent` event against the rendered node of window `kind`, bound to the action `action` of `controller` with `args`; turns until the actor is idle again with nothing left to acknowledge, or answers the census of an operation that never settled.
async fn shell_intent(shell: &mut Shell, runtime: &Runtime, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut laws::OriginalFixtureScope, kind: &str, controller: &str, action: &str, args: serde_json::Value, seq: u64) -> Result<usize, String> {
    let surface = format!("{}:{kind}", shell.instance);
    let revision = shell.revisions.get(&surface).copied().unwrap_or(0);
    let intent = serde_json::json!({ "surface": surface, "revision": revision, "node": 1, "nodeKey": "control", "trigger": "activate", "action": { "scope": controller, "name": action, "version": 1 }, "args": args, "seq": seq });
    shell.events.push_back(Event::UiIntent { instance: PluginInstanceId(shell.instance.to_string()), intent: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::DslValue::from(&intent)), origin: None });
    let mut census = std::collections::BTreeMap::<String, usize>::new();
    for turns in 1..=INTENT_TURN_LIMIT {
        shell.turn(runtime, turn_state, scope, &mut None).await;
        *census.entry(shell.last.clone()).or_default() += 1;
        if turns >= 3 && shell.idle && shell.events.is_empty() && !host(runtime, shell.instance, |app| app.has_pending_typed_operations() || app.store_constructor_is_pending()) { return Ok(turns) }
    }
    Err(format!("the intent did not settle in {INTENT_TURN_LIMIT} turns: {census:?} live={} diagnostic: {}", host(runtime, shell.instance, |app| app.live_typed_operation_slots()), host(runtime, shell.instance, |app| app.typed_operation_diagnostic())))
}

/// 🪟️ The wire of a public app command invoked from the palette.
fn command_wire(owner: &semio_framework::manifest::CommandOwnerAddress, command_id: &str, arguments: &[(&str, semio_framework_value::DslValue)]) -> semio_framework_value::DslValue {
    let invocation = semio_framework::manifest::CommandInvocation { address: semio_framework::manifest::CommandAddress { owner: owner.clone(), command_id: command_id.into() }, arguments: arguments.iter().map(|(name, value)| (name.to_string(), value.clone())).collect() };
    semio_framework_value::ToValue::to_value(&invocation)
}

/// 🛣️ How the shell reaches a command: the palette sends a public `AppCommand::Command`, a navigator control sends the `UiIntent` of its pressed node.
#[derive(Clone, Copy)]
enum Route { Palette, Press }

/// 🧪️ Runs one array formula (a command that settles in a handful of turns) and then every worksheet lifecycle command through `route` on a freshly opened instance with all declared windows mounted, asserting after each that the workbook shows the change; `grant` narrows every turn to the per-turn grant a host issues.
async fn run_lifecycle(route: Route, grant: Option<semio_plugin::RetainedCloneGrant>) -> Vec<(String, usize)> {
    use semio_framework_value::DslValue;
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let _grant = grant.map(laws::arm_host_turn_grant);
    let definition = create_xlsx_editor();
    let app_id = definition.id.clone();
    let described = serde_json::to_value(&definition).expect("the app definition serializes as the descriptor does");
    let plugin = semio_plugin::plugin_app_close_prelude::PluginBuilder::<_, ShardApp>::new("stdio").label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio")).version("0.0.1").package_id("semio:stdio")
        .document_app::<semio_plugin::EditorApp<XlsxEditor>>(semio_plugin::App { definition, examples: Vec::new() }).try_build().expect("the xlsx editor plugin assembles");
    let runtime = Runtime::new(policy).expect("plugin runtime");
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    semio_plugin::plugin_runtime::install_plugin_bundle(&runtime, plugin);
    let instance = 4_022;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let mut shell = Shell { instance, events: Default::default(), effects: Vec::new(), last: String::new(), published: Vec::new(), revisions: Default::default(), idle: false };
    let windows = declared_windows(&described);
    let mode = described["defaultModeId"].as_str().expect("the app names its default mode").to_string();
    for index in 0..windows.len() { request_surface(&mut shell, &runtime, turn_state.as_ref(), &mut scope, &windows, index, &mode).await }
    let navigator = windows.iter().find(|(_, body)| body == "framework.window.tree").map(|(kind, _)| kind.clone()).expect("the editor declares its worksheet navigator tree");
    let view = window_view(&windows, &navigator, &mode);
    let owner = semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "stdio".into(), app_id: app_id.clone() };
    assert_eq!(sheet_names(&runtime, instance), ["Sheet1"]);
    let steps: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-lifecycle-focus.json")).unwrap();
    let mut seq = 700;
    let mut spent = Vec::new();
    for step in &steps {
        let command_id = step["action"].as_str().unwrap();
        let arguments = step["args"].clone();
        let expected: Vec<_> = step["sheets"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        seq += 1;
        let turns = match route {
            Route::Press if command_id != "create-array-formula" => shell_intent(&mut shell, &runtime, turn_state.as_ref(), &mut scope, &navigator, XLSX_CONTROLLER_ID, command_id, arguments, seq).await,
            _ => {
                let arguments: Vec<(&str, DslValue)> = arguments.as_object().expect("argument object").iter().map(|(name, value)| (name.as_str(), DslValue::from(value))).collect();
                shell_command(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, command_wire(&owner, command_id, &arguments), &view).await
            }
        }.unwrap_or_else(|census| panic!("{command_id}: {census}"));
        if command_id == "create-array-formula" {
            use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
            let number = XlsxCellValue::Number(1.0);
            let formula = XlsxCellValue::Formula { expr: "1".into(), cached: Some(Box::new(number.clone())) };
            let cells = host(&runtime, instance, |app| app.snapshot().unwrap().project_workbook().unwrap().sheets.remove(0).cells);
            let values: Vec<_> = cells.into_iter().map(|cell| (cell.row, cell.col, cell.value)).collect();
            assert_eq!(values, [(2, 1, formula), (3, 1, number.clone()), (4, 1, number)], "the shell committed the full array");
        }
        assert_eq!(sheet_names(&runtime, instance), expected, "{command_id} after {turns} turns");
        if let Some(expected_active) = step["active"].as_str() {
            use semio_s_artifact_stdio_xlsx_base::worksheet_pin::SHEETS_DOMAIN;
            use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
            host(&runtime, instance, |app| {
                let snapshot = app.snapshot().unwrap();
                let index = project_worksheet_index(&snapshot).unwrap();
                let expected_id = &index.iter().find(|(_, title)| title == expected_active).unwrap().0;
                let state = app.interaction.test_interaction_selection_snapshot(&app.stores);
                assert_eq!(state.selection(SHEETS_DOMAIN).ids.as_slice(), std::slice::from_ref(expected_id), "{command_id} selects {expected_active}");
            });
        }
        spent.push((command_id.into(), turns));
    }
    fuel.settle(scope.cx());
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime, None).await;
    spent
}

/// ⚖️ LAW: every worksheet lifecycle command (add, rename with `value`, move, remove) sent from the command palette completes through the real instance and pump, the shell acknowledging every typed-operation page and every window mounted, and the workbook shows the change after each.
#[semio_framework_async_macros::async_test]
async fn worksheet_lifecycle_commands_from_the_palette_settle_through_the_shell_driven_pump() { run_lifecycle(Route::Palette, None).await; }

/// ⚖️ LAW: the same four commands pressed on the navigator's own controls (the `UiIntent` route the browser uses) complete and change the workbook.
#[semio_framework_async_macros::async_test]
async fn worksheet_lifecycle_commands_pressed_on_the_navigator_settle_through_the_shell_driven_pump() { run_lifecycle(Route::Press, None).await; }

/// 🧵️ Runs one lifecycle on a thread of its own (the fixture arena and caller state are thread-local) and answers the turns each command took.
fn lifecycle_on_own_thread(route: Route) -> Vec<(String, usize)> {
    struct Noop;
    impl std::task::Wake for Noop { fn wake(self: std::sync::Arc<Self>) {} }
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
        let waker = std::task::Waker::from(std::sync::Arc::new(Noop));
        let mut context = std::task::Context::from_waker(&waker);
        let mut future = std::pin::pin!(run_lifecycle(route, None));
        loop { if let std::task::Poll::Ready(spent) = std::future::Future::poll(future.as_mut(), &mut context) { return spent } }
    }).expect("lifecycle thread").join().expect("the lifecycle completes")
}

/// ⚖️ LAW: a pressed control settles in about the turns the palette needs for the same command (at most twice plus the three turns a press waits to observe idleness), because the intent route spends its granted items within a turn like command ingress and no longer one retained step per host turn (873 to 900 turns before).
#[test]
fn a_pressed_navigator_control_settles_in_about_the_turns_of_the_palette_command() {
    let palette = lifecycle_on_own_thread(Route::Palette);
    let press = lifecycle_on_own_thread(Route::Press);
    for ((command, palette_turns), (_, press_turns)) in palette.iter().zip(press.iter()).filter(|((command, _), _)| command.as_str() != "create-array-formula") {
        assert!(*press_turns <= 2 * *palette_turns + 3, "{command}: the press took {press_turns} turns against {palette_turns} from the palette");
    }
}

/// ⚖️ LAW: under the mounted policy's interactive per-turn grant (64 items, 1 MiB release) every palette command completes through ingress, dispatch and its typed operation within the bounded turns of the shell loop: the parse limits keep every backing releasable within the turn's ingress release share, and the turn reserve keeps the other half and the items for the continuation (`command-ingress-livelock.md`).
#[semio_framework_async_macros::async_test]
async fn worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant() { run_lifecycle(Route::Palette, Some(semio_s_artifact_stdio_contract::testing::mounted_policy().preparation)).await; }

/// 🖱️ LAW: a pressed navigator control completes under the interactive per-turn grant the browser issues, so the receiving scope of its publication is admitted within the turn instead of being refused silently.
#[semio_framework_async_macros::async_test]
async fn worksheet_lifecycle_commands_pressed_on_the_navigator_settle_under_the_interactive_grant() { run_lifecycle(Route::Press, Some(semio_s_artifact_stdio_contract::testing::mounted_policy().preparation)).await; }

/// 📚 Retires one large XLSX arriving through the same command pages and mounted grants as the shell.
#[semio_framework_async_macros::async_test]
async fn large_workbook_shell_archive_keeps_original_pages_through_instance_close() {
    run_large_workbook_archive(false).await;
}

/// 🌳 A wide shared-string snapshot retires using the actual caller authority to cover one indivisible release.
#[semio_framework_async_macros::async_test]
async fn wide_shared_strings_use_original_close_authority() {
    run_large_workbook_archive(true).await;
}

async fn run_large_workbook_archive(shared_strings: bool) {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx,
        snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook, STDIO_XLSX_DOCUMENT_SCHEMA},
    };
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
    use semio_plugin::ArtifactEditor as _;
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let _fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(policy.preparation);
    let definition = create_xlsx_editor();
    let app_id = definition.id.clone();
    let plugin = semio_plugin::plugin_app_close_prelude::PluginBuilder::<_, ShardApp>::new("stdio")
        .label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio")).version("0.0.1").package_id("semio:stdio")
        .document_app::<semio_plugin::EditorApp<XlsxEditor>>(semio_plugin::App { definition, examples: Vec::new() }).try_build().unwrap();
    let runtime = Runtime::new(policy).unwrap();
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    semio_plugin::plugin_runtime::install_plugin_bundle(&runtime, plugin);
    let instance = 4_023;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let mut shell = Shell { instance, events: Default::default(), effects: Vec::new(), last: String::new(), published: Vec::new(), revisions: Default::default(), idle: false };
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json")).unwrap();
    let rows = fixture["capacityRows"].as_u64().unwrap() as u32;
    let columns = fixture["columns"].as_array().unwrap().len() as u32;
    let first = fixture["firstRow"].as_u64().unwrap() as u32;
    let text_bytes = 2 * policy.close.maximum_release_bytes.div_ceil((rows * columns) as usize);
    let value = |index: u32| {
        const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut state = u64::from(index) + 1;
        let mut text = format!("Archived value {index}: ");
        for _ in 0..text_bytes {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push(char::from(ALPHABET[(state >> 58) as usize]));
        }
        text
    };
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet { name: "Capacity".into(), cells: (0..rows * columns).map(|index| XlsxCell {
            row: first + index / columns,
            col: index % columns,
            value: if shared_strings { XlsxCellValue::SharedString(index as usize) } else { XlsxCellValue::InlineString(value(index)) },
        }).collect() }],
        shared_strings: if shared_strings { (0..rows * columns).map(value).collect() } else { Vec::new() },
    });
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<XlsxSnapshot, XlsxMutation>(
        STDIO_XLSX_DOCUMENT_SCHEMA, "xlsx", snapshot, None,
        &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    );
    let files = semio_os_kernel::os_store::text_format::print_document_pack(&envelope).await.unwrap();
    envelope.retire_unadopted();
    assert!(files.pack.len() > policy.close.maximum_release_bytes, "fixture pack is {} bytes against a {} byte single-turn release", files.pack.len(), policy.close.maximum_release_bytes);
    let archive = host(&runtime, instance, |app| app.document_load_archive(&files).unwrap());
    let seq = laws::LAW_DOCUMENT_LOAD_OPERATION;
    let command = semio_os_kernel::AppCommand::LoadDocumentArchive { seq, archive };
    let turns = shell_ingress(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, &command, INTENT_TURN_LIMIT).await.unwrap();
    let mut identity = laws::fixture_identity();
    let mut ready = false;
    for _ in 0..INTENT_TURN_LIMIT {
        use semio_os_kernel::DocumentArchiveLoadState as State;
        let status = laws::plugin_poll_document_load(&runtime, instance, &mut identity, scope.cx()).await.unwrap();
        match status.state {
            State::Pending | State::Running => {}
            State::Ready => { ready = true; break; }
            state => panic!("large archive load ended in {state:?} after {turns} ingress turns"),
        }
    }
    assert!(ready, "large archive reaches Ready");
    host(&runtime, instance, |app| app.acknowledge_document_archive_load(seq).unwrap());
    let bytes = host(&runtime, instance, |app| XlsxEditor::encode_natural_file(&app.snapshot().unwrap()).unwrap());
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let sheet = oracle.worksheet_range("Capacity").unwrap();
    for index in 0..rows * columns {
        assert_eq!(sheet.get_value((first - 1 + index / columns, index % columns)),
            Some(&calamine::Data::String(value(index))));
    }
    let source_release = shared_strings.then_some(policy.preparation.maximum_capacity_bytes);
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime, source_release).await;
}
