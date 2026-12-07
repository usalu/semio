//! 📜️ Native run accounting backed by the common machine run-record contract.

pub(crate) use semio_framework_process_owned_child::tool_streams as tee;

use super::session_store::{atomic, now, number, rows, text, Environment};
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::fs::{self, File, OpenOptions};
use std::hash::BuildHasher;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("run record schema"));
pub(crate) use machine_state::path as machine_path;

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

fn moment(at: u64) -> String {
    let seconds = semio_framework_repo_metrics::format_rfc3339_utc((at / 1000) as i64);
    format!("{}.{:03}Z", seconds.trim_end_matches('Z'), at % 1000)
}

fn run_id(at: u64, pid: u32, random: &str) -> String {
    let time: String = moment(at).chars().filter(|character| character.is_ascii_digit() || matches!(character, 'T' | 'Z')).collect();
    format!("{time}-{pid}-{random}")
}

fn random(at: u64, pid: u32) -> String {
    let mut hash = RandomState::new().hash_one((at, pid));
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    (0..number(&policy()["randomCharacters"])).map(|_| {
        let value = digits[(hash % 36) as usize];
        hash /= 36;
        char::from(value)
    }).collect()
}

fn directory(root: &Path, env: Environment<'_>) -> Option<PathBuf> {
    let parts = || rows(&policy()["directory"]).iter().map(text);
    let routed = machine_path(root, parts(), env);
    let sealed = &policy()["sealedCheckout"];
    if !rows(&sealed["markers"]).iter().all(|name| fs::symlink_metadata(root.join(text(name))).is_ok_and(|value| value.is_file())) {
        return Some(routed);
    }
    let source = fs::canonicalize(root).ok()?;
    let parent = source.parent()?;
    let id = source.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    if parent.file_name().and_then(|name| name.to_str()) != sealed["directory"].as_str()
        || id.len() as u64 != number(&sealed["idCharacters"])
        || !id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Some(routed);
    }
    let enters_source = |path: &Path| path.ancestors().find_map(|ancestor| fs::canonicalize(ancestor).ok())
        .is_none_or(|ancestor| ancestor.starts_with(&source));
    if !enters_source(&routed) { return Some(routed); }
    let fallback = parent.parent()?.join(parts().collect::<PathBuf>());
    (!enters_source(&fallback)).then_some(fallback)
}

fn write_record(directory: &Path, record: &Value) -> io::Result<()> {
    atomic(&directory.join(text(&policy()["recordFile"])), format!("{record}\n").as_bytes(), 0o644)
}

pub(crate) struct Run {
    directory: PathBuf,
    file: File,
    record: Value,
    bytes: u64,
    full: bool,
}

impl Run {
    pub(crate) fn inherited(env: Environment<'_>) -> bool {
        env(text(&policy()["environmentDirectory"])).is_some_and(|value| !value.is_empty())
    }

    pub(crate) fn start(root: &Path, args: &[String], env: Environment<'_>) -> Option<Self> {
        if args.first().is_none_or(|value| value.starts_with('-')) { return None; }
        Self::start_build(root, args, env)
    }

    /// 🏁️ Records a build command already selected by the native entrypoint, preserving leading options.
    pub(crate) fn start_build(root: &Path, args: &[String], env: Environment<'_>) -> Option<Self> {
        let policy = policy();
        if args.is_empty()
            || Self::inherited(env)
            || args.iter().take_while(|value| *value != "--").any(|value| matches!(value.as_str(), "--help" | "-h" | "--version")) {
            return None;
        }
        let at = now();
        let pid = std::process::id();
        let id = run_id(at, pid, &random(at, pid));
        let parent = directory(root, env)?;
        fs::create_dir_all(&parent).ok()?;
        let directory = parent.join(&id);
        fs::create_dir(&directory).ok()?;
        let file = OpenOptions::new().append(true).create_new(true).open(directory.join(text(&policy["outputFile"]))).ok()?;
        let mut command = format!("repo {}", args.join(" "));
        let mut limit = command.len().min(number(&policy["maximumCommandCharacters"]) as usize);
        while !command.is_char_boundary(limit) { limit -= 1; }
        command.truncate(limit);
        let mut record = json!({"version":policy["version"],"id":id,"command":command,"pid":pid,"startedAtMs":at,"state":"running"});
        if let Some(ticket) = env("SEMIO_TICKET_FOLDER").filter(|value| !value.is_empty()) {
            let folder = Path::new(&ticket).join(text(&policy["ticketDirectory"]));
            fs::create_dir_all(&folder).ok()?;
            let mut reference = OpenOptions::new().append(true).create(true).open(folder.join(text(&policy["ticketReferenceFile"]))).ok()?;
            let _ = reference.write_all(format!("{}\n", json!({"id":id,"path":directory,"at":moment(at)})).as_bytes());
            record["ticket"] = json!(ticket);
        }
        write_record(&directory, &record).ok()?;
        let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"]["run.started"];
        let path = directory.to_string_lossy();
        let line = ["en","de"].map(|language| text(&messages[language]).replace("{id}", &id).replace("{path}", &path)).join(" / ");
        let _ = writeln!(io::stderr().lock(), "{line}");
        Some(Self { directory, file, record, bytes: 0, full: false })
    }

    /// 🛤️ Gives the implementation the current record identity and output directory.
    pub(crate) fn command_environment(&self, command: &mut std::process::Command) {
        command.env(text(&policy()["environmentId"]), text(&self.record["id"]))
            .env(text(&policy()["environmentDirectory"]), &self.directory);
    }

    pub(crate) fn copy(&mut self, bytes: &[u8]) {
        if self.full { return; }
        self.bytes = self.bytes.saturating_add(bytes.len() as u64);
        if self.bytes > number(&policy()["maximumOutputBytes"]) {
            self.full = true;
            let _ = self.file.write_all(text(&policy()["truncatedLine"]).as_bytes());
        } else if self.file.write_all(bytes).is_err() {
            self.full = true;
        }
    }

    pub(crate) fn finish(mut self, code: i32) {
        self.record["state"] = json!("finished");
        self.record["finishedAtMs"] = json!(now());
        self.record["exitCode"] = json!(code);
        let _ = write_record(&self.directory, &self.record);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_ids_match_shared_native_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in rows(&fixture["ids"]) {
            assert_eq!(run_id(number(&row["atMs"]), number(&row["pid"]) as u32, text(&row["random"])), text(&row["id"]));
        }
    }

    #[test]
    fn run_locations_match_shared_checkout_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let base = std::env::temp_dir().join(format!("rr-{}-{}", std::process::id(), now()));
        for (index, row) in rows(&fixture["routing"]).iter().enumerate() {
            let area = base.join(index.to_string());
            fs::create_dir_all(&area).unwrap();
            let area = fs::canonicalize(area).unwrap();
            let root = area.join(text(&row["root"]));
            fs::create_dir_all(&root).unwrap();
            let sealed = row["markers"] == true;
            if sealed {
                for marker in rows(&policy()["sealedCheckout"]["markers"]) {
                    fs::write(root.join(text(marker)), "sealed").unwrap();
                }
            }
            let state = row["state"].as_str().map(|value| if value == "relative" { value.into() }
                else { area.join(value).to_string_lossy().into_owned() });
            let env = |name: &str| if name == "SEMIO_MACHINE_STATE_DIRECTORY" { state.clone() } else { None };
            let run = Run::start_build(&root, &["tools".into(), "verify".into(), "rust".into()], &env).unwrap();
            assert_eq!(run.directory.parent(), Some(area.join(text(&row["expected"])).as_path()), "{row}");
            run.finish(0);
            if sealed { assert_eq!(fs::read_dir(root).unwrap().count(), 2, "{row}"); }
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn record_owns_output_references_and_settlement() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("nr-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let ticket = root.join("ticket").to_string_lossy().into_owned();
        let env = |name: &str| (name == "SEMIO_TICKET_FOLDER").then(|| ticket.clone());
        let args = ["session".into(), "list".into(), "--json".into()];
        let mut run = Run::start(&root, &args, &env).unwrap();
        let directory = run.directory.clone();
        run.copy(b"{\"version\":1}\n");
        let record = directory.join("run.json");
        let started: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        assert_eq!(started["command"], "repo session list --json");
        assert_eq!(started["state"], "running");
        run.finish(0);
        let finished: Value = serde_json::from_slice(&fs::read(record).unwrap()).unwrap();
        assert_eq!(finished["state"], "finished");
        assert_eq!(finished["exitCode"], 0);
        assert_eq!(fs::read(directory.join("output.log")).unwrap(), b"{\"version\":1}\n");
        let reference: Value = serde_json::from_slice(&fs::read(Path::new(&ticket).join("🗑️generated/run-references.jsonl")).unwrap()).unwrap();
        assert_eq!(reference["id"], finished["id"]);
        assert_eq!(reference["path"], directory.to_string_lossy().as_ref());
        assert!(Run::start(&root, &args, &|name| (name == "SEMIO_RUN_DIRECTORY").then(|| "parent".into())).is_none());
        let build = ["--tool=semio".into(), "run-many".into(), "--dry-run".into()];
        assert!(Run::start(&root, &build, &env).is_none());
        let build = Run::start_build(&root, &build, &env).unwrap();
        assert_eq!(build.record["command"], "repo --tool=semio run-many --dry-run");
        build.finish(0);

    }
}
