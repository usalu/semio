//! 📋️ Serves the shallow cache ledger from recorded sizes and native volume observations.

use semio_framework_schema_validator::{OwnedJsonSchemaValidator,PatternMatcher};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, fs, io::{self, Read}, path::{Path, PathBuf}, sync::LazyLock, time::{SystemTime, UNIX_EPOCH}};

pub use machine::{alignment as machine_alignment, host_cap as machine_host_cap, host_floor as machine_host_floor, SOURCE as MACHINE_POLICY};
#[path = "🔎️deep/🦀️.rs"]
mod deep;
#[path = "🎚️machine/🦀️.rs"]
mod machine;
#[path = "💽️observe/🦀️.rs"]
mod observe;
#[path = "📖️render/🦀️.rs"]
mod render;

/// 📜️ The declaration used to recognize and account for directory partitions.
pub const DIRECTORY_PARTITION_SCHEMA:&str=observe::DIRECTORY_SOURCE;

#[cfg(target_os="linux")]
/// 📊️ A verified directory partition's declared capacity and actually available bytes.
pub struct DirectoryPartitionSpace {pub attached:bool,pub declared_bytes:u64,pub capacity_bytes:u64,pub free_bytes:u64}

#[cfg(target_os="linux")]
/// 📍️ Checks initial directory authority without walking the contents.
pub fn supports_directory_partition(directory:&Path)->bool{
    observe::supports_directory_partition(directory)
}

#[cfg(target_os="linux")]
/// 🧮️ Measures an existing attached or inactive directory partition under a bounded physical census.
pub fn directory_partition_space(directory:&Path,until:std::time::Instant,cancelled:&dyn Fn()->bool,
    progress:&mut dyn FnMut(u64))->io::Result<DirectoryPartitionSpace>{
    observe::live_directory_space(directory,until,cancelled,progress).map_err(|_|{
        if cancelled(){io::ErrorKind::Interrupted.into()}else{io::ErrorKind::InvalidData.into()}
    })
}

const SCHEMA: &str = include_str!("../../../⚡️caching/💾️storage/🧾️ledger/🧬️schema/🔣️.json");
static LEDGER: LazyLock<Ledger> = LazyLock::new(|| serde_json::from_str(include_str!("../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json")).expect("authored cache ledger"));
static RUNTIME: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("authored cache schema")["$defs"]["runtime"]["const"].clone());
static BUDGET: LazyLock<BudgetPolicy> = LazyLock::new(|| serde_json::from_str::<BudgetPolicy>(include_str!("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")).expect("authored cache partition budget"));
static PARTITIONS: LazyLock<&BTreeMap<String, PartitionBudget>> = LazyLock::new(|| &BUDGET.partitions);
static ELASTIC: LazyLock<&BTreeMap<String, ElasticRange>> = LazyLock::new(|| &BUDGET.elastic);
static SIZES_SCHEMA: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(&json!({"$defs":serde_json::from_str::<Value>(SCHEMA).unwrap()["$defs"],"$ref":"#/$defs/sizeLedger"}).to_string()).expect("authored cache size schema"));

#[derive(Deserialize)]
struct Ledger {
    #[serde(deserialize_with = "ordered_roots")]
    roots: Vec<(String, Root)>,
    areas: Vec<Area>,
    retirements: Vec<Retirement>,
}

fn ordered_roots<'de, D: Deserializer<'de>>(input: D) -> Result<Vec<(String, Root)>, D::Error> {
    struct Roots;
    impl<'de> serde::de::Visitor<'de> for Roots {
        type Value = Vec<(String, Root)>;
        fn expecting(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str("the authored cache roots") }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut source: A) -> Result<Self::Value, A::Error> {
            let mut rows = Vec::new();
            while let Some(row) = source.next_entry()? { rows.push(row); }
            Ok(rows)
        }
    }
    input.deserialize_map(Roots)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Root { directory: String, maximum_bytes: u64, undeclared_unused_age_ms: u64, ignored: Vec<String> }

#[derive(Deserialize)]
struct BudgetPolicy { partitions: BTreeMap<String, PartitionBudget>, #[serde(default)] elastic: BTreeMap<String, ElasticRange> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ElasticRange { minimum_bytes: u64, maximum_bytes: u64 }
/// 📐️ Whether an elastic partition's image has a size its rule admits (minimum to maximum): it grew under pressure and stays that size, so the status never calls it a recreate pending. Mirrors `elasticImageSizeAdmittedV1`.
fn elastic_size_admitted(partition: &str, envelope: Option<u64>) -> bool {
    ELASTIC.get(partition).zip(envelope).is_some_and(|(range, bytes)| bytes >= range.minimum_bytes && bytes <= range.maximum_bytes)
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PartitionBudget { directory: String, capacity_bytes: u64, maximum_logical_bytes: u64 }

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind { Partition, Control, Nested, Tree }
#[derive(Deserialize)]
struct Area {
    id: String,
    root: String,
    kind: Kind,
    directory: Option<String>,
    pattern: Option<String>,
    partition: Option<String>,
    budget: Option<Budget>,
    managed: Option<Owner>,
    recreate: Option<String>,
    collect: Option<Collection>,
}
#[derive(Deserialize)]
struct Owner { owner: String }
#[derive(Deserialize)]
struct Collection { units: Option<String> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Budget { bytes: Option<u64>, basis_points: Option<u64>, #[serde(default)] remainder: bool }
#[derive(Deserialize)]
struct Retirement { root: String, directory: String, within: Option<String> }

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Measured { used_bytes: Option<u64>, partial: bool, source: &'static str, recorded_at_ms: Option<u64> }
impl Measured {
    const UNKNOWN: Self = Self { used_bytes: None, partial: false, source: "unknown", recorded_at_ms: None };
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SizeRecord { used_bytes: u64, partial: bool, at_ms: u64 }
#[derive(Deserialize)]
struct SizeLedger { records: BTreeMap<String, SizeRecord> }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PartitionRow {
    id: String,
    kind: &'static str,
    directory: PathBuf,
    state: &'static str,
    #[serde(flatten)] measure: Measured,
    budget_bytes: Option<u64>,
    capacity_bytes: Option<u64>,
    owner: String,
    envelope_bytes: Option<u64>,
    declared_bytes: Option<u64>,
    recreate: bool,
    #[serde(skip_serializing_if = "Option::is_none")] host_allocated_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")] reclaimable_bytes: Option<u64>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AreaRow {
    id: String,
    root: String,
    partition: Option<String>,
    directory: Option<PathBuf>,
    present: bool,
    measurable: bool,
    #[serde(flatten)] measure: Measured,
    budget_bytes: Option<u64>,
    entries: u64,
    over: bool,
    owner: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EntryRow { root: String, path: String, kind: &'static str, #[serde(flatten)] measure: Measured, entries: u64 }
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RootRow { id: String, directory: String, used_bytes: u64, budget_bytes: u64, partial: bool }
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    version: u8,
    workspace: PathBuf,
    generated_at_ms: u64,
    partitions: Vec<PartitionRow>,
    areas: Vec<AreaRow>,
    roots: Vec<RootRow>,
    retired: Vec<EntryRow>,
    undeclared: Vec<EntryRow>,
    machine: machine::Plan,
}

/// 📖️ Reads one bounded text record from the storage owner.
pub fn read_text(path: &Path, bound: usize) -> io::Result<String> {
    if !path.metadata()?.is_file() { return Err(io::Error::from(io::ErrorKind::InvalidData)); }
    let mut text = String::new();
    fs::File::open(path)?.take(bound as u64 + 1).read_to_string(&mut text)?;
    if text.len() > bound { return Err(io::Error::from(io::ErrorKind::InvalidData)); }
    Ok(text)
}

/// 🕰️ Reads the epoch clock shared by cache observations.
pub fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64 }

/// 🧮️ Where the machine total of the cache budget comes from: the environment, the machine file or the declared default.
pub fn machine_total_source(workspace: &Path) -> Option<&'static str> {
    let (_, root) = LEDGER.roots.iter().find(|(id, _)| id == "repository")?;
    machine::load_total(&workspace.join(&root.directory), None).ok().map(|total| total.source)
}

/// 🔄️ A valid shallow request describes only the native ledger operation.
pub struct Request { json: bool, deep: bool, budget: Option<String>, only: Option<BTreeSet<String>> }

/// 🧷️ Claims the authored shallow status arguments, leaving other cache operations with their owners.
pub fn parse(arguments: &[String]) -> Option<Result<Request, String>> {
    if arguments.first()?.as_str() != "status" || arguments.iter().any(|arg| matches!(arg.as_str(), "-h" | "--help" | "--tasks")) { return None; }
    let (mut json,mut deep) = (false,false);
    let mut budget = None;
    let mut area = None;
    let mut seen = BTreeSet::new();
    let mut arguments = arguments[1..].iter();
    while let Some(argument) = arguments.next() {
        let (name, value) = argument.split_once('=').map_or((argument.as_str(), None), |(key,value)| (key,Some(value)));
        if !seen.insert(name) { return Some(Err(render::both("error.repeated", &[("option",name.to_owned())]))); }
        match name {
            "--json" if value.is_none() => json = true,
            "--deep" if value.is_none() => deep = true,
            "--area" | "--budget" | "--language" => {
                let value = value.or_else(|| arguments.next().map(String::as_str));
                let Some(value) = value.filter(|value| !value.is_empty() && !value.starts_with("--")) else { return Some(Err(render::both("error.value", &[("option",name.to_owned())]))); };
                match name { "--area" => area = Some(value), "--budget" => budget = Some(value.to_owned()), _ => {} }
            }
            _ => return Some(Err(render::both("error.option", &[("option",argument.clone())]))),
        }
    }
    let only = area.map(|value| value.split(',').map(str::to_owned).collect::<BTreeSet<_>>());
    for id in area.into_iter().flat_map(|value| value.split(',')) {
        if id.is_empty() { return Some(Err(render::both("error.areaEmpty", &[]))); }
        if !matches!(id,"retired"|"undeclared") && !LEDGER.areas.iter().any(|area| area.id == id) { return Some(Err(render::both("error.area", &[("id",id.to_owned())]))); }
    }
    Some(Ok(Request { json, deep, budget, only }))
}

#[derive(Debug)]
enum ProbeError { Cancelled, Unavailable, Refused(String) }
fn check(cancelled: &dyn Fn() -> bool) -> Result<(),ProbeError> {
    if cancelled() { Err(ProbeError::Cancelled) } else { Ok(()) }
}

type Patterns = BTreeMap<String, PatternMatcher>;
fn patterns() -> Result<Patterns, ProbeError> {
    LEDGER.areas.iter().flat_map(|row| row.pattern.iter().chain(row.collect.as_ref().and_then(|collect| collect.units.as_ref()))).map(|pattern| {
        let compiled = PatternMatcher::compile(&pattern.replace("(?<pid>","(?:")).map_err(|_| ProbeError::Unavailable)?;
        Ok((pattern.clone(), compiled))
    }).collect()
}

fn size_budget(area: &Area) -> Option<u64> {
    if area.kind == Kind::Partition {
        let partition = &PARTITIONS[area.partition.as_ref()?];
        return Some(partition.capacity_bytes.min(partition.maximum_logical_bytes));
    }
    let budget = area.budget.as_ref()?;
    if budget.bytes.is_some() { return budget.bytes; }
    let limit = PARTITIONS[area.partition.as_ref()?].maximum_logical_bytes;
    if let Some(basis) = budget.basis_points { return Some((u128::from(limit) * u128::from(basis) / 10000) as u64); }
    let siblings: u64 = LEDGER.areas.iter().filter(|other| other.kind == Kind::Nested && other.partition == area.partition && other.id != area.id).filter_map(size_budget).sum();
    Some(limit.saturating_sub(siblings))
}

fn area_directory(workspace: &Path, roots: &BTreeMap<&str, PathBuf>, area: &Area) -> Option<PathBuf> {
    if area.kind == Kind::Nested {
        let base = workspace.join(&PARTITIONS[area.partition.as_ref()?].directory).join(observe::mount_name());
        return Some(area.directory.as_ref().map_or_else(|| base.clone(), |path| base.join(path)));
    }
    Some(roots[area.root.as_str()].join(area.directory.as_ref()?))
}

fn contains_path(base: &str, path: &str) -> bool {
    base == path || path.strip_prefix(base).is_some_and(|tail| tail.starts_with('/'))
}

fn names(base: &Path, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>,ProbeError> {
    let entries = fs::read_dir(base).map_err(|error| if error.kind() == io::ErrorKind::NotADirectory { ProbeError::Refused(String::new()) } else { ProbeError::Unavailable })?;
    let mut names = Vec::new();
    for entry in entries {
        check(cancelled)?;
        let name = entry.map_err(|_| ProbeError::Unavailable)?.file_name().into_string().map_err(|_| ProbeError::Unavailable)?;
        names.push(name);
        if names.len() > 200_000 { return Err(ProbeError::Unavailable); }
    }
    names.sort_unstable_by(|a,b| a.encode_utf16().cmp(b.encode_utf16()));
    Ok(names)
}

fn classify(root: &str, policy: &Root, name: &str, patterns: &Patterns) -> &'static str {
    if policy.ignored.iter().any(|item| item == name) { return "ignored"; }
    if LEDGER.retirements.iter().any(|row| row.within.is_some() && row.root == root && contains_path(&row.directory,name)) { return "retired"; }
    let first = name.split('/').next().unwrap_or(name);
    let areas = || LEDGER.areas.iter().filter(|area| area.root == root);
    let homes = || areas().filter(|area| area.kind != Kind::Nested).filter_map(|area| area.directory.as_deref());
    if areas().filter_map(|row| row.pattern.as_ref()).any(|pattern| matches_pattern(&patterns[pattern],first)) || homes().any(|home| contains_path(home,name)) { return "area"; }
    let retirements = || LEDGER.retirements.iter().filter(|row| row.root == root).map(|row| row.directory.as_str());
    if retirements().any(|home| contains_path(home,name)) { return "retired"; }
    if homes().chain(retirements()).any(|home| contains_path(name,home)) { return "container"; }
    let leaf = name.rsplit('/').next().unwrap_or(name);
    if policy.ignored.iter().any(|item| item == leaf) { "ignored" } else { "undeclared" }
}

fn matches_pattern(pattern: &PatternMatcher, name: &str) -> bool { pattern.is_match(name) }

fn matching(base: &Path, pattern: Option<&String>, patterns: &Patterns, cancelled: &dyn Fn() -> bool) -> Result<Vec<PathBuf>,ProbeError> {
    let Some(pattern) = pattern else { return Ok(vec![base.to_owned()]); };
    match names(base,cancelled) {
        Ok(names) => Ok(names.into_iter().filter(|name| matches_pattern(&patterns[pattern],name)).map(|name| base.join(name)).collect()),
        Err(ProbeError::Cancelled) => Err(ProbeError::Cancelled),
        Err(_) => Ok(Vec::new()),
    }
}

fn measured(sizes: &BTreeMap<String, SizeRecord>, key: &str, paths: &[PathBuf]) -> (bool, Measured) {
    if !paths.iter().any(|path| path.symlink_metadata().is_ok()) { return (false,Measured::UNKNOWN); }
    let measure = sizes.get(key).map_or(Measured::UNKNOWN, |record| Measured { used_bytes: Some(record.used_bytes), partial: record.partial, source: "recorded", recorded_at_ms: Some(record.at_ms) });
    (true,measure)
}

fn count(root: &mut RootRow, size: Measured) {
    root.used_bytes = root.used_bytes.saturating_add(size.used_bytes.unwrap_or(0));
    root.partial |= size.partial || size.used_bytes.is_none();
}

fn undeclared(root: &str, declared: &Root, base: &Path, patterns: &Patterns, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, ProbeError> {
    let mut pending = VecDeque::from([String::new()]);
    let mut found = Vec::new();
    while let Some(prefix) = pending.pop_front() {
        let result = names(&base.join(&prefix),cancelled);
        let listed = match result {
            Ok(rows) => rows,
            Err(ProbeError::Cancelled) => return Err(ProbeError::Cancelled),
            Err(ProbeError::Refused(_)) if !prefix.is_empty() => return Err(ProbeError::Refused(render::both("error.container",&[("path",format!("{root}:{prefix}"))]))),
            Err(_) => continue,
        };
        for name in listed {
            let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            match classify(root,declared,&path,patterns) { "undeclared" => found.push(path), "container" => pending.push_back(path), _ => {} }
        }
    }
    Ok(found)
}

fn read_sizes(path:&Path)->BTreeMap<String,SizeRecord> {
    read_text(path,8*1024*1024).ok().filter(|raw|SIZES_SCHEMA.validate_json(raw).is_ok())
        .and_then(|raw|serde_json::from_str::<SizeLedger>(&raw).ok()).map_or_else(BTreeMap::new,|ledger|ledger.records)
}

fn build_report(workspace: &Path, home: &Path, req: &Request, cancelled: &(dyn Fn() -> bool + Sync),progress:&dyn Fn(&str,u64)) -> Result<Report,ProbeError> {
    let generated = now_ms();
    let mut roots = BTreeMap::new();
    let mut root_rows = Vec::new();
    for (id,root) in &LEDGER.roots {
        let directory = root.directory.strip_prefix("~/").map_or_else(||workspace.join(&root.directory),|path|home.join(path));
        roots.insert(id.as_str(), directory);
        root_rows.push(RootRow { id: id.clone(), directory: root.directory.clone(), used_bytes: 0, budget_bytes: root.maximum_bytes, partial: false });
    }
    let size_path = roots["repository"].join(RUNTIME["sizeLedgerFile"].as_str().expect("size ledger name"));
    let selected = |id: &str| req.only.as_ref().is_none_or(|only| only.contains(id));
    let mut walk = if req.deep {
        if !cfg!(unix) || selected("retired") || selected("undeclared"){return Err(ProbeError::Unavailable);}
        let protected=LEDGER.areas.iter().filter(|area|selected(&area.id)).any(|area|{
            matches!(area.kind,Kind::Partition|Kind::Nested) || area_directory(workspace,&roots,area).is_some_and(|path|deep::overlaps_image(workspace,&path))
        });
        if protected {return Err(ProbeError::Unavailable);}
        Some(deep::Walk::new(workspace,cancelled,progress,generated))
    } else {None};
    let records = if req.deep { BTreeMap::new() } else { read_sizes(&size_path) };
    let mut sizes=|key:&str,paths:&[PathBuf]| match &mut walk {
        Some(walk)=>walk.measure(key,paths),
        None=>{let (present,measure)=measured(&records,key,paths); Ok((present,measure,0))}
    };
    let patterns = patterns()?;
    let partition_areas: Vec<_> = LEDGER.areas.iter().filter(|area| area.kind == Kind::Partition && selected(&area.id)).collect();
    let nested: Vec<_> = LEDGER.areas.iter().filter(|area| area.kind == Kind::Nested && selected(&area.id)).collect();
    let needed: BTreeSet<_> = partition_areas.iter().chain(&nested).filter_map(|row| row.partition.as_deref()).collect();
    let observations = observe::partitions(workspace,needed,&PARTITIONS,generated,cancelled)?;
    let mut partitions = Vec::new();
    let mut areas = Vec::new();
    let mut used = BTreeMap::new();
    for area in LEDGER.areas.iter().filter(|area| selected(&area.id) && (area.kind == Kind::Partition || area.kind == Kind::Control && area.managed.is_some())) {
        check(cancelled)?;
        let directory = area_directory(workspace,&roots,area).ok_or(ProbeError::Unavailable)?;
        let owner = area.managed.as_ref().ok_or(ProbeError::Unavailable)?.owner.clone();
        let budget_bytes = size_budget(area);
        if area.kind == Kind::Partition {
            let partition = area.partition.as_ref().ok_or(ProbeError::Unavailable)?;
            let state = &observations[partition.as_str()];
            partitions.push(PartitionRow { id: area.id.clone(), kind: "partition", directory, state: state.name, measure: state.measure, budget_bytes, capacity_bytes: state.capacity_bytes, owner, envelope_bytes: state.envelope_bytes, declared_bytes: Some(PARTITIONS[partition].capacity_bytes), recreate: area.recreate.as_deref()==Some("derived") && !elastic_size_admitted(partition, state.envelope_bytes), host_allocated_bytes: state.host_allocated_bytes, reclaimable_bytes: state.reclaimable_bytes });
        } else {
            let (present,measure,_) = sizes(&area.id,&[directory.clone()])?;
            if owner == "fleet" && present { count(root_rows.iter_mut().find(|row|row.id==area.root).unwrap(),measure); }
            partitions.push(PartitionRow { id: area.id.clone(), kind: "control", directory, state: if present { "directory" } else { "absent" }, measure, budget_bytes, capacity_bytes: None, owner, envelope_bytes: None, declared_bytes: None, recreate: false, host_allocated_bytes: None, reclaimable_bytes: None });
        }
    }
    let mut nested = nested;
    let remainder = |area: &Area| area.budget.as_ref().is_some_and(|budget| budget.remainder);
    nested.sort_by_key(|area|remainder(area));
    for area in &nested {
        check(cancelled)?;
        let state = &observations[area.partition.as_deref().ok_or(ProbeError::Unavailable)?];
        let directory = area_directory(workspace,&roots,area).ok_or(ProbeError::Unavailable)?;
        let (present,measurable,measure) = if matches!(state.name,"detached"|"absent") { (false,false,Measured::UNKNOWN) }
        else if remainder(area) {
            let measured = nested.iter().filter(|other|other.partition==area.partition && other.id!=area.id).map(|other|used.get(other.id.as_str()).copied()).collect::<Option<Vec<Measured>>>();
            let total = state.measure.used_bytes;
            let measure = match (total,measured) {
                (Some(total),Some(items)) if items.iter().all(|row| row.used_bytes.is_some()) => {
                    let recorded_at_ms = items.iter().filter_map(|item| item.recorded_at_ms).min();
                    Measured { used_bytes: Some(total.saturating_sub(items.iter().filter_map(|item|item.used_bytes).sum())), partial: state.measure.partial || items.iter().any(|item|item.partial), source: if recorded_at_ms.is_some() { "recorded" } else { "statfs" }, recorded_at_ms }
                }
                _ => Measured::UNKNOWN,
            };
            (true,total.is_some(),measure)
        } else {
            let paths = matching(&directory,area.collect.as_ref().and_then(|collect|collect.units.as_ref()),&patterns,cancelled)?;
            let (present,measure,_) = sizes(&area.id,&paths)?;
            used.insert(area.id.as_str(),measure);
            (present,true,measure)
        };
        areas.push(area_row(area,Some(directory),present,measurable,measure,0));
    }
    for area in LEDGER.areas.iter().filter(|area|selected(&area.id) && (area.kind == Kind::Tree || area.kind == Kind::Control && area.collect.is_some())) {
        check(cancelled)?;
        let directory = area_directory(workspace,&roots,area);
        let paths = match &directory { Some(path) => vec![path.clone()], None => matching(&roots[area.root.as_str()],area.pattern.as_ref(),&patterns,cancelled)? };
        let (present,measure,entries) = sizes(&area.id,&paths)?;
        if present { count(root_rows.iter_mut().find(|row|row.id==area.root).unwrap(),measure); }
        areas.push(area_row(area,directory,present,true,measure,entries));
    }
    let mut retired = Vec::new();
    let mut loose = Vec::new();
    if selected("retired") {
        for row in &LEDGER.retirements {
            check(cancelled)?;
            let path = format!("{}:{}",row.root,row.directory);
            let (present,measure,entries) = sizes(&format!("retired:{path}"),&[roots[row.root.as_str()].join(&row.directory)])?;
            if present {
                count(root_rows.iter_mut().find(|root|root.id==row.root).unwrap(),measure);
                retired.push(EntryRow { root: row.root.clone(),path,kind:"retired",measure,entries });
            }
        }
    }
    if selected("undeclared") {
        for ((id,root),total) in LEDGER.roots.iter().zip(&mut root_rows) {
            for name in undeclared(id,root,&roots[id.as_str()],&patterns,cancelled)? {
                check(cancelled)?;
                let path = format!("{id}:{name}");
                let (_,measure,entries) = sizes(&format!("undeclared:{path}"),&[roots[id.as_str()].join(name)])?;
                count(total,measure);
                loose.push(EntryRow { root:id.clone(),path,kind:"undeclared",measure,entries });
            }
        }
    }
    if let Some(walk)=walk { walk.publish(&size_path)?; }
    let total = machine::load_total(&roots["repository"],req.budget.as_deref()).map_err(ProbeError::Refused)?;
    let mut uses: Vec<_> = partitions.iter().filter(|row|row.kind=="partition").map(|row| machine::Use { id:row.id.clone(),used_bytes:row.measure.used_bytes.unwrap_or(0),envelope_bytes:row.envelope_bytes.or(row.capacity_bytes),allocated_bytes:observe::fixed_blocks(&row.directory),evictable_bytes:None }).collect();
    let protected: u64 = partitions.iter().filter(|row|row.kind=="control" && row.owner=="fleet").filter_map(|row|row.measure.used_bytes).sum();
    let used_bytes: u64 = root_rows.iter().map(|root|root.used_bytes).sum();
    uses.push(machine::Use{id:"loose".to_owned(),used_bytes,evictable_bytes:Some(used_bytes.saturating_sub(protected)),..machine::Use::default()});
    let volume = semio_framework_repo_preflight::physical::volume(workspace).ok();
    let machine = machine::plan(total,volume.map(|volume|volume.available_bytes),volume.map(|volume|volume.total_bytes),&uses);
    Ok(Report{version:1,workspace:workspace.to_owned(),generated_at_ms:generated,partitions,areas,roots:root_rows,retired,undeclared:loose,machine})
}

fn area_row(area: &Area, directory: Option<PathBuf>, present: bool, measurable: bool, measure: Measured, entries:u64) -> AreaRow {
    let budget_bytes = size_budget(area);
    AreaRow { id:area.id.clone(),root:area.root.clone(),partition:area.partition.clone(),directory,present,measurable,measure,budget_bytes,entries,over:measure.used_bytes.zip(budget_bytes).is_some_and(|(used,budget)|used>budget),owner:area.managed.as_ref().map(|owner|owner.owner.clone()) }
}

/// 📬️ Returns a complete output, an authored refusal, or an observation that the retained owner must handle.
pub enum Outcome { Output(String), Refused(String), Cancelled(String), Unavailable }

/// 🛑️ Returns the cancellation outcome used by native cache status callers.
pub fn cancelled_status(language: &str) -> Outcome {
    Outcome::Cancelled(render::text(language,"error.cancelled",&[]))
}

/// 🔬️ Runs a bounded shallow read using the machine's native filesystem observations.
pub fn run(workspace: &Path, home: &Path, request: &Request, language: &str, cancelled: &(dyn Fn() -> bool + Sync)) -> Outcome {
    run_with_progress(workspace,home,request,language,cancelled,&|_,_|{})
}

/// 📣️ Reports bounded progress for native deep measurements of loose cache areas.
pub fn run_with_progress(workspace: &Path, home: &Path, request: &Request, language: &str, cancelled: &(dyn Fn() -> bool + Sync), progress:&dyn Fn(&str,u64)) -> Outcome {
    match build_report(workspace,home,request,cancelled,progress) {
        Ok(report) if request.json => serde_json::to_string_pretty(&report).map_or(Outcome::Unavailable,Outcome::Output),
        Ok(report) => Outcome::Output(render::format(language,&report)),
        Err(ProbeError::Cancelled) => cancelled_status(language),
        Err(ProbeError::Unavailable) => Outcome::Unavailable,
        Err(ProbeError::Refused(message)) => Outcome::Refused(message),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
