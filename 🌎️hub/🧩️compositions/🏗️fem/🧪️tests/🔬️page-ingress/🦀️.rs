//! 📥️ The FEM 3D editor driven through the guest entry the shard worker uses: one command page per pick into `poll_kernel_owned`, the per-turn retained-clone ledger of the turns that follow it. See `fem-page-ingress-copies-2026-12-10.md` in the ticket.

use semio_framework::kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceOpenPurpose, ActorInstanceOpenRequest, AppInstanceId, Budget, CommandIngressStatus, CommandPageCursor, Event, FixedCommandPage, RetainedTurnInput, TurnResult, TurnStatus, Effect, MessageEndpoint, PluginInstanceId};
use semio_plugin::artifact_app_laws::{fixture_identity, FixtureUiArena, OriginalFixtureCaller};
use semio_plugin::plugin_runtime::PluginRuntime;
use semio_plugin::reactor_turn_laws::{poll_kernel_owned, ReactorTurnState};
use super::FemApps;

/// 🔖️ The registered id of the 3D editor app, read from the component descriptor.
const FEM3D_EDITOR_APP: &str = "s.fem.fem3d@1/*#editor";
const FEM3D_MODEL_WINDOW: &str = "fem3d-model";
const FEM3D_MODEL_INSTANCE: &str = "model-left";
/// 🏗️ One editor the law drives: its registered app id, its mounted windows `(instance, kind)` and the wire form of the host view context its shell sends for a surface.
pub struct Editor {
    pub app: &'static str,
    pub windows: &'static [(&'static str, &'static str)],
    pub view: fn(Option<&str>) -> Vec<u8>,
}

const EDITOR_3D: Editor = Editor { app: FEM3D_EDITOR_APP, windows: &FEM3D_WINDOWS, view: host_view_wire };

/// 🧮️ What one guest turn copied: the retained-clone ledger delta of the turn and its work units.
#[derive(Clone, Debug, Default)]
pub struct TurnCost {
    pub items: usize,
    pub bytes: usize,
    pub work: u128,
    pub ingress: String,
    pub status: &'static str,
    pub effects: usize,
    pub patches: usize,
}

/// 📥️ What one command cost from its first page to its last quiet turn.
#[derive(Clone, Debug, Default)]
pub struct PageCost {
    pub turns: Vec<TurnCost>,
    }

impl PageCost {
    pub fn items(&self) -> usize {
        self.turns.iter().map(|turn| turn.items).sum()
    }

    pub fn bytes(&self) -> usize {
        self.turns.iter().map(|turn| turn.bytes).sum()
    }

    pub fn peak(&self) -> (usize, usize) {
        self.turns.iter().fold((0, 0), |peak, turn| (peak.0.max(turn.items), peak.1.max(turn.bytes)))
    }

    pub fn report(&self, label: &str) -> String {
        let rows = self.turns.iter().take(6).enumerate().map(|(index, turn)| format!("    t{index:<3} {:>7} i {:>9} B {:>7} w  {} {} effects {} patches {}", turn.items, turn.bytes, turn.work, turn.ingress, turn.status, turn.effects, turn.patches)).collect::<Vec<_>>().join("\n");
        format!("{label:<28} turns {:>4}  copied {:>9} B {:>6} items  peak turn {:?}\n{rows}", self.turns.len(), self.bytes(), self.items(), self.peak())
    }
}

fn retained_turn(cx: &mut semio_framework_job::StepContext<'_>) -> RetainedTurnInput {
    if cx.original_source_epoch().is_none() {
        cx.bind_original_source_epoch(1).expect("the native turn binds its actor epoch on the caller's parent source supplier");
    }
    RetainedTurnInput {
        operation: cx.operation().0,
        generation: cx.generation().0,
        epoch: cx.original_source_epoch().expect("fixture Source epoch"),
        work: semio_framework::kernel::OriginalActorTurnWork { clock_binding: cx.original_clock_binding().expect("fixture Source clock"), absolute_deadline_us: cx.original_absolute_deadline_us(), fuel: cx.fuel_remaining() },
        grant: cx.retained_grant(),
    }
}

/// 🚚️ One host-shaped guest turn: the `poll` export with the staged command page, measured by the retained-clone ledger of the whole turn.
async fn poll(runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, event: Option<Event>, page: &mut Option<(CommandPageCursor, FixedCommandPage)>, host: &mut OriginalFixtureCaller) -> (TurnResult, TurnCost) {
    thread_local! { static ARENA: FixtureUiArena = FixtureUiArena::admit(); }
    ARENA.with(|_| ());
    let mut event = event;
    let mut cost = TurnCost::default();
    let result = host
        .host_turn(|cx| {
            let budget = Budget::from_retained(retained_turn(cx), 64, 16, 65536, 16);
            let before = cx.retained_progress();
            let work = cx.original_work_units_spent();
            let result = ::semio_framework_async::poll::resolve_ready(poll_kernel_owned(runtime, state, &mut event, page, None, budget, || Some(0), &mut fixture_identity(), cx))?;
            let after = cx.retained_progress();
            cost.items = after.copied_items.saturating_sub(before.copied_items);
            cost.bytes = after.copied_bytes.saturating_sub(before.copied_bytes);
            cost.work = cx.original_work_units_spent().saturating_sub(work);
            Ok(result)
        })
        .expect("one native guest turn");
    cost.ingress = format!("{:?}", result.command_ingress).chars().take(14).collect();
    cost.status = match result.status {
        TurnStatus::Idle => "idle",
        TurnStatus::MoreWork => "more-work",
        TurnStatus::CheckpointReady { .. } => "checkpoint",
        TurnStatus::Faulted(_) => "faulted",
    };
    cost.effects = result.effects.len();
    cost.patches = result.ui_patches.len();
    (result, cost)
}

/// 🚪️ Opens the editor instance the way the host does and acknowledges its Captured receipt.
async fn open_editor(editor: &Editor, runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, instance: u32, host: &mut OriginalFixtureCaller) -> semio_framework::kernel::ActorInstanceLifetime {
    let open = Event::InstanceOpen {
        purpose: ActorInstanceOpenPurpose::Ordinary,
        request: ActorInstanceOpenRequest { activation_generation: 41, instance_id: instance, request_sequence: 8 },
        app_id: AppInstanceId(editor.app.into()),
        actor: protocol::LOCAL_ACTOR_ID.into(),
        config: Vec::new(),
        assets: Vec::new(),
        capabilities: Vec::new(),
        quotas: Default::default(),
    };
    let mut turn = poll(runtime, state, Some(open), &mut None, host).await.0;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if turn.lifecycle_receipt.is_some() {
            break;
        }
        turn = poll(runtime, state, None, &mut None, host).await.0;
    }
    let receipt: ActorInstanceLifecycleReceipt = turn.lifecycle_receipt.expect("the editor open publishes its Captured receipt");
    let ActorInstanceLifecycleReceipt::Captured { lifetime, .. } = receipt else { panic!("the open publishes Captured") };
    poll(runtime, state, Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt })), &mut None, host).await;
    lifetime
}

/// 🚪️ Closes the editor instance the way the host does: accepted, acknowledged, then retired by the idle turns that follow.
async fn close_editor(runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, lifetime: semio_framework::kernel::ActorInstanceLifetime, host: &mut OriginalFixtureCaller) {
    let request = semio_framework::kernel::ActorInstanceCloseRequest { lifetime, request_sequence: 9 };
    let accepted = poll(runtime, state, Some(Event::InstanceClose(request)), &mut None, host).await.0.lifecycle_receipt.expect("the close is accepted");
    poll(runtime, state, Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: accepted })), &mut None, host).await;
    for _ in 0..16_384 {
        if let Some(retired @ ActorInstanceLifecycleReceipt::Retired { .. }) = poll(runtime, state, None, &mut None, host).await.0.lifecycle_receipt {
            for _ in 0..8 {
                poll(runtime, state, Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: retired.clone() })), &mut None, host).await;
                if runtime.guest_lifetimes.borrow().get(lifetime.instance_id).is_none() {
                    return;
                }
            }
            panic!("the exact final ACK never released the structural owner");
        }
    }
    panic!("the instance close never retired");
}

/// 📤️ Every page of one command with the cursor the host stamps on it.
async fn command_pages(instance: u32, seq: u64, command: &protocol::AppCommand) -> Vec<(CommandPageCursor, FixedCommandPage)> {
    let encoded = protocol::encode_app_command(command).await.expect("the fixture command encodes");
    let byte_len = encoded.byte_len();
    let mut reader = semio_framework::kernel::PagedCommandReader::new(encoded);
    let mut body = Vec::with_capacity(byte_len);
    for _ in 0..byte_len {
        body.push(reader.read_byte().expect("the encoded command reads back"));
    }
    let page_count = body.len().div_ceil(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
    body.chunks(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES)
        .enumerate()
        .map(|(index, chunk)| {
            let cursor = CommandPageCursor { owner: u64::from(instance), generation: 1, command_index: 0, command_count: 1, instance, seq, kind: body[0], page_index: index as u32, page_count: page_count as u32, item_count: 0, metadata: 0 };
            (cursor, FixedCommandPage::try_copy_from(chunk).expect("a cut page"))
        })
        .collect()
}

fn text(value: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::String(value.into())
}

/// 🪟️ The windows the host mounts for the editor: the base model and results panes and the history pane.
const FEM3D_WINDOWS: [(&str, &str); 3] = [(FEM3D_MODEL_INSTANCE, FEM3D_MODEL_WINDOW), ("results-left", "fem3d-results"), ("history-left", "fem3d-history")];

thread_local! {
    static TREE_WINDOWS: std::cell::Cell<usize> = const { std::cell::Cell::new(12) };
    static PANEL_JSON_BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(256) };
}

/// 🗣️ The wire form of the host view context of one surface: the live roster, the per-window utilities, the open tree containers and the panel state the shell sends with every call, projected onto the window the surface renders for. Built as plain values so no owned map outlives its encoding.
fn host_view_wire(window: Option<&str>) -> Vec<u8> {
    use semio_framework_value::DslValue;
    let object = |entries: Vec<(&str, DslValue)>| DslValue::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect());
    let number = |value: u64| DslValue::Number(semio_framework_value::Number::from(value));
    let DslValue::Object(mut entries) = semio_framework_value::ToValue::to_value(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)) else { panic!("a view context is an object") };
    let mut put = |key: &str, value: DslValue| {
        entries.retain(|(name, _)| name != key);
        entries.push((key.to_string(), value));
    };
    put("activeModeId", text("edit"));
    put("focusedWindowId", text(FEM3D_MODEL_INSTANCE));
    put("windowInstances", DslValue::Array(FEM3D_WINDOWS.iter().map(|(id, kind)| object(vec![("id", text(id)), ("windowKindId", text(kind))])).collect()));
    put("activeUtilityByWindowId", object(FEM3D_WINDOWS.iter().map(|(id, _)| (*id, text("select"))).collect()));
    put("treeWindows", DslValue::Array((0..TREE_WINDOWS.get()).map(|index| object(vec![("bodyKey", text("framework.panel.inspection")), ("nodeKey", text(&format!("fem3d-play-artifact.section-{index}"))), ("open", DslValue::Bool(index % 2 == 0)), ("offset", number(0)), ("rows", number(24))])).collect()));
    put("panelJson", text(&format!("{{\"inspection\":\"{}\"}}", "x".repeat(PANEL_JSON_BYTES.get()))));
    if let Some(id) = window {
        let kind = FEM3D_WINDOWS.iter().find(|(instance, _)| *instance == id).map(|(_, kind)| *kind).expect("a mounted window");
        put("windowId", text(id));
        put("activeWindowKindId", text(kind));
        put("activeUtilityId", text("select"));
    }
    entries.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    protocol::pack_rt::encode_wire_value(&DslValue::Object(entries))
}

/// 🌐️ Converts a JSON value into the wire values the shell packs: non-negative integers stay integers, the way the crossing carries them.
fn json_to_value(json: &serde_json::Value) -> semio_framework_value::DslValue {
    use semio_framework_value::DslValue;
    match json {
        serde_json::Value::Null => DslValue::Null,
        serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
        serde_json::Value::Number(number) => number.as_u64().map_or_else(|| DslValue::from(json), |integer| DslValue::Number(semio_framework_value::Number::from(integer))),
        serde_json::Value::String(string) => text(string),
        serde_json::Value::Array(items) => DslValue::Array(items.iter().map(json_to_value).collect()),
        serde_json::Value::Object(map) => DslValue::Object(map.iter().map(|(key, value)| (key.clone(), json_to_value(value))).collect()),
    }
}

/// 🪟️ Mounts the surfaces a running editor holds: the three window panes and `panels` app panels, each with its own host view context exactly as the shell sends them.
async fn mount_surfaces(editor: &Editor, runtime: &PluginRuntime<FemApps>, instance: u32, panels: usize) {
    for (id, _) in editor.windows {
        semio_plugin::plugin_runtime::plugin_mount_surface(runtime, instance, (*id).into(), format!("body.{id}"), &(editor.view)(Some(id))).await.expect("the window surface mounts");
    }
    for index in 0..panels {
        semio_plugin::plugin_runtime::plugin_mount_surface(runtime, instance, format!("panel-{index}"), format!("framework.panel.{index}"), &(editor.view)(None)).await.expect("the panel surface mounts");
    }
}

/// 🖱️ The wire command of one framework `interactionSelect` pick of the given scoped targets, addressed to the model window.
fn select_command(seq: u64, targets: &[String]) -> protocol::AppCommand {
    let targets = semio_framework_value::DslValue::Array(targets.iter().map(|id| semio_framework_value::ToValue::to_value(&protocol::InteractionTarget { granularity: "element".into(), id: id.clone() })).collect());
    let arguments = [("domainId", text("fem3d")), ("merge", text("replace")), ("method", text("pick")), ("targets", text(&semio_framework_pack_json::to_json_string(&targets))), ("windowId", text(FEM3D_MODEL_INSTANCE))].into_iter().map(|(key, value)| (key.to_string(), value)).collect();
    let invocation = semio_framework::manifest::ActionInvocation {
        expected_document_revision: None,
        address: semio_framework::manifest::ActionAddress { plugin_id: "fem".into(), app_id: FEM3D_EDITOR_APP.into(), mode_id: "edit".into(), window_kind_id: FEM3D_MODEL_WINDOW.into(), window_instance_id: FEM3D_MODEL_INSTANCE.into(), action_id: "interactionSelect".into() },
        arguments,
    };
    protocol::AppCommand::Command { seq, command: protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation)), view_state: host_view_wire(Some(FEM3D_MODEL_INSTANCE)) }
}

/// 🚚️ Delivers every page of `command` as a shard does (one page per turn, the next only after the status of the last) and then polls until the guest is quiet, acknowledging every result page it publishes the way the shard does (a typed operation parks until its page is acknowledged); the turns are the cost.
async fn drive_command(runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, instance: u32, seq: u64, command: &protocol::AppCommand, host: &mut OriginalFixtureCaller, quiet_turns: usize) -> PageCost {
    let pages = command_pages(instance, seq, command).await;
    let mut cost = PageCost::default();
    let mut owed: Vec<PublishedPage> = Vec::new();
    for page in pages {
        let mut carried = Some(page);
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            let (result, turn) = poll(runtime, state, None, &mut carried, host).await;
            cost.turns.push(turn);
            owed.extend(pages_of(&result.effects));
            match result.command_ingress {
                CommandIngressStatus::CommandComplete(_) | CommandIngressStatus::PageAccepted(_) => break,
                CommandIngressStatus::Fault { fault, .. } => panic!("the command page was refused: {}", String::from_utf8_lossy(&fault)),
                _ => {}
            }
        }
    }
    let mut quiet = 0;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        let event = if owed.is_empty() { None } else { Some(acknowledgement(instance, &owed.remove(0))) };
        let (result, turn) = poll(runtime, state, event, &mut None, host).await;
        let fresh = pages_of(&result.effects);
        let idle = matches!(result.status, TurnStatus::Idle) && result.effects.is_empty() && owed.is_empty();
        owed.extend(fresh);
        cost.turns.push(turn);
        quiet = if idle { quiet + 1 } else { 0 };
        if quiet >= quiet_turns {
            break;
        }
    }
    cost
}

/// 🎯️ Opens the editor with `panels` app panels mounted next to its three window panes and picks one element once per entry of `panel_json_bytes`, each pick carrying a host view whose panel json has that size: equal sizes are equal views. Answers the cost of every pick.
async fn picks(panels: usize, panel_json_bytes: &[usize]) -> Vec<PageCost> {
    let mut host = OriginalFixtureCaller::admit().expect("original page route fixture native host admission");
    let runtime = PluginRuntime::<FemApps>::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).expect("explicit test mounted owner policy");
    let state = std::pin::pin!(ReactorTurnState::new());
    semio_plugin::install_plugin_bundle_result(&runtime, super::plugin());
    let instance = 4_040;
    let lifetime = open_editor(&EDITOR_3D, &runtime, state.as_ref(), instance, &mut host).await;
    mount_surfaces(&EDITOR_3D, &runtime, instance, panels).await;
    let target = protocol::wire::encode_scoped_identity(&["element", "fb1_0"]).expect("a scoped element target");
    let targets = std::slice::from_ref(&target);
    let mut costs = Vec::new();
    for (index, bytes) in panel_json_bytes.iter().enumerate() {
        PANEL_JSON_BYTES.set(*bytes);
        let seq = index as u64 + 1;
        costs.push(drive_command(&runtime, state.as_ref(), instance, seq, &select_command(seq, targets), &mut host, 4).await);
    }
    close_editor(&runtime, state.as_ref(), lifetime, &mut host).await;
    host.retire_host().expect("original page route fixture paid native host retirement");
    costs
}

/// 🎯️ The second of two picks under one host view: the first pays the cold document store, the second is the steady state every later pick repeats.
async fn steady_pick(panels: usize) -> PageCost {
    picks(panels, &[256, 256]).await.pop().expect("two picks")
}

/// 🔬️ Prints the per-turn ledger of one steady pick for several mounted-surface counts; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn page_route_profile() {
    for (panels, trees, panel_json) in [(0, 12, 256), (9, 12, 256), (3, 0, 0), (3, 6, 256), (3, 24, 256), (3, 12, 4096)] {
        TREE_WINDOWS.set(trees);
        PANEL_JSON_BYTES.set(panel_json);
        let cost = steady_pick(panels).await;
        eprintln!("{}", cost.report(&format!("select element, {} surfaces, {trees} tree windows, {panel_json} B panel json (page route)", panels + FEM3D_WINDOWS.len())));
    }
}

/// ⚖️ LAW: a selection pick delivered as a command page copies what the command needs, never one projection of the host view per mounted surface.
///
/// 🐢️ The page turn refreshed every mounted surface from the command's host view: one whole-view clone and one whole-view retirement per surface, even when the view had not changed since the last refresh. With the 12 surfaces of a running editor and the view the shell sends (roster, utilities, open tree containers, panel state) that was 46 000 retained items and 8.9 MB for ONE pick, in the first turn after the page and again when the displaced projections retired, while the same pick through the direct action entry costs about 300 items. The law holds the cost of a pick with 12 surfaces to the cost with 3 plus a small per-surface unit, and pins both to their ceilings.
#[semio_framework_async_macros::async_test]
async fn a_select_command_page_copies_a_bounded_amount_independent_of_the_mounted_surfaces() {
    let few = steady_pick(0).await;
    let many = steady_pick(9).await;
    let (few_items, few_bytes, many_items, many_bytes) = (few.items(), few.bytes(), many.items(), many.bytes());
    assert!(many_items <= few_items + 9 * PER_SURFACE_ITEMS, "12 surfaces copied {many_items} items against {few_items} for 3: a surface must cost at most {PER_SURFACE_ITEMS} items of an unchanged view");
    assert!(many_bytes <= few_bytes + 9 * PER_SURFACE_BYTES, "12 surfaces copied {many_bytes} B against {few_bytes} B for 3: a surface must cost at most {PER_SURFACE_BYTES} B of an unchanged view");
    assert!(many_items <= PICK_ITEMS_CEILING && many_bytes <= PICK_BYTES_CEILING, "one pick through the command page copied {many_items} items and {many_bytes} B, ceilings {PICK_ITEMS_CEILING} items and {PICK_BYTES_CEILING} B");
    TREE_WINDOWS.set(0);
    let bare = steady_pick(9).await;
    TREE_WINDOWS.set(24);
    let open = steady_pick(9).await;
    TREE_WINDOWS.set(12);
    assert!(open.items() <= bare.items() + PER_TREE_WINDOW_ITEMS * 24 && open.bytes() <= bare.bytes() + PER_TREE_WINDOW_BYTES * 24, "24 open tree windows copied {} items / {} B against {} / {} with none: an unchanged host view must cost the same whatever it holds", open.items(), open.bytes(), bare.items(), bare.bytes());
    let switched = picks(9, &[256, 256, 4_096, 4_096]).await;
    let (changed, repeated) = (&switched[2], &switched[3]);
    assert!(changed.items() > 4 * repeated.items(), "a changed host view must be decoded in full ({} items) and only then cached ({} items on the repeat)", changed.items(), repeated.items());
    assert!(repeated.items() <= PICK_ITEMS_CEILING && repeated.bytes() <= PICK_BYTES_CEILING, "the repeat under the new view copied {} items and {} B", repeated.items(), repeated.bytes());
    assert!(many.turns.len() <= PICK_TURNS_CEILING, "one pick settled in {} guest turns, ceiling {PICK_TURNS_CEILING}", many.turns.len());
}

/// 📏️ The ceilings of one steady pick with 12 mounted surfaces: the measured cost plus about 15 percent.
const PICK_ITEMS_CEILING: usize = 1_100;
const PICK_BYTES_CEILING: usize = 640_000;
const PICK_TURNS_CEILING: usize = 6;
/// 📏️ What one more mounted surface may add to a pick whose host view did not change.
/// 📏️ What one more open tree window of an unchanged host view may add to a pick.
const PER_TREE_WINDOW_ITEMS: usize = 4;
const PER_TREE_WINDOW_BYTES: usize = 512;
const PER_SURFACE_ITEMS: usize = 16;
const PER_SURFACE_BYTES: usize = 4_096;

/// 🎬️ Opens the 3D editor with `panels` app panels mounted and dispatches `rounds` typed operations, every one under the same host view: `addNode` as a one-shot app command, or `setCamera` as a window action (the route the 2D pointer commands take). Answers the cost of every command.
async fn typed_commands(panels: usize, rounds: usize, as_action: bool) -> Vec<PageCost> {
    let mut host = OriginalFixtureCaller::admit().expect("original page route fixture native host admission");
    let runtime = PluginRuntime::<FemApps>::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).expect("explicit test mounted owner policy");
    let state = std::pin::pin!(ReactorTurnState::new());
    semio_plugin::install_plugin_bundle_result(&runtime, super::plugin());
    let instance = 4_043;
    let lifetime = open_editor(&EDITOR_3D, &runtime, state.as_ref(), instance, &mut host).await;
    mount_surfaces(&EDITOR_3D, &runtime, instance, panels).await;
    let mut costs = Vec::new();
    for seq in 1..=rounds as u64 {
        let command = if as_action { set_camera_action(seq) } else { action_command(seq, "addNode", vec![("x", text("1")), ("y", text("1")), ("z", text("1"))]) };
        costs.push(drive_command(&runtime, state.as_ref(), instance, seq, &command, &mut host, 4).await);
    }
    close_editor(&runtime, state.as_ref(), lifetime, &mut host).await;
    host.retire_host().expect("original page route fixture paid native host retirement");
    costs
}

/// 🎬️ The wire command of the typed `setCamera` view action addressed to the model window, the form the shell dispatches it in from a window: an operation of its own that writes the window config and parks until its result page is acknowledged.
fn set_camera_action(seq: u64) -> protocol::AppCommand {
    let camera = serde_json::json!({ "camera": { "position": [3.0 + seq as f64, 4.0, 5.0], "target": [0.0, 0.0, 0.0], "zoom": 1.0 + seq as f64 / 10.0 } });
    let semio_framework_value::DslValue::Object(entries) = json_to_value(&camera) else { panic!("arguments are an object") };
    let invocation = semio_framework::manifest::ActionInvocation {
        expected_document_revision: None,
        address: semio_framework::manifest::ActionAddress { plugin_id: "fem".into(), app_id: FEM3D_EDITOR_APP.into(), mode_id: "edit".into(), window_kind_id: FEM3D_MODEL_WINDOW.into(), window_instance_id: FEM3D_MODEL_INSTANCE.into(), action_id: "setCamera".into() },
        arguments: entries.into_iter().collect(),
    };
    protocol::AppCommand::Command { seq, command: protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation)), view_state: host_view_wire(Some(FEM3D_MODEL_INSTANCE)) }
}

/// 🔬️ Prints the per-turn ledger of three typed `addNode` commands and typed `setCamera` actions for 0 and 12 open tree windows; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn typed_command_route_profile() {
    for (trees, as_action) in [(0, false), (12, false), (0, true), (12, true)] {
        TREE_WINDOWS.set(trees);
        for (index, cost) in typed_commands(9, 3, as_action).await.iter().enumerate() {
            eprintln!("{}", cost.report(&format!("typed {} #{index}, {trees} tree windows (page route)", if as_action { "setCamera action" } else { "addNode command" })));
        }
    }
    TREE_WINDOWS.set(12);
}

/// ⚖️ LAW: a typed operation delivered as a command page (a one-shot app command, or a window action such as the 2D `canvasPointerDown`/`canvasPointerUp` the browser sends) shares the host view by content identity exactly like a framework verb does: after the first command the same view costs a bounded amount whatever the shell holds open, and the first command, which decodes the view in full, costs several times that.
///
/// 🐢️ Only framework verbs (reserved action invocations) kept the decoded view for the next command: an app command was never keyed at all, and a typed action handed its metadata, and with it the decoded view, to its operation before the cache could take it. Every pointer press, release and inspector edit decoded, bound and retired the whole view again: with 12 open tree windows 15 600 retained items and 6 MB per command against 1 200 items and 1.7 MB with the view shared.
#[semio_framework_async_macros::async_test]
async fn a_typed_operation_page_shares_the_host_view_independent_of_the_open_tree_windows() {
    for as_action in [false, true] {
        TREE_WINDOWS.set(0);
        let bare = typed_commands(9, 3, as_action).await;
        TREE_WINDOWS.set(24);
        let open = typed_commands(9, 3, as_action).await;
        TREE_WINDOWS.set(12);
        let label = if as_action { "setCamera action" } else { "addNode command" };
        let ceiling = if as_action { &TYPED_ACTION_CEILING } else { &TYPED_COMMAND_CEILING };
        for (round, (few, many)) in bare.iter().zip(&open).enumerate().skip(1) {
            assert!(many.items() <= ceiling.items && many.bytes() <= ceiling.bytes && many.turns.len() <= ceiling.turns, "{label} #{round} with 24 open tree windows copied {} items / {} B in {} turns, ceilings {} / {} / {}", many.items(), many.bytes(), many.turns.len(), ceiling.items, ceiling.bytes, ceiling.turns);
            assert!(many.items() <= few.items() + PER_TREE_WINDOW_ITEMS * 24 && many.bytes() <= few.bytes() + PER_TREE_WINDOW_BYTES * 24, "{label} #{round}: 24 open tree windows copied {} items / {} B against {} / {} with none: an unchanged host view must cost the same whatever it holds", many.items(), many.bytes(), few.items(), few.bytes());
        }
        assert!(open[0].items() > 4 * open[1].items(), "{label}: the first command decodes the view in full ({} items) and only then is it shared ({} items on the repeat)", open[0].items(), open[1].items());
    }
}

/// 📏️ The ceilings of one repeated typed operation with 9 app panels and 24 open tree windows: the measured cost plus about 15 percent.
struct TypedCeiling {
    items: usize,
    bytes: usize,
    turns: usize,
}
const TYPED_COMMAND_CEILING: TypedCeiling = TypedCeiling { items: 1_560, bytes: 2_070_000, turns: 34 };
const TYPED_ACTION_CEILING: TypedCeiling = TypedCeiling { items: 2_030, bytes: 2_403_000, turns: 9 };

/// 🧾️ A typed-operation result page the guest handed the shard: its lane tag, its token bytes (the acknowledgement body) and its payload text.
#[derive(Clone, Debug)]
pub struct PublishedPage {
    pub lane: u8,
    pub token: Vec<u8>,
    pub text: String,
}

const PAGE_MAGIC: &[u8] = b"semio.typed-operation-page.v1\0";
const ACK_MAGIC: &[u8] = b"semio.typed-operation-ack.v1\0";
const FAULT_LANE_TAG: u8 = 11;

/// 🔎️ The result pages one turn's effects carry to the shell, decoded the way the shard worker's TypeScript reads them.
fn pages_of(effects: &[Effect]) -> Vec<PublishedPage> {
    effects
        .iter()
        .filter_map(|effect| {
            let Effect::SendMessage { target: MessageEndpoint::Shell { .. }, payload  , .. } = effect else { return None };
            let body = payload.strip_prefix(PAGE_MAGIC)?;
            let (token, rest) = body.split_at(25);
            let lane = rest[0];
            let length = u32::from_le_bytes(rest[1..5].try_into().ok()?) as usize;
            Some(PublishedPage { lane, token: token.to_vec(), text: String::from_utf8_lossy(&rest[5..5 + length]).into_owned() })
        })
        .collect()
}

/// 📨️ The acknowledgement event the shard answers a page with: the guest parks its operation until it lands.
fn acknowledgement(instance: u32, page: &PublishedPage) -> Event {
    let mut payload = ACK_MAGIC.to_vec();
    payload.extend_from_slice(&page.token);
    Event::Message { source: MessageEndpoint::Shell { instance: PluginInstanceId(instance.to_string()) }, payload }
}

/// 🎬️ The wire command of one typed app command, as the shell dispatches it from the Artifact panel.
fn action_command(seq: u64, command: &str, arguments: Vec<(&str, semio_framework_value::DslValue)>) -> protocol::AppCommand {
    let invocation = semio_framework::manifest::CommandInvocation {
        address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "fem".into(), app_id: FEM3D_EDITOR_APP.into() }, command_id: command.into() },
        arguments: arguments.into_iter().map(|(key, value)| (key.to_string(), value)).collect(),
    };
    protocol::AppCommand::Command { seq, command: protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation)), view_state: host_view_wire(Some(FEM3D_MODEL_INSTANCE)) }
}

/// 🚚️ Delivers one command as the shard does and keeps polling, acknowledging every result page the guest publishes, until the guest has been idle for four turns with nothing to say. Answers every page in order and the turn count; a guest that never settles answers its last page set after the bound.
async fn drive_acknowledging(runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, instance: u32, seq: u64, command: &protocol::AppCommand, host: &mut OriginalFixtureCaller) -> (Vec<PublishedPage>, usize, bool) {
    let mut pages = Vec::new();
    let mut owed: Vec<PublishedPage> = Vec::new();
    let mut turns = 0usize;
    for page in command_pages(instance, seq, command).await {
        let mut carried = Some(page);
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            let (result, _) = poll(runtime, state, None, &mut carried, host).await;
            turns += 1;
            let fresh = pages_of(&result.effects);
            owed.extend(fresh.iter().cloned());
            pages.extend(fresh);
            match result.command_ingress {
                CommandIngressStatus::CommandComplete(_) | CommandIngressStatus::PageAccepted(_) => break,
                CommandIngressStatus::Fault { fault, .. } => panic!("the command page was refused: {}", String::from_utf8_lossy(&fault)),
                _ => {}
            }
        }
    }
    let mut quiet = 0;
    let mut settled = false;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        let event = if owed.is_empty() { None } else { Some(acknowledgement(instance, &owed.remove(0))) };
        let (result, _) = poll(runtime, state, event, &mut None, host).await;
        turns += 1;
        let fresh = pages_of(&result.effects);
        owed.extend(fresh.iter().cloned());
        pages.extend(fresh);
        quiet = if matches!(result.status, TurnStatus::Idle) && result.effects.is_empty() && owed.is_empty() { quiet + 1 } else { 0 };
        if quiet >= 4 {
            settled = true;
            break;
        }
    }
    (pages, turns, settled)
}

/// ⚖️ LAW: a one-shot command the app refuses, delivered through the guest entry the shard worker uses, publishes exactly one Fault page that names the refusal and then the guest settles: the shell can only show the localized notice of a fault page it receives, so a refusal that publishes no page, or spins, is invisible in the browser however the native fixture settles.
#[semio_framework_async_macros::async_test]
async fn a_refused_one_shot_publishes_its_fault_page_through_the_shard_entry() {
    let mut host = OriginalFixtureCaller::admit().expect("original page route fixture native host admission");
    let runtime = PluginRuntime::<FemApps>::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).expect("explicit test mounted owner policy");
    let state = std::pin::pin!(ReactorTurnState::new());
    semio_plugin::install_plugin_bundle_result(&runtime, super::plugin());
    let instance = 4_041;
    let lifetime = open_editor(&EDITOR_3D, &runtime, state.as_ref(), instance, &mut host).await;
    mount_surfaces(&EDITOR_3D, &runtime, instance, 0).await;
    let add_node = action_command(1, "addNode", vec![("x", text("1")), ("y", text("1")), ("z", text("1"))]);
    let (accepted, turns, settled) = drive_acknowledging(&runtime, state.as_ref(), instance, 1, &add_node, &mut host).await;
    eprintln!("ACCEPTED addNode: {turns} turns, settled {settled}, pages {:?}", accepted.iter().map(|page| (page.lane, page.text.chars().take(60).collect::<String>())).collect::<Vec<_>>());
    assert!(settled, "an accepted one-shot settles through the shard entry");
    assert!(accepted.iter().all(|page| page.lane != FAULT_LANE_TAG), "an accepted one-shot publishes no fault page: {accepted:?}");
    let refused = action_command(2, "addSupport", vec![("nodeId", text("ghost"))]);
    let (pages, turns, settled) = drive_acknowledging(&runtime, state.as_ref(), instance, 2, &refused, &mut host).await;
    eprintln!("REFUSED addSupport: {turns} turns, settled {settled}, pages {:?}", pages.iter().map(|page| (page.lane, page.text.chars().take(120).collect::<String>())).collect::<Vec<_>>());
    let faults: Vec<&PublishedPage> = pages.iter().filter(|page| page.lane == FAULT_LANE_TAG).collect();
    assert_eq!(faults.len(), 1, "a refused one-shot publishes exactly one fault page through the shard entry: {pages:?}");
    assert!(faults[0].text.contains("node-unknown"), "the fault page names the refusal: {}", faults[0].text);
    assert!(settled, "the guest settles after the refusal page is acknowledged");
    close_editor(&runtime, state.as_ref(), lifetime, &mut host).await;
    host.retire_host().expect("original page route fixture paid native host retirement");
}
