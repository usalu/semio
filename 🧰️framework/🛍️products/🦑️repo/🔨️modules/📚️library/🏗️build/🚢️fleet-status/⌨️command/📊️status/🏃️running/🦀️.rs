//! 🏃️ The remote operations running on this machine, as the lines `repo fleet status` appends to its summary.
//!
//! @see ../../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/📋️registry/🟦️.ts

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use std::path::Path;

const DIRECTORY: [&str; 4] = [".cache", "f", "remote-operations", "requests"];
const MAXIMUM_AGE_MILLISECONDS: f64 = 172_800.0 * 1000.0;

fn valid(row: &Json) -> bool {
    let nonce = row.at("nonce").text();
    let whole = |key: &str, minimum: f64| row.at(key).is_number() && row.at(key).num().fract() == 0.0 && row.at(key).num() >= minimum;
    let progress = row.at("progress");
    let known = row.entries().iter().all(|(key, _)| ["version", "nonce", "operation", "worker", "startedAtMilliseconds", "requesterPid", "progress"].contains(&key.as_str()));
    let fine = progress.is_null() || progress.entries().iter().all(|(key, _)| ["done", "total", "ratePerMinute", "etaSeconds"].contains(&key.as_str()))
        && ["done", "total", "ratePerMinute", "etaSeconds"].iter().all(|key| progress.is_defined(key))
        && progress.at("done").is_number() && progress.at("done").num() >= 0.0 && progress.at("done").num().fract() == 0.0
        && (progress.at("total").is_null() || progress.at("total").is_number() && progress.at("total").num() >= 0.0 && progress.at("total").num().fract() == 0.0)
        && (progress.at("ratePerMinute").is_null() || progress.at("ratePerMinute").is_number() && progress.at("ratePerMinute").num() >= 0.0)
        && (progress.at("etaSeconds").is_null() || progress.at("etaSeconds").is_number() && progress.at("etaSeconds").num() >= 0.0 && progress.at("etaSeconds").num().fract() == 0.0);
    known && row.at("version").num() == 1.0 && nonce.len() == 32 && nonce.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && !row.at("operation").text().is_empty() && !row.at("worker").text().is_empty() && whole("startedAtMilliseconds", 0.0) && whole("requesterPid", 1.0) && fine
}

fn line(language: &str, row: &Json, now: f64) -> String {
    let minutes = ((now - row.at("startedAtMilliseconds").num()) / 60_000.0 + 0.5).floor().max(0.0) as i64;
    let progress = row.at("progress");
    let tail = if progress.is_null() { String::new() } else {
        let total = if progress.at("total").is_null() { String::new() } else { format!("/{}", progress.at("total").show()) };
        let eta = if progress.at("etaSeconds").is_null() { String::new() } else { format!("{}{} min", if language == "en" { ", eta " } else { ", Rest " }, (progress.at("etaSeconds").num() / 60.0).ceil() as i64) };
        format!(" {}{total}{eta}", progress.at("done").show())
    };
    format!("{}  {}  {minutes} min{tail}", row.at("worker").text(), row.at("operation").text())
}

/// 🏃️ The lines of the running remote operations (valid records of live requesters younger than the policy age), oldest first; none when nothing runs.
pub fn lines(root: &Path, language: &str, now: u64) -> Vec<String> {
    let mut directory = root.to_path_buf();
    for part in DIRECTORY { directory.push(part); }
    let Ok(entries) = std::fs::read_dir(&directory) else { return Vec::new() };
    let mut rows: Vec<Json> = entries.filter_map(Result::ok).filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
        .filter_map(|entry| Json::parse(&std::fs::read_to_string(entry.path()).ok()?))
        .filter(|row| valid(row) && semio_framework_agent_sessions::alive(row.at("requesterPid").num() as u64) && (now as f64) - row.at("startedAtMilliseconds").num() < MAXIMUM_AGE_MILLISECONDS)
        .collect();
    if rows.is_empty() { return Vec::new(); }
    rows.sort_by(|left, right| left.at("startedAtMilliseconds").num().total_cmp(&right.at("startedAtMilliseconds").num()));
    let mut out = vec![if language == "en" { "Remote operations running:" } else { "Laufende entfernte Operationen:" }.to_owned()];
    out.extend(rows.iter().map(|row| format!("  {}", line(language, row, now as f64))));
    out
}
