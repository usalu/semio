//! 🔍️ Combines both read-only scanner verdicts from the authorized repository inputs.

use semio_framework_repo_tool_spawn_policy_raw as raw_law;
use super::{still_open, Options, RawFinding, RawReport, RawSite};
use super::super::{evidence::{self, Evidence}, registry::RegistryRules, scan, LedgerEntry, Runtime};
use std::collections::HashSet;
use std::io::{self, Write};

/// 📋️ The documents and ordered file listings consumed by the two source laws.
pub struct Request<'a> {
    pub direct_listing: &'a [u8],
    pub raw_listing: &'a [u8],
    pub registry: &'a serde_json::Value,
    pub ledger: &'a [LedgerEntry<'a>],
    pub allowlist: &'a raw_law::Allowlist,
    pub runtime: Runtime<'a>,
    pub options: Options,
}

pub(crate) fn paths(listing: &[u8]) -> Vec<String> {
    listing.split(|byte| *byte == 0).filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned()).collect()
}

fn raw_finding<'a>(finding: &'a raw_law::Finding<'a>) -> RawFinding<'a> {
    RawFinding { rule: finding.rule, path: finding.path, line: finding.line, program: finding.program, detail: &finding.detail }
}

/// ⚖️ Runs both law consultations and emits a report only with complete source custody.
pub fn consult(request: Request<'_>, evidence: &mut impl Evidence, output: impl Write, diagnostics: impl Write,
    cancelled: &dyn Fn() -> bool) -> io::Result<Option<i32>>
{
    still_open(cancelled)?;
    let interrupted = |_| io::Error::from(io::ErrorKind::Interrupted);
    let direct_paths = paths(request.direct_listing);
    let raw_paths = paths(request.raw_listing);
    let direct_authority = RegistryRules::from_document(request.registry);
    let raw_authority = raw_law::Registry::new(request.registry);
    let direct = scan::repository(direct_paths.iter().map(String::as_str), |path| evidence.source(path),
        &direct_authority, request.runtime, cancelled).map_err(interrupted)?;
    let raw = raw_law::scan::repository(raw_paths.iter().map(String::as_str), |path| evidence.source(path),
        &raw_authority, request.allowlist, cancelled).map_err(|_| io::ErrorKind::Interrupted)?;
    let direct_files: HashSet<_> = direct_paths.iter().map(String::as_str).collect();
    let raw_files: HashSet<_> = raw_paths.iter().map(String::as_str).collect();
    let problems = evidence::problems(request.registry, &direct_files, evidence, cancelled).map_err(interrupted)?;
    let direct = direct.consult(request.ledger, problems, &direct_authority, cancelled).map_err(interrupted)?;
    let verdict = raw.judge(&raw_authority, request.allowlist, cancelled).map_err(|_| io::ErrorKind::Interrupted)?;
    let problems = raw_law::allowlist_problems(&raw_files, request.allowlist, cancelled).map_err(|_| io::ErrorKind::Interrupted)?;
    if !evidence.complete() {
        return Ok(None);
    }
    let raw_rows: Vec<_> = verdict.rows.iter().map(|row| RawSite {
        disposition: &row.disposition, path: row.site.path, line: row.site.line, callee: row.site.callee,
        form: row.site.form.name(), program: row.site.program,
    }).collect();
    let raw_findings: Vec<_> = verdict.findings.iter().map(raw_finding).collect();
    let raw_problems: Vec<_> = problems.iter().map(raw_finding).collect();
    let raw_report = RawReport { scanned: raw.scanned, rows: &raw_rows, findings: &raw_findings,
        problems: &raw_problems, stale: &verdict.stale };
    super::write(&direct, &raw_report, request.options, output, diagnostics, cancelled).map(Some)
}
