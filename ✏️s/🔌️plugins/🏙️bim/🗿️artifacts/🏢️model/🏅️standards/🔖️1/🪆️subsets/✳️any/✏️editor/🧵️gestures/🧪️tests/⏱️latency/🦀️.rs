//! ⏱️ The per-tool interaction latency suite of the BIM editor. `🧫️fixtures/🔣️.json` (schema `🧬️schema/🔣️.json`) scripts one pointer interaction for every tool of the gesture registry; this runner replays each script on a small and a large model through the mounted
//! editor app, the same command dispatch a pointer move uses, renders the window body after every move and records the wall time of each move and commit. The raw samples go to `results.json` (schema `🧬️schema/📊️results/🔣️.json`) and a table to
//! `results.md`; the budgets of the scenarios file judge them. `🐍️.py` is the second implementation that validates the fixtures and re-judges the results.

#[path = "🏗️models/🦀️.rs"]
mod models;
#[path = "📝️report/🦀️.rs"]
mod report;
#[path = "🎞️scripts/🦀️.rs"]
mod scripts;
#[path = "📈️stats/🦀️.rs"]
mod stats;

use scripts::{Kind, Op};
use semio_os_kernel::snapshot::ArtifactDsl;
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::artifact_app_laws::{dispatch_original_fixture_command, fixture_identity, load_document_text, meta, settle_registered_typed_operation};
use semio_plugin::{MountedOwnerPolicyV1, ViewModel};
use semio_s_artifact_bim_model_bim::editor::bim::BimCommand;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::{BIM_TEST_INSTANCE, BimApp, bim_app, canvas_scene, history_verb, view};
use semio_ui_locale::Locale;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const SCENARIOS: &str = include_str!("🧫️fixtures/🔣️.json");
const RESULTS_SCHEMA: &str = include_str!("🧬️schema/📊️results/🔣️.json");

/// 🥞️ The stack of the thread the mounted app runs on, committed lazily.
const STACK_BYTES: usize = 256 * 1024 * 1024;

const PLAN_WINDOW: &str = "bim-plan";
const SHEET_WINDOW: &str = "bim-sheet";

/// 🧵️ Runs `test` to completion on a thread with a big stack and answers its value.
fn on_a_big_stack<T: Send + 'static, F: std::future::Future<Output = T>>(test: impl FnOnce() -> F + Send + 'static) -> T {
    std::thread::Builder::new()
        .name("bim-latency".into())
        .stack_size(STACK_BYTES)
        .spawn(move || {
            let mut future = std::pin::pin!(test());
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            loop {
                if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) {
                    return value;
                }
                std::thread::yield_now();
            }
        })
        .expect("spawn")
        .join()
        .expect("the latency law holds")
}

fn list(name: &str) -> Vec<String> {
    std::env::var(name).map(|value| value.split(',').map(str::trim).filter(|part| !part.is_empty()).map(str::to_string).collect()).unwrap_or_default()
}

/// 🎛️ What a run replays and how: the environment overrides of the scenarios file.
#[derive(Clone)]
struct Settings {
    moves: Option<usize>,
    storeys: Option<usize>,
    tools: Vec<String>,
    models: Vec<String>,
    profile: String,
}

impl Settings {
    fn from_env() -> Self {
        let number = |name: &str| std::env::var(name).ok().and_then(|value| value.parse::<usize>().ok());
        let default = if cfg!(debug_assertions) { "prototype" } else { "interactive" };
        Self { moves: number("SEMIO_BIM_LATENCY_MOVES"), storeys: number("SEMIO_BIM_LATENCY_STOREYS"), tools: list("SEMIO_BIM_LATENCY_TOOLS"), models: list("SEMIO_BIM_LATENCY_MODELS"), profile: std::env::var("SEMIO_BIM_LATENCY_PROFILE").unwrap_or_else(|_| default.to_string()) }
    }
}

/// 🖼️ The canvas the pointer coordinates are projected onto: pixels of a plan centred on the origin.
#[derive(Clone, Copy)]
struct Canvas {
    width: f64,
    height: f64,
    scale: f64,
}

impl Canvas {
    fn of(defaults: &Value) -> Self {
        let canvas = &defaults["canvas"];
        Self { width: canvas["width"].as_f64().unwrap_or(800.0), height: canvas["height"].as_f64().unwrap_or(600.0), scale: canvas["pixelsPerMetre"].as_f64().unwrap_or(40.0) }
    }

    fn pixel(&self, at: [f64; 2]) -> (f64, f64) {
        (self.width / 2.0 + self.scale * at[0], self.height / 2.0 - self.scale * at[1])
    }
}

macro_rules! pointer {
    ($canvas:expr, $at:expr, $module:ident, $name:ident, $variant:ident) => {{
        let (x, y) = $canvas.pixel($at);
        BimCommand::$variant(semio_s_artifact_bim_model_bim::editor::bim::commands::$module::$name { x, y, width: $canvas.width, height: $canvas.height, ..Default::default() })
    }};
}

fn escape() -> BimCommand {
    BimCommand::CanvasEscape(semio_s_artifact_bim_model_gestures::editor::bim::commands::canvas_escape::CanvasEscape {})
}

fn commands_of(kind: &Kind, canvas: &Canvas, anchors: &BTreeMap<String, [f64; 2]>) -> Vec<BimCommand> {
    let at = |name: &String| anchors[name];
    match kind {
        Kind::Press(name) => vec![pointer!(canvas, at(name), canvas_pointer_down, CanvasPointerDown, CanvasPointerDown)],
        Kind::Release(name) => vec![pointer!(canvas, at(name), canvas_pointer_up, CanvasPointerUp, CanvasPointerUp)],
        Kind::Click(name) => vec![pointer!(canvas, at(name), canvas_pointer_down, CanvasPointerDown, CanvasPointerDown), pointer!(canvas, at(name), canvas_pointer_up, CanvasPointerUp, CanvasPointerUp)],
        Kind::Double(name) => vec![pointer!(canvas, at(name), canvas_double_click, CanvasDoubleClick, CanvasDoubleClick)],
        Kind::Finish => vec![BimCommand::CanvasCommitDraft(semio_s_artifact_bim_model_gestures::editor::bim::commands::canvas_commit_draft::CanvasCommitDraft {})],
        Kind::Escape => vec![escape()],
        Kind::Submit(value) => vec![BimCommand::EngagementSubmit(semio_s_artifact_bim_model_gestures::editor::bim::commands::engagement_submit::EngagementSubmit { value: value.clone() })],
        Kind::Hover { .. } | Kind::Type(_) => Vec::new(),
    }
}

fn view_of(utility: &str, window: &str) -> (ViewModel, &'static str) {
    let (id, kind, body) = if window == "sheet" {
        (SHEET_WINDOW, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::BODY_KEY)
    } else {
        (PLAN_WINDOW, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY)
    };
    (ViewModel { active_utility_id: Some(utility.into()), ..view(Locale::En, &[(id, kind)], Some(id)) }, body)
}

struct Sent {
    refused: bool,
    edited: bool,
}

/// 📮️ Dispatches one command to the window the view addresses, the way the host does, and settles its retained operation; a refusal is an answer, not a failure.
async fn send(app: &mut BimApp, command: BimCommand, view: &ViewModel) -> Sent {
    let action_meta = semio_plugin::ActionMeta { instance_id: BIM_TEST_INSTANCE, view_state: Some(view.clone().into()), ..meta("local") };
    let sent = dispatch_original_fixture_command(&mut app.0, &command, &action_meta, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx()).await;
    let settled = settle_registered_typed_operation(&mut app.0, BIM_TEST_INSTANCE, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx()).await;
    Sent { refused: sent.is_err(), edited: settled.is_ok_and(|settled| settled.lanes.contains(&TypedOperationResultLane::Artifact)) }
}

struct Timed {
    dispatch: u64,
    render: u64,
    edited: bool,
    refused: bool,
}

/// 🕐️ Sends the commands, then renders the window body, and times both.
async fn timed(app: &mut BimApp, commands: Vec<BimCommand>, body: &str, view: &ViewModel) -> Timed {
    let start = Instant::now();
    let (mut edited, mut refused) = (false, false);
    for command in commands {
        let sent = send(app, command, view).await;
        edited |= sent.edited;
        refused |= sent.refused;
    }
    let sent_at = Instant::now();
    drop(canvas_scene(app, body, view).await);
    Timed { dispatch: sent_at.duration_since(start).as_micros() as u64, render: sent_at.elapsed().as_micros() as u64, edited, refused }
}

#[derive(Default)]
struct Run {
    edits: usize,
    refused: usize,
    truncated: bool,
    first: Option<u64>,
    move_dispatch: Vec<u64>,
    move_render: Vec<u64>,
    commit_dispatch: Vec<u64>,
    commit_render: Vec<u64>,
}

impl Run {
    fn record_move(&mut self, sample: &Timed) {
        self.refused += usize::from(sample.refused);
        if self.first.is_none() {
            self.first = Some(sample.dispatch + sample.render);
        } else {
            self.move_dispatch.push(sample.dispatch);
            self.move_render.push(sample.render);
        }
    }
}

struct Scenario {
    id: String,
    utility: String,
    window: String,
    expect: Option<usize>,
    ops: Vec<Op>,
}

fn scenarios_of(document: &Value, tools: &[String]) -> Result<Vec<Scenario>, String> {
    document["scenarios"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| tools.is_empty() || tools.iter().any(|tool| row["id"] == tool.as_str()))
        .map(|row| {
            let ops = scripts::parse(row["steps"].as_array().map_or(&[][..], Vec::as_slice))?;
            Ok(Scenario { id: row["id"].as_str().unwrap_or_default().into(), utility: row["utility"].as_str().unwrap_or_default().into(), window: row["window"].as_str().unwrap_or("plan").into(), expect: row["expectEdits"].as_u64().map(|count| count as usize), ops })
        })
        .collect()
}

fn anchors_of(spec: &Value) -> BTreeMap<String, [f64; 2]> {
    spec["anchors"].as_object().into_iter().flatten().map(|(name, at)| (name.clone(), [at[0].as_f64().unwrap_or_default(), at[1].as_f64().unwrap_or_default()])).collect()
}

/// 🎬️ Replays one scenario on the app: the hovers are timed move by move, the steps flagged as commits are timed as commits, and the document, the gesture and the selection are put back afterwards.
async fn play(app: &mut BimApp, scenario: &Scenario, anchors: &BTreeMap<String, [f64; 2]>, canvas: Canvas, settings: &Settings, defaults: &Value) -> Run {
    let started = Instant::now();
    let cap = Duration::from_secs(defaults["toolTimeCapSeconds"].as_u64().unwrap_or(150));
    let (wobble, cycles) = (defaults["wobbleMetres"].as_f64().unwrap_or(0.12), defaults["wobbleCycles"].as_f64().unwrap_or(3.0));
    let mut run = Run::default();
    for op in &scenario.ops {
        let (view, body) = view_of(op.utility.as_deref().unwrap_or(&scenario.utility), &scenario.window);
        match &op.kind {
            Kind::Hover { from, to, moves } => {
                let count = settings.moves.or(*moves).unwrap_or(defaults["moves"].as_u64().unwrap_or(200) as usize);
                for point in scripts::path(anchors[from], anchors[to], count, wobble, cycles) {
                    if started.elapsed() > cap {
                        run.truncated = true;
                        break;
                    }
                    let sample = timed(app, vec![pointer!(canvas, point, canvas_pointer_move, CanvasPointerMove, CanvasPointerMove)], body, &view).await;
                    run.record_move(&sample);
                }
            }
            Kind::Type(value) => {
                for prefix in scripts::keystrokes(value) {
                    let command = BimCommand::EngagementInput(semio_s_artifact_bim_model_gestures::editor::bim::commands::engagement_input::EngagementInput { value: prefix });
                    let sample = timed(app, vec![command], body, &view).await;
                    run.record_move(&sample);
                }
            }
            other => {
                let sample = timed(app, commands_of(other, &canvas, anchors), body, &view).await;
                run.edits += usize::from(sample.edited);
                run.refused += usize::from(sample.refused);
                if op.commit {
                    run.commit_dispatch.push(sample.dispatch);
                    run.commit_render.push(sample.render);
                }
            }
        }
    }
    let (view, _) = view_of(&scenario.utility, &scenario.window);
    send(app, escape(), &view).await;
    for _ in 0..run.edits {
        history_verb(app, "undo").await;
    }
    if scenario.window == "plan" {
        let (select, _) = view_of("select", "plan");
        for command in commands_of(&Kind::Click("empty".into()), &canvas, anchors) {
            send(app, command, &select).await;
        }
    }
    run
}

fn run_row(model: &str, scenario: &Scenario, run: &Run) -> Value {
    let moves = stats::total(&run.move_dispatch, &run.move_render);
    let commits = stats::total(&run.commit_dispatch, &run.commit_render);
    json!({
        "model": model, "tool": scenario.id, "utility": scenario.utility, "window": scenario.window,
        "expectEdits": scenario.expect.map_or(json!("any"), |count| json!(count)),
        "edits": run.edits, "refused": run.refused, "truncated": run.truncated, "firstMicros": run.first.unwrap_or(0),
        "moveDispatchMicros": run.move_dispatch, "moveRenderMicros": run.move_render, "commitDispatchMicros": run.commit_dispatch, "commitRenderMicros": run.commit_render,
        "stats": {
            "moves": moves.len(), "moveP50Micros": stats::percentile(&moves, 50), "moveP95Micros": stats::percentile(&moves, 95), "moveMaxMicros": stats::maximum(&moves),
            "commits": commits.len(), "commitP95Micros": stats::percentile(&commits, 95), "commitMaxMicros": stats::maximum(&commits)
        }
    })
}

/// 🏗️ Builds, loads and warms one model in a fresh mounted app, then replays every scenario on it.
async fn run_model(name: &str, spec: &Value, document: &Value, settings: &Settings, scenarios: &[Scenario]) -> (Value, Vec<Value>) {
    let built = models::build(spec, settings.storeys);
    let mut app = bim_app().await;
    let booted = semio_plugin::PluginApp::document_text(&app.0).await.expect("booted document text");
    let dsl = built.snapshot.print_dsl();
    let loading = Instant::now();
    load_document_text(&mut app.0, &semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: booted.ops }, &mut fixture_identity(), app.1.cx()).await.expect("the model loads");
    let load_millis = loading.elapsed().as_millis() as u64;
    assert_eq!(app.snapshot().expect("snapshot").walls.len(), built.counts["walls"], "the loaded document is the built model");
    let canvas = Canvas::of(&document["defaults"]);
    let anchors = anchors_of(spec);
    let (view, body) = view_of("wall", "plan");
    let warming = Instant::now();
    for point in scripts::path(anchors["f1"], anchors["f2"], 3, 0.0, 0.0) {
        timed(&mut app, vec![pointer!(canvas, point, canvas_pointer_move, CanvasPointerMove, CanvasPointerMove)], body, &view).await;
    }
    let warmup_millis = warming.elapsed().as_millis() as u64;
    let mut rows = Vec::new();
    for scenario in scenarios {
        let run = play(&mut app, scenario, &anchors, canvas, settings, &document["defaults"]).await;
        let row = run_row(name, scenario, &run);
        eprintln!("[latency] {name} {:<14} moves p50 {:>8.2} ms p95 {:>8.2} ms max {:>8.2} ms commit p95 {:>8.2} ms edits {} refused {}{}", scenario.id, stats::millis(row["stats"]["moveP50Micros"].as_u64().unwrap_or(0)), stats::millis(row["stats"]["moveP95Micros"].as_u64().unwrap_or(0)), stats::millis(row["stats"]["moveMaxMicros"].as_u64().unwrap_or(0)), stats::millis(row["stats"]["commitP95Micros"].as_u64().unwrap_or(0)), run.edits, run.refused, if run.truncated { " TRUNCATED" } else { "" });
        rows.push(row);
    }
    (json!({"counts": built.counts, "loadMillis": load_millis, "warmupMillis": warmup_millis}), rows)
}

/// 🧪️ Replays the scenarios on every selected model and answers `bim.tool-latency.results/v1`.
async fn suite(settings: Settings) -> Value {
    let document: Value = serde_json::from_str(SCENARIOS).expect("the scenarios are JSON");
    let scenarios = scenarios_of(&document, &settings.tools).expect("the scenarios decode");
    let mut models = serde_json::Map::new();
    let mut runs = Vec::new();
    for name in ["house", "large"] {
        if !settings.models.is_empty() && !settings.models.iter().any(|selected| selected == name) {
            continue;
        }
        let (model, rows) = run_model(name, &document["models"][name], &document, &settings, &scenarios).await;
        models.insert(name.to_string(), model);
        runs.extend(rows);
    }
    let budget = &document["budgets"][settings.profile.as_str()];
    let storeys = settings.storeys.unwrap_or_else(|| document["models"]["large"]["lattice"]["storeys"].as_u64().unwrap_or(1) as usize);
    json!({
        "schema": "bim.tool-latency.results/v1", "profile": settings.profile,
        "budget": {"perMoveP95Ms": budget["perMoveP95Ms"], "perMoveMaxMs": budget["perMoveMaxMs"], "firstMoveMaxMs": budget["firstMoveMaxMs"], "commitP95Ms": budget["commitP95Ms"], "scalingFactor": budget["scalingFactor"], "scalingFloorMs": budget["scalingFloorMs"]},
        "environment": {"runner": "rust: mounted bim editor app of semio-s-artifact-bim-model-gestures-tests", "debugAssertions": cfg!(debug_assertions), "moves": settings.moves.unwrap_or(document["defaults"]["moves"].as_u64().unwrap_or(200) as usize), "storeys": storeys, "toolFilter": settings.tools, "modelFilter": settings.models},
        "models": models,
        "runs": runs,
    })
}

fn limit(results: &Value, key: &str) -> f64 {
    results["budget"][key].as_f64().unwrap_or(f64::MAX)
}

fn stat_ms(run: &Value, key: &str) -> f64 {
    stats::millis(run["stats"][key].as_u64().unwrap_or(0))
}

/// ⚖️ Judges the runs of `results` against its budget: the per-run move and commit rules, the scenario drift and the scaling of the large model against the small one.
fn judge(results: &Value) -> Vec<String> {
    let runs = results["runs"].as_array().cloned().unwrap_or_default();
    let mut found = Vec::new();
    for run in &runs {
        let label = format!("{}/{}", run["model"].as_str().unwrap_or("?"), run["tool"].as_str().unwrap_or("?"));
        let checks = [("move p95", stat_ms(run, "moveP95Micros"), "perMoveP95Ms"), ("move max", stat_ms(run, "moveMaxMicros"), "perMoveMaxMs"), ("first move", stats::millis(run["firstMicros"].as_u64().unwrap_or(0)), "firstMoveMaxMs")];
        for (rule, actual, key) in checks {
            if actual > limit(results, key) {
                found.push(format!("{label}: {rule} {actual:.2} ms exceeds {} ms", limit(results, key)));
            }
        }
        if run["stats"]["commits"].as_u64().unwrap_or(0) > 0 && stat_ms(run, "commitP95Micros") > limit(results, "commitP95Ms") {
            found.push(format!("{label}: commit p95 {:.2} ms exceeds {} ms", stat_ms(run, "commitP95Micros"), limit(results, "commitP95Ms")));
        }
        if let Some(expected) = run["expectEdits"].as_u64().filter(|expected| Some(*expected) != run["edits"].as_u64()) {
            found.push(format!("{label}: scenario drift, expected {expected} edits, observed {}", run["edits"]));
        }
        if run["truncated"] == true {
            found.push(format!("{label}: truncated by the tool time cap"));
        }
    }
    for small in runs.iter().filter(|run| run["model"] == "house") {
        let Some(large) = runs.iter().find(|run| run["model"] == "large" && run["tool"] == small["tool"]) else { continue };
        let allowed = (stat_ms(small, "moveP50Micros") * limit(results, "scalingFactor")).max(limit(results, "scalingFloorMs"));
        if stat_ms(large, "moveP50Micros") > allowed {
            found.push(format!("scaling/{}: large median {:.2} ms exceeds {:.2} ms (small median {:.2} ms x {})", small["tool"].as_str().unwrap_or("?"), stat_ms(large, "moveP50Micros"), allowed, stat_ms(small, "moveP50Micros"), limit(results, "scalingFactor")));
        }
    }
    found
}

fn write_outputs(results: &Value, violations: &[String]) {
    let directory = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from).join("bim-tool-latency");
    std::fs::create_dir_all(&directory).expect("the output directory");
    std::fs::write(directory.join("results.json"), serde_json::to_string(results).expect("results serialise")).expect("results.json");
    let table = report::markdown(results, violations);
    std::fs::write(directory.join("results.md"), &table).expect("results.md");
    if let Some(path) = std::env::var_os("SEMIO_BIM_LATENCY_REPORT") {
        std::fs::write(path, &table).expect("the report path");
    }
    eprintln!("[latency] wrote {}", directory.display());
}

#[test]
fn the_scenarios_are_well_formed_and_the_models_hold_the_counts_their_specs_name() {
    on_a_big_stack(|| async {
        let document: Value = serde_json::from_str(SCENARIOS).expect("the scenarios are JSON");
        let scenarios = scenarios_of(&document, &[]).expect("every step decodes");
        let mut ids: Vec<&str> = scenarios.iter().map(|scenario| scenario.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), scenarios.len(), "scenario ids are unique");
        let (house, large) = (anchors_of(&document["models"]["house"]), anchors_of(&document["models"]["large"]));
        assert_eq!(house.keys().collect::<Vec<_>>(), large.keys().collect::<Vec<_>>(), "both models define the same anchors");
        for scenario in &scenarios {
            for anchor in scenario.ops.iter().flat_map(scripts::anchors_of) {
                assert!(house.contains_key(anchor), "{}: anchor {anchor} is defined", scenario.id);
            }
        }
        let small = models::build(&document["models"]["house"], None);
        assert_eq!((small.counts["walls"], small.counts["beams"], small.counts["curtain_walls"]), (9, 2, 1));
        let lattice = &document["models"]["large"]["lattice"];
        let number = |key: &str| lattice[key].as_u64().unwrap_or_default() as usize;
        let storeys = 2;
        let tower = models::build(&document["models"]["large"], Some(storeys));
        let walls = storeys * ((number("rows") + 1) * number("columns") + (number("columns") + 1) * number("rows"));
        assert_eq!((tower.counts["storeys"], tower.counts["walls"], tower.counts["openings"]), (storeys, walls, storeys * (number("windowsPerStorey") + number("doorsPerStorey"))));
        assert_eq!(tower.counts["grids"], number("rows") + number("columns") + 2);
        assert_eq!((tower.counts["slabs"], tower.counts["components"], tower.counts["spaces"]), (storeys, storeys * number("componentsPerStorey"), storeys * number("spacesPerStorey")));
    });
}

/// 📐️ Collects what `value` breaks of the JSON schema subset `🧬️schema/📊️results/🔣️.json` uses: type, const, enum, oneOf, minimum, required, properties, additionalProperties and items.
fn conformance(value: &Value, schema: &Value, path: &str, faults: &mut Vec<String>) {
    if let Some(expected) = schema.get("const") {
        if value != expected {
            faults.push(format!("{path}: expected {expected}"));
        }
    }
    if let Some(kind) = schema.get("type").and_then(Value::as_str) {
        let holds = match kind {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "integer" => value.is_i64() || value.is_u64(),
            "number" => value.is_number(),
            _ => false,
        };
        if !holds {
            faults.push(format!("{path}: expected {kind}"));
            return;
        }
    }
    if let Some(options) = schema.get("enum").and_then(Value::as_array) {
        if !options.contains(value) {
            faults.push(format!("{path}: {value} is none of {options:?}"));
        }
    }
    if let Some(options) = schema.get("oneOf").and_then(Value::as_array) {
        let matching = options.iter().filter(|option| {
            let mut inner = Vec::new();
            conformance(value, option, path, &mut inner);
            inner.is_empty()
        });
        if matching.count() != 1 {
            faults.push(format!("{path}: matches none or several of the oneOf options"));
        }
    }
    if let (Some(minimum), Some(number)) = (schema.get("minimum").and_then(Value::as_f64), value.as_f64()) {
        if number < minimum {
            faults.push(format!("{path}: {number} is below {minimum}"));
        }
    }
    if let Some(object) = value.as_object() {
        for key in schema.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if !object.contains_key(key) {
                faults.push(format!("{path}: {key} is required"));
            }
        }
        let properties = schema.get("properties").and_then(Value::as_object);
        for (key, member) in object {
            let child = format!("{path}.{key}");
            match (properties.and_then(|known| known.get(key)), schema.get("additionalProperties")) {
                (Some(rule), _) => conformance(member, rule, &child, faults),
                (None, Some(Value::Bool(false))) => faults.push(format!("{child}: is not a declared field")),
                (None, Some(rule @ Value::Object(_))) => conformance(member, rule, &child, faults),
                (None, _) => {}
            }
        }
    }
    if let (Some(items), Some(rule)) = (value.as_array(), schema.get("items")) {
        for (index, item) in items.iter().enumerate() {
            conformance(item, rule, &format!("{path}[{index}]"), faults);
        }
    }
}

/// 📜️ What `results` breaks of the committed results schema, none when it conforms.
fn results_faults(results: &Value) -> Vec<String> {
    let schema: Value = serde_json::from_str(RESULTS_SCHEMA).expect("the results schema is JSON");
    let mut faults = Vec::new();
    conformance(results, &schema, "$", &mut faults);
    faults
}

#[test]
fn the_results_schema_accepts_a_recorded_shape_and_rejects_a_stray_field_a_missing_one_and_a_wrong_type() {
    let budget = json!({"perMoveP95Ms": 40.0, "perMoveMaxMs": 160.0, "firstMoveMaxMs": 2000.0, "commitP95Ms": 160.0, "scalingFactor": 4.0, "scalingFloorMs": 2.0});
    let stats = json!({"moves": 2, "moveP50Micros": 10, "moveP95Micros": 12, "moveMaxMicros": 12, "commits": 1, "commitP95Micros": 30, "commitMaxMicros": 30});
    let run = json!({
        "model": "house", "tool": "wall", "utility": "wall", "window": "plan", "expectEdits": "any", "edits": 1, "refused": 0, "truncated": false, "firstMicros": 11,
        "moveDispatchMicros": [8, 9], "moveRenderMicros": [2, 3], "commitDispatchMicros": [25], "commitRenderMicros": [5], "stats": stats
    });
    let good = json!({
        "schema": "bim.tool-latency.results/v1", "profile": "prototype", "budget": budget,
        "environment": {"runner": "test", "debugAssertions": true, "moves": 2, "storeys": 1, "toolFilter": [], "modelFilter": []},
        "models": {"house": {"counts": {"walls": 9}, "loadMillis": 3, "warmupMillis": 4}},
        "runs": [run]
    });
    assert_eq!(results_faults(&good), Vec::<String>::new());
    let mut stray = good.clone();
    stray["extra"] = json!(1);
    assert_eq!(results_faults(&stray), vec!["$.extra: is not a declared field".to_string()]);
    let mut missing = good.clone();
    missing.as_object_mut().expect("object").remove("profile");
    assert_eq!(results_faults(&missing), vec!["$: profile is required".to_string()]);
    let mut wrong = good.clone();
    wrong["runs"][0]["edits"] = json!("one");
    assert_eq!(results_faults(&wrong), vec!["$.runs[0].edits: expected integer".to_string()]);
    let mut profile = good;
    profile["profile"] = json!("slow");
    assert_eq!(results_faults(&profile).len(), 1);
}

/// 🏁️ Replays every tool on both models. A debug build is the prototype profile and runs by default; a release build is the interactive profile and runs on request (`-- --ignored every_tool_meets`) because its yardstick needs an optimised build of the whole graph.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the interactive profile judges an optimised build: repo cargo ... -- test ... -- --ignored every_tool_meets")]
fn every_tool_meets_the_interaction_latency_budget_on_the_small_and_the_large_model() {
    let settings = Settings::from_env();
    let results = on_a_big_stack(move || suite(settings));
    let violations = judge(&results);
    write_outputs(&results, &violations);
    let faults = results_faults(&results);
    assert!(faults.is_empty(), "the results break their schema:\n{}", faults.join("\n"));
    assert!(violations.is_empty(), "{} latency violations:\n{}", violations.len(), violations.join("\n"));
}
