//! 🎞️ A fill run in the mounted editor, seen through the windows a person sees: the 3d preview, the graph and the inspector
//! while the run is live, paused, stepped, resumed, cancelled, overtaken by an edit and narrowed by a pin.

use crate::editor::wfc3d::modes::edit::tools::fill::problem::holds_instance;
use crate::editor::wfc3d::modes::edit::tools::fill::{COMMIT_FILL_ACTION_ID, TOOL_ID};
use crate::editor::wfc3d::modes::edit::windows::{graph, preview};
use crate::editor::wfc3d::panels::artifact::{rule_target_id, tile_target_id, WFC_3D_BODY_ARTIFACT, WFC_3D_INTERACTION_DOMAIN};
use crate::editor::wfc3d::panels::inspection::WFC_3D_BODY_INSPECTION;
use crate::editor::wfc3d::transient::assignment_index;
use crate::editor::wfc3d::{create_wfc3d_editor, Wfc3dEditor};
use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile};
use crate::Wfc3dSnapshot;
use semio_framework_tool_run::{TOOL_RUN_ABORT_ACTION_ID, TOOL_RUN_PAUSE_ACTION_ID, TOOL_RUN_RESUME_ACTION_ID, TOOL_RUN_START_ACTION_ID, TOOL_RUN_STEP_ACTION_ID};
use semio_plugin::artifact_app_laws as laws;
use semio_plugin::{DslValue, PluginApp as _, ViewModel};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::io::exchange::export_file;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU32, Ordering};

const FIXTURE: &str = include_str!("../🧫️fixtures/🎞️mounted-run/🔣️.json");
const WINDOW: &str = "preview-1";
static INSTANCES: AtomicU32 = AtomicU32::new(41_000);

type App = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Wfc3dEditor>>;
type Cells = BTreeMap<String, String>;

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn number(key: &str) -> u64 {
    fixture()[key].as_u64().expect(key)
}

/// 🧱️ A box of unit slots joined to their neighbours along every axis, where every pair of tiles may neighbour: one
/// decision per slot and no contradiction, so a run spans many host turns.
fn board() -> Wfc3dSnapshot {
    let extent = [0, 1, 2].map(|axis| fixture()["extent"][axis].as_u64().expect("extent") as usize);
    let tiles: Vec<String> = fixture()["tiles"].as_array().expect("tiles").iter().map(|tile| tile.as_str().expect("tile id").to_owned()).collect();
    let mut document = crate::examples::two_room_corridor::snapshot();
    let media = document.tiles[0].media.clone();
    let id = |index: usize| format!("s{index:03}");
    let slots = extent.iter().product::<usize>();
    let place = |index: usize| [index % extent[0], index / extent[0] % extent[1], index / (extent[0] * extent[1])];
    document.slots = (0..slots)
        .map(|index| {
            let [x, y, z] = place(index).map(|at| at as f64 * 1.5);
            Slot3d { id: id(index), x, y, z, width: 1.0, height: 1.0, depth: 1.0, ..Default::default() }
        })
        .collect();
    let strides = [1, extent[0], extent[0] * extent[1]];
    document.edges = (0..slots)
        .flat_map(|index| (0..3).filter(move |&axis| place(index)[axis] + 1 < extent[axis]).map(move |axis| (index, index + strides[axis])))
        .enumerate()
        .map(|(edge, (from, to))| SlotEdge { id: format!("e{edge:04}"), from_slot_id: id(from), to_slot_id: id(to), relation: "adjacent".into() })
        .collect();
    document.tiles = tiles.iter().map(|tile| Tile { id: tile.clone(), label: None, weight: 1.0, media: media.clone() }).collect();
    document.rules = tiles
        .iter()
        .flat_map(|a| tiles.iter().filter(move |b| a <= *b).map(move |b| GraphRule { id: format!("{a}-{b}"), tile_a_id: a.clone(), tile_b_id: b.clone(), relation: None, allowed: true }))
        .collect();
    document
}

/// 🖼️ What the preview, the graph window and the inspector show at one moment.
#[derive(Clone, PartialEq, Debug)]
struct Picture {
    preview: String,
    graph: String,
    inspector: String,
    decided: usize,
    tiles: Cells,
}

/// 🪟️ A mounted editor of its own app instance, holding the board as its own edit.
struct Mounted {
    scope: laws::OriginalFixtureScope,
    app: Box<App>,
    view: ViewModel,
    meta: semio_plugin::ActionMeta,
}

impl Mounted {
    async fn open() -> Self {
        let scope = laws::OriginalFixtureScope::admit();
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let mut app = Box::new(laws::new_app_with_registry::<semio_plugin::EditorApp<Wfc3dEditor>>(|| semio_plugin::App { definition: create_wfc3d_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut laws::fixture_identity()).await);
        let instance = INSTANCES.fetch_add(1, Ordering::Relaxed);
        app.bind_instance_id(instance).await;
        let view = ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: WINDOW.into(), window_kind_id: preview::WFC_3D_PREVIEW_WINDOW.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance(WINDOW).expect("the preview instance");
        let meta = semio_plugin::ActionMeta { instance_id: instance, view_state: Some(std::sync::Arc::new(view.clone())), ..laws::meta("local") };
        let mut mounted = Self { scope, app, view, meta };
        let board = board();
        let file = export_file(&board, &BTreeMap::new(), "json").expect("json exports");
        mounted.command("importMediaFile", semio_framework::dsl_value!({ "name": file.name, "payload": String::from_utf8(file.bytes).expect("utf-8") })).await;
        mounted.until("the board is opened", |mounted| mounted.document().slots.len() == board.slots.len()).await;
        mounted.turns(8).await;
        mounted
    }

    async fn act(&mut self, action: &str, args: DslValue) -> Option<String> {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        let result = laws::dispatch_fixture_action(&mut *self.app, action, Some(args), &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        result.output.get("toolRun").and_then(DslValue::as_str).map(str::to_string)
    }

    /// ⌨️ Sends one command the way the shell does, by its command address; a declared action goes by id through [`Self::act`].
    async fn command(&mut self, command: &str, args: DslValue) {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: semio_plugin::ArtifactApp::instance_id(&self.app.app).await.to_string() }, command_id: command.into() };
        laws::dispatch_fixture_command(&mut *self.app, &address, Some(args), None, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await.unwrap_or_else(|fault| panic!("{command}: {fault:?}"));
    }

    /// 🧰️ Sends one framework-reserved action and settles its job.
    async fn reserved(&mut self, action: &str, args: DslValue) {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        let admitted = laws::dispatch_fixture_action(&mut *self.app, action, Some(args), &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        laws::settle_framework_reserved_admission(&mut *self.app, admitted, self.scope.cx()).await.unwrap_or_else(|fault| panic!("{action} settles: {fault:?}"));
    }

    /// 🖱️ Replaces the shared selection, as a pick in any window does.
    async fn select(&mut self, granularity: &str, id: &str) {
        let targets = serde_json::json!([{ "granularity": granularity, "id": id }]).to_string();
        self.reserved("interactionSelect", semio_framework::dsl_value!({ "domainId": WFC_3D_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" })).await;
        self.turns(8).await;
    }

    /// 🖥️ One plugin-host turn, including the tool-run actions and the finished result the run sends back.
    async fn turn(&mut self) {
        let (app, meta, cx) = (&mut self.app, &self.meta, self.scope.cx());
        laws::fixture_next_host_turn(cx).expect("fresh host turn");
        let stock = laws::OriginalFixtureCaller::event_stock();
        if cx.original_total_retained_grant().maximum_copy_bytes <= stock.maximum_copy_bytes / 4 {
            laws::fixture_succeed_event_stock(cx, stock).expect("successor event stock");
            laws::fixture_next_host_turn(cx).expect("funded host turn");
        }
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let mut receipts = Vec::new();
        laws::retain_original_ownership_receipts(&mut **app, policy, &mut receipts).expect("host receipts");
        app.maintenance_step(cx, policy.maintenance).expect("maintenance grant");
        laws::retain_original_ownership_receipts(&mut **app, policy, &mut receipts).expect("maintenance receipts");
        laws::fixture_next_host_turn(cx).expect("publication grant");
        let grant = cx.retained_grant().restricted_by(policy.preparation);
        laws::fixture_renew_turn(cx, laws::OriginalFixtureCaller::turn_fuel(), grant).expect("publication turn");
        app.advance_typed_operation_publication(&mut laws::fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("driver turn faulted: {fault:?}"));
        laws::retain_original_ownership_receipts(&mut **app, policy, &mut receipts).expect("publication receipts");
        laws::fixture_next_host_turn(cx).expect("page turn");
        while let Some(mut page) = laws::take_fixture_result_page(&mut **app, meta.instance_id, policy.preparation, cx).expect("result page") {
            assert!(page.lane != semio_plugin::app::TypedOperationResultLane::Fault, "typed operation fault: {}", String::from_utf8_lossy(page.bytes()));
            let token = laws::close_fixture_result_page(&mut page, policy.close, cx).expect("close result page");
            assert!(app.acknowledge_typed_operation_result(token).expect("result ack"), "the exact result ack is admitted");
        }
        let mut effects = app.pending_effects(None, cx).await.expect("pending effects").unwrap_or_default();
        while let Some(effect) = app.take_typed_operation_effect() {
            effects.push(effect);
        }
        while app.take_typed_operation_event().is_some() {}
        while app.take_typed_operation_ui_scope().is_some() {}
        while app.take_typed_operation_completion().await.expect("completion").is_some() {}
        while app.take_local_interaction_query_reply().is_some() {}
        for effect in effects {
            if let semio_plugin::Effect::DispatchAction { action, args, .. } = effect {
                if semio_plugin::is_tool_run_action_id(&action) || action == COMMIT_FILL_ACTION_ID {
                    Box::pin(laws::dispatch_fixture_action(&mut **app, &action, args.clone(), meta, &mut laws::fixture_identity(), cx, policy.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
                }
            }
        }
    }

    async fn turns(&mut self, count: u64) {
        for _ in 0..count {
            self.turn().await;
        }
    }

    async fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            if done(self) {
                return;
            }
            self.turn().await;
        }
        panic!("{what} never happened; run {:?}", self.app.tool_run_presence());
    }

    fn document(&self) -> Wfc3dSnapshot {
        self.app.snapshot().expect("mounted document")
    }

    fn state(&self) -> Option<&'static str> {
        self.app.tool_run_presence().map(|run| run.state.wire_name())
    }

    fn completed(&self) -> u64 {
        self.app.tool_run_presence().map_or(0, |run| run.completed)
    }

    async fn body(&mut self, key: &str) -> String {
        laws::render_registered_fixture_app_over(&mut *self.app, key, None, &self.view, self.scope.cx()).await.unwrap_or_else(|fault| panic!("{key}: {fault:?}"))
    }

    async fn picture(&mut self) -> Picture {
        let body = self.body(preview::WFC_3D_PREVIEW_BODY).await;
        let world = laws::decode_fixture_scene_with_lanes::<semio_plugin::World3dScene>(&body).expect("world scene");
        let instances: Vec<serde_json::Value> = serde_json::from_str(&world.instances_json).expect("instances parse");
        let tiles: Cells = instances.iter().filter_map(|record| Some((record["id"].as_str()?.to_owned(), record["meshId"].as_str()?.strip_prefix("tile:")?.to_owned()))).collect();
        let decided = tiles.len();
        let preview = format!("{}{:?}{:?}", world.instances_json, world.annotations, world.status_json);
        let body = self.body(graph::WFC_GRAPH_BODY).await;
        let graph = format!("{:?}", laws::decode_fixture_scene_with_lanes::<semio_plugin::NodeGraphScene>(&body).expect("graph scene"));
        let inspector = self.body(WFC_3D_BODY_INSPECTION).await;
        Picture { preview, graph, inspector, decided, tiles }
    }

    async fn camera(&mut self) -> serde_json::Value {
        let body = self.body(preview::WFC_3D_PREVIEW_BODY).await;
        let world = laws::decode_fixture_scene_with_lanes::<semio_plugin::World3dScene>(&body).expect("world scene");
        serde_json::from_str(&world.camera_json).expect("camera parses")
    }

    /// 🗄️ The tiles of the finished result the editor holds; nothing while no run has finished.
    async fn retained(&mut self) -> Option<Cells> {
        let document = self.document();
        let transient = self.app.stores.transient_store.current().await;
        let cells: Cells = assignment_index(transient, &document).into_iter().map(|(slot, tile)| (slot.to_string(), tile.to_string())).collect();
        (!cells.is_empty()).then_some(cells)
    }

    /// 🎲️ Changes the seed and counts the host turns until the document holds it.
    async fn turns_to_seed(&mut self, seed: u64) -> u64 {
        self.command("change-seed", semio_framework::dsl_value!({ "seed": seed })).await;
        let mut turns = 0;
        while self.document().seed != seed {
            assert!(turns < laws::OriginalFixtureCaller::maximum_turns() as u64, "the seed never lands; run {:?}", self.app.tool_run_presence());
            self.turn().await;
            turns += 1;
        }
        turns
    }

    /// 📷️ Turns the camera and counts the host turns until the preview shows it turned.
    async fn turns_to_camera(&mut self) -> (u64, serde_json::Value) {
        let framed = self.camera().await;
        self.act("setCamera", semio_framework::dsl_value!({ "windowId": WINDOW, "camera": { "position": [9.0, -7.0, 5.0], "target": [1.0, 1.0, 1.0], "zoom": 1.0 } })).await;
        let mut turns = 0;
        loop {
            let camera = self.camera().await;
            if camera != framed {
                return (turns, camera);
            }
            assert!(turns < laws::OriginalFixtureCaller::maximum_turns() as u64, "the turned camera never reaches the preview; run {:?}", self.app.tool_run_presence());
            self.turn().await;
            turns += 1;
        }
    }

    async fn start(&mut self) {
        let answer = self.act(TOOL_RUN_START_ACTION_ID, semio_framework::dsl_value!({ "toolId": TOOL_ID, "windowId": WINDOW })).await;
        assert_eq!(answer.as_deref(), Some("spawnJob"), "the fill run starts");
    }

    /// 🪪️ The `{runId, generation}` the run panel's buttons carry.
    async fn run_arguments(&mut self) -> (String, u64) {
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
        let panel: serde_json::Value = serde_json::from_str(&self.body(semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await).expect("run panel parses");
        find(&panel).unwrap_or_else(|| panic!("the run panel carries run arguments: {panel}"))
    }

    async fn control(&mut self, action: &str) -> Option<String> {
        let (run, generation) = self.run_arguments().await;
        let args = DslValue::Object(vec![("runId".into(), DslValue::String(run)), ("generation".into(), DslValue::String(generation.to_string()))]);
        self.act(action, args).await
    }

    /// ⏸️ Starts, lets the fixture's decisions pass and pauses.
    async fn pause_early(&mut self) {
        self.start().await;
        self.until("the first decisions", |mounted| mounted.completed() >= number("pausedAfter")).await;
        assert_eq!(self.control(TOOL_RUN_PAUSE_ACTION_ID).await.as_deref(), Some("stopScheduling"));
        self.until("the pause", |mounted| mounted.state() == Some("paused")).await;
        self.turns(number("heldTurns")).await;
        assert_eq!(self.retained().await, None, "the run is paused before its end");
    }

    async fn finish(&mut self) -> Cells {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            if let Some(cells) = self.retained().await {
                assert_eq!(self.picture().await.tiles, cells, "the picture holds the result as soon as it is retained");
                self.turns(number("heldTurns")).await;
                return cells;
            }
            self.turn().await;
        }
        panic!("the run never retained a result; run {:?}", self.app.tool_run_presence());
    }

    fn close(mut self) {
        laws::close_registered_fixture_app(&mut *self.app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.scope.cx()).expect("the mounted app closes");
    }
}

/// 🏁️ What a run over the board collapses to when nobody interferes.
async fn uninterrupted() -> Cells {
    let mut mounted = Mounted::open().await;
    mounted.start().await;
    let cells = mounted.finish().await;
    mounted.close();
    cells
}

/// ⚖️ The most host turns a command may take beside a live run, from what it takes on an idle editor: the run and the command
/// take the units in turn, and the command's worker keeps its own pace.
fn turn_bound(idle: u64) -> u64 {
    4 * idle + number("heldTurns")
}

/// ▶️ The 3d graph differs from the unsolved one while nothing is retained yet, and changes again as the run goes on.
#[semio_framework_async_macros::async_test]
async fn a_live_run_repaints_the_3d_graph_as_it_goes() {
    let mut mounted = Mounted::open().await;
    let idle = mounted.picture().await;
    mounted.start().await;
    mounted.until("the first decisions", |mounted| mounted.completed() >= 1).await;
    let first = mounted.picture().await;
    let reached = mounted.completed();
    mounted.until("further decisions", |mounted| mounted.completed() >= reached + number("liveAdvance")).await;
    let second = mounted.picture().await;
    assert_eq!(mounted.retained().await, None, "both pictures come from the live run");
    assert_ne!(first.preview, idle.preview);
    assert_ne!(first.graph, idle.graph);
    assert_ne!(second.preview, first.preview);
    assert_ne!(second.graph, first.graph);
    assert!(second.decided > first.decided && first.decided > idle.decided, "{} {} {}", idle.decided, first.decided, second.decided);
    mounted.close();
}

/// ⏯️ A paused run stands still and says so, and resumes to the result of an uninterrupted run over the same seed.
#[semio_framework_async_macros::async_test]
async fn a_paused_run_stands_still_and_resumes_to_the_uninterrupted_result() {
    let expected = uninterrupted().await;
    let mut mounted = Mounted::open().await;
    mounted.pause_early().await;
    let (completed, held) = (mounted.completed(), mounted.picture().await);
    for _ in 0..number("heldTurns") {
        mounted.turn().await;
        assert_eq!((mounted.state(), mounted.completed()), (Some("paused"), completed));
        assert_eq!(mounted.picture().await, held);
    }
    assert!(mounted.body(graph::WFC_GRAPH_BODY).await.contains("Paused"), "the graph window names the paused run");
    mounted.control(TOOL_RUN_RESUME_ACTION_ID).await;
    assert_eq!(mounted.finish().await, expected);
    assert_eq!(mounted.picture().await.tiles, expected, "the finished picture misses nothing");
    mounted.close();
}

/// ⏭️ Each step of a paused run is exactly one decision, shown in the preview, the graph and the inspector; the first
/// step after a pause delivers the tick that was in flight.
#[semio_framework_async_macros::async_test]
async fn one_step_of_a_paused_run_is_one_decision_in_every_view() {
    let mut mounted = Mounted::open().await;
    mounted.pause_early().await;
    let in_flight = mounted.completed();
    mounted.control(TOOL_RUN_STEP_ACTION_ID).await;
    mounted.until("the tick in flight at the pause", |mounted| mounted.completed() > in_flight && mounted.state() == Some("paused")).await;
    mounted.turns(number("heldTurns")).await;
    for step in 0..number("steps") {
        let (completed, before) = (mounted.completed(), mounted.picture().await);
        assert_eq!(mounted.control(TOOL_RUN_STEP_ACTION_ID).await.as_deref(), Some("driveOneUnit"));
        mounted.until("the single step", |mounted| mounted.completed() > completed && mounted.state() == Some("paused")).await;
        mounted.turns(number("heldTurns")).await;
        assert_eq!(mounted.completed(), completed + 1, "step {step}");
        let after = mounted.picture().await;
        assert_eq!(after.decided, before.decided + 1, "step {step}");
        assert_ne!(after.preview, before.preview, "step {step}");
        assert_ne!(after.graph, before.graph, "step {step}");
        assert_ne!(after.inspector, before.inspector, "step {step}");
    }
    mounted.close();
}

/// ⏹️ A cancelled run is not painted while it closes, retains nothing, leaves the document and lets the next run start.
#[semio_framework_async_macros::async_test]
async fn a_cancelled_run_leaves_nothing_behind_and_a_new_one_starts() {
    let mut mounted = Mounted::open().await;
    let document = mounted.document();
    let revision = mounted.app.stores.store.content_revision_now();
    let idle = mounted.picture().await;
    mounted.start().await;
    mounted.until("the first decisions", |mounted| mounted.completed() >= number("pausedAfter")).await;
    assert_ne!(mounted.picture().await, idle);
    assert_eq!(mounted.control(TOOL_RUN_ABORT_ACTION_ID).await.as_deref(), Some("closeJob"));
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        assert_eq!(mounted.picture().await, idle, "a cancelled run is not painted, state {:?}", mounted.state());
        if mounted.state() == Some("aborted") {
            break;
        }
        mounted.turn().await;
    }
    assert_eq!(mounted.state(), Some("aborted"), "the abort settles");
    mounted.turns(number("heldTurns")).await;
    assert_eq!(mounted.retained().await, None);
    assert!(!holds_instance(mounted.meta.instance_id), "nothing of the cancelled run is left to keep");
    assert_eq!(mounted.document(), document);
    assert_eq!(mounted.app.stores.store.content_revision_now(), revision);
    assert_eq!(mounted.picture().await, idle);
    mounted.start().await;
    mounted.finish().await;
    mounted.close();
}

/// ✂️ An edit during a paused run takes the old run's decisions off the screen.
#[semio_framework_async_macros::async_test]
async fn an_edited_document_no_longer_shows_the_old_run() {
    let mut mounted = Mounted::open().await;
    let idle = mounted.picture().await;
    mounted.pause_early().await;
    assert_ne!(mounted.picture().await, idle);
    let seed = mounted.document().seed + 1;
    mounted.command("change-seed", semio_framework::dsl_value!({ "seed": seed })).await;
    mounted.until("the edit", |mounted| mounted.document().seed == seed).await;
    mounted.turns(number("heldTurns")).await;
    assert_eq!(mounted.picture().await, idle, "a run of an older revision paints nothing");
    assert_eq!(mounted.retained().await, None);
    mounted.close();
}

/// 📌️ A slot pinned while the run is paused keeps that tile when the run goes on.
#[semio_framework_async_macros::async_test]
async fn a_pin_set_during_a_pause_holds_in_the_result() {
    let board = board();
    let slot = board.slots.last().expect("slots").id.clone();
    let unpinned = uninterrupted().await[&slot].clone();
    let tile = board.tiles.iter().map(|tile| tile.id.clone()).find(|tile| *tile != unpinned).expect("another tile");
    let mut mounted = Mounted::open().await;
    mounted.pause_early().await;
    let generation = mounted.run_arguments().await.1;
    mounted.command("pin-slot", semio_framework::dsl_value!({ "id": slot.clone(), "tileId": tile.clone() })).await;
    mounted.until("the pin", |mounted| mounted.document().slots.last().is_some_and(|slot| slot.pinned_tile_id.is_some())).await;
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        if mounted.run_arguments().await.1 != generation {
            break;
        }
        mounted.turn().await;
    }
    assert_ne!(mounted.run_arguments().await.1, generation, "the run restarts over the pinned document");
    assert!(mounted.picture().await.graph.contains(&format!("Pinned: {tile}")), "the pin shows in the graph");
    mounted.control(TOOL_RUN_RESUME_ACTION_ID).await;
    assert_eq!(mounted.finish().await[&slot], tile);
    mounted.close();
}

/// 🧷️ Keeping during a pause pins exactly the shown tiles, as one undoable edit.
#[semio_framework_async_macros::async_test]
async fn keeping_during_a_pause_pins_exactly_what_is_shown() {
    let mut mounted = Mounted::open().await;
    mounted.pause_early().await;
    let document = mounted.document();
    let shown = mounted.picture().await.tiles;
    assert!(!shown.is_empty() && shown.len() < document.slots.len());
    mounted.command("keep-preview", semio_framework::dsl_value!({ "ids": [] })).await;
    mounted.until("the pins", |mounted| mounted.document() != document).await;
    mounted.turns(number("heldTurns")).await;
    let pinned: Cells = mounted.document().slots.into_iter().filter_map(|slot| Some((slot.id, slot.pinned_tile_id?))).collect();
    assert_eq!(pinned, shown);
    mounted.reserved("undo", semio_framework::dsl_value!({})).await;
    mounted.until("one undo takes every pin back", |mounted| mounted.document() == document).await;
    mounted.close();
}

/// 🎯️ A partial collapse asked for during a pause holds exactly the shown tiles and decides only the selected slot besides.
#[semio_framework_async_macros::async_test]
async fn a_partial_collapse_during_a_pause_holds_exactly_what_is_shown() {
    let mut mounted = Mounted::open().await;
    mounted.pause_early().await;
    let shown = mounted.picture().await.tiles;
    let open = mounted.document().slots.into_iter().map(|slot| slot.id).find(|slot| !shown.contains_key(slot)).expect("an open slot");
    let decided = shown.keys().next().cloned().expect("a decided slot");
    mounted.command("collapse-selected-slots", semio_framework::dsl_value!({ "ids": [open.clone(), decided] })).await;
    let mut cells = mounted.finish().await;
    assert!(cells.remove(&open).is_some(), "the selected slot is decided");
    assert_eq!(cells, shown);
    mounted.close();
}

/// 🔎️ The verbs a projected body targets on `controller`, on rows and on controls.
fn offered_verbs(node: &serde_json::Value, controller: &str, into: &mut BTreeSet<String>) {
    match node {
        serde_json::Value::Object(entries) => {
            if node["scope"].as_str() == Some(controller) {
                into.extend(["name", "activation"].iter().filter_map(|key| node[*key].as_str().map(str::to_string)));
            }
            entries.values().for_each(|value| offered_verbs(value, controller, into));
        }
        serde_json::Value::Array(values) => values.iter().for_each(|value| offered_verbs(value, controller, into)),
        _ => {}
    }
}

/// 🖱️ Every verb the windows, the panels and the keys offer is one the UI dispatch takes: the shell sends a declared action
/// by its id and every other verb by its command address.
#[semio_framework_async_macros::async_test]
async fn every_action_the_windows_and_panels_offer_is_accepted_by_the_ui_dispatch() {
    let definition = create_wfc3d_editor();
    let mut offered: BTreeSet<String> = definition.keybindings.iter().map(|binding| binding.action.action.clone()).collect();
    let keys = offered.len();
    let mut mounted = Mounted::open().await;
    let board = mounted.document();
    let picks = [
        ("node", format!("slot:{}", board.slots[0].id)),
        ("edge", format!("edge:{}", board.edges[0].id)),
        ("tile", tile_target_id(&board.tiles[0])),
        ("rule", rule_target_id(&board.rules[0])),
    ];
    for pick in std::iter::once(None).chain(picks.iter().map(Some)) {
        if let Some((granularity, id)) = pick {
            mounted.select(granularity, id).await;
        }
        for key in [WFC_3D_BODY_INSPECTION, WFC_3D_BODY_ARTIFACT, graph::WFC_GRAPH_BODY, preview::WFC_3D_PREVIEW_BODY] {
            let body: serde_json::Value = serde_json::from_str(&mounted.body(key).await).expect("projected tree");
            offered_verbs(&body, &definition.controller_id, &mut offered);
        }
    }
    mounted.close();
    assert!(offered.len() > keys && offered.contains("delete-tile"), "the panels offer no verb: {offered:?}");
    for id in offered.iter().filter(|id| !semio_plugin::app::is_framework_reserved_action_id(id)) {
        if definition.window_kinds.iter().any(|window| window.actions.iter().any(|action| action.id.as_str() == id.as_str())) || definition.actions.iter().any(|action| action.id.as_str() == id.as_str()) {
            continue;
        }
        let command = definition.commands.iter().find(|command| command.id.as_str() == id.as_str()).unwrap_or_else(|| panic!("{id} is offered but nothing declares it"));
        assert_eq!(command.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated, "{id}");
        if let Err(fault) = <Wfc3dEditor as semio_plugin::ArtifactEditor>::command_from_action(id.as_str(), &mut None, &mut None) {
            assert_ne!(fault.code.0, "wfc3d.action.unknown", "{id}");
        }
    }
}

/// 🌐️ Solving during a paused partial collapse widens the run to every slot and keeps what is shown.
#[semio_framework_async_macros::async_test]
async fn solving_during_a_paused_partial_collapse_widens_and_keeps_what_is_shown() {
    let mut mounted = Mounted::open().await;
    mounted.pause_early().await;
    let shown = mounted.picture().await.tiles;
    let open: Vec<String> = mounted.document().slots.into_iter().map(|slot| slot.id).filter(|slot| !shown.contains_key(slot)).take(32).collect();
    let completed = mounted.completed();
    mounted.command("collapse-selected-slots", semio_framework::dsl_value!({ "ids": open })).await;
    mounted.until("the partial collapse decides", |mounted| mounted.completed() > completed + 2).await;
    assert_eq!(mounted.control(TOOL_RUN_PAUSE_ACTION_ID).await.as_deref(), Some("stopScheduling"));
    mounted.until("the pause", |mounted| mounted.state() == Some("paused")).await;
    mounted.turns(number("heldTurns")).await;
    assert_eq!(mounted.retained().await, None, "the partial collapse is paused before its end");
    let held = mounted.picture().await.tiles;
    mounted.act("solve", semio_framework::dsl_value!({})).await;
    let cells = mounted.finish().await;
    assert_eq!(cells.len(), mounted.document().slots.len(), "every slot is solved");
    assert!(held.iter().all(|(slot, tile)| cells.get(slot) == Some(tile)), "what was shown is kept");
    mounted.close();
}

/// 📷️ A camera turned during a solve lands while the run is still running, stays where it was turned to over every repaint of
/// the run, and is no edit.
#[semio_framework_async_macros::async_test]
async fn a_camera_turned_during_a_solve_stays() {
    let mut idle = Mounted::open().await;
    let bound = turn_bound(idle.turns_to_camera().await.0);
    idle.close();
    let mut mounted = Mounted::open().await;
    let revision = mounted.app.stores.store.content_revision_now();
    mounted.start().await;
    mounted.until("the first decisions", |mounted| mounted.completed() >= number("pausedAfter")).await;
    let completed = mounted.completed();
    let (turns, turned) = mounted.turns_to_camera().await;
    assert!(turns <= bound, "the camera took {turns} host turns beside the run, more than {bound}");
    assert_eq!(mounted.state(), Some("running"), "the camera lands during the run");
    assert_eq!(turned["target"], serde_json::json!([1.0, 1.0, 1.0]));
    mounted.until("the run still advances", |mounted| mounted.completed() > completed).await;
    for _ in 0..number("heldTurns") {
        mounted.turn().await;
        assert_eq!(mounted.camera().await, turned);
    }
    mounted.finish().await;
    assert_eq!(mounted.camera().await, turned);
    assert_eq!(mounted.app.stores.store.content_revision_now(), revision, "a camera is no edit");
    mounted.close();
}

/// 🎲️ A seed changed during a solve lands while the run is still running, and the run goes on to the picture an uninterrupted
/// solve of the new document finishes with.
#[semio_framework_async_macros::async_test]
async fn a_seed_changed_during_a_solve_restarts_it_over_the_new_document() {
    let mut idle = Mounted::open().await;
    let seed = idle.document().seed + 1;
    let bound = turn_bound(idle.turns_to_seed(seed).await);
    idle.turns(number("heldTurns")).await;
    idle.start().await;
    let expected = idle.finish().await;
    idle.close();
    assert_ne!(expected, uninterrupted().await, "the two seeds solve differently");
    let mut mounted = Mounted::open().await;
    mounted.start().await;
    mounted.until("the first decisions", |mounted| mounted.completed() >= number("pausedAfter")).await;
    let turns = mounted.turns_to_seed(seed).await;
    assert!(turns <= bound, "the seed took {turns} host turns beside the run, more than {bound}");
    assert_eq!(mounted.state(), Some("running"), "the seed lands during the run");
    assert_eq!(mounted.finish().await, expected);
    assert_eq!(mounted.picture().await.tiles, expected, "the finished picture is the new document's");
    mounted.close();
}
