//! 🧾️ Renders the public combined read-only verification from the two observed reports.

#[path = "../../🚷️raw-process-spawn/🦀️.rs"]
pub mod raw_law;
pub mod checkout;
mod read_only;
pub use read_only::{consult, Request};
pub(crate) use read_only::paths;

use super::{Finding, Report, Summary};
use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::Hash;
use std::io::{self, Write};

/// 🚦️ Read-only output and stale-row status flags.
#[derive(Clone, Copy, Default)]
pub struct Options {
    pub json: bool,
    pub report: bool,
    pub strict: bool,
    pub sites: bool,
}

impl Options {
    /// 🛑️ Claims only the read-only flags covered by the native consultation.
    pub fn read_only(arguments: &[String]) -> Option<Self> {
        let mut options = Self::default();
        for argument in arguments {
            match argument.as_str() {
                "--json" => options.json = true,
                "--report" => options.report = true,
                "--strict" => options.strict = true,
                "--sites" => options.sites = true,
                _ => return None,
            }
        }
        Some(options)
    }
}

/// 📍️ One production process start with its verdict.
pub struct RawSite<'a> {
    pub disposition: &'a str,
    pub path: &'a str,
    pub line: usize,
    pub callee: &'a str,
    pub form: &'a str,
    pub program: &'a str,
}

/// 🛑️ A finding or a document problem from the raw process law.
#[derive(Serialize)]
pub struct RawFinding<'a> {
    pub rule: &'a str,
    pub path: &'a str,
    pub line: usize,
    pub program: &'a str,
    pub detail: &'a str,
}

/// 📋️ The raw process law's reported facts before rendering.
#[derive(Default)]
pub struct RawReport<'a> {
    pub scanned: usize,
    pub rows: &'a [RawSite<'a>],
    pub findings: &'a [RawFinding<'a>],
    pub problems: &'a [RawFinding<'a>],
    pub stale: &'a [String],
}

struct OrderedCounts<'a>(&'a [(&'a str, usize)]);

impl Serialize for OrderedCounts<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, count) in self.0 {
            map.serialize_entry(name, count)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct RawJson<'a> {
    scanned: usize,
    sites: usize,
    dispositions: OrderedCounts<'a>,
    findings: &'a [RawFinding<'a>],
    problems: &'a [RawFinding<'a>],
    stale: &'a [String],
}

#[derive(Serialize)]
struct CombinedJson<'a> {
    scanned: usize,
    offenders: &'a Summary<'a>,
    findings: &'a [Finding<'a>],
    stale: &'a [String],
    #[serde(rename = "rawProcessSpawn")]
    raw: RawJson<'a>,
}

fn counts<K: Clone + Eq + Hash>(rows: impl IntoIterator<Item = (K, usize)>) -> Vec<(K, usize)> {
    let mut keys = HashMap::new();
    let mut totals: Vec<(K, usize)> = Vec::new();
    for (name, count) in rows {
        let at = *keys.entry(name.clone()).or_insert_with(|| {
            let at = totals.len();
            totals.push((name, 0));
            at
        });
        totals[at].1 += count;
    }
    totals
}

fn still_open(cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    super::ensure_open(cancelled).map_err(|_| io::Error::from(io::ErrorKind::Interrupted))
}

fn status(findings: usize, stale: usize, strict: bool) -> i32 {
    i32::from(findings != 0 || strict && stale != 0)
}

/// 📤️ Writes the combined public document or text with diagnostics on their original stream.
pub fn write(direct: &Report<'_>, raw: &RawReport<'_>, options: Options, mut output: impl Write, mut diagnostics: impl Write, cancelled: &dyn Fn() -> bool) -> io::Result<i32> {
    still_open(cancelled)?;
    let mut dispositions = counts(raw.rows.iter().map(|row| (row.disposition, 1)));
    let direct_count = direct.findings.len();
    let raw_count = raw.findings.len() + raw.problems.len();
    let direct_status = status(direct_count, direct.stale.len(), options.strict);
    let raw_status = status(raw_count, raw.stale.len(), options.strict);
    if options.json {
        let report = CombinedJson {
            scanned: direct.scanned,
            offenders: &direct.offenders,
            findings: &direct.findings,
            stale: &direct.stale,
            raw: RawJson { scanned: raw.scanned, sites: raw.rows.len(), dispositions: OrderedCounts(&dispositions), findings: raw.findings, problems: raw.problems, stale: raw.stale },
        };
        let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
        report.serialize(&mut serde_json::Serializer::with_formatter(&mut output, formatter))?;
        writeln!(output)?;
        return Ok(direct_status.max(raw_status));
    }
    write_direct(direct, options, &mut output, &mut diagnostics, cancelled)?;
    still_open(cancelled)?;
    writeln!(output, "[verify raw-process-spawn] scanned {} files; {} production process starts.", raw.scanned, raw.rows.len())?;
    dispositions.sort_by_key(|(_, count)| Reverse(*count));
    for (name, count) in dispositions {
        writeln!(output, "  {count:>5} {name}")?;
    }
    if options.sites {
        for row in raw.rows {
            still_open(cancelled)?;
            writeln!(output, "{}\t{}\t{}\t{}\t{}\t{}", row.disposition, row.path, row.line, row.callee, row.form, row.program)?;
        }
    }
    if options.report {
        return Ok(0);
    }
    for finding in raw.findings.iter().chain(raw.problems) {
        still_open(cancelled)?;
        write!(diagnostics, "raw-process-spawn\t{}\t{}", finding.rule, finding.path)?;
        if finding.line > 0 {
            write!(diagnostics, ":{}", finding.line)?;
        }
        writeln!(diagnostics, "\t{}\t{}", finding.program, finding.detail)?;
    }
    for row in raw.stale.iter().take(20) {
        writeln!(output, "[verify raw-process-spawn] stale allowlist row {row}")?;
    }
    if !raw.stale.is_empty() {
        writeln!(output, "[verify raw-process-spawn] {} stale allowlist row(s): remove the rows the code no longer needs.", raw.stale.len())?;
    }
    if raw_count != 0 {
        writeln!(output, "[verify raw-process-spawn] {raw_count} finding(s).")?;
    } else if raw_status == 0 {
        writeln!(output, "[verify raw-process-spawn] passed.")?;
    }
    Ok(direct_status.max(raw_status))
}

fn write_direct(direct: &Report<'_>, options: Options, output: &mut impl Write, diagnostics: &mut impl Write, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let entries = &direct.offenders.entries;
    writeln!(output, "[verify tool-spawns] scanned {} files; offenders {} in {} files.", direct.scanned, entries.iter().map(|row| row.count).sum::<usize>(), entries.len())?;
    let mut totals = counts(entries.iter().map(|row| (format!("{} {}", row.tool, row.scope.name()), row.count)));
    totals.sort_by_key(|(_, count)| Reverse(*count));
    for (name, count) in totals {
        writeln!(output, "  {count:>5} {name}")?;
    }
    for row in &direct.offenders.declared {
        writeln!(output, "  {:>5} {} {} declared in manifests (reported only)", row.count, row.tool, row.scope.name())?;
    }
    if options.report {
        return Ok(());
    }
    for finding in &direct.findings {
        still_open(cancelled)?;
        writeln!(diagnostics, "[verify tool-spawns] {} {} {}: {}", finding.rule.name(), finding.path, finding.tool, finding.detail)?;
    }
    for row in direct.stale.iter().take(20) {
        writeln!(output, "[verify tool-spawns] stale ledger row {row}")?;
    }
    if !direct.stale.is_empty() {
        writeln!(output, "[verify tool-spawns] {} stale ledger rows: run repo verify tool-spawns --prune.", direct.stale.len())?;
    }
    if !direct.findings.is_empty() {
        writeln!(output, "[verify tool-spawns] {} finding(s).", direct.findings.len())?;
    } else if status(0, direct.stale.len(), options.strict) == 0 {
        writeln!(output, "[verify tool-spawns] passed.")?;
    }
    Ok(())
}
