//! 📋️ Produces read-only test-file plans for admitted native-language paths.

#[path = "../🧪️vitest/🦀️.rs"]
mod vitest;

#[path = "../🎯️affected/🦀️.rs"]
mod affected;

#[path = "../🧭️runner/🦀️.rs"]
mod runner;
#[path = "../🏃️run/🐹️go/🦀️.rs"]
pub mod go_execution;
#[path = "../🧾️fleet/🦀️.rs"]
pub mod fleet_receipt;
#[path = "🥒️case/🦀️.rs"]
mod cases;

#[path = "🗂️suites/🦀️.rs"]
mod suites;

#[path = "📥️imports/🦀️.rs"]
mod imports;

#[path = "🌲️subtree/🦀️.rs"]
mod subtree;

use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_test_file_contract::{PLAN_SCHEMA as DOCUMENT_SCHEMA, POLICY as POLICY_SOURCE, TEXTS as TEXT_SOURCE};
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, ValidationControl};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

const DOMAIN: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file";
const BUILD_CATALOGUE: &str = semio_framework_repo_build_catalogue::JSON;
const BUILD_CATALOGUE_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json";
const SUITE_SCHEMA_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json";
const SUITE_SCHEMA: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json");
const MAXIMUM_METADATA: u64 = 256 * 1024;
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(POLICY_SOURCE).expect("test-file policy"));
/// 🦀 Supplies the authored Cargo ingress prefix to the execution owner.
pub fn cargo_test_ingress_arguments() -> impl Iterator<Item = &'static str> {
    POLICY["native"]["cargo"]["arguments"].as_array().expect("authored Cargo ingress")
        .iter().map(|value| value.as_str().expect("authored Cargo argument"))
}
static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(TEXT_SOURCE).expect("test-file language"));
static TABLE: LazyLock<Option<OwnedJsonSchemaValidator>> = LazyLock::new(|| {
    let mut schema: Value = serde_json::from_str(SUITE_SCHEMA).ok()?;
    schema.as_object_mut()?.insert("$ref".into(), Value::from("#/definitions/Table"));
    OwnedJsonSchemaValidator::compile(&schema.to_string()).ok()
});

pub enum Outcome { EmptyRun { output: String, notices: Vec<String>, json: bool }, Output(String), Affected { output: String, notices: Vec<String> }, Refused(String), RefusedPlan { output: String, notices: Vec<String> }, Cancelled }

struct Options<'a> { files: Vec<&'a str>, json: bool, affected: bool, subtree: bool, dry_run: bool, bail: bool, level: Option<&'a str> }

enum ArgumentRefusal<'a> {
    Usage,
    Subtree,
    Repeated(&'a str),
    UnknownOption(&'a str),
    TooMany { maximum: usize, count: usize },
}

impl ArgumentRefusal<'_> {
    fn render(&self, language: &str) -> String {
        match self {
            Self::Usage => text(language, "usage", &[]),
            Self::Subtree => text(language, "subtree.usage", &[]),
            Self::Repeated(option) => text(language, "option.repeated", &[("option", option)]),
            Self::UnknownOption(option) => text(language, "option.unknown", &[("option", option)]),
            Self::TooMany { maximum, count } => text(language, "files.too-many", &[("maximum", &maximum.to_string()), ("count", &count.to_string())]),
        }
    }
}

fn arguments(args: &[String]) -> Option<Result<Options<'_>, ArgumentRefusal<'_>>> {
    let operation = match args.first()?.as_str() {
        "--language" => 2,
        flag if flag.starts_with("--language=") => 1,
        _ => 0,
    };
    if args.get(operation)? != "test-file" { return None; }
    if args.iter().take_while(|word| word.as_str() != "--").any(|word| matches!(word.split('=').next(), Some("--help" | "-h" | "--version" | "--repo" | "--tool" | "--workers" | "--graph-policy" | "--service"))) {
        return None;
    }
    let mut words = args[..operation].iter().chain(&args[operation + 1..]).map(String::as_str);
    let mut files = Vec::new();
    let mut flags = HashSet::new();
    let mut level = None;
    while let Some(word) = words.next() {
        if word == "--" {
            files.extend(words);
            break;
        }
        if !word.starts_with('-') || word == "-" {
            files.push(word);
            continue;
        }
        let (key, value) = word.split_once('=').map_or((word, None), |(key,value)| (key, Some(value)));
        let first = flags.insert(key);
        match key {
            "--language" if first && matches!(value.or_else(||words.next()), Some("en"|"de")) => {},
            "--dry-run" | "--json" | "--bail" | "--remote-only" | "--affected" | "--subtree" => {
                if !first { return Some(Err(ArgumentRefusal::Repeated(key))); }
                if value.is_some() { return Some(Err(ArgumentRefusal::UnknownOption(word))); }
            },
            "--language" => return None,
            "--level" if first => match value.or_else(|| words.next()) { Some(chosen @ ("quick" | "long")) => level = Some(chosen), _ => return None },
            "--level" => return Some(Err(ArgumentRefusal::Repeated(key))),
            _ => {
                static CATALOGUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(BUILD_CATALOGUE).expect("build operation catalogue"));
                if CATALOGUE["flags"].as_array()?.iter().any(|flag| flag["name"].as_str() == Some(key)
                    || flag["aliases"].as_array().is_some_and(|aliases| aliases.iter().any(|alias| alias.as_str() == Some(key)))) { return None; }
                return Some(Err(ArgumentRefusal::UnknownOption(word)));
            }
        }
    }
    let subtree = flags.contains("--subtree");
    if subtree && (files.len() != 1 || !flags.contains("--dry-run")
        || ["--affected", "--bail", "--remote-only"].iter().any(|flag| flags.contains(flag))) {
        return Some(Err(ArgumentRefusal::Subtree));
    }
    let maximum = POLICY["limits"]["maximumFiles"].as_u64()? as usize;
    if files.is_empty() { return Some(Err(ArgumentRefusal::Usage)); }
    if files.len() > maximum { return Some(Err(ArgumentRefusal::TooMany { maximum, count: files.len() })); }
    (flags.contains("--dry-run") || flags.contains("--affected")).then(|| Ok(Options {
        files, json: flags.contains("--json"), affected: flags.contains("--affected"), subtree,
        dry_run: flags.contains("--dry-run"), bail: flags.contains("--bail"), level,
    }))
}

/// 🎛️ Identifies a native planning request or argument refusal before reading checkout sources.
pub fn eligible(args: &[String], allow_empty_execution: bool) -> bool {
    arguments(args).is_some_and(|request| request.is_err() || request.is_ok_and(|options| options.dry_run || allow_empty_execution))
}

fn metadata(workspace: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Option<Option<String>> {
    let mut bytes=Vec::new();
    if workspace.observe_optional_bytes(path,MAXIMUM_METADATA,cancelled,&mut |part|bytes.extend_from_slice(part)).ok()? {
        Some(Some(String::from_utf8(bytes).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())))
    }else{
        Some(None)
    }
}

fn go_manifest_present(workspace:&Workspace,path:&str,cancelled:&dyn Fn()->bool)->Option<bool>{
    workspace.observe_optional_file_facts(path,MAXIMUM_METADATA,cancelled).ok().map(|facts|facts.is_some())
}

fn cargo_directory(workspace: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<(String, bool)>> {
    if cancelled() { return None; }
    if matches!(workspace.observe_optional_bytes(path, 0, cancelled, &mut |_| {}), Ok(false)) { return Some(Vec::new()); }
    let cancel = AtomicBool::new(false);
    let entries = workspace.list(path, &cancel, &mut |_| cancel.store(cancelled(), Ordering::Release)).ok()?;
    Some(entries.into_iter().map(|entry| (entry.name, entry.directory)).collect())
}

fn checkout_tables(source: &str, allow_file_need_changes: bool, cancelled: &dyn Fn() -> bool) -> Option<std::borrow::Cow<'static, [Value]>> {
    use std::borrow::Cow;
    if cancelled() { return None; }
    if source == POLICY_SOURCE {
        return Some(Cow::Borrowed(POLICY["tables"].as_array()?));
    }
    static POLICY_SCHEMA: LazyLock<Option<OwnedJsonSchemaValidator>> = LazyLock::new(|| {
        let mut schema: Value = serde_json::from_str(DOCUMENT_SCHEMA).ok()?;
        schema["$ref"] = "#/definitions/Policy".into();
        OwnedJsonSchemaValidator::compile(&schema.to_string()).ok()
    });
    let checked = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(MAXIMUM_METADATA as usize), cancelled).ok()?;
    POLICY_SCHEMA.as_ref()?.validate_value_observing(&checked, &Default::default(), cancelled).ok()?;
    let mut live: serde_json::Map<String, Value> = serde_json::from_str(source).ok()?;
    let Value::Array(tables) = live.remove("tables")? else { return None; };
    let expected = POLICY.as_object()?;
    for (key, value) in &live {
        let pinned = expected.get(key)?;
        if allow_file_need_changes && key == "needs" {
            if value["system"] != pinned["system"] || value["conditions"] != pinned["conditions"] { return None; }
        } else if value != pinned { return None; }
    }
    if live.len() + 1 != expected.len() { return None; }
    let mut ids = HashSet::new();
    if !tables.iter().all(|row| row["id"].as_str().is_some_and(|id| ids.insert(id))) { return None; }
    Some(Cow::Owned(tables))
}

fn read_table(workspace: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Option<JsonValue> {
    let text=metadata(workspace,path,cancelled)??;
    let table = parse_bounded_buffer(&text, JsonBufferBounds::for_bytes(MAXIMUM_METADATA as usize), cancelled).ok()?;
    TABLE.as_ref()?.validate_value_observing(&table, &ValidationControl::default(), cancelled).ok()?;
    let mut suites=HashSet::new();
    for id in table["suites"].as_array()?.iter().map(|value|&value["id"]).chain(table["codeSuites"].as_array()?) {
        if !suites.insert(id.as_str()?) { return None; }
    }
    Some(table)
}

#[derive(Debug, PartialEq)]
enum TableOwnership<'a> { Helper, Suite(Vec<&'a JsonValue>), Unowned }

fn table_ownership<'a>(table: &'a JsonValue, module: &str) -> TableOwnership<'a> {
    if table["helpers"].as_array().is_some_and(|helpers| helpers.iter().any(|file| file == module)) {
        return TableOwnership::Helper;
    }
    let owners = suites::owners(table, module);
    if owners.is_empty() { TableOwnership::Unowned } else { TableOwnership::Suite(owners) }
}

fn has_extension(row: &Value, file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    name.rfind('.').is_some_and(|at| row["extensions"].as_array()
        .is_some_and(|items| items.iter().any(|value| value == &name[at..])))
}

fn path_matches(rule: &Value, file: &str) -> bool {
    let covers = |path: &Value| path.as_str().is_some_and(|path| {
        file == path || file.strip_prefix(path).is_some_and(|tail| tail.starts_with('/'))
    });
    has_extension(rule, file)
        && rule["under"].as_array().is_none_or(|paths| paths.iter().any(covers))
        && !rule["outside"].as_array().is_some_and(|paths| paths.iter().any(covers))
}

fn accepts(rule: &Value, field: &str, value: &str) -> bool {
    rule[field].as_array().is_none_or(|items| items.iter().any(|item| item == value))
}

fn plain_path_rule(file: &str) -> Option<&'static Value> {
    let mut possible = POLICY["rules"].as_array()?.iter().filter(|rule| path_matches(rule, file)
        && (accepts(rule, "owners", "config") || accepts(rule, "owners", "nobody")));
    let rule = possible.next()?;
    (possible.next().is_none() && rule["runner"] == "bun-test"
        && ["imports", "owners", "sources"].iter().all(|field| rule[*field].is_null())).then_some(rule)
}

fn plain_import_rule(file: &str, imported: Option<&str>) -> Option<&'static Value> {
    if imported? != "bun-test" { return None; }
    let rules = POLICY["rules"].as_array()?;
    let select = |owner: &str| {
        let mut matched = rules.iter().filter(|rule| path_matches(rule, file)
            && accepts(rule, "owners", owner) && accepts(rule, "imports", "bun-test") && accepts(rule, "sources", "plain"));
        let rule = matched.next()?;
        (matched.next().is_none() && rule["runner"] == "bun-test" && rule["environment"] != "config").then_some(rule)
    };
    let unowned = select("nobody")?;
    std::ptr::eq(unowned, select("config")?).then_some(unowned)
}

static EXTENSIONS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let groups = [&POLICY["extensions"], &POLICY["oracle"]["extensions"]].into_iter()
        .chain(POLICY["runners"].as_array().into_iter().flatten().map(|runner| &runner["extensions"]));
    let mut extensions = Vec::new();
    for suffix in groups.filter_map(Value::as_array).flatten().filter_map(Value::as_str) {
        if !extensions.contains(&suffix) { extensions.push(suffix); }
    }
    extensions
});

struct PathRefusal<'a> { key: &'static str, file: &'a str }

impl PathRefusal<'_> {
    fn render(&self, language: &str) -> String {
        text(language,self.key,&[("file",self.file),("extensions",&EXTENSIONS.join(", "))])
    }
}

fn resolved_argument(base: &Path, name: &Path) -> Option<std::path::PathBuf> {
    let path=base.join(name);
    if !path.is_absolute() { return None; }
    let mut resolved=std::path::PathBuf::new();
    for piece in path.components() {
        match piece {
            std::path::Component::CurDir => {},
            std::path::Component::ParentDir => { resolved.pop(); },
            _ => resolved.push(piece.as_os_str()),
        }
    }
    Some(resolved)
}

fn repository_path(path: &Path) -> Option<String> {
    Some(path.to_str()?.replace(std::path::MAIN_SEPARATOR, "/"))
}

fn paths<'a>(root:&Path,cwd:&Path,operands:&[&'a str],affected:bool,cancelled:&dyn Fn()->bool) -> Option<Result<Vec<String>,PathRefusal<'a>>> {
    let mut seen=BTreeSet::new();
    let mut files=Vec::new();
    for &file in operands {
        if cancelled() { return None; }
        let name=Path::new(file);
        let local=resolved_argument(cwd,name)?;
        let candidate=if local.try_exists().ok()? { local } else { resolved_argument(root,name)? };
        let refuse=|key|Some(Err(PathRefusal{key,file}));
        let (physical, exists) = match fs::canonicalize(&candidate) {
            Ok(path) => (path, true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && affected => (candidate.clone(), false),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return refuse("file.missing"),
            Err(_) => return None,
        };
        if affected && physical != candidate {
            #[cfg(windows)]
            if semio_framework_repo_workspace::strip_verbatim(&physical) != semio_framework_repo_workspace::strip_verbatim(&candidate) { return None; }
            #[cfg(not(windows))]
            return None;
        }
        if physical.as_os_str().to_str()?.encode_utf16().count()>256 { return None; }
        let Ok(inside)=physical.strip_prefix(root) else { return refuse("file.outside"); };
        let relative=repository_path(inside)?;
        if relative.is_empty() { return refuse("file.outside"); }
        let kind = if exists { Some(fs::metadata(&physical).ok()?) } else { None };
        if affected && kind.as_ref().is_none_or(|kind| kind.is_dir()) {
            if seen.insert(relative.clone()) { files.push(relative); }
            continue;
        }
        if !kind?.is_file() { return refuse("file.not-file"); }
        if !affected && !EXTENSIONS.iter().any(|suffix| relative.ends_with(*suffix)) {
            if cases::candidate(&relative,POLICY["affected"]["testDirectory"].as_str()?) { return None; }
            return refuse("file.not-test");
        }
        if seen.insert(relative.clone()) { files.push(relative); }
    }
    Some(Ok(files))
}

#[derive(Serialize)]
struct RunnerRoute {
    file:String,
    runner:&'static str,
    environment:&'static str,
    table:Option<()>,
    owner:String,
    typecheck:&'static str,
    launcher:Option<()>,
    #[serde(rename="runsOnHost")]
    runs_on_host:bool,
    mode:&'static str,
    suite:&'static str,
    #[serde(rename="budgetMs")]
    budget:u64,
    #[serde(rename="preparationMs",skip_serializing_if="Option::is_none")]
    preparation:Option<u64>,
    python:bool,
    #[serde(skip_serializing_if="Option::is_none")]
    selection:Option<runner::Selection>,
    #[serde(flatten,skip_serializing_if="Option::is_none")]
    vitest:Option<vitest::Owner>,
}

#[derive(Serialize)]
struct DeclaredRoute {
    file: String,
    mode: &'static str,
    runner: &'static str,
    environment: &'static str,
    table: Option<()>,
    suite: &'static str,
    owner: String,
    typecheck: &'static str,
    #[serde(rename = "budgetMs")]
    budget: u64,
    #[serde(rename = "preparationMs", skip_serializing_if = "Option::is_none")]
    preparation: Option<u64>,
    python: bool,
    launcher: Option<()>,
    #[serde(rename = "runsOnHost")]
    runs_on_host: bool,
    #[serde(rename = "caseTarget", skip_serializing_if = "Option::is_none")]
    target: Option<CaseTarget>,
}

#[derive(Serialize)]
struct CaseTarget { project: String, arguments: Vec<String> }

#[derive(Serialize)]
#[serde(untagged)]
enum PlannedRoute {
    Declared(DeclaredRoute),
    Runner(RunnerRoute),
    Suite(suites::SuiteRoute),
}

impl PlannedRoute {
    fn render(&self, language: &str) -> String {
        let (file, mode, suite, typecheck, budget, extras) = match self {
            Self::Suite(row) => return row.render(language),
            Self::Declared(row) => (&row.file, row.mode, row.suite, row.typecheck, row.budget + row.preparation.unwrap_or(0),
                format!("{}{}", if row.python { text(language, "plan.extra-python", &[]) } else { String::new() },
                    row.target.as_ref().and_then(|target| target.arguments.get(3)).map_or_else(String::new, |level| text(language, "plan.extra-level", &[("level", level)])))),
            Self::Runner(row) => {
                let extras = if let Some(selected) = &row.selection {
                    text(language, "plan.extra-selection", &[("command", &selected.command())])
                } else if let Some(owner) = &row.vitest {
                    text(language, "plan.extra-vitest", &[("config", &format!("{}/{}", owner.project, owner.config))])
                } else if row.python { text(language, "plan.extra-python", &[]) } else { String::new() };
                (&row.file, row.mode, row.suite, row.typecheck, row.budget + row.preparation.unwrap_or(0), extras)
            }
        };
        let seconds = ((budget + 500) / 1000).to_string();
        text(language, "plan.row", &[("file", file), ("mode", mode), ("suite", suite),
            ("typecheck", typecheck), ("seconds", &seconds), ("extras", &extras)])
    }
}

#[derive(Serialize)]
struct Plan<Row> { version:u8, files:Vec<Row> }

fn text(language:&str,key:&str,values:&[(&str,&str)]) -> String {
    let mut source=TEXTS["messages"][key][language].as_str().unwrap_or("");
    let mut output=String::new();
    while let Some((literal,placeholder))=source.split_once('{'){
        let Some((name,rest))=placeholder.split_once('}') else{break;};
        output.push_str(literal);
        if let Some((_,value))=values.iter().find(|(candidate,_)|*candidate==name){output.push_str(value);}
        source=rest;
    }
    output.push_str(source);
    output
}

fn oracle_owner(file: &str, mut read: impl FnMut(&str) -> Option<Option<String>>) -> Option<Option<String>> {
    let path = Path::new(file);
    let name = path.file_name()?;
    for directory in path.parent()?.ancestors() {
        let candidate = repository_path(&directory.join(name))?;
        if read(&candidate)?.is_some_and(|source| source.contains("__main__")) {
            return Some(Some(candidate));
        }
    }
    Some(None)
}

fn direct_change(file: &str) -> bool {
    static PATTERNS: LazyLock<Vec<semio_framework_repo_workspace::Pattern>> = LazyLock::new(|| {
        POLICY["affected"]["directTestPatterns"].as_array().expect("direct test patterns").iter()
            .map(|pattern| semio_framework_repo_workspace::Pattern::compile(pattern.as_str().expect("pattern")).expect("direct test glob")).collect()
    });
    let fixture = POLICY["affected"]["fixtureDirectory"].as_str().expect("fixture directory");
    !file.split('/').any(|part| part == fixture) && PATTERNS.iter().any(|pattern| pattern.matches_repository_path(file))
}

fn empty_run(bail: bool, json: bool, language: &str) -> Option<String> {
    if !json {
        return Some(text(language, "totals.passed", &[("passed", "0"), ("failed", "0"), ("skipped", "0"), ("notRun", "0"), ("seconds", "0")]));
    }
    #[derive(serde::Serialize, Default)]
    #[serde(rename_all = "camelCase")]
    struct Counts { passed: usize, failed: usize, skipped: usize, not_run: usize }
    #[derive(serde::Serialize)]
    struct RunResult { version: u8, status: &'static str, seconds: u64, bail: bool, counts: Counts, files: [(); 0] }
    serde_json::to_string_pretty(&RunResult { version: 1, status: "passed", seconds: 0, bail, counts: Counts::default(), files: [] }).ok()
}

fn below_table_root<'a>(file:&'a str,root:&str)->Option<&'a str>{
    file.strip_prefix(root)?.strip_prefix('/')
}

fn read_suite_table(root:&str,files:&[String],whole_selection:bool)->bool{
    whole_selection||files.iter().any(|file|below_table_root(file,root).is_some())
}

fn plan(root:&Path,cwd:&Path,args:&[String],language:&str,cancelled:&dyn Fn()->bool,notices:&mut Vec<String>,on_table:&mut dyn FnMut(&str)) -> Option<Outcome> {
    let options=arguments(args)?;
    let workspace=Workspace::new(root).ok()?;
    for (file,wanted) in [("🧬️schema/🔣️.json",DOCUMENT_SCHEMA),("📖️texts/🔣️.json",TEXT_SOURCE)] {
        if metadata(&workspace,&format!("{DOMAIN}/{file}"),cancelled)??!=wanted { return None; }
    }
    let policy = metadata(&workspace, &format!("{DOMAIN}/🔣️.json"), cancelled)??;
    let table_policies = checkout_tables(&policy, options.is_ok(), cancelled)?;
    let options = match options {
        Ok(options) => options,
        Err(ArgumentRefusal::UnknownOption(_)) if metadata(&workspace, BUILD_CATALOGUE_PATH, cancelled)?? != BUILD_CATALOGUE => return None,
        Err(refusal) => return Some(Outcome::Refused(refusal.render(language))),
    };
    let explicit = if options.subtree { Vec::new() } else {
        match paths(root, cwd, &options.files, options.affected, cancelled)? {
            Ok(files) => files,
            Err(_) if options.affected => return None,
            Err(refusal) => return Some(Outcome::Refused(refusal.render(language))),
        }
    };
    if !options.dry_run && explicit.iter().any(|file| direct_change(file) && root.join(file).is_file()) { return None; }
    let oracle = &POLICY["oracle"];
    let oracle_extensions = oracle["extensions"].as_array()?;
    let is_oracle = |file: &str| oracle_extensions.iter().any(|ext| ext.as_str().is_some_and(|suffix| file.ends_with(suffix)));
    let table_path = |file: &str| table_policies.iter().filter_map(|row| row["root"].as_str())
        .any(|root| below_table_root(file,root).is_some());
    let bun = POLICY["runners"].as_array()?.iter().find(|row| row["id"] == "bun-test")?;
    let tests = POLICY["affected"]["testDirectory"].as_str()?;
    if !options.affected && explicit.iter().any(|file| {
        !is_oracle(file) && !file.ends_with(".go") && !file.ends_with(".rs") && !cases::candidate(file, tests)
            && !table_path(file) && !has_extension(bun, file)
    }) { return None; }
    if metadata(&workspace,SUITE_SCHEMA_PATH,cancelled)?? != SUITE_SCHEMA { return None; }
    let mut tables = Vec::new();
    for row in table_policies.iter() {
        let table_root=row["root"].as_str()?;
        if !read_suite_table(table_root,&explicit,options.affected||options.subtree){continue;}
        let path=row["table"].as_str()?;
        let table=read_table(&workspace,path,cancelled)?;
        on_table(path);
        tables.push((table_root,row,table));
    }
    let files = if options.subtree {
        match subtree::select(root, cwd, options.files[0], &workspace, &tables, cancelled) {
            Ok(files) => files,
            Err(refusal) => return Some(Outcome::Refused(refusal.render(language, options.files[0]))),
        }
    } else { explicit };
    let budget = POLICY["native"]["budgetMs"].as_u64()?;
    let mut projects = vitest::Projects::default();
    let level = cases::resolve_level(options.level, std::env::var("SEMIO_TEST_LEVEL").ok().as_deref());
    let (files, mut cases) = if options.affected {
        let declared = |file: &str| tables.iter().any(|(root, _, table)| {
            file.strip_prefix(*root).and_then(|tail| tail.strip_prefix('/'))
                .is_some_and(|module| matches!(table_ownership(table, module), TableOwnership::Suite(_)))
        });
        match affected::select(root, &workspace, files, tests, level, &mut projects, &tables, budget, language, &declared, cancelled, notices)? {
            Ok(selection) => selection,
            Err(limit) => return Some(Outcome::Refused(limit.message(language))),
        }
    } else {
        let cases = cases::plan(root, &workspace, &files, tests, level, budget, cancelled)?;
        (files, cases)
    };
    if !options.dry_run {
        if !files.is_empty() { return None; }
        return Some(Outcome::EmptyRun { output: empty_run(options.bail, options.json, language)?, notices: std::mem::take(notices), json: options.json });
    }
    let mut rejected = false;
    let mut refuse_file = |message| {
        notices.push(message);
        rejected = true;
    };
    let mut declared_files = HashSet::new();
    let mut suite_planner = suites::Planner::new(root, &workspace, cancelled);
    let mut cargo_evidence = runner::workspace::Evidence::default();
    let mut go_manifests=runner::GoManifestObservations::default();
    let mut output = Plan { version: 1, files: Vec::new() };
    for file in files {
        if cancelled() { return Some(Outcome::Cancelled); }
        if let Some(case) = cases.remove(&file) {
            if declared_files.insert(case.file.clone()) { output.files.push(PlannedRoute::Declared(case)); }
            continue;
        }
        if is_oracle(&file) {
            let Some(owner) = oracle_owner(&file, |path| metadata(&workspace, path, cancelled))? else {
                refuse_file(text(language, "oracle.orphan", &[("file", &file)]));
                continue;
            };
            if declared_files.insert(owner.clone()) {
                let runner = oracle["runner"].as_str()?;
                let definition = POLICY["runners"].as_array()?.iter().find(|row| row["id"] == runner)?;
                output.files.push(PlannedRoute::Declared(DeclaredRoute {
                    file: owner, mode: "oracle", runner, environment: definition["environments"][0].as_str()?,
                    table: None, suite: oracle["id"].as_str()?, owner: oracle["owner"].as_str()?.into(),
                    typecheck: "none", budget: oracle["budgetMs"].as_u64()?, preparation: None, python: true,
                    launcher: None, runs_on_host: true, target: None,
                }));
            }
            continue;
        }
        if let Some(feature)=runner::case_feature(&file,tests) {
            match fs::symlink_metadata(root.join(feature)) {
                Err(error) if error.kind()==std::io::ErrorKind::NotFound => {},
                _ => return None,
            }
        }
        if let Some((owner, table, module)) = tables.iter().find_map(|(root, id, table)| {
            below_table_root(&file,root).map(|module| (*id, table, module))
        }) {
            match table_ownership(table, module) {
                TableOwnership::Helper => {
                    refuse_file(text(language, "file.helper", &[("file", &file), ("table", owner["id"].as_str()?)]));
                    continue;
                }
                TableOwnership::Suite(_) if file.ends_with(".rs") || file.ends_with(".go") => {}
                TableOwnership::Suite(rows) => {
                    let source = metadata(&workspace, &file, cancelled)??;
                    output.files.extend(suite_planner.plan(&file, module, &source, owner, &rows)?.into_iter().map(PlannedRoute::Suite));
                    continue;
                }
                TableOwnership::Unowned => {}
            }
        }
        if has_extension(bun, &file) {
            let plain = &POLICY["plain"];
            let source = metadata(&workspace, &file, cancelled)??;
            let path_rule = plain_path_rule(&file);
            let imported = if path_rule.is_none() { imports::imported(&source, cancelled) } else { None };
            if imported == Some("vitest") {
                let vitest::Resolution::Owned(config) = projects.owner(&file, &workspace, cancelled)? else { return None; };
                let mut choices = POLICY["rules"].as_array()?.iter().filter(|rule| path_matches(rule, &file)
                    && accepts(rule, "owners", "config") && accepts(rule, "imports", "vitest") && accepts(rule, "sources", "plain"));
                let rule = choices.next()?;
                if choices.next().is_some() || rule["environment"] != "config" || rule["runner"] != "vitest" { return None; }
                let vitest = &POLICY["vitest"];
                let environment = POLICY["exceptions"].as_array()?.iter().find(|row| row["file"] == file)
                    .and_then(|row| row["environment"].as_str()).unwrap_or(config.environment);
                output.files.push(PlannedRoute::Runner(RunnerRoute {
                    file, runner: "vitest", environment, table: None, owner: vitest["owner"].as_str()?.to_owned(),
                    typecheck: "none", launcher: None, runs_on_host: true, mode: "vitest", suite: vitest["id"].as_str()?,
                    budget: vitest["budgetMs"].as_u64()?, preparation: None, python: false, selection: None, vitest: Some(config),
                }));
                continue;
            }
            let rule = path_rule.or_else(|| plain_import_rule(&file, imported))?;
            let environment = POLICY["exceptions"].as_array()?.iter().find(|row| row["file"] == file)
                .unwrap_or(rule)["environment"].as_str()?;
            let python = POLICY["pythonHints"].as_array()?.iter().filter_map(Value::as_str)
                .any(|hint| source.contains(hint));
            output.files.push(PlannedRoute::Runner(RunnerRoute {
                file, mode: "plain", runner: rule["runner"].as_str()?, environment,
                table: None, suite: plain["id"].as_str()?, owner: plain["owner"].as_str()?.into(),
                typecheck: plain["typecheck"].as_str()?, budget: plain["budgetMs"].as_u64()?,
                python, launcher: None, runs_on_host: true, preparation: None, selection: None, vitest: None,
            }));
            continue;
        }
        let unresolved = |reason| text(language, reason, &[("file", &file)]);
        let (mode,runner,preparation,selection)=if file.ends_with(".go"){
            let mut observe=|path:&str|go_manifest_present(&workspace,path,cancelled);
            let Some(selection)=go_manifests.select(&file,POLICY["native"]["go"]["manifest"].as_str()?,&mut observe,cancelled)? else {refuse_file(unresolved("runner.go-module")); continue;};
            ("go","go-test",None,selection)
        }else if file.ends_with(".rs"){
            let mut read=|name:&str|metadata(&workspace,name,cancelled);
            let rules=&POLICY["native"]["cargo"];
            if rules["uncompiled"].as_array()?.iter().any(|path|path==&file) {refuse_file(unresolved("runner.cargo-uncompiled")); continue;}
            let selection = match runner::cargo(&file,rules,&mut cargo_evidence,&mut read,&|path| fs::symlink_metadata(root.join(path)).is_err_and(|e| e.kind()==std::io::ErrorKind::NotFound),cancelled) {
                Some(Some(selection)) => selection,
                Some(None) => { refuse_file(unresolved("runner.cargo-manifest")); continue; }
                None => match cargo_evidence.select(&file,rules,&mut read,&mut |path| cargo_directory(&workspace,path,cancelled),cancelled)? {
                    runner::workspace::Ownership::Selected(selection) => selection,
                    runner::workspace::Ownership::Refused { code, targets } => {
                        refuse_file(text(language,code,&[("file",&file),("targets",&targets)]));
                        continue;
                    }
                },
            };
            ("cargo","cargo-test",rules["maximumFundedMs"].as_u64(),selection)
        }else{return None;};
        let environment=POLICY["exceptions"].as_array()?.iter().find(|row|row["file"]==file).map(|row|&row["environment"]);
        if environment.is_some_and(|row|row!="native") {return None;}
        output.files.push(PlannedRoute::Runner(RunnerRoute{file,mode,runner,environment:"native",table:None,suite:runner,
            owner:POLICY["plain"]["owner"].as_str()?.to_owned(),typecheck:"none",budget,preparation,python:false,
            launcher:None,runs_on_host:true,selection:Some(selection),vitest:None}));
    }
    if rejected && options.subtree {
        return Some(Outcome::RefusedPlan { output: String::new(), notices: std::mem::take(notices) });
    }
    let rendered=if options.json {serde_json::to_string_pretty(&output).ok()?}
        else {output.files.iter().map(|row| row.render(language)).collect::<Vec<_>>().join("\n")};
    if rejected {
        return Some(Outcome::RefusedPlan { output: rendered, notices: std::mem::take(notices) });
    }
    Some(Outcome::Output(rendered))
}

/// 🤲️ Plans when the live policy, suite contracts and native runner selection can all be proven in-process.
pub fn direct_plan(root:&Path,cwd:&Path,args:&[String],language:&str,cancelled:&dyn Fn()->bool)->Option<Outcome>{
    direct_plan_with_table_reads(root,cwd,args,language,cancelled,&mut |_|{})
}

fn direct_plan_with_table_reads(root:&Path,cwd:&Path,args:&[String],language:&str,cancelled:&dyn Fn()->bool,on_table:&mut dyn FnMut(&str))->Option<Outcome>{
    let mut notices = Vec::new();
    let result = plan(root,cwd,args,language,cancelled,&mut notices,on_table);
    if cancelled() { return Some(Outcome::Cancelled); }
    if result.is_none() && arguments(args).is_some_and(|options| options.is_ok_and(|options| options.subtree)) {
        return Some(Outcome::Refused(text(language, "subtree.unavailable", &[])));
    }
    if notices.is_empty() { return result; }
    match result {
        Some(Outcome::Output(output)) => Some(Outcome::Affected { output, notices }),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
