//! 🎞️ The fill run in the mounted editor: what the graph window, the preview and the inspector show while it runs, pauses,
//! steps, is cancelled, loses its document and takes a pin in between.

use crate::editor::wfc2d::modes::edit::tools::fill::TOOL_ID;
use crate::editor::wfc2d::modes::edit::windows::{graph, preview};
use crate::editor::wfc2d::panels::artifact::{WFC_2D_BODY_ARTIFACT, WFC_2D_TREE_EDGES, WFC_2D_TREE_RULES};
use crate::editor::wfc2d::panels::inspection::WFC_2D_BODY_INSPECTION;
use crate::editor::wfc2d::transient::{assignment_index, Wfc2dTransient};
use crate::editor::wfc2d::{create_wfc2d_editor, Wfc2dEditor, Wfc2dEditorCommand};
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dSnapshot, Wfc2dTile, WFC_2D_DEFAULT_RELATION};
use crate::standards::v1::subsets::any::io::exchange::export_file;
use semio_framework_tool_run::{TOOL_RUN_ABORT_ACTION_ID, TOOL_RUN_PAUSE_ACTION_ID, TOOL_RUN_RESUME_ACTION_ID, TOOL_RUN_START_ACTION_ID, TOOL_RUN_STEP_ACTION_ID};
use semio_plugin::artifact_app_laws as laws;
use semio_plugin::{DslValue, PluginApp as _, ViewModel};
use std::io::Write as _;

type App = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Wfc2dEditor>>;

const SLOTS: usize = 96;
/// ⏱️ The units a real plugin-host turn runs.
const HOST_TURN_UNITS: usize = 256;
const COLUMNS: usize = 12;
const WINDOW: &str = "preview-1";
/// 🔢️ Every mounted app takes its own instance id: the run folds and solve scopes are process-wide and tests run side by side.
static INSTANCES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(7_000);

/// 🧱️ A chain of slots on a grid where every pair of three tiles may neighbour: one decision per slot and no contradiction.
fn board() -> Wfc2dSnapshot {
    let mut document = crate::examples::two_room_corridor::document();
    let media = document.tiles[0].media.clone();
    let id = |index: usize| format!("s{index:03}");
    document.slots = (0..SLOTS).map(|index| Wfc2dSlot { id: id(index), x: (index % COLUMNS) as f64 * 3.0, y: (index / COLUMNS) as f64 * 3.0, width: 2.0, height: 2.0, pinned_tile_id: None, allowed_tile_ids: Vec::new() }).collect();
    document.edges = (1..SLOTS).map(|index| Wfc2dSlotEdge { id: format!("e{index:03}"), from_slot_id: id(index - 1), to_slot_id: id(index), relation: WFC_2D_DEFAULT_RELATION.into() }).collect();
    document.tiles = ["a", "b", "c"].map(|tile| Wfc2dTile { id: tile.into(), label: None, weight: 1.0, media: media.clone() }).to_vec();
    document.rules = ["a", "b", "c"].iter().flat_map(|a| ["a", "b", "c"].iter().filter(move |b| a <= *b).map(move |b| Wfc2dRule { id: format!("{a}-{b}"), tile_a_id: (*a).into(), tile_b_id: (*b).into(), relation: None, allowed: true })).collect();
    document
}

/// 🖼️ What the two windows and the inspector show at one moment.
#[derive(Clone, PartialEq, Debug)]
struct Picture {
    graph: String,
    preview: String,
    inspector: String,
}

struct Mounted {
    scope: laws::OriginalFixtureScope,
    app: Box<App>,
    view: ViewModel,
    meta: semio_plugin::ActionMeta,
    refusals: Vec<String>,
    units: usize,
    acted: usize,
    camera_changed: bool,
}

impl Mounted {
    async fn open() -> Self {
        let mut scope = laws::OriginalFixtureScope::admit();
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let mut app = Box::new(laws::new_app_with_registry::<semio_plugin::EditorApp<Wfc2dEditor>>(|| semio_plugin::App { definition: create_wfc2d_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut laws::fixture_identity()).await);
        let instance = INSTANCES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        app.bind_instance_id(instance).await;
        let view = ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: WINDOW.into(), window_kind_id: preview::WFC_2D_PREVIEW_WINDOW.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance(WINDOW).expect("preview window belongs to app");
        let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), instance_id: instance, ..laws::meta("local") };
        let file = export_file(&board(), &Default::default(), "json").expect("json exports");
        let import = Wfc2dEditorCommand::ImportMediaFile { name: file.name, payload: String::from_utf8(file.bytes).expect("utf-8") };
        laws::dispatch_original_fixture_command(&mut *app, &import, &meta, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("the board opens");
        laws::settle_registered_typed_operation(&mut *app, instance, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("the board publishes");
        assert_eq!(app.snapshot().expect("document").slots.len(), SLOTS);
        Self { scope, app, view, meta, refusals: Vec::new(), units: 0, acted: 0, camera_changed: false }
    }

    /// 🖥️ One plugin-host turn, including the tool-run actions the run asks for.
    async fn turn(&mut self) {
        self.units += 1;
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
            if page.lane == semio_plugin::app::TypedOperationResultLane::Fault {
                self.refusals.push(String::from_utf8_lossy(page.bytes()).into_owned());
            }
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
                if semio_plugin::is_tool_run_action_id(&action) || action == crate::editor::wfc2d::modes::edit::tools::fill::COMMIT_FILL_ACTION_ID || action == semio_plugin::INTERACTION_SELECT_ACTION_ID {
                    Box::pin(laws::dispatch_fixture_action(&mut **app, &action, args.clone(), meta, &mut laws::fixture_identity(), cx, policy.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
                }
            }
        }
    }

    async fn turns(&mut self, count: usize) {
        for _ in 0..count {
            self.turn().await;
        }
    }

    fn state(&self) -> Option<&'static str> {
        self.app.tool_run_presence().map(|run| run.state.wire_name())
    }

    fn completed(&self) -> u64 {
        self.app.tool_run_presence().map_or(0, |run| run.completed)
    }

    /// 🗄️ The packed cells of the retained result; empty while nothing is retained.
    async fn retained(&mut self) -> String {
        self.app.stores.transient_store.current().await.cells.clone()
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

    async fn finish(&mut self) {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            if !self.retained().await.is_empty() {
                self.turns(8).await;
                return;
            }
            self.turn().await;
        }
        panic!("the run never retained a result; run {:?}", self.app.tool_run_presence());
    }

    async fn body(&mut self, key: &str) -> String {
        laws::render_registered_fixture_app_over(&mut *self.app, key, None, &self.view, self.scope.cx()).await.unwrap_or_else(|fault| panic!("{key}: {fault:?}"))
    }

    /// 🔢️ How many slots the graph, the preview and the inspector each show a tile for.
    async fn decided(&mut self) -> [usize; 3] {
        let picture = self.picture().await;
        let layers: serde_json::Value = serde_json::from_str(&picture.preview).expect("preview layers parse");
        let preview = layers.as_array().expect("layers").iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("slot-")) && layer["name"].as_str().is_some_and(|name| name.contains('·'))).count();
        let (before, _) = picture.inspector.split_once(&format!("/{SLOTS}\"")).unwrap_or_else(|| panic!("the inspector counts the decided slots: {}", picture.inspector));
        let digits = before.len() - before.trim_end_matches(|sign: char| sign.is_ascii_digit()).len();
        [picture.graph.matches("square-check").count() + picture.graph.matches("\"lock\"").count(), preview, before[before.len() - digits..].parse().expect("a count")]
    }

    fn pinned(&self) -> Vec<(String, String)> {
        self.app.snapshot().expect("document").slots.iter().filter_map(|slot| slot.pinned_tile_id.clone().map(|tile| (slot.id.clone(), tile))).collect()
    }

    /// 📌️ Every slot the preview shows a tile for, with that tile.
    async fn shown(&mut self) -> Vec<(String, String)> {
        let layers: serde_json::Value = serde_json::from_str(&self.picture().await.preview).expect("preview layers parse");
        layers.as_array().expect("layers").iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("slot-"))).filter_map(|layer| layer["name"].as_str()?.split_once('·').map(|(slot, tile)| (slot.to_string(), tile.to_string()))).collect()
    }

    async fn keep(&mut self) {
        self.command("keep-preview", DslValue::Object(Vec::new())).await;
    }

    async fn picture(&mut self) -> Picture {
        let graph = self.body(graph::WFC_GRAPH_BODY).await;
        let graph = format!("{:?}", laws::decode_fixture_scene_with_lanes::<semio_plugin::NodeGraphScene>(&graph).expect("graph scene"));
        let preview = self.body(preview::WFC_2D_PREVIEW_BODY).await;
        let preview = laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&preview).expect("canvas scene").layers_json;
        let inspector = self.body(WFC_2D_BODY_INSPECTION).await;
        Picture { graph, preview, inspector }
    }

    async fn act(&mut self, action: &str, args: impl Into<Option<DslValue>>) -> Option<String> {
        self.acted = self.units;
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        let result = laws::dispatch_fixture_action(&mut *self.app, action, args.into(), &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        result.output.get("toolRun").and_then(DslValue::as_str).map(str::to_string)
    }

    /// ⌨️ Sends a command the way the host does, by its command address; the action route only knows declared actions.
    async fn command(&mut self, command: &str, args: DslValue) {
        let app_id = semio_plugin::ArtifactApp::instance_id(&self.app.app).await.to_string();
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id }, command_id: command.into() };
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        laws::dispatch_fixture_command(&mut *self.app, &address, Some(args), None, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await.unwrap_or_else(|fault| panic!("{command}: {fault:?}"));
    }

    async fn select(&mut self, slots: &[String]) {
        let targets = serde_json::Value::Array(slots.iter().map(|id| serde_json::json!({ "granularity": "node", "id": format!("slot:{id}") })).collect()).to_string();
        self.act(semio_plugin::INTERACTION_SELECT_ACTION_ID, semio_framework::dsl_value!({ "domainId": "slot", "targets": targets, "merge": "replace", "method": "pick" })).await;
        let mut wanted: Vec<String> = slots.iter().map(|id| format!("slot:{id}")).collect();
        wanted.sort();
        self.arrives("a selection", &wanted).await;
    }

    /// 🕸️ Every later command is dispatched from the graph window of a view that shows both windows.
    fn focus_graph(&mut self) {
        let windows = [(WINDOW, preview::WFC_2D_PREVIEW_WINDOW), ("graph-1", graph::WFC_GRAPH_WINDOW)].map(|(id, kind)| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() });
        let view = ViewModel { window_instances: windows.to_vec(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance("graph-1").expect("graph window belongs to app");
        self.meta.view_state = Some(std::sync::Arc::new(view));
    }

    /// 🪪️ Every run the run panel names.
    async fn runs(&mut self) -> std::collections::BTreeSet<String> {
        fn collect(value: &serde_json::Value, into: &mut std::collections::BTreeSet<String>) {
            match value {
                serde_json::Value::Object(entries) => {
                    into.extend(entries.get("runId").map(ToString::to_string));
                    entries.values().for_each(|value| collect(value, into));
                }
                serde_json::Value::Array(values) => values.iter().for_each(|value| collect(value, into)),
                _ => {}
            }
        }
        let panel: serde_json::Value = serde_json::from_str(&self.body(semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await).expect("run panel parses");
        let mut runs = Default::default();
        collect(&panel, &mut runs);
        runs
    }

    /// 🧩️ Slot id → tile id of the retained result.
    async fn solved(&mut self) -> std::collections::BTreeMap<String, String> {
        let cells = self.retained().await;
        let document = self.app.snapshot().expect("document");
        let solved = assignment_index(&Wfc2dTransient { cells, ..Default::default() }, &document).into_iter().map(|(slot, tile)| (slot.to_string(), tile.to_string())).collect();
        solved
    }

    async fn start(&mut self) {
        let args = semio_framework::dsl_value!({ "toolId": TOOL_ID, "windowId": WINDOW });
        assert_eq!(self.act(TOOL_RUN_START_ACTION_ID, args).await.as_deref(), Some("spawnJob"), "the fill run starts");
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

    /// ⏸️ Starts, lets `decided` steps pass and pauses.
    async fn paused_after(&mut self, decided: u64) {
        self.start().await;
        self.until("the first decisions", |run| run.completed() >= decided).await;
        assert_eq!(self.control(TOOL_RUN_PAUSE_ACTION_ID).await.as_deref(), Some("stopScheduling"));
        self.until("the pause", |run| run.state() == Some("paused")).await;
        self.turns(8).await;
        assert!(self.retained().await.is_empty(), "the run is paused before its end");
    }

    fn close(mut self) {
        assert!(self.refusals.is_empty(), "typed operation faults: {:?}", self.refusals);
        laws::close_registered_fixture_app(&mut *self.app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.scope.cx()).expect("the mounted app closes");
    }
}

/// ▶️ Both windows change while nothing is retained yet, and change again as the run goes on.
#[semio_framework_async_macros::async_test]
async fn a_live_run_repaints_graph_and_preview_as_it_goes() {
    let mut app = Mounted::open().await;
    let idle = app.picture().await;
    app.start().await;
    app.until("the first decisions", |run| run.completed() >= 1).await;
    let first = app.picture().await;
    let reached = app.completed();
    app.until("further decisions", |run| run.completed() >= reached + 8).await;
    let second = app.picture().await;
    assert!(app.retained().await.is_empty(), "both pictures come from the live run");
    assert_ne!(first.graph, idle.graph);
    assert_ne!(first.preview, idle.preview);
    assert_ne!(second.graph, first.graph);
    assert_ne!(second.preview, first.preview);
    app.close();
}

/// ⏯️ A paused run stands still and resumes to the result of an uninterrupted run over the same seed.
#[semio_framework_async_macros::async_test]
async fn a_paused_run_stands_still_and_resumes_to_the_uninterrupted_result() {
    let mut straight = Mounted::open().await;
    straight.start().await;
    straight.finish().await;
    let expected = straight.picture().await;
    straight.close();
    let mut app = Mounted::open().await;
    app.paused_after(4).await;
    let held = app.picture().await;
    let completed = app.completed();
    app.turns(32).await;
    assert_eq!((app.state(), app.completed()), (Some("paused"), completed));
    assert_eq!(app.picture().await, held);
    assert_ne!(held.preview, expected.preview);
    app.control(TOOL_RUN_RESUME_ACTION_ID).await;
    app.finish().await;
    let resumed = app.picture().await;
    assert_eq!(resumed.preview, expected.preview);
    assert_eq!(resumed.graph, expected.graph);
    app.close();
}

/// ⏭️ Each step of a paused run, the first after the pause included, adds exactly one decision to graph, preview and inspector.
#[semio_framework_async_macros::async_test]
async fn one_step_of_a_paused_run_is_one_decision_in_every_view() {
    let mut app = Mounted::open().await;
    app.paused_after(4).await;
    for _ in 0..3 {
        let before = app.picture().await;
        let decided = app.decided().await;
        assert_eq!(decided, [decided[1]; 3], "the three views agree");
        let completed = app.completed();
        assert_eq!(app.control(TOOL_RUN_STEP_ACTION_ID).await.as_deref(), Some("driveOneUnit"));
        app.until("the single step", |run| run.completed() > completed && run.state() == Some("paused")).await;
        app.turns(8).await;
        assert_eq!(app.completed(), completed + 1);
        assert_eq!(app.decided().await, decided.map(|count| count + 1));
        let after = app.picture().await;
        assert_ne!(after.graph, before.graph);
        assert_ne!(after.preview, before.preview);
        assert_ne!(after.inspector, before.inspector);
    }
    app.close();
}

/// 📌️ Keeping during a pause pins exactly the shown tiles, not the decision the run has already taken past them.
#[semio_framework_async_macros::async_test]
async fn keeping_during_a_pause_pins_exactly_what_is_shown() {
    let mut app = Mounted::open().await;
    app.paused_after(4).await;
    let shown = app.shown().await;
    assert!(!shown.is_empty() && shown.len() < SLOTS);
    app.keep().await;
    app.until("the pins", |run| !run.pinned().is_empty()).await;
    app.turns(8).await;
    assert_eq!(app.pinned(), shown);
    app.close();
}

/// 🚮️ A cancelled run leaves nothing to keep: its decisions pin no slot.
#[semio_framework_async_macros::async_test]
async fn keeping_after_a_cancel_pins_nothing() {
    let mut app = Mounted::open().await;
    app.paused_after(4).await;
    app.control(TOOL_RUN_ABORT_ACTION_ID).await;
    app.until("the abort", |run| run.state() == Some("aborted")).await;
    app.turns(8).await;
    assert!(app.shown().await.is_empty());
    let revision = app.app.stores.store.content_revision_now();
    app.keep().await;
    app.until("the refusal", |run| !run.refusals.is_empty()).await;
    let refusals = std::mem::take(&mut app.refusals);
    assert!(refusals.iter().all(|refusal| refusal.contains("wfc2d.keep.nothing-shown")), "{refusals:?}");
    assert!(app.pinned().is_empty());
    assert_eq!(app.app.stores.store.content_revision_now(), revision);
    app.close();
}

/// 📌️ The inspector offers Keep only while a result is shown that is not yet pinned.
#[semio_framework_async_macros::async_test]
async fn keep_is_offered_only_for_a_shown_result() {
    let mut app = Mounted::open().await;
    assert!(!app.body(WFC_2D_BODY_INSPECTION).await.contains("keep-preview"), "nothing is solved");
    app.select(&["s001".into()]).await;
    assert!(!app.body(WFC_2D_BODY_INSPECTION).await.contains("keep-preview"), "the selected slot shows nothing");
    app.start().await;
    app.finish().await;
    assert!(app.body(WFC_2D_BODY_INSPECTION).await.contains("keep-preview"), "the selected slot shows a tile");
    app.turns(16).await;
    app.close();
}

/// 🏷️ The tree names a rule's tiles by their labels.
#[semio_framework_async_macros::async_test]
async fn the_tree_names_a_rule_by_its_tile_labels() {
    let mut app = Mounted::open().await;
    app.view.tree_windows = vec![semio_framework::TreeWindowRequest { body_key: WFC_2D_BODY_ARTIFACT.into(), node_key: WFC_2D_TREE_RULES.into(), open: Some(true), offset: 0, rows: 8 }];
    app.command("change-tile-label", semio_framework::dsl_value!({ "tileId": "a", "label": "Moss" })).await;
    app.turns(16).await;
    let tree = app.body(WFC_2D_BODY_ARTIFACT).await;
    assert!(tree.contains("Moss → Moss"), "the rule a-a is not named by its label: {tree}");
    assert!(!tree.contains("\" · "), "a rule without a relation starts its description with a separator: {tree}");
    app.close();
}

/// ⏹️ A cancelled run leaves the document and the views as before it, retains nothing and lets the next run start.
#[semio_framework_async_macros::async_test]
async fn a_cancelled_run_leaves_nothing_behind_and_a_new_one_starts() {
    let mut app = Mounted::open().await;
    let document = app.app.snapshot().expect("document");
    let revision = app.app.stores.store.content_revision_now();
    let idle = app.picture().await;
    app.start().await;
    app.until("the first decisions", |run| run.completed() >= 4).await;
    app.control(TOOL_RUN_ABORT_ACTION_ID).await;
    app.until("the abort", |run| run.state() == Some("aborted")).await;
    app.turns(8).await;
    assert!(app.retained().await.is_empty());
    assert_eq!(app.app.snapshot().expect("document"), document);
    assert_eq!(app.app.stores.store.content_revision_now(), revision);
    let cancelled = app.picture().await;
    assert_eq!((cancelled.graph, cancelled.preview), (idle.graph, idle.preview));
    app.start().await;
    app.finish().await;
    app.close();
}

/// ✂️ An edit during a paused run takes the old run's decisions off the screen.
#[semio_framework_async_macros::async_test]
async fn an_edited_document_no_longer_shows_the_old_run() {
    let mut app = Mounted::open().await;
    let idle = app.picture().await;
    app.paused_after(4).await;
    let revision = app.app.stores.store.content_revision_now();
    let seed = app.app.snapshot().expect("document").seed + 1;
    app.command("change-seed", semio_framework::dsl_value!({ "seed": seed })).await;
    app.until("the edit", |run| run.app.stores.store.content_revision_now() != revision).await;
    app.turns(32).await;
    let edited = app.picture().await;
    assert_eq!((edited.graph, edited.preview), (idle.graph, idle.preview));
    app.close();
}

/// 📌️ A slot pinned while the run is paused keeps that tile when the run is resumed.
#[semio_framework_async_macros::async_test]
async fn a_pin_set_during_a_pause_is_respected() {
    let mut app = Mounted::open().await;
    app.start().await;
    app.finish().await;
    let slot = format!("s{:03}", SLOTS - 1);
    let decided = |cells: String, document: &Wfc2dSnapshot| -> String {
        let transient = Wfc2dTransient { cells, ..Default::default() };
        assignment_index(&transient, document)[slot.as_str()].to_string()
    };
    let unpinned = decided(app.retained().await, &app.app.snapshot().expect("document"));
    app.close();
    let tile = if unpinned == "a" { "b" } else { "a" };
    let mut app = Mounted::open().await;
    app.paused_after(4).await;
    let generation = app.run_arguments().await.1;
    let pin = Wfc2dEditorCommand::PinSlot { id: slot.clone(), tile_id: tile.into() };
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    laws::dispatch_original_fixture_command(&mut *app.app, &pin, &app.meta, policy, &mut laws::fixture_identity(), app.scope.cx()).await.expect("the pin is admitted during the pause");
    let pinned = |run: &Mounted| run.app.snapshot().expect("document").slots[SLOTS - 1].pinned_tile_id.is_some();
    app.until("the pin", pinned).await;
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        if app.run_arguments().await.1 != generation {
            break;
        }
        app.turn().await;
    }
    assert_ne!(app.run_arguments().await.1, generation, "the run restarts over the pinned document");
    app.control(TOOL_RUN_RESUME_ACTION_ID).await;
    app.finish().await;
    let document = app.app.snapshot().expect("document");
    assert_eq!(decided(app.retained().await, &document), tile);
    app.close();
}

/// ▶️ Solve goes on with a paused run over every slot, after an edit too.
#[semio_framework_async_macros::async_test]
async fn solve_during_a_pause_resumes_the_run() {
    for edited in [false, true] {
        let mut app = Mounted::open().await;
        app.paused_after(4).await;
        if edited {
            let revision = app.app.stores.store.content_revision_now();
            let seed = app.app.snapshot().expect("document").seed + 1;
            app.command("change-seed", semio_framework::dsl_value!({ "seed": seed })).await;
            app.until("the edit", |run| run.app.stores.store.content_revision_now() != revision).await;
            app.turns(8).await;
        }
        app.act("solve", DslValue::Object(Vec::new())).await;
        app.finish().await;
        assert_eq!(app.solved().await.len(), SLOTS, "edited: {edited}");
        app.close();
    }
}

/// 📌️ Collapsing selected slots during a pause, from the graph window, keeps every shown slot and goes on in the same run.
#[semio_framework_async_macros::async_test]
async fn a_collapse_from_the_graph_window_keeps_the_shown_slots_in_the_same_run() {
    let mut app = Mounted::open().await;
    app.paused_after(4).await;
    let shown = app.shown().await;
    let open: Vec<String> = (0..SLOTS).map(|index| format!("s{index:03}")).filter(|id| !shown.iter().any(|(slot, _)| slot == id)).take(2).collect();
    app.select(&open).await;
    let runs = app.runs().await;
    app.focus_graph();
    app.command("collapse-selected-slots", DslValue::Object(Vec::new())).await;
    app.until("the resume", |run| run.state() == Some("running")).await;
    assert_eq!(app.runs().await, runs);
    app.finish().await;
    let solved = app.solved().await;
    assert!(shown.iter().all(|(slot, tile)| solved.get(slot) == Some(tile)), "{solved:?}");
    assert!(open.iter().all(|slot| solved.contains_key(slot)), "{solved:?}");
    assert_eq!(solved.len(), shown.len() + open.len());
    app.close();
}

/// 🔭️ Solve on a paused run over selected slots widens it to every slot and keeps what was shown.
#[semio_framework_async_macros::async_test]
async fn solve_widens_a_paused_selection_run_and_keeps_the_shown_slots() {
    let mut app = Mounted::open().await;
    let selected: Vec<String> = (56..SLOTS).map(|index| format!("s{index:03}")).collect();
    app.select(&selected).await;
    app.command("collapse-selected-slots", DslValue::Object(Vec::new())).await;
    app.until("the first decisions", |run| run.completed() >= 4).await;
    app.control(TOOL_RUN_PAUSE_ACTION_ID).await;
    app.until("the pause", |run| run.state() == Some("paused")).await;
    app.turns(8).await;
    let shown = app.shown().await;
    assert!(!shown.is_empty() && shown.len() < selected.len());
    app.act("solve", DslValue::Object(Vec::new())).await;
    app.finish().await;
    let solved = app.solved().await;
    assert_eq!(solved.len(), SLOTS);
    assert!(shown.iter().all(|(slot, tile)| solved.get(slot) == Some(tile)), "{solved:?}");
    app.close();
}

/// 🔎️ The verbs a projected body targets on `controller`, on rows and on controls.
fn offered_verbs(node: &serde_json::Value, controller: &str, into: &mut std::collections::BTreeSet<String>) {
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

/// 🖱️ Every verb the windows, the panels and the keys offer is one the UI dispatch takes: the framework handles its reserved verbs itself, the shell sends a declared action by its id and every other verb by its command address.
#[semio_framework_async_macros::async_test]
async fn every_action_the_windows_and_panels_offer_is_accepted_by_the_ui_dispatch() {
    let mut app = Mounted::open().await;
    let definition = create_wfc2d_editor();
    let mut offered: std::collections::BTreeSet<String> = definition.keybindings.iter().map(|binding| binding.action.action.clone()).collect();
    let keys = offered.len();
    for selection in [&["slot:s000"][..], &["slot:s000", "slot:s001"], &["edge:e001"], &["tile:a"], &["rule:a-a"]] {
        let targets = serde_json::Value::Array(selection.iter().map(|id| serde_json::json!({ "granularity": if id.starts_with("edge:") { "edge" } else { "node" }, "id": id })).collect()).to_string();
        app.act(semio_plugin::INTERACTION_SELECT_ACTION_ID, semio_framework::dsl_value!({ "domainId": "slot", "targets": targets, "merge": "replace", "method": "pick" })).await;
        app.turns(8).await;
        for key in [WFC_2D_BODY_INSPECTION, WFC_2D_BODY_ARTIFACT, graph::WFC_GRAPH_BODY, preview::WFC_2D_PREVIEW_BODY] {
            let body: serde_json::Value = serde_json::from_str(&app.body(key).await).expect("projected tree");
            offered_verbs(&body, &definition.controller_id, &mut offered);
        }
    }
    assert!(offered.len() > keys && offered.contains("release-slots"), "the panels offer no verb: {offered:?}");
    for id in offered.iter().filter(|id| !semio_plugin::app::is_framework_reserved_action_id(id)) {
        let job = definition.commands.iter().find(|command| &command.id == id).map(|command| command.semantics.execution.interactive_job);
        let declared = job.is_some() || definition.window_kinds.iter().flat_map(|window| window.actions.iter()).chain(definition.actions.iter()).any(|action| &action.id == id);
        assert!(declared, "{id} is offered but nothing declares it");
        if let Some(job) = job {
            assert_eq!(job, semio_plugin::InteractiveJobClassification::Migrated, "{id}");
            <Wfc2dEditor as semio_plugin::ArtifactEditor>::command_from_action(id, &mut None, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        }
    }
    app.act(semio_plugin::CLEAR_SELECTION_ACTION_ID, None::<DslValue>).await;
    app.turns(8).await;
    app.close();
}

/// 🔎️ The node of a projected body that carries `key`.
fn node_by_key<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    match node {
        serde_json::Value::Object(_) if node["key"] == key => Some(node),
        serde_json::Value::Object(entries) => entries.values().find_map(|value| node_by_key(value, key)),
        serde_json::Value::Array(values) => values.iter().find_map(|value| node_by_key(value, key)),
        _ => None,
    }
}

/// 🔎️ The selection targets a projected control dispatches.
fn dispatched_targets(node: &serde_json::Value) -> Option<&str> {
    match node {
        serde_json::Value::String(text) => Some(text.as_str()).filter(|text| text.starts_with('[') && text.contains("\"granularity\"")),
        serde_json::Value::Object(entries) => entries.values().find_map(dispatched_targets),
        serde_json::Value::Array(values) => values.iter().find_map(dispatched_targets),
        _ => None,
    }
}

impl Mounted {
    async fn graph_scene(&mut self) -> semio_plugin::NodeGraphScene {
        let body = self.body(graph::WFC_GRAPH_BODY).await;
        laws::decode_fixture_scene_with_lanes::<semio_plugin::NodeGraphScene>(&body).expect("graph scene")
    }

    async fn pick(&mut self, targets: &str) {
        self.act(semio_plugin::INTERACTION_SELECT_ACTION_ID, semio_framework::dsl_value!({ "domainId": "slot", "targets": targets.to_string(), "merge": "replace", "method": "pick" })).await;
    }

    /// 🕸️ What the canvas publishes for a click on records of its scene: each id behind the prefix the scene's own domain names.
    async fn click_graph(&mut self, nodes: &[&str], edges: &[&str]) {
        let domain = self.graph_scene().await.interaction_domain.expect("an interaction domain");
        let targets = nodes.iter().map(|id| serde_json::json!({ "granularity": "node", "id": format!("{}{id}", domain.node_target_prefix) })).chain(edges.iter().map(|id| serde_json::json!({ "granularity": "edge", "id": format!("{}{id}", domain.edge_target_prefix) })));
        self.pick(&serde_json::Value::Array(targets.collect()).to_string()).await;
    }

    /// 👆️ A click on the preview at authored board coordinates.
    async fn click_preview(&mut self, x: f64, y: f64, additive: bool) {
        let fit = preview::preview_fit(&board());
        let (x, y) = (fit.x(x), fit.y(y));
        self.act("canvasPointerUp", semio_framework::dsl_value!({ "worldX": x, "worldY": y, "shift": additive })).await;
    }

    /// 🔲️ A left drag on the preview between two board points, as the canvas reports its release at `zoom`: the drag's end, and the surface path it traced.
    async fn drag_preview(&mut self, from: (f64, f64), to: (f64, f64), zoom: f64, shift: bool, ctrl: bool) {
        let fit = preview::preview_fit(&board());
        let (from, to) = ((fit.x(from.0), fit.y(from.1)), (fit.x(to.0), fit.y(to.1)));
        let (end_x, end_y) = (to.0 * zoom, to.1 * zoom);
        self.act("canvasPointerUp", semio_framework::dsl_value!({ "x": end_x, "y": end_y, "worldX": to.0, "worldY": to.1, "path": [[from.0 * zoom, from.1 * zoom], [end_x, end_y]], "shift": shift, "ctrl": ctrl })).await;
    }

    /// 🔭️ Runs host turns until the preview is drawn at `zoom`, as a user sees it before the next gesture.
    async fn preview_zooms_to(&mut self, zoom: f64) {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            let body = self.body(preview::WFC_2D_PREVIEW_BODY).await;
            if laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&body).expect("canvas scene").zoom == zoom {
                let _ = writeln!(std::io::stderr(), "wfc2d units: the camera was drawn after {}", self.units - self.acted);
                self.camera_changed = true;
                return;
            }
            self.turn().await;
        }
        panic!("the preview never drew at zoom {zoom}: {:?}", self.refusals);
    }

    async fn click_tree(&mut self, target: &str) {
        let tree: serde_json::Value = serde_json::from_str(&self.body(WFC_2D_BODY_ARTIFACT).await).expect("projected tree");
        let row = node_by_key(&tree, target).unwrap_or_else(|| panic!("no tree row {target}"));
        let granularity = if target.starts_with("edge:") { "edge" } else { "node" };
        assert!(row.to_string().contains(&format!("\"{granularity}\"")), "{row}");
        self.pick(&serde_json::json!([{ "granularity": granularity, "id": target }]).to_string()).await;
    }

    async fn click_neighbour(&mut self, edge: &str) {
        let inspector: serde_json::Value = serde_json::from_str(&self.body(WFC_2D_BODY_INSPECTION).await).expect("projected tree");
        let row = node_by_key(&inspector, &format!("wfc-wfc2d-inspector.neighbour.{edge}")).unwrap_or_else(|| panic!("no neighbour row {edge}: {inspector}"));
        let targets = dispatched_targets(row).unwrap_or_else(|| panic!("the row selects nothing: {row}")).to_string();
        self.pick(&targets).await;
    }

    /// ⏳️ Runs host turns until the shared selection is `wanted`, reports the units since the last gesture and holds them to one real host turn.
    async fn arrives(&mut self, source: &str, wanted: &[String]) {
        let camera = if self.camera_changed { "after a camera change" } else { "without a camera change" };
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            let mut selected = self.app.interaction_state().await.selection.get("slot").map(|selection| selection.ids.clone()).unwrap_or_default();
            selected.sort();
            if selected == wanted {
                let units = self.units - self.acted;
                let _ = writeln!(std::io::stderr(), "wfc2d units: {source} arrived after {units}, {camera}");
                assert!(units <= HOST_TURN_UNITS, "{source}: the selection took {units} units, more than one host turn, {camera}");
                self.turns(8).await;
                return;
            }
            self.turn().await;
        }
        panic!("{source}: the selection never arrived {camera}, {} units after the gesture; refusals: {:?}", self.units - self.acted, self.refusals);
    }

    /// 🔗️ The graph, the preview, the tree and the inspector all show exactly `slots` and `edges`.
    async fn all_show(&mut self, source: &str, slots: &[&str], edges: &[&str], heading: &str) {
        let mut wanted: Vec<String> = slots.iter().map(|id| format!("slot:{id}")).chain(edges.iter().map(|id| format!("edge:{id}"))).collect();
        wanted.sort();
        self.arrives(source, &wanted).await;
        let mut selected = self.app.interaction_state().await.selection.get("slot").map(|selection| selection.ids.clone()).unwrap_or_default();
        selected.sort();
        assert_eq!(selected, wanted, "{source}: the shared selection");
        let mut shown = self.graph_scene().await.selection;
        shown.sort();
        assert_eq!(shown, if slots.is_empty() { edges } else { slots }, "{source}: the graph");
        let body = self.body(preview::WFC_2D_PREVIEW_BODY).await;
        let layers = laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&body).expect("canvas scene").layers_json;
        assert!(slots.iter().all(|id| layers.contains(&format!("\"picked-{id}\""))) && edges.iter().all(|id| layers.contains(&format!("\"picked-edge-{id}\""))), "{source}: the preview");
        assert_eq!((layers.matches("\"picked-inner-").count(), layers.matches("\"picked-edge-").count()), (slots.len(), edges.len()), "{source}: the preview shows more");
        let tree: serde_json::Value = serde_json::from_str(&self.body(WFC_2D_BODY_ARTIFACT).await).expect("projected tree");
        assert!(wanted.iter().all(|target| node_by_key(&tree, target).is_some()), "{source}: the tree has no such row");
        let inspector = self.body(WFC_2D_BODY_INSPECTION).await;
        assert!(inspector.contains(heading), "{source}: the inspector lacks {heading}");
    }
}

/// 🔗️ A click in the graph, the preview, the tree or the inspector's neighbour list shows the same slots and edges in all four.
#[semio_framework_async_macros::async_test]
async fn a_pick_anywhere_is_shown_by_the_graph_the_preview_the_tree_and_the_inspector() {
    let mut app = Mounted::open().await;
    app.focus_graph();
    app.view.tree_windows = vec![semio_framework::TreeWindowRequest { body_key: WFC_2D_BODY_ARTIFACT.into(), node_key: WFC_2D_TREE_EDGES.into(), open: Some(true), offset: 0, rows: 8 }];
    let board = board();
    let centre = |index: usize| (board.slots[index].x + board.slots[index].width / 2.0, board.slots[index].y + board.slots[index].height / 2.0);

    app.click_graph(&["s001"], &[]).await;
    app.all_show("graph", &["s001"], &[], "Slot s001").await;
    app.click_neighbour("e002").await;
    app.all_show("inspector", &["s002"], &[], "Slot s002").await;
    app.click_tree("slot:s003").await;
    app.all_show("tree", &["s003"], &[], "Slot s003").await;
    let (x, y) = centre(4);
    app.click_preview(x, y, false).await;
    app.all_show("preview", &["s004"], &[], "Slot s004").await;
    let (x, y) = centre(5);
    app.click_preview(x, y, true).await;
    app.all_show("preview, additive", &["s004", "s005"], &[], "2 slots").await;
    app.click_graph(&["s000", "s001"], &[]).await;
    app.all_show("graph, several", &["s000", "s001"], &[], "2 slots").await;
    app.click_graph(&[], &["e001"]).await;
    app.all_show("graph, edge", &[], &["e001"], "Edge e001").await;
    app.click_tree("edge:e002").await;
    app.all_show("tree, edge", &[], &["e002"], "Edge e002").await;
    let ((ax, ay), (bx, by)) = (centre(2), centre(3));
    app.click_preview((ax + bx) / 2.0, (ay + by) / 2.0, false).await;
    app.all_show("preview, edge", &[], &["e003"], "Edge e003").await;
    app.close();
}

/// 🔲️ Select All holds every slot of the board; a plain click then replaces the selection and a shift click adds to it.
#[semio_framework_async_macros::async_test]
async fn select_all_holds_every_slot_of_the_board() {
    let mut app = Mounted::open().await;
    app.act("selectAll", None).await;
    let mut every: Vec<String> = board().slots.iter().map(|slot| format!("slot:{}", slot.id)).collect();
    every.sort();
    app.arrives("Select All", &every).await;
    assert_eq!(app.graph_scene().await.selection.len(), SLOTS);
    let inspector = app.body(WFC_2D_BODY_INSPECTION).await;
    assert!(inspector.contains(&format!("{SLOTS} slots")), "{inspector}");
    let board = board();
    let centre = |index: usize| (board.slots[index].x + board.slots[index].width / 2.0, board.slots[index].y + board.slots[index].height / 2.0);
    let (x, y) = centre(4);
    app.click_preview(x, y, false).await;
    app.all_show("a plain click", &["s004"], &[], "Slot s004").await;
    let (x, y) = centre(5);
    app.click_preview(x, y, true).await;
    app.all_show("a shift click", &["s004", "s005"], &[], "2 slots").await;
    app.turns(16).await;
    app.close();
}

/// 🔲️ A rectangle over three slots selects exactly these everywhere; shift adds, Ctrl removes, and it still reads the drag after the preview zoomed.
#[semio_framework_async_macros::async_test]
async fn a_rectangle_on_the_preview_selects_exactly_the_slots_it_covers() {
    let definition = create_wfc2d_editor();
    let preview_actions: Vec<&str> = definition.window_kinds.iter().filter(|window| window.id == preview::WFC_2D_PREVIEW_WINDOW).flat_map(|window| window.actions.iter().map(|action| action.id.as_str())).collect();
    assert!(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "setCamera"].iter().all(|id| preview_actions.contains(id)), "the canvas sends only the verbs its window declares: {preview_actions:?}");

    let mut app = Mounted::open().await;
    let body = app.body(preview::WFC_2D_PREVIEW_BODY).await;
    let layers = laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&body).expect("canvas scene").layers_json;
    assert!(layers.contains("localDrag"), "the preview asks the canvas to draw the rectangle");
    let board = board();
    let centre = |index: usize| (board.slots[index].x + board.slots[index].width / 2.0, board.slots[index].y + board.slots[index].height / 2.0);
    app.drag_preview(centre(0), centre(2), 1.0, false, false).await;
    app.all_show("a rectangle", &["s000", "s001", "s002"], &[], "3 slots").await;
    app.drag_preview(centre(3), centre(4), 1.0, true, false).await;
    app.all_show("a shift rectangle", &["s000", "s001", "s002", "s003", "s004"], &[], "5 slots").await;
    app.drag_preview(centre(0), centre(1), 1.0, false, true).await;
    app.all_show("a Ctrl rectangle", &["s002", "s003", "s004"], &[], "3 slots").await;

    app.act("setCamera", semio_framework::dsl_value!({ "surfaceId": "wfc.wfc2d.preview", "camera": { "x": 0.0, "y": 0.0, "zoom": 2.5 } })).await;
    app.preview_zooms_to(2.5).await;
    app.drag_preview(centre(5), centre(7), 2.5, false, false).await;
    app.all_show("a rectangle on the zoomed preview", &["s005", "s006", "s007"], &[], "3 slots").await;
    assert_eq!(app.refusals, Vec::<String>::new(), "the release on the zoomed preview is taken");
    let (x, y) = centre(4);
    app.click_preview(x, y, false).await;
    app.all_show("a plain click on the zoomed preview", &["s004"], &[], "Slot s004").await;
    assert_eq!(app.refusals, Vec::<String>::new(), "the click on the zoomed preview is taken");
    app.turns(16).await;
    app.close();
}

/// ⎋️ Escape, pressed in either window, clears the selection in the graph, the preview, the tree and the inspector.
#[semio_framework_async_macros::async_test]
async fn escape_in_either_window_clears_the_selection_everywhere() {
    let definition = create_wfc2d_editor();
    for window in [graph::WFC_GRAPH_WINDOW, preview::WFC_2D_PREVIEW_WINDOW] {
        assert!(definition.window_kinds.iter().any(|kind| kind.id == window && !kind.interactions.is_empty()), "{window} declares no interaction domain");
    }
    let mut app = Mounted::open().await;
    let in_preview = app.meta.view_state.clone();
    for source in ["graph", "preview"] {
        match source {
            "graph" => app.focus_graph(),
            _ => app.meta.view_state = in_preview.clone(),
        }
        app.select(&["s001".into(), "s002".into()]).await;
        app.all_show(source, &["s001", "s002"], &[], "2 slots").await;
        app.act(semio_framework::CLEAR_SELECTION_ACTION_ID, None).await;
        app.all_show(source, &[], &[], "").await;
        let inspector = app.body(WFC_2D_BODY_INSPECTION).await;
        assert!(!inspector.contains("2 slots") && !inspector.contains("Slot s00"), "{source}: the inspector still shows the selection: {inspector}");
    }
    app.turns(16).await;
    app.close();
}
