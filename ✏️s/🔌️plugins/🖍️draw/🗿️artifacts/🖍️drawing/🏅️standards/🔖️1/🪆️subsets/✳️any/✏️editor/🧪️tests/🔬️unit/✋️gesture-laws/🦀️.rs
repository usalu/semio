//! ✋️ Drawing editor unit laws over gestures: rectangle drag, pen draft, escape cancel, direct drag publication and repeated shape gestures.

use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 🐚️ The gesture sequence as the shard worker drives it: command pages, more-work turns, result page acknowledgements and UI refreshes through the real reactor.
mod shard_gestures {
use super::*;
use semio_plugin::{artifact_app_laws as laws, kernel::{self, CommandBatch, CommandBatchDriver, CommandBatchProgress, CommandEnvelope, CommandEnvelopeSet, Effect, Event, MessageEndpoint, PluginInstanceId}};

type ShardApp = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<DrawingPlayApp>>;
type Runtime = semio_plugin::plugin_runtime::PluginRuntime<ShardApp>;

/// ⛽️ The fuel one shard turn grants in the browser.
const SHARD_TURN_FUEL: u64 = 50_000_000;
/// 🔢️ Host turns one command's ingress or one final drain may spend.
const COMMAND_TURN_LIMIT: usize = 4_096;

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
                    let (output, _) = semio_plugin::reactor::jobs::reserved::drive_framework_reserved_registry_job(job, input, scope.cx(), &mut |_| Ok(())).expect("the host drives the reserved job to its output");
                    self.events.push_back(Event::JobCompleted { job, result: kernel::RequestOutcome::Ok(output) });
                }
                Effect::SpawnJob { job, ref kind, ref input, .. } if kind == "semio.draw.mounted-vector" => {
                    let mut driver = semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver::generous(job);
                    driver.start(kind, input.clone(), None).expect("the host admits the scene job");
                    let done = (0..100_000).any(|_| matches!(driver.step().expect("the host steps the scene job"), semio_plugin::reactor::jobs::JobStep::Done(_)));
                    assert!(done, "the scene job ends");
                }
                effect => { eprintln!("[shell-effect] {}", match &effect { Effect::SendMessage { payload, .. } => String::from_utf8_lossy(payload).into_owned(), other => format!("{other:?}").chars().take(200).collect::<String>() }); self.effects.push(effect) }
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

/// 🪟️ The view the shell sends with a surface request or a command: every declared window, the named one focused, the rectangle tool active.
fn window_view(windows: &[(String, String)], kind: &str, mode: &str) -> semio_plugin::ViewModel {
    semio_plugin::ViewModel { active_mode_id: Some(mode.into()), active_window_kind_id: Some(kind.into()), window_id: Some(kind.into()), focused_window_id: Some(kind.into()), active_tool_id: Some("shapeRect".into()), window_instances: windows.iter().map(|(kind, _)| semio_plugin::ViewWindowInstance { id: kind.clone(), window_kind_id: kind.clone() }).collect(), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// 🔄️ The shell's UI refresh: every surface is requested again and stays queued, so it runs while the next command arrives.
fn queue_refresh(shell: &mut Shell, windows: &[(String, String)], mode: &str) {
    for (kind, body_key) in windows {
        shell.events.push_back(Event::SurfaceVisible { surface: format!("{}:{kind}", shell.instance), body_key: body_key.clone(), view_state: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&window_view(windows, kind, mode))) });
    }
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


/// 🧪️ Two rectangle gestures, each followed by a hover move. After a command's ingress completed the host waits `gap` turns, or for `None` until no typed operation is pending, then queues a UI refresh and sends the next command.
async fn run_gestures(gap: Option<usize>) {
    drop(drawing_app().await);
    semio_framework_trace::set_runtime_diagnostics(true);
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let definition = create_drawing_app();
    let app_id = definition.id.clone();
    let described = serde_json::to_value(&definition).expect("the app definition serializes as the descriptor does");
    let plugin = semio_plugin::plugin_app_close_prelude::PluginBuilder::<_, ShardApp>::new("draw").label(semio_plugin::LocalizedLabel::native("Draw", "Zeichnen")).version("0.0.1").package_id("semio:draw")
        .document_app::<semio_plugin::EditorApp<DrawingPlayApp>>(semio_plugin::App { definition, examples: Vec::new() }).try_build().expect("the drawing editor plugin assembles");
    let runtime = Runtime::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).expect("plugin runtime");
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    semio_plugin::plugin_runtime::install_plugin_bundle(&runtime, plugin);
    let instance = 4_023;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let mut shell = Shell { instance, events: Default::default(), effects: Vec::new(), last: String::new(), published: Vec::new(), revisions: Default::default(), idle: false };
    let windows = declared_windows(&described);
    let mode = described["defaultModeId"].as_str().expect("the app names its default mode").to_string();
    queue_refresh(&mut shell, &windows, &mode);
    for _ in 0..COMMAND_TURN_LIMIT {
        shell.turn(&runtime, turn_state.as_ref(), &mut scope, &mut None).await;
        if shell.events.is_empty() && shell.idle { break }
    }
    let view = window_view(&windows, DRAWING_PLAY_WINDOW_CANVAS, &mode);
    let before = host(&runtime, instance, |app| app.snapshot().expect("the drawing is open").layers.len());
    let mut seq = 700;
    for (index, (command_id, x, y)) in [200.0, 500.0].into_iter().flat_map(|x| [("canvasPointerDown", x, 300.0), ("canvasPointerMove", x + 100.0, 420.0), ("canvasPointerUp", x + 100.0, 420.0), ("canvasPointerMove", x + 120.0, 440.0)]).enumerate() {
        seq += 1;
        let pointer = [("x", x), ("y", y), ("width", 1000.0), ("height", 800.0)].into_iter().map(|(name, value)| (name.to_string(), semio_framework_value::DslValue::from(&serde_json::json!(value))));
        let modifiers = ["shift", "ctrl", "meta"].into_iter().map(|name| (name.to_string(), semio_framework_value::DslValue::from(&serde_json::json!(false))));
        let invocation = semio_framework::manifest::ActionInvocation { expected_document_revision: None, address: semio_framework::manifest::ActionAddress { plugin_id: "draw".into(), app_id: app_id.clone(), mode_id: mode.clone(), window_kind_id: DRAWING_PLAY_WINDOW_CANVAS.into(), window_instance_id: DRAWING_PLAY_WINDOW_CANVAS.into(), action_id: command_id.into() }, arguments: pointer.chain(modifiers).collect() };
        let command = semio_os_kernel::AppCommand::Command { seq, command: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation)), view_state: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&view)) };
        shell_ingress(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, &command, COMMAND_TURN_LIMIT).await.unwrap_or_else(|census| panic!("gap {gap:?}, command {index} {command_id}: {census}"));
        match gap {
            Some(turns) => for _ in 0..turns { shell.turn(&runtime, turn_state.as_ref(), &mut scope, &mut None).await; },
            None => for _ in 0..COMMAND_TURN_LIMIT {
                if !host(&runtime, instance, |app| app.has_pending_typed_operations()) { break }
                shell.turn(&runtime, turn_state.as_ref(), &mut scope, &mut None).await;
            },
        }
        eprintln!("[TRACE] gap {gap:?} command {index} {command_id} sent: {} {}", shell.last, host(&runtime, instance, |app| app.typed_operation_diagnostic()));
        queue_refresh(&mut shell, &windows, &mode);
    }
    let mut settled = false;
    for _ in 0..COMMAND_TURN_LIMIT {
        if shell.events.is_empty() && !host(&runtime, instance, |app| app.has_pending_typed_operations()) { settled = true; break }
        shell.turn(&runtime, turn_state.as_ref(), &mut scope, &mut None).await;
    }
    assert!(settled, "gap {gap:?}: an operation never ended: {} {}", shell.last, host(&runtime, instance, |app| app.typed_operation_diagnostic()));
    assert_eq!(host(&runtime, instance, |app| app.snapshot().expect("the drawing is open").layers.len()), before + 2, "gap {gap:?}: both gestures commit");
    fuel.settle(scope.cx());
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime, None).await;
}

/// ⚖️ Law: two rectangle gestures sent as the shell sends them, canvas actions addressed to the window, both commit and every operation ends, however many turns after a command's ingress the host sends the next one, while the previous drain and UI refresh still run.
#[semio_framework_async_macros::async_test]
async fn gestures_admitted_while_the_previous_drain_and_refresh_run_all_end_through_the_shard_turns() {
    for gap in [None, Some(0), Some(1), Some(2), Some(4), Some(8), Some(16)] {
        run_gestures(gap).await;
    }
}
}


/// 🛎️ Law: whatever is admitted while the committed gesture still settles, the hover move or the next gesture's press, ends, and the next gesture commits, wherever in that settlement it lands.
#[semio_framework_async_macros::async_test]
async fn a_hover_move_admitted_while_the_commit_settles_ends_and_the_next_gesture_commits() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let down = |x: f64| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y: 300.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() });
    let drag = |x: f64| DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y: 420.0, width: 1000.0, height: 800.0, samples: Vec::new() });
    let up = |x: f64| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y: 420.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false });
    for (units, pressed) in [false, true].into_iter().flat_map(|pressed| [0usize, 1, 2, 4, 8, 16, 32, 64, 128, 256].map(move |units| (units, pressed))) {
        let mut app = drawing_app().await;
        let meta = meta_with_utility("shapeRect");
        let before = app.snapshot().expect("initial snapshot").layers.len();
        settled(&mut app, down(200.0), &meta).await;
        settled(&mut app, drag(300.0), &meta).await;
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &up(300.0), &meta, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|fault| panic!("units {units}: pointer up {fault:?}"));
        let grant = app.1.cx().original_turn_ceiling().0;
        for _ in 0..units {
            semio_plugin::artifact_app_laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("one settling turn");
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("one settling publication unit");
            app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("one settling maintenance turn");
        }
        println!("[TRACE] units={units} pressed={pressed} before the follow-up: {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0));
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &if pressed { down(500.0) } else { drag(320.0) }, &meta, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|fault| panic!("units {units} pressed {pressed}: follow-up {fault:?}"));
        let ended = artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await;
        match ended {
            Ok(receipt) => assert!(!receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Fault), "units {units} pressed {pressed}: the follow-up ended only with a fault: {:?}", receipt.lanes),
            Err(failure) => panic!("units {units} pressed {pressed}: the follow-up never ended: {failure:?} {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0)),
        }
        if !pressed {
            settled(&mut app, down(500.0), &meta).await;
        }
        settled(&mut app, drag(600.0), &meta).await;
        settled(&mut app, up(600.0), &meta).await;
        assert_eq!(app.snapshot().expect("published snapshot").layers.len(), before + 2, "units {units} pressed {pressed}: both gestures commit");
    }
}

/// 🎨️ Law: a pointer move or press admitted beside a commit from the inspector, at any turn up to and while that commit's presented page awaits its acknowledgement, ends, and the next gesture commits.
#[semio_framework_async_macros::async_test]
async fn a_press_admitted_after_an_inspector_fill_edit_ends_and_the_next_gesture_commits() {
    use semio_s_artifact_draw_drawing_model::fill::{FillEdit, FillType};
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let down = |x: f64| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y: 300.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() });
    let drag = |x: f64| DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y: 420.0, width: 1000.0, height: 800.0, samples: Vec::new() });
    let up = |x: f64| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y: 420.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false });
    for (turns, pressed) in (0..=64usize).chain([4_096]).flat_map(|turns| [(turns, false), (turns, true)]) {
        eprintln!("[TRACE] law turns={turns} pressed={pressed}: drawing the shape");
        let mut app = drawing_app().await;
        semio_plugin::artifact_app_laws::OriginalFixtureCaller::run_clock();
        let meta = meta_with_utility("shapeRect");
        settled(&mut app, down(200.0), &meta).await;
        settled(&mut app, drag(300.0), &meta).await;
        settled(&mut app, up(300.0), &meta).await;
        let layers = app.snapshot().expect("snapshot with the shape").layers.len();
        let id = app.snapshot_ref().layers.iter().next().map(|layer| semio_s_artifact_draw_drawing_model::layer_base(layer).id.to_string_owner()).expect("drawn shape");
        let fill = DrawingCommand::EditFill(semio_s_artifact_draw_drawing_editor_commands::edit_fill::EditFill { layer_id: id, edit: Box::new(FillEdit::Type { value: FillType::LinearGradient }) });
        eprintln!("[TRACE] law turns={turns} pressed={pressed}: dispatching the fill edit");
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &fill, &meta, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|fault| panic!("turns {turns}: fill edit {fault:?}"));
        let grant = app.1.cx().original_turn_ceiling().0;
        eprintln!("[TRACE] law turns={turns} pressed={pressed}: settling beside it");
        let mut owed = Vec::new();
        for _ in 0..turns {
            if turns > 64 && !owed.is_empty() { break; }
            semio_plugin::artifact_app_laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("one turn after the fill edit");
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("one publication unit");
            app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("one maintenance turn");
            while let Some(mut page) = semio_plugin::artifact_app_laws::take_fixture_result_page(&mut app.0, meta.instance_id, policy.preparation, app.1.cx()).expect("presented page") {
                owed.push(semio_plugin::artifact_app_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("page close"));
            }
        }
        assert!(turns <= 64 || !owed.is_empty() && semio_plugin::PluginApp::typed_operation_diagnostic(&app.0).contains("'editFill' AwaitingAck"), "the fill edit never awaited its acknowledgement: {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0));
        eprintln!("[TRACE] law turns={turns} pressed={pressed}: dispatching the pointer beside {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0));
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &if pressed { down(500.0) } else { drag(320.0) }, &meta, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|fault| panic!("turns {turns} pressed {pressed}: pointer {fault:?}"));
        eprintln!("[TRACE] law turns={turns} pressed={pressed}: pointer admitted");
        for token in owed {
            semio_plugin::PluginApp::acknowledge_typed_operation_result(&mut app.0, token).expect("acknowledgement of the fill edit's page");
        }
        eprintln!("[TRACE] law turns={turns} pressed={pressed}: settling both");
        let ended = artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await;
        match ended {
            Ok(receipt) => assert!(!receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Fault), "turns {turns}: ended only with a fault: {:?}", receipt.lanes),
            Err(failure) => panic!("turns {turns}: the press never ended: {failure:?} {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0)),
        }
        if !pressed { settled(&mut app, down(500.0), &meta).await; }
        settled(&mut app, drag(600.0), &meta).await;
        settled(&mut app, up(600.0), &meta).await;
        assert_eq!(app.snapshot().expect("snapshot after the gesture").layers.len(), layers + 1, "turns {turns}: the next gesture commits");
    }
}

/// ✏️ Law: the first press after a pencil stroke of 400 samples answers as quickly as the press after it.
#[semio_framework_async_macros::async_test]
async fn the_first_press_after_a_pencil_stroke_is_as_quick_as_the_next() {
    let preview_scope: semio_framework::kernel::UiDirtyScope =
        serde_json::from_str(include_str!("pencil-preview.json")).expect("pencil preview scope");
    let mut slow = Vec::new();
    for count in [40_usize, 120, 400, 1400] {
        let mut app = drawing_app().await;
        let pencil = meta_with_utility("pencil");
        let at = |p: usize| [20.0 + ((p * 3) % 700) as f64 + (p % 7) as f64, 31.0 + (((p / 233) * 9) % 500) as f64 + 40.0 * (p as f64 / 11.0).sin()];
        let down = |[x, y]: [f64; 2]| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: 800.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() });
        let up = |[x, y]: [f64; 2]| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 800.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false });
        settled(&mut app, down(at(0)), &pencil).await;
        let samples = (1..count).map(at).collect::<Vec<_>>();
        for batch in samples.chunks(256) {
            let [x, y] = batch[batch.len() - 1];
            let (_, receipt) = settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y, width: 800.0, height: 800.0, samples: batch.to_vec() }), &pencil).await;
            assert_eq!(receipt.ui_scope.as_ref(), Some(&preview_scope));
            assert!(receipt.history_patches.is_empty(), "a pencil sample stays in its preview");
        }
        settled(&mut app, up(at(count - 1)), &pencil).await;
        let cubics = format!("{:?}", app.snapshot_ref().layers).matches("Cubic").count();
        let select = meta_with_utility("selectMarquee");
        let mut took = Vec::new();
        for press in ["first", "second"] {
            eprintln!("[TRACE] {press} press begins samples={count} cubics={cubics}");
            let census = semio_plugin::app::typed_operation_unit_census();
            let stages = semio_plugin::app::maintenance_stage_census();
            let started = std::time::Instant::now();
            settled(&mut app, down([760.0, 760.0]), &select).await;
            took.push(started.elapsed());
            eprintln!("[TRACE] {press} press took {:?} samples={count} cubics={cubics}", took[took.len() - 1]);
            let counted = semio_plugin::app::typed_operation_unit_census() - census;
            eprintln!("[TRACE] {press} press counted samples={count} {counted}");
            let moved = semio_plugin::app::maintenance_stage_census().iter().zip(stages).enumerate().filter(|(_, (now, then))| *now > then).map(|(stage, (now, then))| (stage, now - then)).collect::<Vec<_>>();
            eprintln!("[TRACE] {press} press units by stage samples={count} {moved:?}");
            assert!(counted.walks > 0 && (press == "second" || counted.admissions > 0), "{press} press: the counters count: {counted}");
            settled(&mut app, up([760.0, 760.0]), &select).await;
        }
        if took[0] >= took[1] * 4 + std::time::Duration::from_millis(500) { slow.push((count, cubics, took[0], took[1])); }
    }
    assert!(slow.is_empty(), "(samples, cubics, first press, second press): {slow:?}");
}

/// 🧠️ Law: 500 pencil strokes with the tool kept leave live memory growing by what each drawing keeps and never faster, stroke 200 to 500 as stroke 20 to 200.
#[semio_framework_async_macros::async_test]
async fn five_hundred_pencil_strokes_keep_live_memory_growth_constant() {
    let mut app = drawing_app().await;
    let pencil = meta_with_utility("pencil");
    let at = |stroke: usize, p: usize| [20.0 + ((p * 3) % 700) as f64 + (p % 7) as f64, 31.0 + ((stroke * 11) % 500) as f64 + 40.0 * (p as f64 / 11.0).sin()];
    let down = |[x, y]: [f64; 2]| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: 800.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() });
    let up = |[x, y]: [f64; 2]| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 800.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false });
    let layers = app.snapshot().expect("initial snapshot").layers.len();
    let mut live = vec![semio_framework_trace::retained_heap_bytes()];
    for stroke in 0..500usize {
        let started = std::time::Instant::now();
        settled(&mut app, down(at(stroke, 0)), &pencil).await;
        let samples = (1..80).map(|p| at(stroke, p)).collect::<Vec<_>>();
        let [x, y] = samples[samples.len() - 1];
        settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y, width: 800.0, height: 800.0, samples }), &pencil).await;
        settled(&mut app, up(at(stroke, 79)), &pencil).await;
        live.push(semio_framework_trace::retained_heap_bytes());
        if stroke < 5 || (stroke + 1) % 10 == 0 {
            eprintln!("[TRACE] stroke {} live={} grew={} peak={} took={:?} slots={} {}", stroke + 1, live[stroke + 1], live[stroke + 1] - live[stroke], semio_framework_trace::peak_heap_bytes(), started.elapsed(), app.0.live_typed_operation_slots(), semio_plugin::PluginApp::typed_operation_diagnostic(&app.0).chars().take(160).collect::<String>());
        }
    }
    assert_eq!(app.snapshot().expect("snapshot after the strokes").layers.len(), layers + 500, "every stroke commits");
    let early = (live[200] - live[20]) / 180;
    let late = (live[500] - live[200]) / 300;
    eprintln!("[TRACE] per stroke: early={early} late={late}");
    assert!(late <= early + early / 4 + 16_384 && late <= 524_288, "live memory per stroke: {early} bytes up to stroke 200, {late} bytes after");
}

/// 🖱️ Law: a hit test retained from an older revision never takes the scene from a newer one, so it sees that it is stale and ends.
#[semio_framework_async_macros::async_test]
async fn an_older_hit_test_cannot_take_the_scene_from_a_newer_revision() {
    use semio_s_artifact_draw_drawing_scene::identity::{admission::SceneAdmissionStatus, SceneIdentity};
    use semio_s_artifact_draw_drawing_scene_mounted::{prepare_query, with_query};
    let app = drawing_app().await;
    let document = app.snapshot().expect("initial snapshot");
    let newer = SceneIdentity { instance: 4_321, base: 9, generation: 5, revision: [5; 32] };
    let older = SceneIdentity { instance: 4_321, base: 8, generation: 4, revision: [4; 32] };
    assert!(prepare_query(newer, &document), "the newer revision claims the scene");
    assert!(!prepare_query(older, &document), "the older hit test is not admitted");
    assert!(with_query(older, |status, _| status == SceneAdmissionStatus::Stale), "the older hit test sees that it is stale");
    assert!(with_query(newer, |status, _| status == SceneAdmissionStatus::Pending), "the newer revision keeps the scene");
}

/// 🖱️ Law: a hover whose hit test cannot be answered, then a press, eleven drag moves and a release admitted behind it: the shape lands.
#[semio_framework_async_macros::async_test]
async fn a_shape_drawn_behind_an_unanswered_hover_lands() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = meta_with_utility("shapeRect");
    let down = |x: f64| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y: 300.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() });
    let drag = |x: f64| DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y: 420.0, width: 1000.0, height: 800.0, samples: Vec::new() });
    let up = |x: f64| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y: 420.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false });
    let mut app = drawing_app().await;
    settled(&mut app, down(200.0), &meta).await;
    settled(&mut app, drag(300.0), &meta).await;
    settled(&mut app, up(300.0), &meta).await;
    let layers = app.snapshot().expect("snapshot with the first shape").layers.len();
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let commands = std::iter::once(drag(500.0)).chain(std::iter::once(down(500.0))).chain((1..=11).map(|step| drag(500.0 + f64::from(step) * 10.0))).chain(std::iter::once(up(610.0)));
    for (index, command) in commands.enumerate() {
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|fault| panic!("command {index}: {fault:?}"));
    }
    artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|failure| panic!("the gesture never ended: {failure:?} {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0)));
    assert_eq!(app.snapshot().expect("snapshot after the second shape").layers.len(), layers + 1, "the shape lands");
}

/// 📏️ Law: after a pencil stroke of 1 400 or 10 000 samples the document still answers a press and takes the next shape.
#[semio_framework_async_macros::async_test]
async fn a_long_pencil_stroke_keeps_the_document_alive() {
    let at = |p: usize| [20.0 + ((p * 3) % 700) as f64 + (p % 7) as f64, 31.0 + (((p / 233) * 9) % 500) as f64 + 40.0 * (p as f64 / 11.0).sin()];
    let down = |[x, y]: [f64; 2]| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: 800.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() });
    let drag = |[x, y]: [f64; 2], samples: Vec<[f64; 2]>| DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y, width: 800.0, height: 800.0, samples });
    let up = |[x, y]: [f64; 2]| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 800.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false });
    for length in [1_400usize, 10_000] {
        eprintln!("[TRACE] stroke of {length} samples");
        let mut app = drawing_app().await;
        let layers = app.snapshot().expect("initial snapshot").layers.len();
        let pencil = meta_with_utility("pencil");
        settled(&mut app, down(at(0)), &pencil).await;
        let samples = (1..length).map(at).collect::<Vec<_>>();
        for batch in samples.chunks(256) {
            settled(&mut app, drag(batch[batch.len() - 1], batch.to_vec()), &pencil).await;
        }
        settled(&mut app, up(at(length - 1)), &pencil).await;
        let select = meta_with_utility("selectDirect");
        settled(&mut app, down([760.0, 760.0]), &select).await;
        settled(&mut app, up([760.0, 760.0]), &select).await;
        let shape = meta_with_utility("shapeRect");
        settled(&mut app, down([100.0, 600.0]), &shape).await;
        settled(&mut app, drag([200.0, 700.0], Vec::new()), &shape).await;
        settled(&mut app, up([200.0, 700.0]), &shape).await;
        assert_eq!(app.snapshot().expect("snapshot after the shape").layers.len(), layers + 2, "{length} samples: the stroke and the shape stand");
    }
}

/// 🎯️ Law: a press on a shape selects it, when the scene of the current revision is ready and when it is still being prepared.
#[semio_framework_async_macros::async_test]
async fn a_press_on_a_shape_selects_it_before_and_after_its_scene_is_ready() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    for late in [false, true] {
        let (mut app, mut meta) = inline_selection_app().await;
        let mut target = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Target".to_string().into()).expect("nonempty authored identity"), "Target");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut target).attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [0.2, 0.7, 0.6, 1.0] });
        let target_id = layer_id(&target).to_string();
        load_drawing_fixture(&mut app, &DrawingSnapshot { id: "late-scene".into(), layers: vec![target].into(), ..Default::default() }).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
        let down = DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 400.0, y: 300.0, width: 800.0, height: 600.0, ..Default::default() });
        let up = DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 400.0, y: 300.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false });
        if late {
            let fill = DrawingCommand::EditFill(semio_s_artifact_draw_drawing_editor_commands::edit_fill::EditFill { layer_id: target_id.clone(), edit: Box::new(semio_s_artifact_draw_drawing_model::fill::FillEdit::Type { value: semio_s_artifact_draw_drawing_model::fill::FillType::LinearGradient }) });
            settled(&mut app, fill, &meta).await;
            let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
            semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &down, &meta, policy, &mut identity, app.1.cx()).await.expect("the press");
            turn_then_render(&mut app, &meta, 32).await;
            artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("the press settles once its scene is there");
        } else {
            settled(&mut app, down, &meta).await;
        }
        settled(&mut app, up, &meta).await;
        assert_eq!(selected_strokes(&app).await, vec![target_id.clone()], "late {late}: the pressed shape is selected");
    }
}

/// 🖱️ A selection app whose shape was changed after the last render, so the next hit test finds no scene yet.
async fn an_app_before_its_scene() -> (DrawingAppFixture, semio_plugin::ActionMeta) {
    let (mut app, mut meta) = inline_selection_app().await;
    let target = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Target".to_string().into()).expect("nonempty authored identity"), "Target");
    load_drawing_fixture(&mut app, &DrawingSnapshot { id: "late-press".into(), layers: vec![target].into(), ..Default::default() }).await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
    let fill = DrawingCommand::EditFill(semio_s_artifact_draw_drawing_editor_commands::edit_fill::EditFill { layer_id: "Target".into(), edit: Box::new(semio_s_artifact_draw_drawing_model::fill::FillEdit::Type { value: semio_s_artifact_draw_drawing_model::fill::FillType::LinearGradient }) });
    settled(&mut app, fill, &meta).await;
    (app, meta)
}

/// ⏳️ Law: a press whose scene never comes ends with a sentence of its own, and the next gesture still draws.
#[semio_framework_async_macros::async_test]
async fn a_press_whose_scene_never_comes_ends_and_frees_the_queue() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let (mut app, meta) = an_app_before_its_scene().await;
    let down = DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 400.0, y: 300.0, width: 800.0, height: 600.0, ..Default::default() });
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &down, &meta, policy, &mut identity, app.1.cx()).await.expect("the press");
    let grant = app.1.cx().original_turn_ceiling().0;
    let (mut faults, started) = (String::new(), std::time::Instant::now());
    while !faults.contains("drawing.gesture.press-unanswered") {
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "the press still waits: {}", semio_plugin::PluginApp::typed_operation_diagnostic(&app.0));
        semio_plugin::artifact_app_laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("one turn");
        app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("publication unit");
        semio_plugin::PluginApp::maintenance_step(&mut app.0, app.1.cx(), policy.maintenance).expect("maintenance");
        while let Some(mut page) = semio_plugin::artifact_app_laws::take_fixture_result_page(&mut app.0, meta.instance_id, policy.preparation, app.1.cx()).expect("presented page") {
            if page.lane == semio_plugin::app::TypedOperationResultLane::Fault { faults.push_str(&String::from_utf8_lossy(page.bytes())); }
            let token = semio_plugin::artifact_app_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("page close");
            semio_plugin::PluginApp::acknowledge_typed_operation_result(&mut app.0, token).expect("acknowledgement");
        }
    }
    artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("the refused press ends");
    let shape = meta_with_utility("shapeRect");
    let layers = app.snapshot_ref().layers.len();
    settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 100.0, y: 100.0, width: 800.0, height: 600.0, ..Default::default() }), &shape).await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 200.0, y: 200.0, width: 800.0, height: 600.0, samples: Vec::new() }), &shape).await;
    settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 200.0, y: 200.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &shape).await;
    assert_eq!(app.snapshot_ref().layers.len(), layers + 1, "the queue goes on");
}

/// 🔁️ Law: a press whose scene moved on to a newer revision asks again with the same point instead of faulting.
#[semio_framework_async_macros::async_test]
async fn a_press_under_a_newer_scene_asks_again() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let (mut app, meta) = an_app_before_its_scene().await;
    let down = DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 400.0, y: 300.0, width: 800.0, height: 600.0, ..Default::default() });
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &down, &meta, policy, &mut identity, app.1.cx()).await.expect("the press");
    let document = app.snapshot().expect("the document");
    let newer = semio_s_artifact_draw_drawing_scene::identity::SceneIdentity { instance: meta.instance_id, base: 0, generation: u64::MAX, revision: [9; 32] };
    assert!(semio_s_artifact_draw_drawing_scene_mounted::prepare_query(newer, &document), "a newer revision claims the scene");
    let receipt = artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("the press ends without a fault");
    assert!(!receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Fault), "no fault notice: {:?}", receipt.lanes);
    assert!(receipt.effects.iter().any(|effect| matches!(effect, Effect::DispatchAction { action, .. } if action == "canvasPointerDown")), "the press asks again: {:?}", receipt.effects);
}

/// 🧺️ Law: the press that is sent again selects what is under it, unless a newer press, Escape or another tool came first; then it changes nothing.
#[semio_framework_async_macros::async_test]
async fn a_press_sent_again_falls_away_behind_newer_input() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let press = |x: f64, y: f64, asked: Option<u64>| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: 800.0, height: 600.0, checkpoint_pending_work: asked, ..Default::default() });
    let release = |x: f64, y: f64| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false });
    for meanwhile in ["nothing", "press", "escape", "utility", "tool"] {
        let (mut app, mut meta) = an_app_before_its_scene().await;
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &press(400.0, 300.0, None), &meta, policy, &mut identity, app.1.cx()).await.expect("the press");
        let document = app.snapshot().expect("the document");
        let newer = semio_s_artifact_draw_drawing_scene::identity::SceneIdentity { instance: meta.instance_id, base: 0, generation: u64::MAX, revision: [9; 32] };
        assert!(semio_s_artifact_draw_drawing_scene_mounted::prepare_query(newer, &document), "a newer revision claims the scene");
        artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("the press ends and asks again");
        settled(&mut app, release(400.0, 300.0), &meta).await;
        match meanwhile {
            "press" => {
                settled(&mut app, press(20.0, 20.0, None), &meta).await;
                settled(&mut app, release(20.0, 20.0), &meta).await;
            }
            "escape" => {
                settled(&mut app, DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {}), &meta).await;
            }
            "utility" => std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectLasso".into()),
            "tool" => {
                let view = std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap());
                view.active_utility_id = None;
                view.active_tool_id = Some("pen".into());
            }
            _ => {}
        }
        settled(&mut app, press(400.0, 300.0, Some(1)), &meta).await;
        let expected = if meanwhile == "nothing" { vec!["Target".to_string()] } else { Vec::new() };
        assert_eq!(selected_strokes(&app).await, expected, "{meanwhile}");
    }
}

/// 🪟️ Interleaved gestures stay local when one window commits or cancels.
#[semio_framework_async_macros::async_test]
async fn two_canvas_windows_keep_their_own_shape_gestures() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("two-windows.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let (mut app, meta) = inline_selection_app().await;
        let scoped = |id: &str| {
            let mut action = meta.clone();
            action.view_state = Some(ViewModel {
                window_id: Some(id.into()), focused_window_id: Some(id.into()), active_tool_id: Some("shapeRect".into()),
                window_instances: ["left", "right"].into_iter().map(|id| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: "drawing-composite".into() }).collect(),
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            }.into());
            action
        };
        let left = scoped("left");
        let mut right = scoped("right");
        let before = app.snapshot().unwrap().layers.len();
        let down = |x, y| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { x, y, width: 800.0, height: 600.0, ..Default::default() });
        let travel = |x, y| DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { x, y, width: 800.0, height: 600.0, world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, samples: Vec::new() });
        let up = |x, y, cancelled| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { x, y, width: 800.0, height: 600.0, world_x: None, world_y: None, shift: false, alt: false, ctrl: false, meta: false, cancelled });
        settled(&mut app, down(100.0, 100.0), &left).await;
        settled(&mut app, travel(180.0, 180.0), &left).await;
        settled(&mut app, down(300.0, 200.0), &right).await;
        settled(&mut app, travel(390.0, 290.0), &right).await;
        let (_, receipt) = settled(&mut app, up(180.0, 180.0, row["left"] == "cancel"), &left).await;
        if row["left"] == "commit" {
            assert!(receipt.effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { tool_id } if tool_id.is_empty())));
            std::sync::Arc::make_mut(right.view_state.as_mut().unwrap()).active_tool_id = None;
        }
        settled(&mut app, up(390.0, 290.0, false), &right).await;
        assert_eq!(app.snapshot().unwrap().layers.len(), before + row["expectedLayers"].as_u64().unwrap() as usize, "{row}");
        artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close drawing fixture");
    }
}

#[semio_framework_async_macros::async_test]
async fn shape_rect_drag_commits_one_layer_and_requests_utility_reset() {
    let mut app = drawing_app().await;
    let utility_meta = meta_with_utility("shapeRect");
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 500.0,
            y: 400.0,
            width: 1000.0,
            height: 800.0,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &utility_meta,
    )
    .await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 600.0, y: 500.0, width: 1000.0, height: 800.0, samples: Vec::new() }), &utility_meta).await;
    let (result, receipt) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 600.0, y: 500.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
    assert!(result.mutations.is_empty(), "the migrated gesture retains its operation until publication");
    assert_one_artifact_publication(&receipt);
    let projection = app.snapshot().unwrap();
    assert!(projection.layers.iter().any(|layer| matches!(layer, DrawingLayerNode::Shape(shape) if shape.shape_kind == "rect")));
    assert!(
        matches!(
            receipt.effects.as_slice(),
            [Effect::SetActiveTool { tool_id }] if tool_id.is_empty()
        ),
        "the canvas returns to select-direct via a host effect, not a document operation"
    );
}

#[semio_framework_async_macros::async_test]
async fn pen_draft_commits_path_layer_on_enter() {
    let mut app = drawing_app().await;
    let utility_meta = meta_with_utility("pen");
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 400.0,
            y: 300.0,
            width: 800.0,
            height: 600.0,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &utility_meta,
    )
    .await;
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 500.0,
            y: 300.0,
            width: 800.0,
            height: 600.0,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &utility_meta,
    )
    .await;
    let (result, receipt) = settled(&mut app, DrawingCommand::CanvasCommitDraft(canvas_commit_draft::CanvasCommitDraft {}), &utility_meta).await;
    assert!(result.mutations.is_empty(), "the migrated gesture retains its operation until publication");
    assert_one_artifact_publication(&receipt);
    let projection = app.snapshot().unwrap();
    assert!(projection.layers.iter().any(|layer| matches!(layer, DrawingLayerNode::Path(path) if !path.segments.is_empty())));
    let created=projection.layers.last().unwrap();
    assert_eq!(selected_strokes(&app).await,vec![layer_id(created).to_string()]);
    assert!(semio_s_artifact_draw_drawing_model::layer_base(created).attributes.stroke.as_ref().is_some_and(|stroke|stroke.width>0.0));
    assert!(!receipt.effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })));
}

/// 🖊️ Law: Escape on a pen or polygon draft of two points ends it there: the path is kept, selected and one undo takes it away.
#[semio_framework_async_macros::async_test]
async fn canvas_escape_keeps_a_draft_of_two_points() {
    for utility in ["pen", "shapePolygon"] {
        let mut app = drawing_app().await;
        let before = app.snapshot().unwrap().layers.len();
        let utility_meta = meta_with_utility(utility);
        for x in [400.0, 500.0] {
            settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y: 300.0, width: 800.0, height: 600.0, ..Default::default() }), &utility_meta).await;
            settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y: 300.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
        }
        let (_, receipt) = settled(&mut app, DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {}), &utility_meta).await;
        assert_one_artifact_publication(&receipt);
        let after = app.snapshot().unwrap();
        assert_eq!(after.layers.len(), before + 1, "{utility}: the drawn points stay");
        assert_eq!(selected_strokes(&app).await, vec![layer_id(after.layers.last().unwrap()).to_string()], "{utility}");
        artifact_laws::settle_history_verb_as(&mut app.0, "undo", &utility_meta, utility_meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        assert_eq!(app.snapshot().unwrap().layers.len(), before, "{utility}: one undo takes it away");
    }
}

#[semio_framework_async_macros::async_test]
async fn canvas_escape_cancels_draft_without_committing() {
    let mut app = drawing_app().await;
    let before = app.snapshot().unwrap().layers.len();
    let utility_meta = meta_with_utility("pen");
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 400.0,
            y: 300.0,
            width: 800.0,
            height: 600.0,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &utility_meta,
    )
    .await;
    let (result, _) = settled(&mut app, DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {}), &utility_meta).await;
    assert!(result.mutations.is_empty());
    assert_eq!(app.snapshot().unwrap().layers.len(), before);
}

#[semio_framework_async_macros::async_test]
async fn direct_drag_projects_without_editing_and_publishes_only_on_release() {
    let surface_behavior: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🎬️surface-behavior/🔣️.json")).expect("shared surface behavior fixture");
    let law = surface_behavior["cases"].as_array().unwrap().iter().find(|entry| entry["id"] == "draw-canvas2d").expect("Draw surface behavior");
    assert_eq!(law["appId"], "s.draw.drawing@1/*#editor");
    assert_eq!(law["terminalPolicy"], "cancelled-action-discards-draft");
    assert_eq!(law["publishedOnCancel"][0]["action"], "canvasPointerUp");
    assert_eq!(law["publishedOnCancel"][0]["cancelled"], true);
    for cancelled in [true, false] {
        let (mut app, mut meta) = inline_selection_app().await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
        let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Drag target")).to_string().into()).expect("nonempty authored identity"), "Drag target");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid{color:[0.0,0.0,0.0,1.0]});
        let id = layer_id(&layer).to_string();
        let snapshot = DrawingSnapshot { id: "direct-drag".into(), layers: vec![layer].into(), ..Default::default() };
        load_drawing_fixture(&mut app, &snapshot).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        let before = app.snapshot().unwrap();
        let view = meta.view_state.as_ref().unwrap();
        let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, view).await.unwrap());
        let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
        let original = records.iter().find(|record| record["id"] == id).unwrap()["transform"].clone();
        let (_, down) = settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 400.0, y: 300.0, width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
        assert!(!down.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        assert_eq!(app.snapshot().unwrap(), before);
        let (_, moved) = settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 430.0, y: 320.0, width: 800.0, height: 600.0, samples: vec![[410.0,310.0],[430.0,320.0]] }), &meta).await;
        assert!(!moved.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        assert_eq!(app.snapshot().unwrap(), before);
        let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, view).await.unwrap());
        let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
        let preview = &records.iter().find(|record| record["id"] == id).unwrap()["transform"];
        assert_eq!(preview[4].as_f64().unwrap(), original[4].as_f64().unwrap() + 30.0);
        assert_eq!(preview[5].as_f64().unwrap(), original[5].as_f64().unwrap() + 20.0);
        let (_, released) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 430.0, y: 320.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled }), &meta).await;
        if cancelled {
            assert!(!released.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
            assert_eq!(app.snapshot().unwrap(), before);
            assert_eq!(law["artifactAfterCancel"], "unchanged");
            let (_, stale_move) = settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 450.0, y: 340.0, width: 800.0, height: 600.0, samples: vec![[450.0,340.0]] }), &meta).await;
            let (_, stale_up) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 450.0, y: 340.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
            assert!(!stale_move.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
            assert!(!stale_up.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
            assert_eq!(app.snapshot().unwrap(), before, "a stale move/up that crosses the renderer fence still cannot mutate the Draw document");
            settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 400.0, y: 300.0, width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
            settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 430.0, y: 320.0, width: 800.0, height: 600.0, samples: vec![[430.0,320.0]] }), &meta).await;
            let (_, fresh) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 430.0, y: 320.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
            assert_one_artifact_publication(&fresh);
            let after = app.snapshot().unwrap();
            let transform = &semio_s_artifact_draw_drawing_model::layer_base(&after.layers[0]).transform;
            assert!((transform.x-30.0).abs()<1e-10&&(transform.y-20.0).abs()<1e-10);
        } else {
            assert_one_artifact_publication(&released);
            assert_eq!(law["freshGestureResult"], "one-artifact-publication");
            let after = app.snapshot().unwrap();
            let transform = &semio_s_artifact_draw_drawing_model::layer_base(&after.layers[0]).transform;
            assert!((transform.x-30.0).abs()<1e-10);
            assert!((transform.y-20.0).abs()<1e-10);
        }
    }
}

fn drawing_composite_shape_meta() -> semio_plugin::ActionMeta {
    use semio_plugin::{ViewSessionIdentity, ViewWindowInstance};
    let view = ViewModel {
        active_utility_by_window_id: [(DRAWING_PLAY_WINDOW_CANVAS.to_string(), None)].into(),
        window_id: Some(DRAWING_PLAY_WINDOW_CANVAS.into()),
        active_window_kind_id: Some(DRAWING_PLAY_WINDOW_CANVAS.into()),
        active_tool_id: Some("shapeRect".into()),
        focused_window_id: Some(DRAWING_PLAY_WINDOW_CANVAS.into()),
        window_instances: vec![ViewWindowInstance { id: DRAWING_PLAY_WINDOW_CANVAS.into(), window_kind_id: DRAWING_PLAY_WINDOW_CANVAS.into() }],
        session_identity: Some(ViewSessionIdentity { user_id: "draw-repeat-owner".into(), display_name: "Draw Repeat Owner".into() }),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    semio_plugin::ActionMeta { view_state: Some(view.into()), ..artifact_laws::meta("local") }
}

fn drawing_gesture_observation(meta: &semio_plugin::ActionMeta, receipt: &artifact_laws::TypedOperationFixtureReceipt) -> String {
    let view = meta.view_state.as_ref().expect("drawing composite view");
    format!(
        "utility={} window={:?} session={:?} operations={:?} revisions={:?} lanes={:?} completions={}",
        drawing_active_utility(view),
        view.window_id,
        view.session_identity,
        receipt.completion_operations,
        receipt.revisions,
        receipt.lanes,
        receipt.completions
    )
}

fn has_direct_select_reset(receipt: &artifact_laws::TypedOperationFixtureReceipt) -> bool {
    receipt.effects.iter().any(|effect| {
        matches!(effect, Effect::SetActiveTool { tool_id } if tool_id.is_empty())
    })
}

/// 🖱️ Draw10's real retained-owner order: idle hover, rectangle drag, published revision, a fresh
/// per-window view rearm, then one non-overlapping rectangle drag through the same production owner.
#[semio_framework_async_macros::async_test]
async fn repeated_shape_rect_gestures_from_fresh_published_views_commit_distinct_layers_and_reset_twice() {
    let mut app = drawing_app().await;
    let first_meta = drawing_composite_shape_meta();
    let first_view = first_meta.view_state.as_ref().expect("first drawing-composite view");
    let initial_tree = rendered_drawing_canvas(&mut app, None, first_view).await.expect("initial drawing-composite render");
    drop(initial_tree);
    let before = app.snapshot().expect("initial Drawing snapshot").layers.len();
    let width = 1587.0;
    let height = 907.0;

    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 396.75, y: 317.45, width, height, samples: Vec::new() }), &first_meta).await;
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 396.75,
            y: 317.45,
            width,
            height,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &first_meta,
    )
    .await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 603.06, y: 453.5, width, height, samples: Vec::new() }), &first_meta).await;
    let (_first_up, first_receipt) = settled(
        &mut app,
        DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 603.06, y: 453.5, width, height, shift: false, ctrl: false, meta: false, cancelled: false }),
        &first_meta,
    )
    .await;
    let first_observation = drawing_gesture_observation(&first_meta, &first_receipt);
    let first_layer_count = app.snapshot().expect("first published Drawing snapshot").layers.len();
    let first_reset = has_direct_select_reset(&first_receipt);

    let second_meta = drawing_composite_shape_meta();
    let second_view = second_meta.view_state.as_ref().expect("fresh post-publication drawing-composite view");
    let refreshed_tree = rendered_drawing_canvas(&mut app, None, second_view).await.expect("post-publication drawing-composite render");
    drop(refreshed_tree);
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 825.24, y: 317.45, width, height, samples: Vec::new() }), &second_meta).await;
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 825.24,
            y: 317.45,
            width,
            height,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &second_meta,
    )
    .await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 1031.55, y: 453.5, width, height, samples: Vec::new() }), &second_meta).await;
    let (_second_up, second_receipt) = settled(
        &mut app,
        DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 1031.55, y: 453.5, width, height, shift: false, ctrl: false, meta: false, cancelled: false }),
        &second_meta,
    )
    .await;
    let second_observation = drawing_gesture_observation(&second_meta, &second_receipt);
    let second_reset = has_direct_select_reset(&second_receipt);
    let second_layer_count = app.snapshot().expect("twice-published Drawing snapshot").layers.len();

    let third_meta = drawing_composite_shape_meta();
    let third_view = third_meta.view_state.as_ref().expect("fresh identical-geometry drawing-composite view");
    let third_tree = rendered_drawing_canvas(&mut app, None, third_view).await.expect("identical-geometry drawing-composite render");
    drop(third_tree);
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 825.24, y: 317.45, width, height, samples: Vec::new() }), &third_meta).await;
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 825.24,
            y: 317.45,
            width,
            height,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &third_meta,
    )
    .await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 1031.55, y: 453.5, width, height, samples: Vec::new() }), &third_meta).await;
    let (_third_up, third_receipt) = settled(
        &mut app,
        DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 1031.55, y: 453.5, width, height, shift: false, ctrl: false, meta: false, cancelled: false }),
        &third_meta,
    )
    .await;
    let third_observation = drawing_gesture_observation(&third_meta, &third_receipt);
    let third_reset = has_direct_select_reset(&third_receipt);

    let projection = app.snapshot().expect("three-times-published Drawing snapshot");
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    retire_owned_fixture_view(first_meta);
    retire_owned_fixture_view(second_meta);
    retire_owned_fixture_view(third_meta);
    assert_eq!(first_layer_count, before + 1, "first rectangle publication: {first_observation}");
    assert!(first_reset, "first PointerUp returns its exact drawing-composite utility to Direct Select: {first_observation}");
    assert!(second_reset, "second PointerUp returns its exact drawing-composite utility to Direct Select: {second_observation}");
    assert_eq!(second_layer_count, before + 2, "two retained-owner gestures publish two layers; first=[{first_observation}] second=[{second_observation}]");
    assert!(third_reset, "identical-geometry PointerUp returns its exact drawing-composite utility to Direct Select: {third_observation}");
    assert_eq!(projection.layers.len(), before + 3, "a separate identical-geometry creation still publishes a third layer; second=[{second_observation}] third=[{third_observation}]");
    let [DrawingLayerNode::Shape(first), DrawingLayerNode::Shape(second), DrawingLayerNode::Shape(third)] = [projection.layers.get(before).unwrap(),projection.layers.get(before+1).unwrap(),projection.layers.get(before+2).unwrap()] else {
        panic!("all retained-owner additions are shape layers; first=[{first_observation}] second=[{second_observation}] third=[{third_observation}]")
    };
    let first_rect = first.rect.as_ref().expect("first rectangle geometry");
    let second_rect = second.rect.as_ref().expect("second rectangle geometry");
    let third_rect = third.rect.as_ref().expect("identical rectangle geometry");
    assert_eq!((first.shape_kind.eq_str("rect"), second.shape_kind.eq_str("rect"), third.shape_kind.eq_str("rect")), (true, true, true));
    assert_ne!(first.base.id, second.base.id, "two commits own distinct layer identities; first=[{first_observation}] second=[{second_observation}]");
    assert!(first_rect.x + first_rect.width < second_rect.x, "the two physical coordinate ranges remain non-overlapping; first={first_rect:?} second={second_rect:?}");
    assert_eq!(second_rect, third_rect, "the third creation intentionally repeats the second geometry");
    assert_ne!(second.base.id, third.base.id, "separate identical-geometry creations own distinct identities; second=[{second_observation}] third=[{third_observation}]");
}

/// 🖱️ One press, move and release of `utility` over a fresh drawing, settled the way the host settles it: the receipt, the layer count before and the document after.
async fn drag_shape(utility: &str) -> (artifact_laws::TypedOperationFixtureReceipt, usize, DrawingSnapshot) {
    let mut app = drawing_app().await;
    let utility_meta = meta_with_utility(utility);
    let before = app.snapshot().unwrap().layers.len();
    settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 500.0, y: 400.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() }), &utility_meta).await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 600.0, y: 500.0, width: 1000.0, height: 800.0, samples: Vec::new() }), &utility_meta).await;
    let (_, receipt) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 600.0, y: 500.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
    (receipt, before, app.snapshot().unwrap())
}

/// ⭕️ A shapeEllipse drag commits one ellipse layer and returns the canvas to select-direct.
#[semio_framework_async_macros::async_test]
async fn shape_ellipse_drag_commits_one_ellipse_layer_and_requests_utility_reset() {
    let (receipt, before, document) = drag_shape("shapeEllipse").await;
    assert_one_artifact_publication(&receipt);
    assert_eq!(document.layers.len(), before + 1);
    let Some(DrawingLayerNode::Shape(shape)) = document.layers.last() else { panic!("the drag commits a shape layer") };
    assert!(shape.shape_kind == "ellipse" && shape.rect.is_none() && shape.line.is_none());
    let ellipse = shape.ellipse.as_ref().expect("ellipse geometry");
    assert!(ellipse.rx > 0.0 && ellipse.ry > 0.0);
    assert!(matches!(receipt.effects.as_slice(), [Effect::SetActiveTool { tool_id }] if tool_id.is_empty()));
}

/// ➖️ A shapeLine drag commits one line layer and returns the canvas to select-direct.
#[semio_framework_async_macros::async_test]
async fn shape_line_drag_commits_one_line_layer_and_requests_utility_reset() {
    let (receipt, before, document) = drag_shape("shapeLine").await;
    assert_one_artifact_publication(&receipt);
    assert_eq!(document.layers.len(), before + 1);
    let Some(DrawingLayerNode::Shape(shape)) = document.layers.last() else { panic!("the drag commits a shape layer") };
    assert!(shape.shape_kind == "line" && shape.rect.is_none() && shape.ellipse.is_none());
    let line = shape.line.as_ref().expect("line geometry");
    assert!(line.x1 != line.x2 || line.y1 != line.y2);
    assert!(matches!(receipt.effects.as_slice(), [Effect::SetActiveTool { tool_id }] if tool_id.is_empty()));
}

#[semio_framework_async_macros::async_test]
async fn eyedropper_applies_the_sampled_style_to_the_selection_in_one_publication() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/🖌️style-transfer/🧪️tests/🧫️fixtures/👁️gesture/🔣️.json")).expect("eyedropper gesture rows");
    for row in rows.as_array().unwrap() {
        let (mut app, mut meta) = inline_selection_app().await;
        let layer = |name: &str, color: [f64; 4], x: f64| {
            let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity"), name);
            let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
            base.attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color });
            base.transform.x = x;
            layer
        };
        let color = |key: &str| serde_json::from_value::<[f64; 4]>(row[key].clone()).unwrap();
        let target = layer("Target", color("target"), 0.0);
        let target_id = layer_id(&target).to_string();
        let snapshot = DrawingSnapshot { id: "eyedropper".into(), layers: vec![target, layer("Source", color("source"), 200.0)].into(), ..Default::default() };
        load_drawing_fixture(&mut app, &snapshot).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
        settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 400.0, y: 300.0, width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 400.0, y: 300.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
        assert_eq!(selected_strokes(&app).await, vec![target_id.clone()]);
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("eyedropper".into());
        let point = serde_json::from_value::<[f64; 2]>(row["sample"].clone()).unwrap();
        let (_, receipt) = settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: point[0], y: point[1], width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
        if row["publishes"].as_bool().unwrap() {
            assert_one_artifact_publication(&receipt);
        } else {
            assert!(!receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact), "{}", row["name"]);
        }
        let after = app.snapshot().unwrap();
        let target = semio_s_artifact_draw_drawing_model::find_drawing_layer(&after, &target_id).expect("target layer");
        assert!(matches!(&semio_s_artifact_draw_drawing_model::layer_base(target).attributes.fill, Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: fill }) if *fill == color("expected")), "{}", row["name"]);
        assert_eq!(after.layers.len(), 2);
    }
}

/// 🔤️ The overlay the canvas window currently publishes, `None` when nothing is being typed.
async fn published_text_edit(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta) -> Option<serde_json::Value> {
    let scene = canvas_scene(rendered_drawing_canvas(app, None, meta.view_state.as_ref().unwrap()).await.unwrap());
    let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
    records.iter().find(|record| record["role"] == "meta").and_then(|record| record.get("textEdit").cloned())
}

async fn text_tool_app() -> (DrawingAppFixture, semio_plugin::ActionMeta) {
    let (mut app, mut meta) = inline_selection_app().await;
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_tool_id = Some("text".into());
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    (app, meta)
}

async fn text_tool_drag(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, start: [f64; 2], end: [f64; 2]) {
    let (_, down) = settled(app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: start[0], y: start[1], width: 800.0, height: 600.0, ..Default::default() }), meta).await;
    assert!(!down.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
    let (_, up) = settled(app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: end[0], y: end[1], width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), meta).await;
    assert!(!up.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact), "opening a field edits nothing");
}

async fn commit_text(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, id: &str, value: &str) {
    let (_, receipt) = settled(app, DrawingCommand::TextEditCommit(semio_s_artifact_draw_drawing_editor_commands::text_edit_commit::TextEditCommit { id: id.into(), value: value.into() }), meta).await;
    assert_one_artifact_publication(&receipt);
    assert!(published_text_edit(app, meta).await.is_none());
}

fn text_layers(app: &DrawingAppFixture) -> Vec<(String, String)> {
    app.snapshot().unwrap().layers.iter().filter_map(|layer| match layer {
        DrawingLayerNode::Text(text) => Some((layer_id(layer).to_string(), text.content.to_string_owner())),
        _ => None,
    }).collect()
}

#[semio_framework_async_macros::async_test]
async fn text_tool_places_then_reopens_a_text_on_click() {
    let (mut app, meta) = text_tool_app().await;
    text_tool_drag(&mut app, &meta, [300.0, 300.0], [300.0, 300.0]).await;
    let draft = published_text_edit(&mut app, &meta).await.expect("a click opens a draft");
    assert!(draft.get("width").is_none());
    commit_text(&mut app, &meta, draft["id"].as_str().unwrap(), "Hello world").await;
    let [(layer, _)]: [(String, String); 1] = text_layers(&app).try_into().expect("one text layer");
    text_tool_drag(&mut app, &meta, [312.0, 300.0], [312.0, 300.0]).await;
    let edit = published_text_edit(&mut app, &meta).await.expect("a click on the text edits it");
    assert_eq!(edit["value"], "Hello world");
    commit_text(&mut app, &meta, edit["id"].as_str().unwrap(), "Changed").await;
    assert_eq!(text_layers(&app), vec![(layer, "Changed".to_string())]);
}

#[semio_framework_async_macros::async_test]
async fn text_tool_drag_opens_a_box_through_the_window_lane() {
    let (mut app, meta) = text_tool_app().await;
    text_tool_drag(&mut app, &meta, [500.0, 260.0], [340.0, 360.0]).await;
    let draft = published_text_edit(&mut app, &meta).await.expect("a drag opens a draft");
    assert_eq!(draft["width"].as_f64(), Some(160.0));
    let (_, typed) = settled(&mut app, DrawingCommand::TextEditInput(semio_s_artifact_draw_drawing_editor_commands::text_edit_input::TextEditInput { id: draft["id"].as_str().unwrap().into(), value: "boxed".into(), refused: None }), &meta).await;
    assert!(!typed.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
    assert_eq!(published_text_edit(&mut app, &meta).await.unwrap()["value"], "boxed");
    settled(&mut app, DrawingCommand::TextEditCancel(semio_s_artifact_draw_drawing_editor_commands::text_edit_cancel::TextEditCancel { id: draft["id"].as_str().unwrap().into() }), &meta).await;
    assert!(published_text_edit(&mut app, &meta).await.is_none());
    assert!(text_layers(&app).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn typed_text_outlives_a_removed_or_locked_target() {
    for lock in [false, true] {
        let (mut app, meta) = text_tool_app().await;
        text_tool_drag(&mut app, &meta, [300.0, 300.0], [300.0, 300.0]).await;
        let draft = published_text_edit(&mut app, &meta).await.unwrap();
        commit_text(&mut app, &meta, draft["id"].as_str().unwrap(), "old").await;
        let [(layer, _)]: [(String, String); 1] = text_layers(&app).try_into().expect("one text layer");
        settled(&mut app, DrawingCommand::EditText(semio_s_artifact_draw_drawing_editor_commands::edit_text::EditText { layer_id: Some(layer.clone()) }), &meta).await;
        let edit = published_text_edit(&mut app, &meta).await.unwrap();
        assert_eq!(edit["closing"], false);
        let other = if lock {
            DrawingCommand::PatchLayer(patch_layer::PatchLayer { layer_id: layer.clone(), field: "locked".into(), value: "true".into() })
        } else {
            DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: layer.clone() })
        };
        settled(&mut app, other, &meta).await;
        assert_eq!(published_text_edit(&mut app, &meta).await.unwrap()["closing"], true);
        commit_text(&mut app, &meta, edit["id"].as_str().unwrap(), "typed").await;
        assert!(text_layers(&app).iter().any(|(id, content)| content == "typed" && *id != layer));
    }
}

/// 🌍️ A refit cannot remap samples already captured by the canvas.
#[semio_framework_async_macros::async_test]
async fn retained_pencil_uses_world_samples_across_a_camera_change() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🌉️args-bridge/🔣️world.json")).unwrap();
    let decode = |action: &str, row: &serde_json::Value| {
        let args = semio_framework_pack_json::from_json_str(&row.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        semio_s_artifact_draw_drawing_editor::args_bridge::command_from_action(action, Some(&args)).unwrap()
    };
    let mut app = drawing_app().await;
    let meta = meta_with_utility("pencil");
    let before = app.snapshot_ref().layers.len();
    settled(&mut app, decode("canvasPointerDown", &rows["down"]), &meta).await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 100.0, y: 200.0, zoom: 2.0 } }), &meta).await;
    settled(&mut app, decode("canvasPointerMove", &rows["move"]), &meta).await;
    settled(&mut app, decode("canvasPointerUp", &rows["up"]), &meta).await;
    let snapshot = app.snapshot_ref();
    assert_eq!(snapshot.layers.len(), before + 1);
    let layer = snapshot.layers.iter().last().unwrap();
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path) = layer else { panic!("pencil creates a path") };
    let first = path.segments.iter().find_map(|segment| match segment { semio_s_artifact_draw_drawing_model::PathSegment::Move { to } => Some(*to), _ => None }).unwrap();
    let last = path.segments.iter().filter_map(|segment| match segment { semio_s_artifact_draw_drawing_model::PathSegment::Move { to } | semio_s_artifact_draw_drawing_model::PathSegment::Line { to } | semio_s_artifact_draw_drawing_model::PathSegment::Cubic { to, .. } => Some(*to), _ => None }).last().unwrap();
    assert_eq!(first, [10.0, 20.0]);
    assert_eq!(last, [12.5, -4.25]);
}
