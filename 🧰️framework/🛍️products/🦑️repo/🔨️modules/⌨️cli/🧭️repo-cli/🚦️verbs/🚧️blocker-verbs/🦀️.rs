//! 🚧️ Blocker verbs: report, confirm, triage, resolve, list and show the fleet blockers through GraphQL and emit the schema rows of `🚧️blockers/🧬️schema/🔣️.json`.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧬️schema/🔣️.json

use super::{extract_client, extract_llm};
use semio_framework_repo_blockers as blockers;
use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_event_stream::Format;
use semio_framework_repo_graphql::{blocker_selection, Executor};
use serde_json::{json, Map, Value as Json};

fn both(english: &str, german: &str) -> String {
    format!("{english} / {german}")
}

fn names(vocabulary: &[&str]) -> String {
    vocabulary.join(", ")
}

fn wire(raw: &str) -> String {
    raw.trim().replace('-', "_").to_uppercase()
}

fn required(invocation: &Invocation<'_>, flag: &str, hint: &str) -> Result<String, CliError> {
    Some(invocation.text(flag)).filter(|value| !value.trim().is_empty()).ok_or_else(|| CliError::Message(both(&format!("missing --{flag} ({hint})"), &format!("--{flag} fehlt ({hint})"))))
}

fn identifier(invocation: &Invocation<'_>) -> Result<String, CliError> {
    Some(invocation.arg(0)).filter(|id| !id.is_empty()).ok_or_else(|| CliError::Message(both("missing blocker id", "Blocker-ID fehlt")))
}

fn copy(invocation: &Invocation<'_>, input: &mut Json, flags: &[(&str, &str)]) {
    for (key, flag) in flags {
        let value = invocation.text(flag);
        if !value.is_empty() {
            input[*key] = Json::String(if *key == "priority" { wire(&value) } else { value });
        }
    }
}

fn stamp(invocation: &Invocation<'_>, input: &mut Json) {
    copy(invocation, input, &[("agent", "agent"), ("ticket", "ticket")]);
    for (key, (value, _)) in [("client", extract_client(invocation, Vec::new())), ("llm", extract_llm(invocation, Vec::new()))] {
        if !value.is_empty() {
            input[key] = Json::String(value);
        }
    }
}

fn execute(invocation: &Invocation<'_>, query: &str, variables: Json) -> Result<Json, CliError> {
    let variables = match variables {
        Json::Object(members) => members,
        _ => Map::new(),
    };
    Executor::new(&invocation.context()).execute(query, &variables).map_err(|error| CliError::Message(error.message))
}

fn answer(error: String) -> CliError {
    CliError::Message(both(&format!("unexpected blocker answer: {error}"), &format!("unerwartete Blocker-Antwort: {error}")))
}

fn emit(invocation: &mut Invocation<'_>, command: &str, object: &Json) -> Result<(), CliError> {
    let found = blockers::Blocker::from_graphql(object).map_err(answer)?;
    if matches!(invocation.config.format, Format::Json) {
        return invocation.stream(command, vec![json!(found)], Vec::new());
    }
    for line in table(std::slice::from_ref(&found)) {
        invocation.println(&line);
    }
    Ok(())
}

fn row(invocation: &mut Invocation<'_>, command: &str, query: &str, field: &str, variables: Json) -> Result<(), CliError> {
    let data = execute(invocation, query, variables)?;
    emit(invocation, command, &data[field])
}

pub fn blocker_report(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let summary = Some(invocation.text("summary")).filter(|value| !value.is_empty()).unwrap_or_else(|| invocation.arg(0));
    if summary.trim().is_empty() {
        return Err(CliError::Message(both("missing --summary (one line: what blocks)", "--summary fehlt (eine Zeile: was blockiert)")));
    }
    let mut input = json!({
        "summary": summary,
        "severity": wire(&required(invocation, "severity", &names(blockers::Severity::NAMES))?),
        "category": wire(&required(invocation, "category", &names(blockers::Category::NAMES))?),
        "suggestion": {
            "summary": required(invocation, "suggestion", &both("one line: the long-term fix", "eine Zeile: die langfristige Lösung"))?,
            "kind": wire(&required(invocation, "suggestion-kind", &names(blockers::SuggestionKind::NAMES))?),
            "scope": wire(&required(invocation, "scope", &names(blockers::SuggestionScope::NAMES))?),
        },
        "evidence": invocation.texts("evidence"),
    });
    copy(invocation, &mut input, &[("area", "area"), ("detail", "detail"), ("goal", "goal")]);
    stamp(invocation, &mut input);
    let query = format!("mutation BlockerReport($input: BlockerReportInput!) {{ blockerReport(input: $input) {{ {} }} }}", blocker_selection("BlockerReport"));
    let data = execute(invocation, &query, json!({ "input": input }))?;
    let outcome = blockers::report_outcome(&data["blockerReport"]).map_err(answer)?;
    if matches!(invocation.config.format, Format::Json) {
        return invocation.stream("blocker report", vec![outcome], Vec::new());
    }
    let reported = blockers::Blocker::from_graphql(&data["blockerReport"]["blocker"]).map_err(answer)?;
    let similar = blockers::rows(data["blockerReport"]["similar"].as_array().map_or(&[][..], Vec::as_slice)).map_err(answer)?;
    invocation.println(&if outcome["confirmedExisting"].as_bool().unwrap_or(false) { both(&format!("confirmed existing blocker {}", reported.id), &format!("bestehenden Blocker {} bestätigt", reported.id)) } else { both(&format!("reported blocker {}", reported.id), &format!("Blocker {} gemeldet", reported.id)) });
    for line in table(std::slice::from_ref(&reported)) {
        invocation.println(&line);
    }
    if !similar.is_empty() {
        invocation.println(&both("similar open blockers (confirm one with `repo blocker confirm <id>` if it is the same):", "ähnliche offene Blocker (mit `repo blocker confirm <id>` bestätigen, falls derselbe):"));
        for line in table(&similar) {
            invocation.println(&line);
        }
    }
    Ok(())
}

pub fn blocker_confirm(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let mut input = json!({ "id": identifier(invocation)? });
    copy(invocation, &mut input, &[("note", "note")]);
    stamp(invocation, &mut input);
    let query = format!("mutation BlockerConfirm($input: BlockerConfirmInput!) {{ blockerConfirm(input: $input) {{ {} }} }}", blocker_selection("Blocker"));
    row(invocation, "blocker confirm", &query, "blockerConfirm", json!({ "input": input }))
}

pub fn blocker_triage(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let mut input = json!({ "id": identifier(invocation)?, "decision": wire(&required(invocation, "decision", &names(blockers::Decision::NAMES))?) });
    copy(invocation, &mut input, &[("priority", "priority"), ("duplicateOf", "duplicate-of"), ("note", "note")]);
    stamp(invocation, &mut input);
    let query = format!("mutation BlockerTriage($input: BlockerTriageInput!) {{ blockerTriage(input: $input) {{ {} }} }}", blocker_selection("Blocker"));
    row(invocation, "blocker triage", &query, "blockerTriage", json!({ "input": input }))
}

pub fn blocker_resolve(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let mut input = json!({ "id": identifier(invocation)?, "resolution": required(invocation, "resolution", &both("what fixed it", "was es behoben hat"))? });
    stamp(invocation, &mut input);
    let query = format!("mutation BlockerResolve($input: BlockerResolveInput!) {{ blockerResolve(input: $input) {{ {} }} }}", blocker_selection("Blocker"));
    row(invocation, "blocker resolve", &query, "blockerResolve", json!({ "input": input }))
}

pub fn blocker_show(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let id = identifier(invocation)?;
    let query = format!("query Blocker($id: String!) {{ blocker(id: $id) {{ {} }} }}", blocker_selection("Blocker"));
    let data = execute(invocation, &query, json!({ "id": id }))?;
    if data["blocker"].is_null() {
        return Err(CliError::Message(both(&format!("blocker {id} not found"), &format!("Blocker {id} nicht gefunden"))));
    }
    emit(invocation, "blocker show", &data["blocker"])
}

fn clipped(value: &str, width: usize) -> String {
    let flat = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= width { flat } else { format!("{}…", flat.chars().take(width - 1).collect::<String>()) }
}

fn columns(cells: [&str; 10]) -> String {
    format!("{:>3}  {:<16} {:<9} {:<4} {:<9} {:<13} {:>5} {:>4} {:>7}  {}", cells[0], cells[1], cells[2], cells[3], cells[4], cells[5], cells[6], cells[7], cells[8], cells[9])
}

/// 📊️ The human table of ranked blockers, one block per blocker with its suggestion below; the header names every column in English and German.
fn table(rows: &[blockers::Blocker]) -> Vec<String> {
    if rows.is_empty() {
        return vec![both("no blockers", "keine Blocker")];
    }
    let mut lines = vec![columns(["#", "ID", "STATUS", "PRI", "SEVERITY", "CATEGORY", "SEEN", "ORIG", "SCORE", "SUMMARY"]), columns(["", "", "STATUS", "PRIO", "SCHWERE", "KATEGORIE", "GES.", "URSP", "PKT", "TEXT"])];
    for (index, row) in rows.iter().enumerate() {
        let priority = row.priority.map_or("", blockers::Priority::as_str);
        let seen = format!("{}x", row.confirmations + 1);
        let (origins, score) = (row.origins.len().to_string(), format!("{:.1}", row.score));
        lines.push(columns([&(index + 1).to_string(), &clipped(&row.id, 16), row.status.as_str(), priority, row.severity.as_str(), row.category.as_str(), &seen, &origins, &score, &clipped(&row.summary, 90)]));
        let linked = [row.triage_ticket.as_deref(), row.ticket.as_deref()].into_iter().flatten().find(|ticket| !ticket.is_empty()).map(|ticket| format!("  ({ticket})")).unwrap_or_default();
        lines.push(format!("{:>5}↳ [{}/{}] {}{}", "", row.suggestion.scope, row.suggestion.kind, clipped(&row.suggestion.summary, 100), linked));
    }
    lines
}

pub fn blocker_list(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let mut variables = Map::new();
    let status = invocation.text("status");
    for (key, value) in [("status", status.clone()), ("category", invocation.text("category")), ("origin", invocation.text("origin"))] {
        if !value.is_empty() {
            variables.insert(key.to_string(), Json::String(if key == "origin" { value } else { wire(&value) }));
        }
    }
    let query = format!(
        "query Blockers($status: BlockerStatus, $category: BlockerCategory, $origin: String) {{ blockers(status: $status, category: $category, origin: $origin) {{ {} }} blockerWarnings {{ {} }} }}",
        blocker_selection("Blocker"),
        blocker_selection("BlockerWarning")
    );
    let data = execute(invocation, &query, Json::Object(variables))?;
    let rows = blockers::rows(data["blockers"].as_array().map_or(&[][..], Vec::as_slice)).map_err(answer)?;
    let warnings = data["blockerWarnings"].as_array().cloned().unwrap_or_default();
    let found = blockers::listed(rows, invocation.flag("all") || !status.is_empty(), invocation.int("limit").max(0) as usize);
    if matches!(invocation.config.format, Format::Json) {
        return invocation.stream("blocker list", vec![blockers::listing(&found, &warnings)], Vec::new());
    }
    for line in table(&found) {
        invocation.println(&line);
    }
    for warning in &warnings {
        invocation.println(&format!("! {} #{}: {}", warning["origin"].as_str().unwrap_or_default(), warning["sequence"], warning["message"].as_str().unwrap_or_default()));
    }
    Ok(())
}
