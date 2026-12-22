//! 🔎️ Finds the first failure without collecting an output log's lines.

use super::{failure, number, policy, rows, text};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

fn matches(line: &str, pattern: &Value) -> bool {
    if pattern["starts"].as_str().is_some_and(|start| !line.starts_with(start)) { return false; }
    let mut at = 0;
    for fragment in rows(&pattern["contains"]) {
        let Some(found) = line[at..].find(text(fragment)) else { return false; };
        at += found + text(fragment).len();
    }
    !rows(&pattern["excludes"]).iter().any(|fragment| line.contains(text(fragment)))
}

fn capture(line: &str, task: &Value) -> Option<String> {
    let after = text(&task["after"]);
    let rest = &line[line.find(after)? + after.len()..];
    let rest = task["until"].as_str().and_then(|until| rest.find(until).map(|end| &rest[..end])).unwrap_or(rest).trim();
    (!rest.is_empty()).then(|| rest.to_owned())
}

fn applies(task: &Value, kind: &str) -> bool {
    rows(&task["kinds"]).iter().any(|row| text(row) == kind)
}

struct Scan {
    tasks: Vec<(&'static Value, Option<String>)>,
    patterns: &'static [Value],
    kind: Option<&'static str>,
    follow: bool,
    summary: String,
    limit: usize,
}

impl Scan {
    fn new() -> Self {
        let rules = failure();
        Self {
            tasks: rows(&rules["tasks"]).iter().map(|task| (task, None)).collect(),
            patterns: rows(&rules["patterns"]),
            kind: None, follow: false, summary: String::new(),
            limit: number(&rules["lineCharacters"]) as usize,
        }
    }

    fn line(&mut self, line: &str) -> bool {
        let first = self.kind.is_none();
        if first {
            for (rule, task) in &mut self.tasks {
                if rule["scope"] == "before" && matches(line, rule) {
                    if let Some(name) = capture(line, rule) { *task = Some(name); }
                }
            }
            let Some(pattern) = self.patterns.iter().find(|pattern| matches(line, pattern)) else { return false };
            self.kind = Some(text(&pattern["kind"]));
            self.follow = pattern["followLine"] == true;
            self.summary.extend(line.trim().chars().take(self.limit));
        } else if std::mem::take(&mut self.follow) {
            let remaining = self.limit.saturating_sub(self.summary.chars().count());
            self.summary.extend(std::iter::once(' ').chain(line.trim().chars()).take(remaining));
        }
        let kind = self.kind.expect("matched failure");
        for (rule, task) in &mut self.tasks {
            if task.is_none() && applies(rule, kind) && (rule["scope"] == "after" || first && rule["scope"] == "same")
                && matches(line, rule)
            {
                *task = capture(line, rule);
            }
        }
        if self.follow { return false; }
        for (rule, task) in self.tasks.iter().filter(|(rule, _)| applies(rule, kind)) {
            if task.is_some() { return true; }
            if rule["scope"] == "after" { return false; }
        }
        true
    }

    fn finish(self) -> Option<Value> {
        let kind = self.kind?;
        let task = self.tasks.into_iter().find_map(|(rule, task)| applies(rule, kind).then_some(task).flatten());
        Some(match task {
            Some(task) => json!({"kind":kind,"task":task,"line":self.summary}),
            None => json!({"kind":kind,"line":self.summary}),
        })
    }
}

fn read_failure(input: impl Read, log: bool, chunk: usize, maximum: u64) -> Option<Value> {
    let line_maximum = number(&policy()["failureLineMaximumBytes"]) as usize;
    let mut reader = BufReader::with_capacity(chunk, input.take(maximum));
    let mut scan = Scan::new();
    let mut bytes = Vec::new();
    let mut newline = false;
    loop {
        let part = reader.fill_buf().ok()?;
        if part.is_empty() {
            if !bytes.is_empty() || log && newline {
                scan.line(&String::from_utf8_lossy(&bytes));
            }
            break;
        }
        let end = part.iter().position(|byte| *byte == b'\n');
        let extent = end.unwrap_or(part.len());
        let keep = extent.min(line_maximum.saturating_sub(bytes.len()));
        bytes.extend_from_slice(&part[..keep]);
        newline = end.is_some();
        reader.consume(extent + newline as usize);
        if !newline { continue; }
        if !log && bytes.last() == Some(&b'\r') { bytes.pop(); }
        if scan.line(&String::from_utf8_lossy(&bytes)) { break; }
        bytes.clear();
    }
    scan.finish()
}

fn scan(input: impl Read, log: bool) -> Option<Value> {
    read_failure(input, log, number(&policy()["failureReadChunkBytes"]) as usize, number(&policy()["failureScanBytes"]))
}

/// 🩺️ Finds the first failure in a bounded captured output prefix without copying its rows.
pub fn first_failure_prefix(input: &[u8]) -> Option<Value> { scan(input, false) }

pub(super) fn output_failure(path: &Path) -> Option<Value> { scan(File::open(path).ok()?, true) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_streams_preserve_the_shared_wire_outcomes() {
        let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/failure-stream.json")).unwrap();
        for row in rows {
            let mut input = vec![b'x'; row["repeatLeadingBytes"].as_u64().unwrap_or(0) as usize];
            match row["text"].as_str() {
                Some(value) => input.extend_from_slice(value.as_bytes()),
                None => input.extend(serde_json::from_value::<Vec<u8>>(row["text"].clone()).unwrap()),
            }
            let maximum = row["maximumBytes"].as_u64().unwrap_or(input.len() as u64);
            for chunk in [1, 7, 65_536] {
                assert_eq!(
                    read_failure(input.as_slice(), row["mode"] == "file", chunk, maximum).unwrap_or(Value::Null),
                    row["expected"], "{} at chunk {chunk}", row["name"],
                );
            }
        }
    }
}
