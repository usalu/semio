//! 🪟️ Rates: what the counters of every machine added up to in the trailing windows, from the metric rings each machine published to the fleet store.
//!
//! @see ../🟦️.ts `readFleetRatesV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::text::policy;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::mpsc;

fn facts(origins: &BTreeMap<String, Json>) -> Json {
    let rates = Json::obj()
        .with("windowsSeconds", Json::from_value(&policy()["rates"]["windowsSeconds"]))
        .with("origins", Json::Obj(origins.iter().map(|(name, totals)| (name.clone(), totals.clone())).collect()));
    Json::obj().with("rates", rates)
}

fn ordered(totals: &Value) -> Json {
    let metrics = policy()["rates"]["metrics"].as_array().map(Vec::as_slice).unwrap_or_default();
    Json::Obj(metrics.iter().filter_map(Value::as_str).filter_map(|id| totals.get(id).map(|counts| (id.to_owned(), Json::from_value(counts)))).collect())
}

/// 🪟️ The windowed totals of every origin with metric rings, one origin at a time; the origins read so far are kept when the budget ends.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let Some(store) = ctx.store()? else { return Ok(Json::obj()) };
    let (send, receive) = mpsc::channel();
    let (root, now) = (ctx.root.clone(), ctx.now);
    ctx.spawn_observation(move || {
        if crate::native::rates::collect(store, now, Some(root), send.clone()).is_err() { let _ = send.send(json!({"type":"complete","complete":false})); }
    });
    let mut origins = BTreeMap::new();
    loop {
        let Ok(frame) = receive.recv_timeout(ctx.remaining()) else { return Err(ctx.timeout()) };
        match frame["type"].as_str() {
            Some("origin") => {
                if frame["totals"].is_null() { continue; }
                origins.insert(frame["origin"].as_str().unwrap_or_default().to_owned(), ordered(&frame["totals"]));
                ctx.publish(facts(&origins));
            }
            Some("complete") if frame["complete"] == true => break,
            Some("complete") => return Err(ctx.timeout()),
            _ => {}
        }
        if ctx.cancelled() { return Err(ctx.timeout()); }
    }
    Ok(if origins.is_empty() { Json::obj() } else { facts(&origins) })
}
