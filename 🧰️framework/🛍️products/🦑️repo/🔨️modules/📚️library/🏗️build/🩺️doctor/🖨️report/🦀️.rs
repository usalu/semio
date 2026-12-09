//! 🖨️ Renders the doctor report as text in the requested languages.
//! @see ../🖨️report/🟦️.ts

use crate::{num, text, Json, Q};

fn phase_key(phase: &str) -> &'static str { match phase { "waiting-lease" => "phaseWaitingLease", "waiting-capacity" => "phaseWaitingCapacity", "holding" => "phaseHolding", "admitted" => "phaseAdmitted", "orphan" => "phaseOrphan", _ => "phaseRunning" } }
fn severity_key(severity: &str) -> &'static str { match severity { "error" => "severityError", "warn" => "severityWarn", _ => "severityInfo" } }
fn verdict_key(verdict: &str) -> &'static str { match verdict { "ok" => "verdictOk", "degraded" => "verdictDegraded", _ => "verdictBlocked" } }
fn probe_key(status: &str) -> &'static str { match status { "ok" => "probeOk", "unavailable" => "probeUnavailable", "failed" => "probeFailed", "timeout" => "probeTimeout", _ => "probeSkipped" } }
fn state_key(state: &str) -> &'static str { match state { "running" => "rootStateRunning", "waiting" => "rootStateWaiting", "gone" => "rootStateGone", _ => "rootStateUnknown" } }

fn value(row: &Json) -> String { if row.is_null() { "n/a".to_owned() } else { row.display().unwrap_or_default() } }

fn fix_lines(language: &str, row: &Json) -> Vec<String> {
    let fix = row.g("fix");
    let note = fix.g("note").g(language).s().to_owned();
    let command = fix.g("command").s().to_owned();
    match fix.g("kind").s() {
        "automatic" => vec![text(language, "fixAutomatic", &[("command", command), ("note", note)])],
        "command" => vec![text(language, "fixCommand", &[("command", command), ("note", note)])],
        "wait" => vec![text(language, "fixWait", &[("note", note)])],
        _ => vec![if fix.g("command").is_null() { text(language, "fixAsk", &[("note", note)]) } else { text(language, "fixAskCommand", &[("note", note), ("command", command)]) }],
    }
}

fn wait_lines(language: &str, row: &Json) -> Vec<String> {
    let waited = num(row.g("waitedSeconds").n());
    let mut lines = vec![if row.g("kind").s() == "lease" {
        let position = if row.g("position").is_null() { String::new() } else { text(language, "waitPosition", &[("position", value(row.g("position")))]) };
        text(language, "waitLease", &[("pid", value(row.g("pid"))), ("command", value(row.g("command"))), ("waited", waited), ("subject", value(row.g("subject"))), ("position", position)])
    } else {
        text(language, "waitCapacity", &[("pid", value(row.g("pid"))), ("command", value(row.g("command"))), ("waited", waited), ("operation", value(row.g("subject"))), ("reason", value(row.g("reason")))])
    }];
    for party in row.g("behind").as_array() {
        let key = match party.g("role").s() { "holder" => "behindHolder", "ahead" => "behindAhead", _ => "behindGrant" };
        lines.push(text(language, key, &[("pid", value(party.g("pid"))), ("command", value(party.g("command"))), ("held", value(party.g("heldSeconds"))), ("reserved", value(party.g("reservedMegabytes")))]));
    }
    let root = row.g("root");
    if !root.is_null() {
        let held = if root.g("heldSeconds").is_null() { String::new() } else { text(language, "rootHeld", &[("held", value(root.g("heldSeconds")))]) };
        lines.push(text(language, "rootLine", &[("pid", value(root.g("pid"))), ("command", value(root.g("command"))), ("state", text(language, state_key(root.g("state").s()), &[])), ("held", held)]));
    }
    lines
}

/// 📄️ Renders the report in one language: verdict, wait chains, findings with their fixes, running processes, repairs and probes.
pub fn format_in(language: &str, report: &Json) -> Vec<String> {
    let mut lines = vec![
        text(language, "header", &[("verdict", text(language, verdict_key(report.g("verdict").s()), &[]))]),
        text(language, "counts", &[("error", value(report.g("counts").g("error"))), ("warn", value(report.g("counts").g("warn"))), ("info", value(report.g("counts").g("info")))]),
    ];
    let ran = |area: &str| report.g("probes").as_array().iter().any(|row| row.g("area").s() == area && row.g("status").s() != "skipped");
    let waits = report.g("waits").as_array();
    if !waits.is_empty() || ran("leases") && ran("capacity") {
        lines.extend([String::new(), format!("## {}", text(language, "headingWaits", &[]))]);
        if waits.is_empty() { lines.push(text(language, "noWaits", &[])); }
        for row in waits { lines.extend(wait_lines(language, row)); }
    }
    lines.extend([String::new(), format!("## {}", text(language, "headingFindings", &[]))]);
    if report.g("findings").as_array().is_empty() { lines.push(text(language, "noFindings", &[])); }
    for row in report.g("findings").as_array() {
        lines.push(text(language, "findingLine", &[("severity", text(language, severity_key(row.g("severity").s()), &[])), ("title", row.g("title").g(language).s().to_owned()), ("area", value(row.g("area"))), ("owner", value(row.g("owner")))]));
        lines.push(text(language, "detailLine", &[("detail", row.g("detail").g(language).s().to_owned())]));
        lines.extend(fix_lines(language, row));
    }
    let processes = report.g("processes").as_array();
    if !processes.is_empty() || ran("processes") {
        lines.extend([String::new(), format!("## {}", text(language, "headingProcesses", &[]))]);
        if processes.is_empty() { lines.push(text(language, "noProcesses", &[])); }
    }
    for row in processes {
        let via = if row.g("via").is_null() { String::new() } else { text(language, "processVia", &[("via", value(row.g("via")))]) };
        lines.push(text(language, "processLine", &[("pid", value(row.g("pid"))), ("phase", text(language, phase_key(row.g("phase").s()), &[])), ("via", via), ("age", value(row.g("ageSeconds"))), ("rss", value(row.g("rssMegabytes"))), ("cpu", value(row.g("cpuPercent"))), ("command", value(row.g("command")))]));
    }
    let repairs = report.g("repairs").as_array();
    if !repairs.is_empty() {
        lines.extend([String::new(), format!("## {}", text(language, "headingRepairs", &[]))]);
        for row in repairs {
            let key = match (row.g("status").s(), row.g("dryRun").as_bool() == Some(true)) { ("done", true) => "repairDry", ("done", false) => "repairDone", ("nothing", _) => "repairNothing", ("unavailable", _) => "repairUnavailable", ("cancelled", _) => "repairCancelled", _ => "repairFailed" };
            lines.push(text(language, key, &[("id", value(row.g("id"))), ("removed", value(row.g("removed"))), ("bytes", value(row.g("bytes"))), ("reason", row.g("reason").as_str().map_or_else(|| "n/a".to_owned(), str::to_owned))]));
        }
    }
    lines.extend([String::new(), format!("## {}", text(language, "headingProbes", &[]))]);
    for row in report.g("probes").as_array() {
        let reason = row.g("reason").as_str().filter(|reason| !reason.is_empty()).map_or_else(String::new, |reason| format!(": {reason}"));
        lines.push(text(language, "probeLine", &[("area", value(row.g("area"))), ("status", text(language, probe_key(row.g("status").s()), &[])), ("duration", value(row.g("durationMs"))), ("reason", reason)]));
    }
    lines
}

/// 🗞️ Renders the report in every requested language, one block after the other when two are requested.
pub fn format(report: &Json, languages: &[&str]) -> Vec<String> {
    languages.iter().enumerate().flat_map(|(index, language)| { let mut block = if index > 0 { vec![String::new(), String::new()] } else { Vec::new() }; block.extend(format_in(language, report)); block }).collect()
}
