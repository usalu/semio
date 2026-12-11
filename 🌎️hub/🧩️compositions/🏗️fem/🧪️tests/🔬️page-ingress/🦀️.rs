//! 📥️ The FEM 3D editor driven through the guest entry the shard worker uses: one command page per pick into `poll_kernel_owned`, the per-turn retained-clone ledger of the turns that follow it. See `fem-page-ingress-copies-2026-12-10.md` in the ticket.

use semio_framework::kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceOpenPurpose, ActorInstanceOpenRequest, AppInstanceId, Budget, CommandIngressStatus, CommandPageCursor, Event, FixedCommandPage, RetainedTurnInput, TurnResult, TurnStatus};
use semio_plugin::artifact_app_laws::{fixture_identity, FixtureUiArena, OriginalFixtureCaller};
use semio_plugin::plugin_runtime::PluginRuntime;
use semio_plugin::reactor_turn_laws::{poll_kernel_owned, ReactorTurnState};
use super::FemApps;

/// 🔖️ The registered id of the 3D editor app, read from the component descriptor.
const FEM3D_EDITOR_APP: &str = "s.fem.fem3d@1/*#editor";
const FEM3D_MODEL_WINDOW: &str = "fem3d-model";
const FEM3D_MODEL_INSTANCE: &str = "model-left";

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
async fn open_editor(runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, instance: u32, host: &mut OriginalFixtureCaller) -> semio_framework::kernel::ActorInstanceLifetime {
    let open = Event::InstanceOpen {
        purpose: ActorInstanceOpenPurpose::Ordinary,
        request: ActorInstanceOpenRequest { activation_generation: 41, instance_id: instance, request_sequence: 8 },
        app_id: AppInstanceId(FEM3D_EDITOR_APP.into()),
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

/// 🪟️ Mounts the surfaces a running editor holds: the three window panes and `panels` app panels, each with its own host view context exactly as the shell sends them.
async fn mount_surfaces(runtime: &PluginRuntime<FemApps>, instance: u32, panels: usize) {
    for (id, _) in FEM3D_WINDOWS {
        semio_plugin::plugin_runtime::plugin_mount_surface(runtime, instance, id.into(), format!("body.{id}"), &host_view_wire(Some(id))).await.expect("the window surface mounts");
    }
    for index in 0..panels {
        semio_plugin::plugin_runtime::plugin_mount_surface(runtime, instance, format!("panel-{index}"), format!("framework.panel.{index}"), &host_view_wire(None)).await.expect("the panel surface mounts");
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

/// 🚚️ Delivers every page of `command` as a shard does (one page per turn, the next only after the status of the last) and then polls until the guest is quiet; the turns are the cost.
async fn drive_command(runtime: &PluginRuntime<FemApps>, state: std::pin::Pin<&ReactorTurnState>, instance: u32, seq: u64, command: &protocol::AppCommand, host: &mut OriginalFixtureCaller, quiet_turns: usize) -> PageCost {
    let pages = command_pages(instance, seq, command).await;
    let mut cost = PageCost::default();
    for page in pages {
        let mut carried = Some(page);
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            let (result, turn) = poll(runtime, state, None, &mut carried, host).await;
            cost.turns.push(turn);
            match result.command_ingress {
                CommandIngressStatus::CommandComplete(_) | CommandIngressStatus::PageAccepted(_) => break,
                CommandIngressStatus::Fault { fault, .. } => panic!("the command page was refused: {}", String::from_utf8_lossy(&fault)),
                _ => {}
            }
        }
    }
    let mut quiet = 0;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        let (result, turn) = poll(runtime, state, None, &mut None, host).await;
        let idle = matches!(result.status, TurnStatus::Idle) && result.effects.is_empty();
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
    let lifetime = open_editor(&runtime, state.as_ref(), instance, &mut host).await;
    mount_surfaces(&runtime, instance, panels).await;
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
