//! 🧾️ Bounded repository scan and public report for the direct tool declarations law.

use super::{CommandError, document::{Document, DocumentError, Rules}};
use serde::Serialize;
use std::io::{self, Read, Write};
use std::path::{Component, Path};

const MAX_SOURCE_BYTES: u64 = 8_000_000;
pub const AUTHORED: &str = include_str!("../🔣️.json");
pub const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

/// 🚧️ Conditions that prevent returning a complete repository scan.
#[derive(Debug)]
pub enum ScanError {
    EmptyScope,
    Documents(DocumentError),
    Scope(io::Error),
}

impl From<DocumentError> for ScanError {
    fn from(value: DocumentError) -> Self {
        Self::Documents(value)
    }
}

/// 📍️ One enforced declaration with its source location and rendered excerpt.
#[derive(Serialize)]
struct Finding<'a> {
    path: String,
    line: usize,
    tool: &'a str,
    word: String,
    command: String,
    kind: &'a str,
    context: &'static str,
    allowed: Option<()>,
}

/// 📊️ The completed verification report in repository listing order.
#[derive(Default, Serialize)]
pub struct Report<'a> {
    scanned: usize,
    findings: Vec<Finding<'a>>,
    allowed: usize,
}

fn excerpt(command: &str) -> String {
    let source = command.trim_matches(|ch: char| (ch.is_whitespace() && ch != '\u{85}') || ch == '\u{feff}');
    let chars = source.encode_utf16().take(160);
    char::decode_utf16(chars).map(|part| part.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
}

fn source(root: &Path, path: &Path) -> Option<String> {
    if path.components().any(|component| !matches!(component, Component::Normal(_))) {
        return None;
    }
    let full = root.join(path).canonicalize().ok()?;
    if !full.starts_with(root) {
        return None;
    }
    let facts = full.metadata().ok()?;
    if !facts.is_file() || facts.len() > MAX_SOURCE_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(full).ok()?.take(MAX_SOURCE_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return None;
    }
    let text = std::str::from_utf8(&bytes).ok()?;
    Some(text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n"))
}

/// 📥️ Decodes the authored rules consumed by this native gate.
pub fn authored_document() -> Result<Document, DocumentError> {
    Document::parse(AUTHORED)
}

/// 🔎 Scans tracked and nonignored untracked paths in the order received.
pub fn scan<'a>(
    root: &Path,
    listing: &[u8],
    rules: &Rules<'a>,
    cancelled: &dyn Fn() -> bool,
    mut progress: impl FnMut(),
) -> Result<Report<'a>, ScanError> {
    let root = root.canonicalize().map_err(ScanError::Scope)?;
    let mut paths = listing.split(|byte| *byte == 0).filter(|path| !path.is_empty()).peekable();
    if paths.peek().is_none() {
        return Err(ScanError::EmptyScope);
    }
    let mut report = Report::default();
    for path in paths {
        if cancelled() {
            return Err(DocumentError::Command(CommandError::Cancelled).into());
        }
        progress();
        let path = String::from_utf8_lossy(path);
        if rules.policy.excluded(&path).is_some() {
            continue;
        }
        let Some(kind) = rules.policy.kind(&path) else { continue };
        let Some(text) = source(&root, Path::new(&*path)) else { continue };
        report.scanned += 1;
        for row in rules.extract(&path, &text, cancelled)? {
            for invocation in rules.policy.commands(&row.command, cancelled).map_err(DocumentError::Command)? {
                if !invocation.enforced {
                    continue;
                }
                if rules.policy.allowed(&path, invocation.tool, row.context).is_some() {
                    report.allowed += 1;
                } else {
                    report.findings.push(Finding {
                        path: path.to_string(), line: row.line, tool: invocation.tool, word: invocation.word,
                        command: excerpt(&row.command), kind, context: row.context, allowed: None,
                    });
                }
            }
        }
    }
    Ok(report)
}

impl Report<'_> {
    /// 📤️ Writes the existing JSON or localized text contract and returns its status.
    pub fn write(&self, mut out: impl Write, language: &str, json: bool, report_only: bool) -> io::Result<i32> {
        if json {
            let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
            self.serialize(&mut serde_json::Serializer::with_formatter(&mut out, formatter))?;
            writeln!(out)?;
            return Ok(i32::from(!self.findings.is_empty()));
        }
        for finding in &self.findings {
            writeln!(out, "{}:{}: {} ({}, {}) {}", finding.path, finding.line, finding.tool,
                finding.kind, finding.context, finding.command)?;
        }
        let count = self.findings.len();
        if count == 0 {
            let (scanned, allowed) = (self.scanned, self.allowed);
            if language == "de" {
                writeln!(out, "[verify tool-declarations] bestanden: {scanned} Dateien gelesen, {allowed} erlaubt.")?;
            } else {
                writeln!(out, "[verify tool-declarations] passed: {scanned} files read, {allowed} allowed.")?;
            }
        } else if language == "de" {
            writeln!(out, "[verify tool-declarations] {count} direkte(r) Werkzeugaufruf(e): rufe stattdessen \x60repo ...\x60 auf.")?;
        } else {
            writeln!(out, "[verify tool-declarations] {count} direct tool invocation(s): call \x60repo ...\x60 instead.")?;
        }
        Ok(i32::from(count > 0 && !report_only))
    }
}
