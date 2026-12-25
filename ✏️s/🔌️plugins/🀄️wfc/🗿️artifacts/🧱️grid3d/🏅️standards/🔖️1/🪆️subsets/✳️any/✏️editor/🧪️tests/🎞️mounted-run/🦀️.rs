//! 🎞️ A fill run in the mounted editor, seen through the windows a person sees: live, paused, stepped, resumed, cancelled, overtaken by an edit and narrowed by a pin.

use super::*;
use semio_plugin::artifact_app_laws as laws;
use semio_plugin::{PluginApp as _, ViewModel};
use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::io::exchange::export_file;

const FIXTURE: &str = include_str!("../🧫️fixtures/🎞️mounted-run/🔣️.json");

type App = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Grid3dEditor>>;
type Pins = std::collections::BTreeSet<(u32, u32, u32, String)>;

fn number(key: &str) -> u64 {
    serde_json::from_str::<serde_json::Value>(FIXTURE).expect("fixture parses")[key].as_u64().expect(key)
}

/// 🧱️ The bundled blocks, stretched until a run takes many host turns, with nothing placed by hand.
fn stretched() -> crate::Grid3dSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    let [width, height, depth] = [0, 1, 2].map(|axis| fixture["extent"][axis].as_u64().expect("extent") as u32);
    let mut document = crate::examples::blocks::snapshot();
    (document.width, document.height, document.depth) = (width, height, depth);
    (document.cell_sizes_x, document.cell_sizes_y, document.cell_sizes_z) = (vec![1.0; width as usize], vec![1.0; height as usize], vec![1.0; depth as usize]);
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    document
}

/// 🖥️ One plugin-host turn: maintenance, one publication turn, every result page acknowledged, every outbox drained, and every action the run asks for dispatched back. Answers what the editor said: faults and other effects.
async fn host_turn(app: &mut App, meta: &semio_plugin::ActionMeta, cx: &mut semio_framework_job::StepContext<'_>) -> Vec<String> {
    let mut said = Vec::new();
    laws::fixture_next_host_turn(cx).expect("fresh host turn");
    let stock = laws::OriginalFixtureCaller::event_stock();
    if cx.original_total_retained_grant().maximum_copy_bytes <= stock.maximum_copy_bytes / 4 {
        laws::fixture_succeed_event_stock(cx, stock).expect("successor event stock");
        laws::fixture_next_host_turn(cx).expect("funded host turn");
    }
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut receipts = Vec::new();
    laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("host receipts");
    app.maintenance_step(cx, policy.maintenance).expect("maintenance grant");
    laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("maintenance receipts");
    laws::fixture_next_host_turn(cx).expect("publication grant");
    let grant = cx.retained_grant().restricted_by(policy.preparation);
    laws::fixture_renew_turn(cx, laws::OriginalFixtureCaller::turn_fuel(), grant).expect("publication turn");
    if let Err(fault) = app.advance_typed_operation_publication(&mut laws::fixture_identity(), cx).await {
        said.push(format!("fault: {fault:?}"));
    }
    laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("publication receipts");
    laws::fixture_next_host_turn(cx).expect("page turn");
    while let Some(mut page) = laws::take_fixture_result_page(app, meta.instance_id, policy.preparation, cx).expect("result page") {
        if page.lane == semio_plugin::app::TypedOperationResultLane::Fault {
            said.push(format!("fault: {}", String::from_utf8_lossy(page.bytes())));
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
        if let semio_plugin::Effect::DispatchAction { action, args, .. } = &effect {
            Box::pin(laws::dispatch_fixture_action(app, &action, args.clone(), meta, &mut laws::fixture_identity(), cx, policy.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        } else {
            said.push(format!("{effect:?}"));
        }
    }
    said
}

/// 🪟️ A mounted editor with a preview window, holding `document` as its own edit.
struct Mounted {
    app: App,
    scope: laws::OriginalFixtureScope,
    view: ViewModel,
    meta: semio_plugin::ActionMeta,
}

impl Mounted {
    async fn open(document: &crate::Grid3dSnapshot) -> Self {
        let scope = laws::OriginalFixtureScope::admit();
        let mut app = laws::new_app_with_registry::<semio_plugin::EditorApp<Grid3dEditor>>(
            || semio_plugin::App { definition: create_grid3d_editor(), examples: Vec::new() },
            semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut laws::fixture_identity(),
        )
        .await;
        static INSTANCES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let instance_id = INSTANCES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        app.bind_instance_id(instance_id).await;
        let view = ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: "preview-1".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance("preview-1").expect("the preview instance");
        let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), instance_id, ..laws::meta("local") };
        let mut mounted = Self { app, scope, view, meta };
        let file = export_file(document, &Default::default(), "json").expect("json exports");
        mounted.act("importMediaFile", semio_framework::dsl_value!({ "name": file.name, "payload": String::from_utf8(file.bytes).expect("utf-8") })).await;
        mounted.until("the document is opened", |mounted| mounted.document() == *document).await;
        mounted
    }

    /// ⌨️ Sends a verb the way the shell does: a declared action by its id, every other verb by its command address.
    async fn send(&mut self, verb: &str, args: Option<semio_framework_value::DslValue>) -> Result<semio_framework::kernel::InvocationResult, semio_framework_job::OriginalTurnFailure> {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        if !create_grid3d_editor().commands.iter().any(|command| command.id == verb) {
            return laws::dispatch_fixture_action(&mut self.app, verb, args, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await;
        }
        let app_id = semio_plugin::ArtifactApp::instance_id(&self.app.app).await.to_string();
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id }, command_id: verb.into() };
        laws::dispatch_fixture_command(&mut self.app, &address, args, None, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await
    }

    async fn act(&mut self, verb: &str, args: semio_framework_value::DslValue) -> Option<String> {
        let result = self.send(verb, Some(args)).await.unwrap_or_else(|fault| panic!("{verb}: {fault:?}"));
        result.output.get("toolRun").and_then(semio_framework_value::DslValue::as_str).map(str::to_string)
    }

    async fn turn(&mut self) {
        let said = host_turn(&mut self.app, &self.meta, self.scope.cx()).await;
        assert!(!said.iter().any(|line| line.starts_with("fault: ")), "typed operation fault: {said:?}");
    }

    /// 🚫️ What the editor says to an action it turns down.
    async fn refusal(&mut self, action: &str, args: semio_framework_value::DslValue) -> String {
        let mut said = Vec::new();
        match self.send(action, Some(args)).await {
            Ok(result) => said.push(format!("{:?}", result.output)),
            Err(fault) => said.push(format!("fault: {fault:?}")),
        }
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            if said.iter().any(|line| line.starts_with("fault: ")) {
                break;
            }
            said.extend(host_turn(&mut self.app, &self.meta, self.scope.cx()).await);
        }
        for _ in 0..number("heldTurns") {
            said.extend(host_turn(&mut self.app, &self.meta, self.scope.cx()).await);
        }
        said.join("\n")
    }

    /// 🔢️ How many decided cells the preview window says it shows.
    async fn shown_decided(&mut self) -> u64 {
        let body = self.render(preview::BODY_KEY).await;
        let world = laws::decode_fixture_scene_with_lanes::<semio_ui_declaration::ui::World3dScene>(&body).expect("world lanes");
        serde_json::from_str::<serde_json::Value>(world.status_json.as_deref().expect("status")).expect("status parses")["solved"].as_u64().expect("solved")
    }

    async fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            if done(self) {
                return;
            }
            self.turn().await;
        }
        panic!("{what}: never reached; run {:?}", self.app.tool_run_presence());
    }

    fn document(&self) -> crate::Grid3dSnapshot {
        self.app.snapshot().expect("mounted document")
    }

    fn state(&self) -> Option<&'static str> {
        self.app.tool_run_presence().map(|run| run.state.wire_name())
    }

    fn completed(&self) -> u64 {
        self.app.tool_run_presence().expect("a run").completed
    }

    /// 🪟️ Makes one of two open windows the addressed one, as the shell does for a verb or a body of that window.
    fn focus(&mut self, window: &str) {
        let window_instances = vec![semio_plugin::ViewWindowInstance { id: "preview-1".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }, semio_plugin::ViewWindowInstance { id: "grid-1".into(), window_kind_id: grid::WINDOW_KIND_ID.into() }];
        self.view = ViewModel { window_instances, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance(window).expect("an open window");
        self.meta.view_state = Some(std::sync::Arc::new(self.view.clone()));
    }

    /// 📷️ The camera the addressed window's body carries.
    async fn camera(&mut self, body_key: &str) -> serde_json::Value {
        let body = self.render(body_key).await;
        let world = laws::decode_fixture_scene_with_lanes::<semio_ui_declaration::ui::World3dScene>(&body).expect("world lanes");
        serde_json::from_str(&world.camera_json).expect("camera parses")
    }

    async fn render(&mut self, body_key: &str) -> String {
        laws::render_registered_fixture_app_over(&mut self.app, body_key, None, &self.view, self.scope.cx()).await.unwrap_or_else(|fault| panic!("render {body_key}: {fault:?}"))
    }

    /// 👁️ The cells and shapes the preview window paints.
    async fn picture(&mut self) -> (String, String) {
        let body = self.render(preview::BODY_KEY).await;
        let world = laws::decode_fixture_scene_with_lanes::<semio_ui_declaration::ui::World3dScene>(&body).expect("world lanes");
        (world.instances_json, world.meshes_json)
    }

    /// 🫥️ The preview of the current document with no run at all.
    fn unsolved(&self) -> (String, String) {
        let world = preview::scene(&self.document(), &Default::default(), &[], None);
        (world.instances_json, world.meshes_json)
    }

    /// 🗄️ The cells of the finished collapse the editor holds; nothing while no run has finished.
    async fn retained(&mut self) -> Option<Pins> {
        let payload = fill_tool::Grid3dFillPayload::decode(self.app.stores.transient_store.current().await.payload_json.as_bytes()).filter(|payload| payload.done && payload.parts == 0)?;
        Some(payload.decided_assignments(&self.document()).into_iter().map(|cell| (cell.x, cell.y, cell.z, cell.tile_id)).collect())
    }

    async fn start(&mut self) {
        let answer = self.act(semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, semio_framework::dsl_value!({ "toolId": fill_tool::TOOL_ID, "windowId": "preview-1" })).await;
        assert_eq!(answer.as_deref(), Some("spawnJob"), "the framework starts the fill run");
    }

    /// 🪪️ The run and generation the framework run panel's buttons carry.
    async fn run_arguments(&mut self) -> semio_framework_value::DslValue {
        fn find(value: &serde_json::Value) -> Option<(String, u64)> {
            if let Some(object) = value.as_object() {
                if let (Some(run), Some(generation)) = (object.get("runId"), object.get("generation")) {
                    let run = run.as_str().map(str::to_string).or_else(|| run.get("text").and_then(serde_json::Value::as_str).map(str::to_string)).or_else(|| run.as_u64().map(|run| run.to_string()))?;
                    let generation = generation.as_u64().or_else(|| generation.as_f64().map(|value| value as u64)).or_else(|| generation.get("number").and_then(serde_json::Value::as_f64).map(|value| value as u64))?;
                    return Some((run, generation));
                }
                return object.values().find_map(find);
            }
            value.as_array()?.iter().find_map(find)
        }
        let panel: serde_json::Value = serde_json::from_str(&self.render(semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await).expect("panel projection parses");
        let (run, generation) = find(&panel).unwrap_or_else(|| panic!("the run panel carries run arguments: {panel}"));
        semio_framework::dsl_value!({ "runId": run, "generation": generation.to_string() })
    }

    async fn drive(&mut self, action: &str) -> Option<String> {
        let arguments = self.run_arguments().await;
        self.act(action, arguments).await
    }

    /// 👀️ Turns until the running preview shows something the unsolved document does not.
    async fn watch(&mut self) -> (String, String) {
        let unsolved = self.unsolved();
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            self.turn().await;
            let picture = self.picture().await;
            if picture != unsolved && self.app.tool_run_presence().is_some_and(|run| run.completed > 0) {
                return picture;
            }
        }
        panic!("the live run never reached the preview; run {:?}", self.app.tool_run_presence());
    }

    async fn pause(&mut self) {
        assert_eq!(self.drive(semio_framework_tool_run::TOOL_RUN_PAUSE_ACTION_ID).await.as_deref(), Some("stopScheduling"));
        self.until("the pause settles", |mounted| mounted.state() == Some("paused")).await;
        for _ in 0..number("heldTurns") {
            self.turn().await;
        }
    }

    async fn resume_to_the_end(&mut self) -> Pins {
        self.drive(semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID).await;
        self.finish().await
    }

    async fn finish(&mut self) -> Pins {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            if let Some(cells) = self.retained().await {
                return cells;
            }
            self.turn().await;
        }
        panic!("the run never finished; run {:?}", self.app.tool_run_presence());
    }

    fn close(mut self) {
        laws::close_registered_fixture_app(&mut self.app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.scope.cx()).expect("the mounted app closes");
    }
}

/// 🏁️ What a run over `document` collapses to when nobody interferes.
async fn uninterrupted(document: &crate::Grid3dSnapshot) -> Pins {
    let mut mounted = Mounted::open(document).await;
    mounted.start().await;
    let cells = mounted.finish().await;
    mounted.close();
    cells
}

#[semio_framework_async_macros::async_test]
async fn the_preview_shows_the_run_while_it_runs() {
    let mut mounted = Mounted::open(&stretched()).await;
    mounted.start().await;
    let first = mounted.watch().await;
    assert_eq!(mounted.retained().await, None, "what is painted comes from the run, not from a retained result");
    let mut second = first.clone();
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        if second != first {
            break;
        }
        mounted.turn().await;
        second = mounted.picture().await;
    }
    assert_ne!(second, first, "the picture goes on changing");
    assert_ne!(second, mounted.unsolved());
    assert_eq!(mounted.retained().await, None, "both pictures are intermediate states");
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn a_paused_run_stands_still_and_resumes_to_the_uninterrupted_result() {
    let document = stretched();
    let expected = uninterrupted(&document).await;
    let mut mounted = Mounted::open(&document).await;
    mounted.start().await;
    mounted.watch().await;
    mounted.pause().await;
    let (completed, held) = (mounted.completed(), mounted.picture().await);
    for _ in 0..number("heldTurns") {
        mounted.turn().await;
        assert_eq!((mounted.state(), mounted.completed()), (Some("paused"), completed));
        assert_eq!(mounted.picture().await, held);
    }
    assert_eq!(mounted.resume_to_the_end().await, expected);
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn one_step_is_one_step_further_in_the_window_and_the_inspector() {
    let mut mounted = Mounted::open(&stretched()).await;
    mounted.start().await;
    mounted.watch().await;
    mounted.pause().await;
    let inspector = mounted.render(inspection_panel::WFC_GRID3D_BODY_INSPECTION).await;
    let mut inspected = false;
    for step in 0..number("inspectorSteps") {
        let (completed, before) = (mounted.completed(), mounted.picture().await);
        assert_eq!(mounted.drive(semio_framework_tool_run::TOOL_RUN_STEP_ACTION_ID).await.as_deref(), Some("driveOneUnit"));
        mounted.until("one step settles", |mounted| mounted.state() == Some("paused") && mounted.completed() > completed).await;
        for _ in 0..number("heldTurns") {
            mounted.turn().await;
        }
        assert_eq!(mounted.completed(), completed + 1, "step {step}");
        assert_ne!(mounted.picture().await, before, "step {step} shows in the window");
        inspected |= mounted.render(inspection_panel::WFC_GRID3D_BODY_INSPECTION).await != inspector;
        if inspected && step + 1 >= number("steps") {
            break;
        }
    }
    assert!(inspected, "the steps show in the inspector");
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn a_cancelled_run_leaves_nothing_behind_and_a_new_one_starts() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    let inspector = mounted.render(inspection_panel::WFC_GRID3D_BODY_INSPECTION).await;
    mounted.start().await;
    mounted.watch().await;
    assert_ne!(mounted.render(inspection_panel::WFC_GRID3D_BODY_INSPECTION).await, inspector, "the live run shows in the inspector");
    assert_eq!(mounted.drive(semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID).await.as_deref(), Some("closeJob"));
    assert_eq!(mounted.state(), Some("aborting"));
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        assert_eq!(mounted.picture().await, mounted.unsolved(), "a cancelled run is not painted while it closes");
        assert_eq!(mounted.render(inspection_panel::WFC_GRID3D_BODY_INSPECTION).await, inspector, "nor read by the inspector");
        if mounted.state() == Some("aborted") {
            break;
        }
        mounted.turn().await;
    }
    assert_eq!(mounted.state(), Some("aborted"), "the abort settles");
    for _ in 0..number("heldTurns") {
        mounted.turn().await;
    }
    assert_eq!(mounted.retained().await, None);
    assert_eq!(mounted.document(), document);
    assert_eq!(mounted.picture().await, mounted.unsolved());
    let said = mounted.refusal("keep-preview", semio_framework::dsl_value!({ "cells": "" })).await;
    assert!(said.contains("wfc.grid3d.keep.nothing-shown"), "a cancelled run leaves nothing to keep: {said}");
    assert_eq!(mounted.document(), document);
    mounted.start().await;
    mounted.watch().await;
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn each_window_keeps_the_camera_turned_during_a_run() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    mounted.focus("grid-1");
    let untouched = mounted.camera(grid::BODY_KEY).await;
    mounted.focus("preview-1");
    mounted.start().await;
    mounted.watch().await;
    let pose = serde_json::json!({ "position": [12.5, -7.0, 9.0], "target": [4.0, 4.0, 3.0], "zoom": 2.5 });
    mounted.act("setCamera", semio_framework::dsl_value!({ "windowId": "preview-1", "camera": { "position": [12.5, -7.0, 9.0], "target": [4.0, 4.0, 3.0], "zoom": 2.5 } })).await;
    let shows = |camera: &serde_json::Value| ["position", "target", "zoom"].iter().all(|key| camera[*key] == pose[*key]);
    let mut arrived = false;
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        arrived = shows(&mounted.camera(preview::BODY_KEY).await);
        if arrived {
            break;
        }
        mounted.turn().await;
    }
    assert!(arrived, "the turned camera reaches the preview");
    let completed = mounted.completed();
    for _ in 0..number("heldTurns") {
        mounted.turn().await;
        assert!(shows(&mounted.camera(preview::BODY_KEY).await), "a tick of the run does not move the camera back");
    }
    assert!(mounted.completed() >= completed, "turning the view does not restart the run");
    mounted.focus("grid-1");
    assert_eq!(mounted.camera(grid::BODY_KEY).await, untouched, "the other window keeps its own camera");
    assert_eq!(mounted.document(), document);
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn an_edit_during_the_run_takes_the_old_run_off_the_window() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    mounted.start().await;
    let old = mounted.watch().await;
    mounted.pause().await;
    mounted.act("change-seed", semio_framework::dsl_value!({ "seed": document.seed + number("otherSeedOffset") })).await;
    mounted.until("the edit lands", |mounted| mounted.document() != document).await;
    for _ in 0..number("heldTurns") {
        mounted.turn().await;
    }
    let picture = mounted.picture().await;
    assert_ne!(picture, old);
    assert_eq!(picture, mounted.unsolved(), "a run of an older revision paints nothing");
    assert_eq!(mounted.retained().await, None);
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn a_pin_set_during_a_pause_holds_when_the_run_goes_on() {
    let document = stretched();
    let mut reseeded = document.clone();
    reseeded.seed += number("otherSeedOffset");
    let (plain, other) = (uninterrupted(&document).await, uninterrupted(&reseeded).await);
    let pin = other.difference(&plain).next().cloned().expect("two seeds collapse differently");
    let (x, y, z, tile) = pin.clone();
    let mut mounted = Mounted::open(&document).await;
    mounted.start().await;
    mounted.watch().await;
    mounted.pause().await;
    mounted.act("pin-cells", semio_framework::dsl_value!({ "cells": crate::schema::snapshot::cell_key(x, y, z), "tileId": tile })).await;
    mounted.until("the pin lands", |mounted| mounted.document() != document).await;
    mounted.until("the run restarts over the new document and stays paused", |mounted| mounted.state() == Some("paused")).await;
    let cells = mounted.resume_to_the_end().await;
    assert!(cells.contains(&pin), "the pin is respected: {pin:?}");
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn keeping_during_a_pause_pins_exactly_what_the_preview_shows() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    mounted.start().await;
    mounted.watch().await;
    mounted.pause().await;
    let shown = mounted.shown_decided().await;
    assert!(shown > 0, "the paused run has decided cells");
    mounted.act("keep-preview", semio_framework::dsl_value!({ "cells": "" })).await;
    mounted.until("the pins land", |mounted| mounted.document() != document).await;
    assert_eq!(mounted.document().pinned.len() as u64, shown);
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn solving_again_during_a_pause_goes_on_with_the_paused_run() {
    let document = stretched();
    let expected = uninterrupted(&document).await;
    let mut mounted = Mounted::open(&document).await;
    mounted.start().await;
    mounted.watch().await;
    mounted.pause().await;
    mounted.send("solve", None).await.unwrap_or_else(|fault| panic!("solve: {fault:?}"));
    assert_eq!(mounted.finish().await, expected);
    mounted.close();
}

/// 🍰️ The cells of the lower or upper half of the layers, as `collapse-selected` names them.
fn half_of(document: &crate::Grid3dSnapshot, upper: bool) -> String {
    let half = document.depth / 2;
    let from = if upper { half } else { 0 };
    (from..from + half).flat_map(|z| (0..document.width).flat_map(move |x| (0..document.height).map(move |y| crate::schema::snapshot::cell_key(x, y, z)))).collect::<Vec<_>>().join(",")
}

fn upper_cells(document: &crate::Grid3dSnapshot, decided: &Pins) -> u32 {
    decided.iter().filter(|cell| cell.2 >= document.depth / 2).count() as u32
}

impl Mounted {
    async fn collapse(&mut self, cells: String) {
        self.send("collapse-selected", Some(semio_framework::dsl_value!({ "cells": cells }))).await.unwrap_or_else(|fault| panic!("collapse: {fault:?}"));
    }
}

#[semio_framework_async_macros::async_test]
async fn collapsing_another_selection_during_a_pause_keeps_what_is_shown() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    mounted.collapse(half_of(&document, false)).await;
    mounted.watch().await;
    mounted.pause().await;
    let shown = mounted.shown_decided().await;
    mounted.collapse(half_of(&document, true)).await;
    let decided = mounted.finish().await;
    let upper = document.width * document.height * (document.depth / 2);
    assert_eq!(upper_cells(&document, &decided), upper, "the new selection is decided: {decided:?}");
    assert!(decided.len() as u64 >= shown + u64::from(upper), "the {shown} shown cells stay: {decided:?}");
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn collapsing_a_selection_during_a_paused_solve_takes_over_that_run() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    mounted.start().await;
    mounted.watch().await;
    mounted.pause().await;
    let shown = mounted.shown_decided().await;
    mounted.collapse(half_of(&document, true)).await;
    let decided = mounted.finish().await;
    assert_eq!(upper_cells(&document, &decided), document.width * document.height * (document.depth / 2), "the selection is decided: {decided:?}");
    assert!(decided.len() as u64 >= shown, "the {shown} shown cells stay: {decided:?}");
    mounted.close();
}

#[semio_framework_async_macros::async_test]
async fn collapsing_from_the_other_window_goes_on_with_the_paused_run_in_both_directions() {
    let document = stretched();
    for (solving, collapsing) in [("preview-1", "grid-1"), ("grid-1", "preview-1")] {
        let mut mounted = Mounted::open(&document).await;
        mounted.focus(solving);
        mounted.send("solve", None).await.unwrap_or_else(|fault| panic!("solve from {solving}: {fault:?}"));
        mounted.focus("preview-1");
        mounted.watch().await;
        mounted.pause().await;
        let run = mounted.run_arguments().await.get("runId").cloned();
        let shown = mounted.shown_decided().await;
        mounted.focus(collapsing);
        mounted.collapse(half_of(&document, true)).await;
        mounted.until("the resume", |mounted| mounted.state() == Some("running")).await;
        assert_eq!(mounted.run_arguments().await.get("runId").cloned(), run, "{solving} then {collapsing}: the same run goes on");
        let decided = mounted.finish().await;
        assert_eq!(upper_cells(&document, &decided), document.width * document.height * (document.depth / 2), "the selection is decided: {decided:?}");
        assert!(decided.len() as u64 >= shown, "the {shown} shown cells stay: {decided:?}");
        mounted.close();
    }
}

#[semio_framework_async_macros::async_test]
async fn solving_during_a_paused_collapse_widens_it_to_every_cell() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    mounted.collapse(half_of(&document, false)).await;
    mounted.watch().await;
    mounted.pause().await;
    mounted.send("solve", None).await.unwrap_or_else(|fault| panic!("solve: {fault:?}"));
    let decided = mounted.finish().await;
    assert_eq!(decided.len() as u32, document.width * document.height * document.depth);
    mounted.close();
}

fn declared_verb(definition: &semio_plugin::AppDefinition, id: &str) -> Option<semio_plugin::InteractiveJobClassification> {
    definition.commands.iter().find(|command| command.id == id).map(|command| command.semantics.execution.interactive_job).or_else(|| definition.window_kinds.iter().flat_map(|window| window.actions.iter()).chain(definition.actions.iter()).find(|action| action.id == id).map(|action| action.semantics.execution.interactive_job))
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

/// 🖱️ Every verb the windows, the panels and the keys offer is declared, and the UI dispatch takes it.
#[semio_framework_async_macros::async_test]
async fn every_verb_the_windows_panels_and_keys_offer_is_declared_and_accepted() {
    let mut mounted = Mounted::open(&crate::examples::blocks::snapshot()).await;
    let definition = create_grid3d_editor();
    let mut offered: std::collections::BTreeSet<String> = definition.keybindings.iter().map(|binding| binding.action.action.clone()).collect();
    let keys = offered.len();
    for selection in ["select-all-cells", "select-right"] {
        mounted.send(selection, None).await.unwrap_or_else(|fault| panic!("{selection}: {fault:?}"));
        for _ in 0..number("heldTurns") {
            mounted.turn().await;
        }
        for key in [inspection_panel::WFC_GRID3D_BODY_INSPECTION, artifact_panel::WFC_GRID3D_BODY_ARTIFACT, grid::BODY_KEY, preview::BODY_KEY] {
            let body: serde_json::Value = serde_json::from_str(&mounted.render(key).await).expect("projected tree");
            offered_verbs(&body, &definition.controller_id, &mut offered);
        }
    }
    assert!(offered.len() > keys && offered.contains("release-cells"), "the panels offer no verb: {offered:?}");
    for id in offered.iter().filter(|id| !semio_plugin::is_tool_run_action_id(id) && !semio_plugin::app::is_framework_reserved_action_id(id)) {
        let job = declared_verb(&definition, id).unwrap_or_else(|| panic!("{id} is offered but nothing declares it"));
        if definition.commands.iter().any(|command| &command.id == id) {
            assert_eq!(job, semio_plugin::InteractiveJobClassification::Migrated, "{id}");
            if let Err(fault) = <Grid3dEditor as ArtifactEditor>::command_from_action(id, &mut None, &mut None) {
                assert_ne!(fault.code, semio_plugin::FaultCode::new("app.command.unsupported"), "{id} has no route: {fault:?}");
            }
        }
    }
    mounted.send(semio_framework::CLEAR_SELECTION_ACTION_ID, None).await.unwrap_or_else(|fault| panic!("clear selection: {fault:?}"));
    mounted.close();
}
