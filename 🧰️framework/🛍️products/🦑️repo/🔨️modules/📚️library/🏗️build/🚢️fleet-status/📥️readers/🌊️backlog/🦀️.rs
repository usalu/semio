//! 🌊️ The replication backlog of the fleet: the replicas whose events behind exceed the declared bound with the busiest source of the events they still have to read, and the ticket files that look like tool output, both from the group store and its journal.
//!
//! @see ../../../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts `backlogFactsOfV1`
//! @see ../../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts `backlogReportV1`, `toolOutputFindingsV1`

#![cfg_attr(windows, feature(windows_by_handle))]

use context::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::{n, round};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{mpsc, LazyLock};
use std::time::Duration;

use crate::native::backlog as owner;

#[path = "📋️status/🦀️.rs"]
pub mod status;

#[path = "🧭️native/🦀️.rs"]
pub mod native;

static WATCH: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🧬️schema/🔣️.json")).expect("watch policy")["definitions"]["Policy"]["const"].clone());

fn plain(text: &str) -> String { text.replace('\u{fe0f}', "") }

/// 🏷️ The class id of a worktree-relative path under the declared policy.
pub fn classify(path: &str) -> String {
    let policy = &*WATCH;
    let text = plain(path);
    let parts: Vec<&str> = text.split('/').collect();
    let root: Vec<String> = plain(policy["ticketRoot"].as_str().unwrap_or("")).split('/').map(str::to_owned).collect();
    let scripts = plain(policy["ticketScripts"].as_str().unwrap_or(""));
    let prefix = policy["ticketProofPrefix"].as_str().unwrap_or("");
    let ticket = if parts.len() <= root.len() || root.iter().enumerate().any(|(at, part)| parts[at] != part) { None } else {
        let rest = &parts[root.len()..];
        match rest.iter().position(|part| **part == *scripts) {
            None => Some("input"),
            Some(at) => if rest.len() > at + 3 && rest[at + 2].starts_with(prefix) { Some("proof") } else { Some("script") },
        }
    };
    for class in policy["classes"].as_array().into_iter().flatten() {
        if let Some(wanted) = class["ticket"].as_str() { if ticket == Some(wanted) { return class["id"].as_str().unwrap_or("").to_owned(); } continue; }
        let rooted = class["rooted"].as_array().into_iter().flatten().filter_map(Value::as_str).map(plain).any(|root| text == root || text.starts_with(&format!("{root}/")));
        let named = class["names"].as_array().into_iter().flatten().filter_map(Value::as_str).map(plain).any(|name| parts.contains(&name.as_str()));
        if rooted || named { return class["id"].as_str().unwrap_or("").to_owned(); }
    }
    "source".to_owned()
}

/// 🌊️ The origins over the declared bound, each with the busiest source of the journal tail.
pub fn over(behind: &[(String, f64)], tail: &[String]) -> Vec<Json> {
    let policy = &WATCH["backlog"];
    let bound = policy["maximumBehindEvents"].as_f64().unwrap_or(0.0);
    let mut counts: Vec<(String, f64)> = Vec::new();
    for path in tail {
        let source = classify(path);
        match counts.iter_mut().find(|(name, _)| *name == source) { Some(slot) => slot.1 += 1.0, None => counts.push((source, 1.0)) }
    }
    counts.sort_by(|left, right| right.1.total_cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let top = counts.first().map(|(source, events)| (source.clone(), round(100.0 * events / tail.len() as f64)));
    let mut rows: Vec<&(String, f64)> = behind.iter().filter(|row| row.1 > bound).collect();
    rows.sort_by(|left, right| right.1.total_cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    rows.into_iter().map(|row| Json::obj().with("origin", Json::from(row.0.clone())).with("events", n(row.1)).with("bound", n(bound))
        .with("source", Json::from(top.as_ref().map_or("-".to_owned(), |top| top.0.clone()))).with("share", n(top.as_ref().map_or(0.0, |top| top.1)))).collect()
}

/// 🧾️ One folded ticket input path: its newest size, how often it was published, when.
struct Activity { bytes: f64, rewrites: f64, at: f64 }

/// 🧮️ The ticket files that look like tool output, largest total traffic first.
pub fn tool_output(events: &[(String, f64, Option<f64>)]) -> Vec<Json> {
    let policy = &WATCH["toolOutput"];
    let mut rows: Vec<(String, Activity)> = Vec::new();
    for (path, at, bytes) in events {
        if classify(path) != "ticket-input" { continue; }
        match rows.iter_mut().find(|(known, _)| known == path) {
            None => rows.push((path.clone(), Activity { bytes: bytes.unwrap_or(0.0), rewrites: 1.0, at: *at })),
            Some((_, row)) => { row.rewrites += 1.0; if *at >= row.at { row.at = *at; row.bytes = bytes.unwrap_or(row.bytes); } }
        }
    }
    let (minimum_bytes, minimum_rewrites) = (policy["minimumBytes"].as_f64().unwrap_or(0.0), policy["minimumRewrites"].as_f64().unwrap_or(0.0));
    let extensions: Vec<&str> = policy["extensions"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut found: Vec<&(String, Activity)> = rows.iter().filter(|(path, row)| {
        let name = path.rsplit('/').next().unwrap_or("");
        name.rfind('.').is_some_and(|dot| dot > 0 && extensions.contains(&name[dot + 1..].to_lowercase().as_str())) && (row.bytes >= minimum_bytes || row.rewrites >= minimum_rewrites)
    }).collect();
    found.sort_by(|left, right| (right.1.bytes * right.1.rewrites).total_cmp(&(left.1.bytes * left.1.rewrites)).then_with(|| left.0.cmp(&right.0)));
    found.truncate(policy["listed"].as_u64().unwrap_or(0) as usize);
    let hours = policy["lookbackHours"].as_f64().unwrap_or(0.0);
    found.into_iter().map(|(path, row)| Json::obj().with("path", Json::from(path.clone())).with("bytes", n(row.bytes)).with("rewrites", n(row.rewrites)).with("hours", n(hours))).collect()
}

fn facts(behind: Option<&[(String, f64)]>, tail: &[String], origins: &BTreeMap<String, Vec<(String, f64, Option<f64>)>>) -> Json {
    let events: Vec<(String, f64, Option<f64>)> = origins.values().flatten().cloned().collect();
    let (over, output) = (over(behind.unwrap_or(&[]), tail), tool_output(&events));
    if over.is_empty() && output.is_empty() { return Json::obj(); }
    Json::obj().with("backlog", Json::obj().with("over", Json::Arr(over)).with("toolOutput", Json::Arr(output)))
}

/// 📥️ The `backlog` fact: the lag reader and the ticket activity reader of the journal run side by side under the budget of the context.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let Some(store) = ctx.store()? else { return Ok(Json::obj()) };
    let base = store.join("v1").join("origins");
    let env = |name: &str| ctx.env(name);
    let witness = (ctx.env("SEMIO_FLEET_JOURNAL_WITNESSES").as_deref() == Some("1")).then(|| ctx.root.clone());
    let cache = (|| {
        let file = machine_state::path(&ctx.root, [".cache", "f", "backlog-observation.json"], &env);
        let parent = std::fs::canonicalize(file.parent()?).ok()?;
        let store_directory = std::fs::canonicalize(&store).ok()?;
        (!parent.starts_with(&store_directory)).then(|| parent.join("backlog-observation.json"))
    })();
    let record = cache.as_ref().map(|file| status::file(file));
    let mut miss = None;
    if let Some(file) = &record {
        match status::load(file, ctx.now) { Ok(facts) => return Ok(facts), Err(reason) => miss = Some(reason) }
    }
    if let Some(file) = cache.as_ref().map(|file| file.with_file_name("replica-segments.json")) { owner::model::bind(file); }
    let (lag_send, lag_receive) = mpsc::channel();
    let (activity_send, activity_receive) = mpsc::channel();
    let (lag_base, activity_base, now) = (base.clone(), base, ctx.now);
    ctx.spawn_observation(move || { let _ = owner::lag::collect(lag_base, false, witness, lag_send); });
    ctx.spawn_observation(move || { let _ = owner::collect(activity_base, now, cache, activity_send); });
    let (mut behind, mut tail, mut origins): (Option<Vec<(String, f64)>>, Vec<String>, BTreeMap<String, Vec<(String, f64, Option<f64>)>>) = (None, Vec::new(), BTreeMap::new());
    let (mut lag_done, mut activity_done, mut failure) = (false, false, None::<String>);
    while !(lag_done && activity_done) {
        if ctx.cancelled() || ctx.remaining().is_zero() { return Err(ctx.timeout()); }
        let mut idle = true;
        loop {
            let frame = match lag_receive.try_recv() { Ok(frame) => frame, Err(mpsc::TryRecvError::Empty) => break, Err(mpsc::TryRecvError::Disconnected) => { if !lag_done { lag_done = true; failure.get_or_insert_with(|| "The lag reader stopped unexpectedly".to_owned()); } break } };
            idle = false;
            match frame["type"].as_str() {
                Some("behind") => behind = Some(frame["rows"].as_array().into_iter().flatten().map(|row| (row["origin"].as_str().unwrap_or("").to_owned(), row["events"].as_f64().unwrap_or(0.0))).collect()),
                Some("paths") => tail.extend(frame["paths"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)),
                Some("error") => failure = frame["message"].as_str().map(str::to_owned),
                Some("complete") => { lag_done = true; if frame["complete"] != true && failure.is_none() { failure = Some(ctx.timeout()); } }
                _ => {}
            }
        }
        loop {
            let frame = match activity_receive.try_recv() { Ok(frame) => frame, Err(mpsc::TryRecvError::Empty) => break, Err(mpsc::TryRecvError::Disconnected) => { if !activity_done { activity_done = true; failure.get_or_insert_with(|| "The activity reader stopped unexpectedly".to_owned()); } break } };
            idle = false;
            match frame["type"].as_str() {
                Some("origin") if frame["events"].as_array().is_some_and(|events| !events.is_empty()) => {
                    let events = frame["events"].as_array().into_iter().flatten().map(|event| (event["path"].as_str().unwrap_or("").to_owned(), event["at"].as_f64().unwrap_or(0.0), event["bytes"].as_f64())).collect();
                    origins.insert(frame["origin"].as_str().unwrap_or("").to_owned(), events);
                }
                Some("complete") => { activity_done = true; if frame["complete"] != true { failure.get_or_insert_with(|| ctx.timeout()); } }
                _ => {}
            }
        }
        if idle { std::thread::sleep(Duration::from_millis(2)); } else { ctx.publish(facts(behind.as_deref(), &tail, &origins)); }
    }
    if let Some(message) = failure { return Err(message); }
    let found = facts(behind.as_deref(), &tail, &origins);
    if let (Some(file), Some(reason)) = (&record, miss) { status::publish(file, &status::origin(file), ctx.now, reason, &found); }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_repo_fleet_status::access::Q;

    fn fixture() -> Json { Json::parse(include_str!("../🧪️tests/🧫️fixtures/group-d.json")).expect("fixture") }

    #[test]
    fn paths_are_classified_like_the_typescript_twin() {
        for pair in fixture().at("classify").list() { assert_eq!(classify(pair.list()[0].text()), pair.list()[1].text(), "{}", pair.list()[0].text()); }
    }

    #[test]
    fn the_facts_equal_the_typescript_twin() {
        let fixture = fixture();
        let backlog = fixture.at("backlog");
        let behind: Vec<(String, f64)> = backlog.at("behind").list().iter().map(|row| (row.at("origin").text().to_owned(), row.at("events").num())).collect();
        let tail: Vec<String> = backlog.at("tail").list().iter().map(|path| path.text().to_owned()).collect();
        let events: Vec<(String, f64, Option<f64>)> = backlog.at("events").list().iter().map(|row| (row.at("path").text().to_owned(), row.at("at").num(), row.at("bytes").as_f64())).collect();
        let origins = BTreeMap::from([("origin".to_owned(), events)]);
        assert_eq!(facts(Some(&behind), &tail, &origins).at("backlog").pretty(), backlog.at("facts").pretty());
        assert_eq!(facts(None, &[], &BTreeMap::new()).pretty(), Json::obj().pretty());
    }
}
