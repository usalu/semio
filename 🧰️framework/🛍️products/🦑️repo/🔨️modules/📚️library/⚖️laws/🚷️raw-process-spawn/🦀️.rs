//! ⚖️ Read-only verdicts for the raw-process-spawn law.

#[path = "../registry_glob.rs"]
mod glob;
use glob::{matches_path, TOOLS_MODULE};
#[path = "../spawn_text.rs"]
mod source_text;
use source_text::{literal, whitespace};
#[path = "../rust_spawn_source.rs"]
mod rust_source;
pub mod rust;
pub mod go;
pub mod python;
pub mod ecma;
pub mod scan;
#[path = "../spawn_utf16.rs"]
mod utf16;
#[path = "../go_spawn_source.rs"]
mod go_source;
#[path = "../python_spawn_source.rs"]
mod python_source;
#[path = "../ecma_spawn_source.rs"]
mod ecma_source;
/// 🧬️ The authored JSON Schema of the raw process-spawn allowlist.
pub const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 📒️ The authored allowlist of reviewed raw process-spawn sites.
pub const AUTHORED: &str = include_str!("📒️allowlist/🔣️.json");
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// 🌐️ Source languages covered by raw process observations.
#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language { Ts, Rust, Go, Python }

/// 🚦️ The process boundary used by an observation.
#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Form { Spawn, Shell, Funnel }

impl Form {
    pub fn name(self) -> &'static str {
        match self { Self::Spawn => "spawn", Self::Shell => "shell", Self::Funnel => "funnel" }
    }
}

/// 🧭️ Production and test authority of a source position.
#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope { Prod, Test }

/// 🚀️ One observed process start with its source location and program.
#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct Site<'a> {
    pub path: &'a str,
    pub line: usize,
    pub language: Language,
    pub callee: &'a str,
    pub form: Form,
    pub program: &'a str,
    pub scope: Scope,
}

/// 🚀️ A process observation with a program resolved from source.
#[derive(serde::Serialize)]
pub struct Observation<'a> {
    path: &'a str,
    line: usize,
    language: Language,
    callee: &'a str,
    form: Form,
    program: String,
    scope: Scope,
}

impl Observation<'_> {
    /// 📍️ Borrows the observation for raw process policy consultation.
    pub fn site(&self) -> Site<'_> {
        Site { path: self.path, line: self.line, language: self.language, callee: self.callee,
            form: self.form, program: &self.program, scope: self.scope }
    }
}

#[derive(Deserialize)]
struct Reason { en: String, de: String }

#[derive(Deserialize)]
struct Interface { glob: String, reason: Reason }

#[derive(Deserialize)]
struct Exception {
    path: String,
    program: String,
    count: u64,
    #[serde(rename = "class")]
    category: String,
    reason: Reason,
}

#[derive(Deserialize)]
struct Funnel { name: String, language: Language, argument: usize }

#[derive(Deserialize)]
struct Primitive { name: String, language: Language, shape: String, imported: Option<bool> }

/// 📒️ Validated allowlist fields required by the read-only verdict.
#[derive(Deserialize)]
pub struct Allowlist {
    roots: Vec<String>,
    interfaces: Vec<Interface>,
    exceptions: Vec<Exception>,
    #[serde(rename = "commandFunnels")]
    funnels: Vec<Funnel>,
    #[serde(rename = "extraCallees")]
    extra_callees: Vec<Primitive>,
    #[serde(rename = "processModules")]
    process_modules: Vec<String>,
}

impl Allowlist {
    /// 📂️ Supplies the authored Git pathspec in document order.
    pub fn roots(&self) -> &[String] { &self.roots }
}


fn values(document: &Value) -> impl Iterator<Item = &Value> {
    document.as_array().into_iter().flatten()
}

fn words(document: &Value) -> impl Iterator<Item = &str> {
    values(document).filter_map(Value::as_str)
}

/// 🧰️ Registered commands and interface paths read from the validated tool registry.
pub struct Registry<'a> {
    owners: HashMap<&'a str, usize>,
    adapters: Vec<Vec<&'a str>>,
    interfaces: Vec<&'a str>,
    scan: &'a Value,
}

impl<'a> Registry<'a> {
    /// 📖️ Projects process ownership and interface paths from an authored registry document.
    pub fn new(document: &'a Value) -> Self {
        let mut owners = HashMap::new();
        let mut adapters = Vec::new();
        let mut interfaces = vec![TOOLS_MODULE];
        for (index, tool) in values(&document["tools"]).enumerate() {
            owners.extend(words(&tool["commands"]).map(|command| (command, index)));
            let mut paths: Vec<_> = words(&tool["adapterScope"]).chain(tool["adapter"].as_str())
                .chain(tool["provision"]["installer"].as_str()).collect();
            interfaces.extend_from_slice(&paths);
            paths.push(TOOLS_MODULE);
            adapters.push(paths);
        }
        interfaces.extend(values(&document["funnels"]).filter_map(|row| row["path"].as_str()));
        Self { owners, adapters, interfaces, scan: &document["scan"] }
    }
}

fn scope(path: &str, registry: &Registry<'_>) -> Scope {
    let test_suffix = path.rsplit_once('.').is_some_and(|(stem, ext)| !ext.is_empty()
        && ext.bytes().all(|byte| byte.is_ascii_lowercase()) && (stem.ends_with(".test") || stem.ends_with(".spec")));
    if test_suffix || path.ends_with("_test.go")
        || path.split('/').any(|part| words(&registry.scan["testSegments"]).any(|segment| part == segment))
    { Scope::Test } else { Scope::Prod }
}

fn resolve<'a>(expression: &str, registry: &Registry<'_>, alias: impl FnOnce(&str) -> Result<Option<std::borrow::Cow<'a, str>>, Cancelled>) -> Result<String, Cancelled> {
    let expression = expression.trim_matches(whitespace);
    let expression = expression.strip_prefix('&').unwrap_or(expression);
    let expression = [".to_string()", ".as_str()", ".into()"].iter()
        .find_map(|suffix| expression.strip_suffix(suffix)).unwrap_or(expression);
    let self_expression = |expression| words(&registry.scan["selfExpressions"]).any(|word| word == expression);
    if let Some(program) = literal(expression.trim_matches(whitespace)) {
        return Ok(program.to_owned());
    }
    if self_expression(expression) {
        return Ok("<self>".to_owned());
    }
    let mut name = expression.bytes();
    if !name.next().is_some_and(|first| first.is_ascii_alphabetic() || matches!(first, b'_' | b'$'))
        || !name.all(|part| part.is_ascii_alphanumeric() || matches!(part, b'_' | b'$'))
    {
        return Ok("<dynamic>".to_owned());
    }
    let Some(right) = alias(expression)? else { return Ok("<dynamic>".to_owned()) };
    let right = right.trim_matches(whitespace);
    if self_expression(right) {
        return Ok("<self>".to_owned());
    }
    let cast = right.strip_suffix("const").filter(|prefix| prefix.ends_with(whitespace))
        .and_then(|prefix| prefix.trim_end_matches(whitespace).strip_suffix("as"));
    let right = cast
        .filter(|prefix| prefix.chars().next_back().is_some_and(whitespace))
        .map_or(right, |prefix| prefix.trim_end_matches(whitespace));
    Ok(literal(right.trim_end_matches([';', ',', ' '])).unwrap_or("<dynamic>").to_owned())
}

fn program_name(program: &str) -> &str {
    let name = program.rsplit(['/', '\\']).next().unwrap_or_default();
    name.rsplit_once('.').filter(|(_, suffix)| ["exe", "cmd", "bat"].iter().any(|ending| ending.eq_ignore_ascii_case(suffix))).map_or(name, |(stem, _)| stem)
}

/// 🧾️ A production observation and the rule that accounted for it.
#[derive(Serialize)]
pub struct Row<'a> {
    #[serde(flatten)]
    pub site: Site<'a>,
    pub disposition: String,
}

/// 🚩️ A raw-process policy violation.
#[derive(Serialize)]
pub struct Finding<'a> {
    pub rule: &'static str,
    pub path: &'a str,
    pub line: usize,
    pub program: &'a str,
    pub detail: String,
}

/// 📊️ Ordered raw-process rows, findings, and unused exception counts.
#[derive(Serialize)]
pub struct Verdict<'a> {
    pub rows: Vec<Row<'a>>,
    pub findings: Vec<Finding<'a>>,
    pub stale: Vec<String>,
}

/// ⛔️ The raw-process consultation was cancelled.
#[derive(Debug)]
pub struct Cancelled;

fn ensure_open(cancelled: &dyn Fn() -> bool) -> Result<(), Cancelled> {
    if cancelled() { Err(Cancelled) } else { Ok(()) }
}

struct Budget<'a> { count: u64, remaining: u64, category: &'a str }

fn disposition(site: Site<'_>, registry: &Registry<'_>, allowlist: &Allowlist) -> Result<&'static str, &'static str> {
    let literal = !matches!(site.program, "<self>" | "<dynamic>");
    let owner = literal.then(|| registry.owners.get(program_name(site.program))).flatten();
    match (literal, owner, site.form) {
        (true, None, _) => Err("unregistered-command"),
        (_, _, Form::Funnel) => Ok("funnel"),
        (_, Some(&owner), _) if registry.adapters[owner].iter().any(|glob| matches_path(glob, site.path)) => Ok("adapter"),
        (_, None, _) if registry.interfaces.iter().copied().chain(allowlist.interfaces.iter().map(|row| row.glob.as_str())).any(|glob| matches_path(glob, site.path)) => Ok("interface"),
        _ => Err("raw-spawn"),
    }
}

/// ⚖️ Judges production source in listing order and consumes exceptions one site at a time.
pub fn judge<'a>(sites: &[Site<'a>], registry: &Registry<'_>, allowlist: &Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Verdict<'a>, Cancelled> {
    ensure_open(cancelled)?;
    let roots: Vec<_> = allowlist.roots.iter().map(|root| format!("{}/", root.trim_end_matches('/'))).collect();
    let mut budget = HashMap::<_, Budget<'_>>::new();
    for row in &allowlist.exceptions {
        ensure_open(cancelled)?;
        let entry = budget.entry((row.path.as_str(), row.program.as_str())).or_insert(Budget { count: 0, remaining: 0, category: "" });
        entry.count = entry.count.saturating_add(row.count);
        entry.remaining = entry.count;
        entry.category = &row.category;
    }
    let mut rows = Vec::new();
    let mut findings = Vec::new();
    for &site in sites {
        ensure_open(cancelled)?;
        if site.scope != Scope::Prod || !roots.iter().any(|root| site.path.starts_with(root.as_str())) {
            continue;
        }
        let disposition = match disposition(site, registry, allowlist) {
            Ok(allowed) => allowed.to_owned(),
            Err(rule) => match budget.get_mut(&(site.path, site.program)).filter(|entry| entry.remaining > 0) {
                Some(entry) => {
                    entry.remaining -= 1;
                    format!("exception:{}", entry.category)
                }
                None => {
                    findings.push(Finding { rule, path: site.path, line: site.line, program: site.program,
                        detail: format!("{} {} of {} outside the interface modules and without an allowlist row", site.callee, site.form.name(), site.program) });
                    format!("FINDING:{rule}")
                }
            },
        };
        rows.push(Row { site, disposition });
    }
    let mut stale = Vec::new();
    for ((path, program), entry) in budget {
        ensure_open(cancelled)?;
        if entry.remaining > 0 {
            stale.push(format!("{path} {program} {}/{}", entry.count - entry.remaining, entry.count));
        }
    }
    stale.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    Ok(Verdict { rows, findings, stale })
}

/// 🩺️ Reports missing interface files and English or German allowance reasons.
pub fn allowlist_problems<'a>(files: &HashSet<&str>, allowlist: &'a Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Vec<Finding<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    let mut problems = Vec::new();
    let mut found = |path, detail| problems.push(Finding { rule: "allowlist", path, line: 0, program: "", detail });
    for row in &allowlist.exceptions {
        ensure_open(cancelled)?;
        if row.reason.en.is_empty() || row.reason.de.is_empty() {
            found(&row.path, format!("exception {} has no English and German reason", row.program));
        }
    }
    for row in &allowlist.interfaces {
        ensure_open(cancelled)?;
        if row.reason.en.is_empty() || row.reason.de.is_empty() {
            found(&row.glob, "interface has no English and German reason".to_owned());
        }
        if !row.glob.contains('*') && !files.contains(row.glob.as_str()) {
            found(&row.glob, "interface matches no file".to_owned());
        }
    }
    Ok(problems)
}
