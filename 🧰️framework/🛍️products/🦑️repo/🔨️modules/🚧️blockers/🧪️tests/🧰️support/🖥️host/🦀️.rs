//! 🖥️ What the Rust adapters of the blockers cases share: the scenario fixtures, the replay of a scenario and the projection into the host's JSON. The includer provides `blockers` (the crate under test).

#![allow(dead_code)]

use super::blockers;
use blockers::serde_json::{self, json, Value};
use semio_repo_test_host::{Context, Json};
use std::fs;
use std::path::PathBuf;

#[path = "../🔬️steps/🦀️.rs"]
pub mod steps;
use steps::{list_query, ranked, run_step};

/// 📥️ A shared fixture parsed from its `shared://` uri.
pub fn fixture(ctx: &Context, uri: &str) -> Result<Value, String> {
    serde_json::from_slice(&ctx.input_bytes(uri)?).map_err(|error| error.to_string())
}

/// 🗂️ A scenario of the scenarios fixture and an empty working directory for it.
pub fn scenario(ctx: &Context, id: &str) -> Result<(Value, PathBuf), String> {
    let found = fixture(ctx, "shared://📥️scenarios.json")?["scenarios"].as_array().and_then(|all| all.iter().find(|item| item["id"] == id).cloned()).ok_or("unknown scenario")?;
    let dir = ctx.work_dir.join(id);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    Ok((found, dir))
}

/// ▶️ A scenario applied step by step: the scenario, every step answer, a reader handle and the scenario time.
pub fn run_scenario(ctx: &Context, id: &str) -> Result<(Value, Vec<Value>, blockers::Blockers, u64), String> {
    let (found, dir) = scenario(ctx, id)?;
    let results = found["steps"].as_array().ok_or("no steps")?.iter().map(|step| run_step(&dir, step)).collect();
    let reader = blockers::Blockers::open(&dir, "g1-reader").map_err(|error| error.to_string())?;
    let now = found["now"].as_u64().ok_or("no now")?;
    Ok((found, results, reader, now))
}

/// 📚️ The ids and scores every query of a scenario answers.
pub fn queried(found: &Value, reader: &blockers::Blockers, now: u64) -> Result<Vec<Value>, String> {
    found["queries"].as_array().ok_or("no queries")?.iter().map(|filter| {
        let listing = reader.list(&list_query(filter), now, &blockers::Uninterrupted).map_err(|error| error.to_string())?;
        Ok(ranked(&listing.blockers))
    }).collect()
}

/// 🪞️ A JSON value in the host's JSON vocabulary.
pub fn project(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Bool(flag) => Json::Bool(*flag),
        Value::Number(number) => Json::Number(number.as_f64().unwrap_or_default()),
        Value::String(text) => Json::String(text.clone()),
        Value::Array(items) => Json::Array(items.iter().map(project).collect()),
        Value::Object(members) => Json::Object(members.iter().map(|(key, item)| (key.clone(), project(item))).collect()),
    }
}

/// 🔢️ The rows every status lists at a scenario time, as the schema's `BlockerList`.
pub fn all_rows(reader: &blockers::Blockers, now: u64) -> Result<Value, String> {
    reader.list(&blockers::ListQuery::default(), now, &blockers::Uninterrupted).map(|listing| json!(listing.blockers)).map_err(|error| error.to_string())
}
