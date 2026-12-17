//! ⚖️ Registered tool spawn observations, ledger verdicts and the combined read-only report.

#[path = "⌨️command/🦀️.rs"]
pub mod command;
pub mod ecma;
pub mod evidence;
pub mod go;
pub mod manifest;
pub(crate) mod mutation;
#[path = "../spawn_utf16.rs"]
mod utf16;
#[path = "../go_spawn_source.rs"]
mod go_source;
#[path = "../python_spawn_source.rs"]
mod python_source;
#[path = "../ecma_spawn_source.rs"]
mod ecma_source;
pub mod python;
pub mod registry;
pub mod rust;
pub mod scan;
pub mod shell;
#[path = "../spawn_text.rs"]
mod source_text;
use source_text::whitespace;

use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;

/// 🧭️ Production or test custody as classified by the source scanner.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    Prod,
    Test,
}
impl Scope {
    fn name(self) -> &'static str {
        match self {
            Self::Prod => "prod",
            Self::Test => "test",
        }
    }
}

/// 🛠️ How a known tool appears in the source.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Spawn,
    Shell,
    Declared,
}

impl Form {
    fn name(self) -> &'static str {
        match self {
            Self::Spawn => "spawn",
            Self::Shell => "shell",
            Self::Declared => "declared",
        }
    }
}

/// 🏷️ Runtime names used to recognize the host executable and its Repo invocation.
#[derive(Clone, Copy)]
pub struct Runtime<'a> {
    pub executable: &'a str,
    pub commands: &'a [&'a str],
}

/// 📍️ An observed spawn with source details for differential tests.
#[derive(Debug, Serialize)]
pub struct Spawn<'a> {
    pub path: &'a str,
    pub line: usize,
    pub callee: Cow<'a, str>,
    pub form: Form,
    pub tool: &'a str,
    pub argument: String,
    pub scope: Scope,
}

impl<'a> Spawn<'a> {
    /// 🧮️ Supplies the narrower observation consumed by ledger consultation.
    pub fn site(&self) -> Site<'a> {
        Site { path: self.path, tool: Some(self.tool), form: self.form, scope: self.scope }
    }
}

/// 📍️ One source observation reported by the registered-tool scanner.
#[derive(Debug, Deserialize)]
pub struct Site<'a> {
    pub path: &'a str,
    pub tool: Option<&'a str>,
    pub form: Form,
    pub scope: Scope,
}

/// 📞️ A literal call of the registered tool interface.
#[derive(Debug, Deserialize)]
pub struct Call<'a> {
    pub path: &'a str,
    pub line: usize,
    pub callee: &'a str,
    pub tool: &'a str,
}

/// 🧾️ One authored test allowance in the ledger's original order.
#[derive(Debug, Deserialize)]
pub struct LedgerEntry<'a> {
    pub path: &'a str,
    pub tool: &'a str,
    pub form: Form,
    pub count: usize,
}

/// 🧰️ Registry decisions for one registered tool and repository path.
pub struct Access {
    pub raw_spawn: bool,
    pub caller: bool,
}

/// 🔌️ Receives the native registry's scope and caller decisions at the observation boundary.
pub trait Registry {
    fn access(&self, tool: &str, path: &str) -> Option<Access>;
}

/// 📚️ The observed registered commands before document and ledger checks.
#[derive(Debug, Default, Serialize)]
pub struct Summary<'a> {
    pub entries: Vec<Entry<'a>>,
    pub declared: Vec<Declared<'a>>,
}

/// 🧮️ Counts one offender per path, tool, form and source scope.
#[derive(Debug, Serialize)]
pub struct Entry<'a> {
    pub path: &'a str,
    pub tool: &'a str,
    pub form: Form,
    pub scope: Scope,
    pub count: usize,
}

/// 📑️ A manifest command count that the verifier reports without judging.
#[derive(Debug, Serialize)]
pub struct Declared<'a> {
    pub tool: &'a str,
    pub scope: Scope,
    pub count: usize,
}

/// 🚧️ The rule behind one registered-tool finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    RawSpawn,
    CallerNotAllowed,
    UnknownTool,
    Registry,
}

impl Rule {
    fn name(self) -> &'static str {
        match self {
            Self::RawSpawn => "raw-spawn",
            Self::CallerNotAllowed => "caller-not-allowed",
            Self::UnknownTool => "unknown-tool",
            Self::Registry => "registry",
        }
    }
}

/// 🔎️ A registered-tool violation with a report-ready explanation.
#[derive(Debug, Serialize)]
pub struct Finding<'a> {
    pub rule: Rule,
    pub path: &'a str,
    pub tool: &'a str,
    pub detail: String,
}

/// 📊️ The structured registered-tool half of the combined report.
#[derive(Debug, Default, Serialize)]
pub struct Report<'a> {
    pub scanned: usize,
    pub offenders: Summary<'a>,
    pub findings: Vec<Finding<'a>>,
    pub stale: Vec<String>,
}

/// ⛔️ Observation or consultation stopped before a complete report could be returned.
#[derive(Debug)]
pub struct Cancelled;

fn ensure_open(cancelled: &dyn Fn() -> bool) -> Result<(), Cancelled> {
    if cancelled() {
        Err(Cancelled)
    } else {
        Ok(())
    }
}

fn utf16_order(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn excerpt(text: &str, units: usize) -> String {
    char::decode_utf16(text.encode_utf16().take(units)).map(|part| part.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
}

fn classify<'a>(registry: &registry::RegistryRules<'a>, runtime: &Runtime<'_>, command: &str, next: Option<&str>) -> Option<&'a str> {
    let (tool, primary) = registry.command(command)?;
    if next == Some("repo") && runtime.commands.contains(&primary) {
        return registry.command("repo").map(|(repo, _)| repo);
    }
    Some(tool)
}

/// 🧮️ Groups observed sites in the public report's key order.
pub fn summarize<'a>(sites: &[Site<'a>], registry: &dyn Registry, cancelled: &dyn Fn() -> bool) -> Result<Summary<'a>, Cancelled> {
    let mut groups = HashMap::new();
    let mut declared = HashMap::new();
    let mut summary = Summary::default();
    ensure_open(cancelled)?;
    for site in sites {
        ensure_open(cancelled)?;
        let Some(tool) = site.tool else { continue };
        let Some(access) = registry.access(tool, site.path) else { continue };
        if site.form == Form::Declared {
            *declared.entry((tool, site.scope)).or_default() += 1;
        } else if !access.raw_spawn {
            let at = *groups.entry((site.path, tool, site.form, site.scope)).or_insert_with(|| {
                let at = summary.entries.len();
                summary.entries.push(Entry { path: site.path, tool, form: site.form, scope: site.scope, count: 0 });
                at
            });
            summary.entries[at].count += 1;
        }
    }
    summary.entries.sort_by(|a, b| utf16_order(a.path, b.path).then_with(|| utf16_order(a.tool, b.tool)).then_with(|| a.form.name().cmp(b.form.name())));
    summary.declared = declared.into_iter().map(|((tool, scope), count)| Declared { tool, scope, count }).collect();
    summary.declared.sort_by(|a, b| utf16_order(a.tool, b.tool).then_with(|| a.scope.cmp(&b.scope)));
    Ok(summary)
}

/// ⚖️ Applies the test ledger and caller policy and appends the filesystem registry checks.
pub fn consult<'a>(scanned: usize, sites: &[Site<'a>], calls: &[Call<'a>], ledger: &[LedgerEntry<'_>], registry_problems: Vec<Finding<'a>>, registry: &dyn Registry, cancelled: &dyn Fn() -> bool) -> Result<Report<'a>, Cancelled> {
    let offenders = summarize(sites, registry, cancelled)?;
    let tolerated: HashMap<_, _> = ledger.iter().map(|row| ((row.path, row.tool, row.form), row.count)).collect();
    let mut seen = HashMap::new();
    let mut findings = Vec::new();
    for row in &offenders.entries {
        ensure_open(cancelled)?;
        let key = (row.path, row.tool, row.form);
        let allowed = if row.scope == Scope::Test {
            seen.insert(key, row.count);
            tolerated.get(&key).copied().unwrap_or(0)
        } else {
            0
        };
        if row.count > allowed {
            let form = row.form.name();
            let overflow = row.count - allowed;
            let name = row.tool;
            let mut detail = format!("{overflow} {form} of {name} outside its adapter");
            if row.scope == Scope::Test {
                detail.push_str(&format!(" ({allowed} ledgered)"));
            }
            findings.push(Finding { rule: Rule::RawSpawn, path: row.path, tool: row.tool, detail });
        }
    }
    let mut stale = Vec::new();
    for row in ledger {
        ensure_open(cancelled)?;
        let count = seen.get(&(row.path, row.tool, row.form)).copied().unwrap_or(0);
        if count < row.count {
            stale.push(format!("{} {} {} {count}/{}", row.path, row.tool, row.form.name(), row.count));
        }
    }
    for call in calls {
        ensure_open(cancelled)?;
        let Call { path, line, callee, tool } = *call;
        let (rule, detail) = match registry.access(tool, path) {
            None => (Rule::UnknownTool, format!("line {line}: {callee}(\"{tool}\") names no registered tool")),
            Some(access) if !access.caller => (Rule::CallerNotAllowed, format!("line {line}: {path} is not an allowed caller of {tool}")),
            Some(_) => continue,
        };
        findings.push(Finding { rule, path, tool, detail });
    }
    ensure_open(cancelled)?;
    findings.extend(registry_problems);
    Ok(Report { scanned, offenders, findings, stale })
}
