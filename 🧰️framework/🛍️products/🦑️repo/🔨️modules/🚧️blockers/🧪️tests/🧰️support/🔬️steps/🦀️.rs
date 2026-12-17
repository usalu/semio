//! 🔬️ The step runner every blockers test shares: one scenario step applied through the blockers API, with the key of a refusal as its answer. The includer provides `blockers` (the crate under test).

use super::blockers;
use blockers::serde_json::{self, json, Value};
use std::path::Path;

/// 🔤️ An optional string member of a step.
pub fn text(step: &Value, key: &str) -> Option<String> {
    step[key].as_str().map(str::to_owned)
}

/// 🏷️ An optional vocabulary member of a step; a value outside the vocabulary reads as absent.
pub fn parsed<T: std::str::FromStr<Err = blockers::BlockerError>>(step: &Value, key: &str) -> Option<T> {
    step[key].as_str().and_then(|value| value.parse().ok())
}

/// 🔎️ The list filter a scenario query states.
pub fn list_query(filter: &Value) -> blockers::ListQuery {
    blockers::ListQuery {
        status: filter["status"].as_array().map(|items| items.iter().filter_map(|item| item.as_str().and_then(|value| value.parse().ok())).collect()),
        category: parsed(filter, "category"),
        origin: text(filter, "origin"),
        limit: filter["limit"].as_u64().map(|limit| limit as usize),
    }
}

/// 📚️ The ids and scores of ranked rows.
pub fn ranked(rows: &[blockers::Blocker]) -> Value {
    json!({"ids": rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>(), "scores": rows.iter().map(|row| row.score).collect::<Vec<_>>()})
}

/// 🚨️ The origin and sequence of every warning, the part of a warning both implementations agree on.
pub fn located(warnings: &[blockers::Warning]) -> Value {
    json!(warnings.iter().map(|warning| json!({"origin": warning.origin, "sequence": warning.sequence})).collect::<Vec<_>>())
}

fn attempt(root: &Path, step: &Value) -> Result<Value, blockers::BlockerError> {
    let handle = blockers::Blockers::open(root, step["origin"].as_str().unwrap_or_default())?;
    let none = &blockers::Uninterrupted;
    let operation = step["op"].as_str().unwrap_or_default();
    if operation == "append" {
        return Ok(json!({"ok": true, "sequence": handle.append_raw(step["kind"].as_str().unwrap_or_default(), &step["data"], none)?}));
    }
    let (agent, at, client, llm) = (step["agent"].as_str().unwrap_or_default(), step["at"].as_u64(), text(step, "client"), text(step, "llm"));
    let blocker = step["blocker"].as_str().unwrap_or_default();
    match operation {
        "report" => {
            let suggestion = serde_json::from_value(step["suggestion"].clone()).map_err(|_| blockers::BlockerError::Required("suggestion"))?;
            let mut request = blockers::ReportRequest::new(agent, step["summary"].as_str().unwrap_or_default(), parsed(step, "category").ok_or(blockers::BlockerError::Required("category"))?, parsed(step, "severity").ok_or(blockers::BlockerError::Required("severity"))?, suggestion);
            (request.client, request.llm, request.at, request.detail, request.area, request.ticket, request.goal) = (client, llm, at, text(step, "detail"), text(step, "area"), text(step, "ticket"), text(step, "goal"));
            request.evidence = step["evidence"].as_array().map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default();
            let outcome = handle.report(request, none)?;
            Ok(json!({"ok": true, "confirmedExisting": outcome.confirmed_existing, "blocker": outcome.blocker, "similar": outcome.similar.iter().map(|row| row.id.clone()).collect::<Vec<_>>()}))
        }
        "confirm" => {
            let mut request = blockers::ConfirmRequest::new(agent, blocker);
            (request.client, request.llm, request.at, request.note, request.ticket) = (client, llm, at, text(step, "note"), text(step, "ticket"));
            Ok(json!({"ok": true, "blocker": handle.confirm(request, none)?}))
        }
        "triage" => {
            let mut request = blockers::TriageRequest::new(agent, blocker, parsed(step, "decision").ok_or(blockers::BlockerError::Required("decision"))?);
            (request.client, request.llm, request.at, request.priority) = (client, llm, at, parsed(step, "priority"));
            (request.duplicate_of, request.ticket, request.note) = (text(step, "duplicateOf"), text(step, "ticket"), text(step, "note"));
            Ok(json!({"ok": true, "blocker": handle.triage(request, none)?}))
        }
        _ => {
            let mut request = blockers::ResolveRequest::new(agent, blocker, step["resolution"].as_str().unwrap_or_default());
            (request.client, request.llm, request.at, request.ticket) = (client, llm, at, text(step, "ticket"));
            Ok(json!({"ok": true, "blocker": handle.resolve(request, none)?}))
        }
    }
}

/// ▶️ Applies one step as the origin it names; a refusal answers `{"ok": false, "error": <key>}`.
pub fn run_step(root: &Path, step: &Value) -> Value {
    attempt(root, step).unwrap_or_else(|error| json!({"ok": false, "error": error.key()}))
}
