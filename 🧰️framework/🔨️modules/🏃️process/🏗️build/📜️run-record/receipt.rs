//! 🔎️ Projects one physical Run receipt from the machine-owned store.

use super::{RunOwner, SCHEMA, directory, owner, policy};
use semio_framework_agent_sessions::{Environment, number, text};
use semio_framework_filesystem_workspace::{Error, ErrorKind, Workspace};
use serde_json::{Value, json};
use std::io;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunState { Running, Finished, Failed, Cancelled, Abandoned }

impl RunState {
    fn code(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Finished => "finished",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Abandoned => "abandoned",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunAttempt {
    pub run_id: String,
    pub ordinal: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunReceipt {
    pub id: String,
    pub command: String,
    pub pid: u64,
    pub started_at_ms: u64,
    pub state: RunState,
    pub finished_at_ms: Option<u64>,
    pub exit_code: Option<i32>,
    pub attempt_of: Option<RunAttempt>,
    pub owner: Option<RunOwner>,
}

impl RunReceipt {
    /// 🧷️ Checks the receipt against independently observed kernel identity.
    pub fn owned_by(&self, expected: RunOwner) -> bool { self.owner == Some(expected) }

    /// 📦️ Serializes the bounded receipt projection for Repo command clients.
    pub fn to_json(&self) -> String {
        let mut result = json!({
            "version": policy()["version"], "id": self.id, "command": self.command, "pid": self.pid,
            "startedAtMs": self.started_at_ms, "state": self.state.code(),
        });
        if let Some(owner) = self.owner { result["ownerProcess"] = owner.record_value(); }
        if let Some(at) = self.finished_at_ms { result["finishedAtMs"] = json!(at); }
        if let Some(code) = self.exit_code { result["exitCode"] = json!(code); }
        if let Some(attempt) = &self.attempt_of {
            result["attemptOf"] = json!({"runId":attempt.run_id,"ordinal":attempt.ordinal});
        }
        result.to_string()
    }

    /// 🗣️ Renders the selected receipt state and attempt relationship in the requested language.
    pub fn summary(&self, language: &str) -> String {
        let status = receipt_query_text(self.state.code(), language);
        let mut line = format!("{}  {status}", self.id);
        if let Some(code) = self.exit_code {
            line.push_str(&format!("  ({} {code})", receipt_query_text("exit", language)));
        }
        if let Some(attempt) = &self.attempt_of {
            line.push_str("  ");
            line.push_str(&receipt_query_text("attempt", language).replace("{id}", &attempt.run_id)
                .replace("{ordinal}", &attempt.ordinal.to_string()));
        }
        line
    }
}

/// 🔤️ Resolves Run receipt presentation text for a previously selected command language.
pub fn receipt_query_text(key: &str, language: &str) -> &'static str {
    text(&SCHEMA["definitions"]["ReceiptQueryMessages"]["const"][key][language])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunReceiptError { Cancelled, InvalidId, InvalidRecord, Missing, TooLarge, Unavailable }

impl RunReceiptError {
    /// 🏷️ Provides the stable refusal code of the exact Run query.
    pub fn code(self) -> &'static str {
        match self {
            Self::Cancelled => "cancelled",
            Self::InvalidId => "invalid-id",
            Self::InvalidRecord => "invalid-record",
            Self::Missing => "missing",
            Self::TooLarge => "too-large",
            Self::Unavailable => "unavailable",
        }
    }
}

pub(super) fn id_pid(id: &str) -> Option<u64> {
    let random_characters = number(&policy()["randomCharacters"]) as usize;
    if id.len() > 19 + 2 + 10 + random_characters { return None; }
    let (date, rest) = id.split_once('-')?;
    let (pid, entropy) = rest.split_once('-')?;
    let date = date.as_bytes();
    if date.len() != 19 || date[8] != b'T' || date[18] != b'Z'
        || !date[..8].iter().chain(&date[9..18]).all(u8::is_ascii_digit)
        || pid.starts_with('0') || pid.is_empty() || pid.len() > 10
        || !pid.bytes().all(|byte| byte.is_ascii_digit())
        || entropy.len() != random_characters
        || !entropy.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    {
        return None;
    }
    pid.parse().ok()
}

fn maximum_bytes() -> usize {
    number(&SCHEMA["definitions"]["ReceiptReadPolicy"]["const"]["maximumBytes"]) as usize
}

fn read_error(error: Error) -> RunReceiptError {
    match error.kind {
        ErrorKind::Cancelled => RunReceiptError::Cancelled,
        ErrorKind::TooLarge => RunReceiptError::TooLarge,
        _ => RunReceiptError::Unavailable,
    }
}

/// 📬️ Reads the selected Run without walking history or reading logs. The state is the published receipt state.
pub fn read_receipt(
    root: &Path,
    id: &str,
    env: Environment<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<RunReceipt, RunReceiptError> {
    if cancelled() { return Err(RunReceiptError::Cancelled); }
    let pid = id_pid(id).ok_or(RunReceiptError::InvalidId)?;
    let store = directory(root, env).ok_or(RunReceiptError::Unavailable)?;
    let workspace = Workspace::new(&store).map_err(|error| {
        if std::fs::symlink_metadata(&store).is_err_and(|cause| cause.kind() == io::ErrorKind::NotFound) {
            RunReceiptError::Missing
        } else {
            read_error(error)
        }
    })?;
    let path = format!("{id}/{}", text(&policy()["recordFile"]));
    let bytes = workspace.read_opened_record(&path, maximum_bytes(), cancelled)
        .map_err(read_error)?.ok_or(RunReceiptError::Missing)?;
    if cancelled() { return Err(RunReceiptError::Cancelled); }
    let record: Value = serde_json::from_slice(&bytes).map_err(|_| RunReceiptError::InvalidRecord)?;
    project(&record, id, pid).ok_or(RunReceiptError::InvalidRecord)
}

fn project(record: &Value, id: &str, pid: u64) -> Option<RunReceipt> {
    if record["version"] != policy()["version"] || record["id"] != id || record["pid"].as_u64() != Some(pid) {
        return None;
    }
    let state = match record["state"].as_str()? {
        "running" => RunState::Running,
        "finished" => RunState::Finished,
        "failed" => RunState::Failed,
        "cancelled" => RunState::Cancelled,
        "abandoned" => RunState::Abandoned,
        _ => return None,
    };
    let command = record["command"].as_str().filter(|command| !command.is_empty())?;
    let started_at_ms = record["startedAtMs"].as_u64()?;
    let finished_at_ms = match record.get("finishedAtMs") {
        Some(value) => Some(value.as_u64()?),
        None => None,
    };
    let exit_code = match record.get("exitCode") {
        Some(value) => Some(i32::try_from(value.as_i64()?).ok()?),
        None => None,
    };
    let attempt_of = match record.get("attemptOf") {
        Some(value) => {
            if value.as_object()?.len() != 2 { return None; }
            let run_id = value["runId"].as_str()?;
            if run_id == id || id_pid(run_id).is_none() { return None; }
            let ordinal = u32::try_from(value["ordinal"].as_u64()?).ok().filter(|value| *value > 0)?;
            Some(RunAttempt { run_id: run_id.to_owned(), ordinal })
        }
        None => None,
    };
    let owner = if record.get("ownerProcess").is_some() { Some(owner::from_record(record)?) } else { None };
    Some(RunReceipt { id: id.to_owned(), command: command.to_owned(), pid, started_at_ms, state, finished_at_ms, exit_code, attempt_of, owner })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_agent_sessions::{now, rows};
    use std::fs;

    #[test]
    fn exact_run_read_matches_neutral_vectors() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/read-receipt.json")).unwrap();
        let base = std::env::temp_dir().join(format!("rr-receipt-{}-{}", std::process::id(), now()));
        let env = |_: &str| None;
        for (index, row) in rows(&cases).iter().enumerate() {
            let root = base.join(index.to_string());
            let id = text(&row["id"]);
            if let Some(record) = row.get("record") {
                assert!(id_pid(id).is_some());
                let folder = directory(&root, &env).unwrap().join(id);
                fs::create_dir_all(&folder).unwrap();
                fs::write(folder.join(text(&policy()["recordFile"])), record.to_string()).unwrap();
            }
            let result = read_receipt(&root, id, &env, &|| row["cancelled"] == true);
            if let Some(error) = row["error"].as_str() {
                assert_eq!(result.unwrap_err().code(), error, "{row}");
                continue;
            }
            let receipt = result.unwrap();
            assert_eq!(receipt.id, id, "{row}");
            let json: Value = serde_json::from_str(&receipt.to_json()).unwrap();
            assert_eq!(json["state"], row["status"]);
            assert_eq!(json["attemptOf"], row["record"]["attemptOf"]);
            assert_eq!(json["ownerProcess"], row["processOwner"]);
            if let Some(owner) = receipt.owner {
                assert!(receipt.owned_by(owner));
                assert!(!receipt.owned_by(RunOwner { started_at_ms: owner.started_at_ms + 1, ..owner }));
                assert!(!receipt.owned_by(RunOwner { pid: owner.pid + 1, ..owner }));
                assert!(!receipt.owned_by(RunOwner { boot_at_ms: owner.boot_at_ms + 1, ..owner }));
            }
            assert!(json.get("result").is_none());
            assert!(receipt.summary("en").starts_with(id));
            assert!(receipt.summary("de").starts_with(id));
            match text(&row["status"]) {
                "running" => assert_eq!(receipt.state, RunState::Running),
                "finished" => assert_eq!(receipt.state, RunState::Finished),
                value => panic!("unexpected expected state {value}"),
            }
            assert_eq!(receipt.exit_code.map(i64::from), row["exitCode"].as_i64());
            assert_eq!(receipt.attempt_of.as_ref().map(|value| value.run_id.as_str()), row["owner"].as_str());
            assert_eq!(receipt.attempt_of.as_ref().map(|value| u64::from(value.ordinal)), row["ordinal"].as_u64());
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn oversized_run_receipt_is_refused_before_parsing() {
        let root = std::env::temp_dir().join(format!("rr-oversize-{}-{}", std::process::id(), now()));
        let env = |_: &str| None;
        let id = "20261220T213500000Z-42-a1b2c3";
        let folder = directory(&root, &env).unwrap().join(id);
        fs::create_dir_all(&folder).unwrap();
        let record = fs::File::create(folder.join(text(&policy()["recordFile"]))).unwrap();
        record.set_len((maximum_bytes() + 1) as u64).unwrap();
        drop(record);
        assert_eq!(read_receipt(&root, id, &env, &|| false), Err(RunReceiptError::TooLarge));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn run_receipt_reader_refuses_links_and_non_regular_entries() {
        let root = std::env::temp_dir().join(format!("rr-linked-{}-{}", std::process::id(), now()));
        let env = |_: &str| None;
        let id = "20261220T213500000Z-42-a1b2c3";
        let folder = directory(&root, &env).unwrap().join(id);
        fs::create_dir_all(&folder).unwrap();
        let record = folder.join(text(&policy()["recordFile"]));
        std::os::unix::fs::symlink(root.join("elsewhere"), &record).unwrap();
        assert_eq!(read_receipt(&root, id, &env, &|| false), Err(RunReceiptError::Unavailable));
        fs::remove_file(&record).unwrap();
        fs::create_dir(&record).unwrap();
        assert_eq!(read_receipt(&root, id, &env, &|| false), Err(RunReceiptError::Unavailable));
        fs::remove_dir_all(root).unwrap();
    }
}
