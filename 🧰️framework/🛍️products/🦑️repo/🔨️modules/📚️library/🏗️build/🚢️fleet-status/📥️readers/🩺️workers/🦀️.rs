//! 🩺️ Workers: every origin of the fleet store judged by the age of its readiness record and of the heartbeats of its machine, with the disk, the collection, the host name, the replica access and the mapping queue each published, and how its tree differs from this machine's.
//!
//! @see ../🟦️.ts `readFleetWorkersV1`

#![cfg_attr(windows, feature(windows_by_handle))]

use context::{host_capacity, Context};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_dashboard_fleet::workers::{collect, EnrichmentPolicy};
use semio_framework_repo_fleet_status::text::policy;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::{mpsc, LazyLock};
use std::time::Instant;

#[path = "🧭️order/🦀️.rs"]
mod order;

#[path = "../🛡️memory/🦀️.rs"]
pub mod memory;

#[path = "🌳️trees/🦀️.rs"]
mod trees;

static READY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json")).expect("readiness schema"));

#[derive(Default)]
struct Entry { row: Value, details: Map<String, Value>, tree: Option<Json> }

fn snapshot(entries: &BTreeMap<String, Entry>) -> Json {
    if entries.is_empty() { return Json::obj(); }
    let offline = READY["definitions"]["Policy"]["const"]["offlineMilliseconds"].as_f64().unwrap_or(0.0) / 1000.0;
    let rows = entries.values().map(|entry| {
        let mut row = order::arrange(&entry.row, &order::ROW);
        if let Some(tree) = &entry.tree { row.set("tree", tree.clone()); }
        if let Json::Obj(details) = order::arrange(&Value::Object(entry.details.clone()), &order::DETAILS) {
            for (key, value) in details { row.set(&key, value); }
        }
        row
    });
    Json::obj().with("workers", Json::obj().with("offlineSeconds", Json::from_value(&serde_json::json!(offline))).with("rows", Json::arr(rows)))
}

/// 🩺️ The worker facts of the fleet store; nothing without a store, and the workers read so far when the budget ends.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let Some(store) = ctx.store()? else { return Ok(Json::obj()) };
    let readers = &policy()["readers"];
    let enrichment = EnrichmentPolicy {
        maximum_bytes: readers["maximumMemoryRecordBytes"].as_u64().unwrap_or(262_144),
        mapping_fresh_seconds: readers["mappingFreshSeconds"].as_u64().unwrap_or(600),
        deadline: Instant::now() + ctx.remaining(),
    };
    let (send, receive) = mpsc::channel();
    let (base, now, origin, root) = (store.join("v1").join("origins"), ctx.now, ctx.worker_origin.clone(), store.clone());
    ctx.spawn_observation(move || {
        if collect(base, now, origin, false, Some((root, enrichment)), send.clone()).is_err() { let _ = send.send(serde_json::json!({"type":"complete","complete":false})); }
    });
    let (tree_send, tree_receive) = mpsc::channel();
    let (own, tree_store) = (ctx.clone(), store.clone());
    ctx.spawn_observation(move || { let _ = tree_send.send(trees::read(&own, &tree_store)); });
    let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
    loop {
        let Ok(frame) = receive.recv_timeout(ctx.remaining()) else { return Err(ctx.timeout()) };
        match frame["type"].as_str() {
            Some("row") => {
                let name = frame["row"]["origin"].as_str().unwrap_or_default().to_owned();
                entries.entry(name).or_default().row = frame["row"].clone();
            }
            Some("recent") => {
                if let Some(entry) = entries.get_mut(frame["origin"].as_str().unwrap_or_default()) { entry.row["recent"] = frame["recent"].clone(); }
            }
            Some("enrichment") => {
                if let (Some(entry), Some(details)) = (entries.get_mut(frame["origin"].as_str().unwrap_or_default()), frame["details"].as_object()) {
                    for (key, value) in details { entry.details.insert(key.clone(), value.clone()); }
                }
            }
            Some("complete") if frame["complete"] == true => break,
            Some("complete") => return Err(ctx.timeout()),
            _ => continue,
        }
        ctx.publish(snapshot(&entries));
        if ctx.cancelled() { return Err(ctx.timeout()); }
    }
    let Ok(found) = tree_receive.recv_timeout(ctx.remaining()) else { return Err(ctx.timeout()) };
    for (origin, tree) in found?.into_iter().flatten() { if let Some(entry) = entries.get_mut(&origin) { entry.tree = Some(tree); } }
    Ok(snapshot(&entries))
}
