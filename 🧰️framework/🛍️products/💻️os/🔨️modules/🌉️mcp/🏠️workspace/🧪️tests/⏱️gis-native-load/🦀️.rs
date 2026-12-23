//! ⏱️ The native GIS document-load harness: a real persisted GIS document loads through the same plugin component, channel, stepped archive load, maintenance ladder and hydration the gateway uses, driven by turns instead of wall time, and its cost is held to the budgets of `🧫️fixtures/gis-native-load.json`.

use semio_os_mcp_catalog::plugin_paths_and_descriptor::{find_plugin_entry, find_repo_root, load_plugin_registry, resolve_plugin_wasm_path};
use semio_os_mcp_plugin_runtime::plugin_artifact_channel::PluginArtifactChannel;
use semio_os_mcp_port::channel_port::{exchange_blocking, ActivationScope, AppCommand, AppFrame, ArtifactChannel};
use semio_os_mcp_routing::routing_and_shell_routed::{open_plugin_artifact_channel_scoped, PluginComponentSource};
use serde_json::{json, Value};

const LAW: &str = include_str!("🧫️fixtures/gis-native-load.json");
const REPORT_PATH_ENV: &str = "SEMIO_GIS_NATIVE_LOAD_REPORT";
const LOAD_INSTANCE: u32 = 2;

struct Counts {
    finished: bool,
    pack_bytes: u64,
    turns: u64,
    steps: u64,
    drive_steps: u64,
    slices: u64,
    fuel: u64,
}

impl Counts {
    fn from_json(value: &Value) -> Self {
        let number = |key: &str| value[key].as_u64().unwrap_or_else(|| panic!("count `{key}`"));
        Self { finished: value["finished"].as_bool().expect("finished"), pack_bytes: number("packBytes"), turns: number("turns"), steps: number("steps"), drive_steps: number("driveSteps"), slices: number("slices"), fuel: number("fuel") }
    }
}

/// ⚖️ The budgets a load breaks, in the canonical order of the fixture schema; every ratio is taken against at least one step.
fn violations(budgets: &Value, counts: &Counts) -> Vec<&'static str> {
    let limit = |key: &str| budgets[key].as_f64().unwrap_or_else(|| panic!("budget `{key}`"));
    let steps = counts.steps.max(1) as f64;
    let pack = counts.pack_bytes as f64;
    let mut found = Vec::new();
    if !counts.finished { found.push("unfinished"); }
    if counts.steps as f64 / pack > limit("maxStepsPerPackByte") { found.push("steps-per-pack-byte"); }
    if counts.turns as f64 / (pack / 1024.0) > limit("maxTurnsPerKiB") { found.push("turns-per-kib"); }
    if counts.slices as f64 / steps > limit("maxSlicesPerStep") { found.push("slices-per-step"); }
    if counts.drive_steps as f64 / steps > limit("maxDriveStepsPerStep") { found.push("drive-steps-per-step"); }
    if counts.fuel as f64 / pack > limit("maxFuelPerPackByte") { found.push("fuel-per-pack-byte"); }
    found
}

#[test]
fn the_load_budget_verdicts_follow_the_fixture() {
    let law: Value = serde_json::from_str(LAW).expect("fixture");
    for row in law["laws"].as_array().expect("laws") {
        let expected: Vec<&str> = row["violations"].as_array().expect("violations").iter().map(|name| name.as_str().expect("name")).collect();
        assert_eq!(violations(&law["budgets"], &Counts::from_json(&row["counts"])), expected, "{}", row["id"]);
    }
}

/// 📖️ Loads the genesis document of `row`'s app, created exactly as `artifact_create` does, into a fresh instance and reports what the load cost; `None` when the plugin component is not built.
fn measured_load(law: &Value, row: &Value) -> Option<(Counts, Value)> {
    let Ok(repo_root) = find_repo_root() else {
        eprintln!("skipped: repo root not found from this test binary's CARGO_MANIFEST_DIR");
        return None;
    };
    let plugin_id = law["pluginId"].as_str().expect("pluginId");
    let entry = load_plugin_registry(&repo_root).ok().and_then(|registry| find_plugin_entry(&registry, plugin_id).ok().cloned());
    let Some(entry) = entry else {
        eprintln!("skipped: `{plugin_id}` not in the plugin registry");
        return None;
    };
    if resolve_plugin_wasm_path(&repo_root, &entry).is_err() {
        eprintln!("skipped: the launcher has no retained `{plugin_id}` component model");
        return None;
    }
    let driver_policy = serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("production host driver policy");
    let operation_policy = serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("production host operation policy");
    let scope = ActivationScope::detached();
    let source = PluginComponentSource::Repo(repo_root);
    let mut channel = open_plugin_artifact_channel_scoped(Some(&source), plugin_id, Some(row["appId"].as_str().expect("appId")), "agent:gis-native-load", &scope, driver_policy, operation_policy).expect("a real channel to the plugin");
    channel.activate(PluginArtifactChannel::FIRST_GUEST_INSTANCE, &scope).expect("the genesis guest activates");
    let (pack, spr) = match exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::ReadArtifact]).expect("the genesis document reads back").into_iter().next() {
        Some(AppFrame::Artifact { pack, spr }) => (pack, spr),
        other => panic!("ReadArtifact must answer Artifact, received {other:?}"),
    };
    semio_plugin_interpreter_instance::reset_slice_exits();
    let booked = semio_plugin_interpreter::thread_booked();
    let started = std::time::Instant::now();
    let report = channel.load_document_measured(LOAD_INSTANCE, &pack, &spr, row["turnLimit"].as_u64().expect("turnLimit")).expect("the load runs to a verdict");
    let wall = started.elapsed();
    let exits = semio_plugin_interpreter_instance::slice_exits();
    let items = semio_plugin_interpreter::thread_booked();
    let slices = exits.host.0 + exits.pending.0 + exits.other.0 + exits.error.0;
    assert!(report.steps == 0 || slices > 0, "the guest ran off the test thread: its slice counters read zero over {} steps", report.steps);
    let counts = Counts { finished: report.finished, pack_bytes: pack.len() as u64, turns: report.turns, steps: report.steps, drive_steps: report.drive_steps, slices, fuel: report.fuel };
    let measurement = json!({
        "id": row["id"], "appId": row["appId"], "packBytes": pack.len(), "sprBytes": spr.len(), "finished": report.finished,
        "turns": report.turns, "steps": report.steps, "total": report.total, "driveSteps": report.drive_steps, "fuel": report.fuel,
        "sliceExits": { "host": [exits.host.0, exits.host.1], "pending": [exits.pending.0, exits.pending.1], "other": [exits.other.0, exits.other.1], "error": [exits.error.0, exits.error.1] },
        "slices": slices, "retainedItemsBooked": items.0 - booked.0, "retainedCopyBytesBooked": items.1 - booked.1,
        "completedByTurn": report.completed_by_turn, "wallMilliseconds": wall.as_millis(),
    });
    println!("[gis-native-load] {measurement}");
    if let Some(path) = std::env::var_os(REPORT_PATH_ENV) {
        std::fs::write(path, serde_json::to_string_pretty(&measurement).expect("report")).expect("report written");
    }
    Some((counts, measurement))
}

fn assert_within_budget(id: &str) {
    let law: Value = serde_json::from_str(LAW).expect("fixture");
    let row = law["documents"].as_array().expect("documents").iter().find(|row| row["id"] == id).expect("document row");
    let Some((counts, measurement)) = measured_load(&law, row) else { return };
    let broken = violations(&law["budgets"], &counts);
    assert!(broken.is_empty(), "`{id}` breaks {broken:?} against {}: {measurement}", law["budgets"]);
}

#[test]
fn a_gis_terrain_genesis_document_loads_within_the_native_load_budget() {
    assert_within_budget("terrain-genesis");
}

#[test]
fn a_gis_map_genesis_document_loads_within_the_native_load_budget() {
    assert_within_budget("map-genesis");
}

/// 🪓️ A real guest answers its document in 64 byte pieces over the real channel, and the host joins them into the document it
/// reads in one go.
#[test]
#[ignore = "needs the built `gis` component: run with --ignored"]
fn a_document_read_in_small_pieces_from_a_real_guest_joins_whole() {
    let law: Value = serde_json::from_str(LAW).expect("fixture");
    let row = law["documents"].as_array().expect("documents").iter().find(|row| row["id"] == "map-genesis").expect("document row");
    let repo_root = find_repo_root().expect("repo root");
    let driver_policy = serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("production host driver policy");
    let operation_policy = serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("production host operation policy");
    let scope = ActivationScope::detached();
    let source = PluginComponentSource::Repo(repo_root);
    let mut channel = open_plugin_artifact_channel_scoped(Some(&source), law["pluginId"].as_str().expect("pluginId"), Some(row["appId"].as_str().expect("appId")), "agent:chunked-read", &scope, driver_policy, operation_policy).expect("a real channel to the built plugin");
    channel.activate(PluginArtifactChannel::FIRST_GUEST_INSTANCE, &scope).expect("the genesis guest activates");
    let (pack, spr) = match exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::ReadArtifact]).expect("the genesis document reads back").into_iter().next() {
        Some(AppFrame::Artifact { pack, spr }) => (pack, spr),
        other => panic!("ReadArtifact must answer Artifact, received {other:?}"),
    };
    assert!(pack.len() > 64, "the document takes several pieces");
    let files = channel.read_state_in_pieces(PluginArtifactChannel::FIRST_GUEST_INSTANCE, json!({ "part": "files" }), 64, &scope).expect("the document reads back in pieces");
    assert_eq!(store::decode_document_files(&files).expect("document files"), (pack, spr));
}
