//! 🤝️ Joins identical native test-file runs on the existing serial lane: same words and same fingerprint follow one run through its shared log and take its clean result, anything else runs here.
//! @see ../../../🗂️queries/direct_lane.rs

use crate::repo_cli::{build_queries::current_plan::{self, direct_lane}, run_record};
use semio_framework_repo_scheduler_identity::{self as identity, task_log};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::{Path, PathBuf}, process::Command, sync::{LazyLock, Mutex}, time::SystemTime};

static RULES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("test-file join rules"));

/// 🏁️ How one run of a file ended, as published for followers; only a clean verdict is shared.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Finished { pub exit: i32, pub shareable: bool, pub json: Option<String>, pub human: BTreeMap<String, String> }

impl Finished {
    /// 🛑️ An ending without a result document: cancelled or unable to run.
    pub(super) fn bare(exit: i32) -> Self { Self { exit, shareable: false, json: None, human: BTreeMap::new() } }
}

fn published(line: &str) -> Option<Finished> { serde_json::from_str(line.strip_prefix(RULES["marker"].as_str()?)?).ok() }

fn stamps(root: &Path, directory: &Path, found: &mut BTreeMap<PathBuf, (u64, u128)>) {
    for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if super::law::authored(root, &path).is_none() { continue; }
        if kind.is_dir() { stamps(root, &path, found); continue; }
        let Ok(metadata) = entry.metadata() else { continue };
        let modified = metadata.modified().ok().and_then(|at| at.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |at| at.as_nanos());
        found.insert(path, (metadata.len(), modified));
    }
}

/// 🔏️ What makes two runs of a file the same: the planned arguments, the build environment and the state of the sources of the tested module.
pub(super) fn material(root: &Path, file: &str, arguments: &[String], env: &dyn Fn(&str) -> Option<String>) -> String {
    let manifest = arguments.iter().position(|word| word == "--manifest-path").and_then(|at| arguments.get(at + 1)).map(|path| root.join(path));
    let module = manifest.as_deref().and_then(Path::parent).map(|directory| {
        let packaged = directory.parent().is_some_and(|parent| parent.file_name().and_then(|name| name.to_str()) == RULES["packagesSegment"].as_str());
        if packaged { directory.ancestors().nth(2).unwrap_or(directory) } else { directory }
    });
    let mut found = BTreeMap::new();
    for directory in module.into_iter().chain(root.join(file).parent()).filter(|directory| *directory != root) { stamps(root, directory, &mut found); }
    let variables: Vec<Option<String>> = RULES["environment"].as_array().into_iter().flatten().filter_map(Value::as_str).map(env).collect();
    json!([arguments, variables, found.iter().collect::<Vec<_>>()]).to_string()
}

fn run_directory(record: &Option<run_record::Run>) -> Option<PathBuf> {
    let mut carrier = Command::new("repo");
    record.as_ref()?.command_environment(&mut carrier);
    carrier.get_envs().find(|(name, _)| *name == "SEMIO_RUN_DIRECTORY").and_then(|(_, value)| value.map(PathBuf::from))
}

/// 🤝️ Runs `own`, or follows the identical run already in flight and answers its clean result.
pub(super) fn shared(root: &Path, env: direct_lane::Environment<'_>, file: &str, arguments: &[String], language: &str, stop: &(dyn Fn() -> bool + Sync),
    record: &mut Option<run_record::Run>, own: &mut dyn FnMut(&mut Option<run_record::Run>, &(dyn Fn() -> bool + Sync)) -> Finished) -> Finished {
    let words = ["test-file", file];
    let fingerprint = material(root, file, arguments, &|name| env(name));
    let key = identity::key(&words, &fingerprint);
    for _ in 0..RULES["attempts"].as_u64().unwrap_or(1) {
        let (class, estimate_class, floor) = direct_lane::work_class(&Value::Null);
        let estimate = crate::repo_cli::host_capacity::directory(env).and_then(|capacity| direct_lane::estimate(&capacity, estimate_class, floor, stop));
        let session = semio_framework_agent_sessions::scheduled_session(root, env, semio_framework_repo_workspace::spawn_command).ok();
        let (Some(estimate), Some(session), Some(workspace)) = (estimate, session, root.to_str()) else { break };
        let (messages, waiting) = current_plan::lane_texts(language);
        let claim = direct_lane::Claim { workspace: workspace.to_owned(), agent: session.agent_id.clone(), weight: session.weight, class, estimate,
            fingerprint: Some(fingerprint.clone()), why: String::new(), steps: 1, messages, run_directory: run_directory(record) };
        let heard = Mutex::new((None::<Finished>, Vec::new()));
        let write = |text: &str| for line in text.lines() {
            let result = published(line);
            if let Ok(mut heard) = heard.lock() {
                match result { Some(result) => heard.0 = Some(result), None => { eprintln!("{line}"); heard.1.push(format!("{line}\n")); } }
            }
        };
        let mut ran = None;
        let ended = direct_lane::hold(env, &words, &claim, language, waiting, stop, &write, |_, cancelled| {
            let finished = own(record, cancelled);
            if let (Ok(line), Some(marker)) = (serde_json::to_string(&finished), RULES["marker"].as_str()) {
                let _ = task_log::append(&task_log::path(root, &key), &format!("{marker}{line}"));
            }
            let exit = finished.exit;
            ran = Some(finished);
            exit
        });
        if let Some(finished) = ran { return finished; }
        if stop() { return Finished::bare(130); }
        if ended.is_err() { break; }
        let (result, lines) = heard.into_inner().unwrap_or_default();
        if let Some(record) = record.as_mut() { for line in &lines { record.copy(line.as_bytes()); } }
        if let Some(result) = result.filter(|result| result.shareable) { return result; }
        eprintln!("{}", RULES["messages"]["takingOver"][language].as_str().unwrap_or_default());
    }
    own(record, stop)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
