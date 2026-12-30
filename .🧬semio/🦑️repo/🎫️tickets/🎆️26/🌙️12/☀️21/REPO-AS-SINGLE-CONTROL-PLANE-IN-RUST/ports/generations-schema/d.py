import pathlib,json
S=pathlib.Path("/private/tmp/claude-501/s/021920679700/scratchpad/t4"); T=S/"d/new"
M=T/"🧰️framework/🛍️products/🦑️repo/🔨️modules"; L=M/"📚️library"; N=L/"🏗️build/🕸️graph/🏭️native-producer"
def sub(p,a,b,n=1):
    t=p.read_text(); assert t.count(a)==n,(p.name,a,t.count(a)); p.write_text(t.replace(a,b))
schema=N/"🧬️schema/🔣️.json"
sub(schema,'        "directoriesFile": "directories.json",\n','''        "directoriesFile": "directories.json",
        "namesDirectory": ".cache/declared-names",
        "namesFile": "names.tsv",
        "progressIntervalMilliseconds": 1000,
''')
pol=N/"policy.rs"
sub(pol,'    pub directories_file: String,\n','    pub directories_file: String,\n    pub names_directory: String,\n    pub names_file: String,\n    pub progress_interval_milliseconds: u64,\n')
sub(pol,'directories_file: text("directoriesFile"), ','directories_file: text("directoriesFile"),\n        names_directory: text("namesDirectory"), names_file: text("namesFile"), progress_interval_milliseconds: number("progressIntervalMilliseconds"),\n        ')
sub(pol,'/// 🗣️ Renders one authored message','''/// 🚰️ Admits at most one periodic line per interval; a zero interval admits every line.
pub struct Pacer { every: Duration, last: Mutex<Option<Instant>> }

impl Pacer {
    /// 🚰️ A pacer that admits its first line at once.
    pub fn new(every: Duration) -> Self { Self { every, last: Mutex::new(None) } }

    /// 🚰️ Whether a line offered at this instant is written.
    pub fn admits(&self, now: Instant) -> bool {
        let mut last = self.last.lock().expect("pacer");
        if last.is_some_and(|last| now.saturating_duration_since(last) < self.every) { return false; }
        *last = Some(now);
        true
    }
}

/// 🗣️ Renders one authored message''')
pol.write_text(pol.read_text().replace('use std::sync::LazyLock;','use std::sync::{LazyLock, Mutex};\nuse std::time::{Duration, Instant};',1))

walk=N/"walk.rs"
sub(walk,'struct Listing { mtime: u128, roster: Vec<String>, sources: Vec<String>, children: Vec<String>, files: usize }','pub(crate) struct Listing { pub(crate) mtime: u128, pub(crate) roster: Vec<String>, sources: Vec<String>, pub(crate) children: Vec<String>, files: usize }')
sub(walk,'pub struct DirectoryStamps { rows: HashMap<String, Listing> }','pub struct DirectoryStamps { pub(crate) rows: HashMap<String, Listing> }')
sub(walk,'fn modified(path: &Path)','pub(crate) fn modified(path: &Path)')

(N/"memo.rs").write_text('''//! 🧠️ Remembers the declared names with the proofs that they still hold, so an unchanged tree is answered without a walk, a manifest parse or an inference.
//! @see ./🧪️tests/declared-names-memo.json

use super::infer::RootConfig;
use super::policy::POLICY;
use super::roster::Roster;
use super::stamps::{settled_nanos, stamp_of, Stamp};
use super::walk::{modified, DirectoryStamps};
use super::{parallel, Learned};
use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const CHUNK: usize = 512;

/// 📇️ The sorted names one derivation found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names { pub projects: Vec<String>, pub targets: Vec<String> }

/// 🔑️ Everything besides the tree that decides the names: the walk rules, the producer contract and the running executable.
pub fn key(rules: &Roster) -> String {
    let executable = std::env::current_exe().ok().and_then(|path| stamp_of(&path)).map(|stamp| (stamp.mtime.to_string(), stamp.size));
    sha256_hex(&serde_json::to_vec(&json!([rules.fingerprint(), super::policy::schema(), executable])).unwrap_or_default())
}

fn below(directory: &str, name: &str) -> String { if directory.is_empty() { name.to_owned() } else { format!("{directory}/{name}") } }

fn listing<'a>(children: impl IntoIterator<Item = &'a str>, files: impl IntoIterator<Item = &'a str>) -> String {
    let rows: BTreeSet<String> = children.into_iter().map(|name| format!("d/{name}")).chain(files.into_iter().map(|name| format!("f/{name}"))).collect();
    sha256_hex(rows.into_iter().collect::<Vec<_>>().join("\\n").as_bytes())
}

fn relisted(root: &Path, directory: &str, rules: &Roster, project: bool) -> Option<String> {
    let (mut children, mut files) = (Vec::new(), Vec::new());
    for entry in std::fs::read_dir(if directory.is_empty() { root.to_path_buf() } else { root.join(directory) }).ok()? {
        let entry = entry.ok()?;
        let kind = entry.file_type().ok()?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue; };
        if kind.is_dir() {
            if rules.descends(&name, &below(directory, &name), directory) { children.push(name); }
        } else if kind.is_file() && (POLICY.roster_suffixes.iter().any(|suffix| name.ends_with(suffix.as_str())) || (project && POLICY.config_files.contains(&name))) {
            files.push(name);
        }
    }
    Some(listing(children.iter().map(String::as_str), files.iter().map(String::as_str)))
}

fn proof(mtime: u128) -> u128 { if settled_nanos(mtime) { mtime } else { 0 } }

/// 📌️ Writes the names with one proof per walked directory and per read configuration file; nothing is written when a path does not fit a line.
pub(crate) fn remember(file: &Path, key: &str, names: &Names, walked: &DirectoryStamps, configs: &BTreeMap<String, RootConfig>, learned: &Learned) -> std::io::Result<()> {
    let mut text = serde_json::to_string(&json!({"version": 1, "key": key, "projects": names.projects, "targets": names.targets}))? + "\\n";
    for (directory, row) in &walked.rows {
        if directory.contains('\\n') { return Ok(()); }
        let config = configs.get(directory);
        let held = config.into_iter().flat_map(|config| config.files.iter().map(|(name, _)| name.as_str()));
        let digest = listing(row.children.iter().map(String::as_str), row.roster.iter().map(String::as_str).chain(held));
        text.push_str(&format!("d\\t{}\\t{}\\t{digest}\\t{directory}\\n", proof(row.mtime), u8::from(config.is_some())));
    }
    let stamps: HashMap<&str, Stamp> = learned.iter().map(|(path, stamp, _)| (path.as_str(), *stamp)).collect();
    for (directory, config) in configs {
        for (name, read) in &config.files {
            let path = below(directory, name);
            let Some(stamp) = stamps.get(path.as_str()) else { return Ok(()); };
            text.push_str(&format!("f\\t{}\\t{}\\t{}\\t{path}\\n", proof(stamp.mtime), stamp.size, read.sha256));
        }
    }
    super::seal::write_atomic(file, text.as_bytes())
}

enum Row<'a> { Directory { mtime: u128, project: bool, digest: &'a str, path: &'a str }, File { stamp: Stamp, digest: &'a str, path: &'a str } }

impl Row<'_> {
    fn parse(line: &str) -> Option<Row<'_>> {
        let mut parts = line.splitn(5, '\\t');
        let (kind, first, second, digest, path) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        match kind {
            "d" => Some(Row::Directory { mtime: first.parse().ok()?, project: second == "1", digest, path }),
            "f" => Some(Row::File { stamp: Stamp { mtime: first.parse().ok()?, size: second.parse().ok()? }, digest, path }),
            _ => None,
        }
    }

    /// 🔎️ `None` when the row no longer holds, otherwise the line that proves it from now on when its stamp moved.
    fn check(&self, root: &Path, rules: &Roster) -> Option<Option<String>> {
        match *self {
            Row::Directory { mtime, project, digest, path } => {
                let current = modified(&if path.is_empty() { root.to_path_buf() } else { root.join(path) })?;
                if current == mtime { return Some(None); }
                (relisted(root, path, rules, project)? == digest).then(|| (proof(current) != mtime).then(|| format!("d\\t{}\\t{}\\t{digest}\\t{path}", proof(current), u8::from(project))))
            }
            Row::File { stamp, digest, path } => {
                let current = stamp_of(&root.join(path))?;
                if current == stamp { return Some(None); }
                let text = super::read_file(&root.join(path))?;
                (sha256_hex(text.as_bytes()) == digest).then(|| (proof(current.mtime) != stamp.mtime).then(|| format!("f\\t{}\\t{}\\t{digest}\\t{path}", proof(current.mtime), current.size)))
            }
        }
    }
}

/// 🧠️ The remembered names when every proof still holds; `None` for a changed tree, a foreign file or a cancelled run.
pub fn recall(root: &Path, file: &Path, key: &str, rules: &Roster, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<Names> {
    let text = std::fs::read_to_string(file).ok()?;
    let (header, body) = text.split_once('\\n')?;
    let document: Value = serde_json::from_str(header).ok()?;
    if document["version"] != 1 || document["key"] != key { return None; }
    let lines: Vec<&str> = body.lines().collect();
    let chunks: Vec<(usize, &[&str])> = lines.chunks(CHUNK).enumerate().collect();
    let changed = AtomicBool::new(false);
    let moved = parallel::map(&chunks, threads, &|| cancelled() || changed.load(Ordering::Relaxed), &|(chunk, rows)| {
        let mut moved = Vec::new();
        for (index, line) in rows.iter().enumerate() {
            match Row::parse(line).and_then(|row| row.check(root, rules)) {
                Some(Some(next)) => moved.push((chunk * CHUNK + index, next)),
                Some(None) => {}
                None => { changed.store(true, Ordering::Relaxed); break; }
            }
        }
        moved
    })?;
    if changed.load(Ordering::Relaxed) || cancelled() { return None; }
    let names = |value: &Value| -> Option<Vec<String>> { value.as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect() };
    let found = Names { projects: names(&document["projects"])?, targets: names(&document["targets"])? };
    let moved: HashMap<usize, String> = moved.into_iter().flatten().collect();
    if !moved.is_empty() {
        let mut next = format!("{header}\\n");
        for (index, line) in lines.iter().enumerate() {
            next.push_str(moved.get(&index).map_or(*line, String::as_str));
            next.push('\\n');
        }
        let _ = super::seal::write_atomic(file, next.as_bytes());
    }
    Some(found)
}
''')

lib=N/"🦀️.rs"
sub(lib,'pub mod manifest;\n','pub mod manifest;\npub mod memo;\n')
sub(lib,'use policy::{message, POLICY};','use policy::{message, Pacer, POLICY};')
sub(lib,'pub cache: bool, pub closure_root: Option<PathBuf> }','pub cache: bool, pub closure_root: Option<PathBuf>, pub pace: Duration }')
sub(lib,'cache: true, closure_root: None }','cache: true, closure_root: None, pace: Duration::ZERO }')
sub(lib,'use std::time::Instant;','use std::time::{Duration, Instant};')
t=lib.read_text()
a=t.index('/// 📇️ The sorted project names or target names'); b=t.index('/// 🏭️ Discovers and infers the project graph')
t=t[:a]+'''/// 📇️ The sorted project names or target names the workspace declares, from the project declarations alone: no sealed generation and no seal. What it
/// learned is remembered beside the graph store, so the next call over an unchanged tree only verifies it.
pub fn declared_names(root: &Path, subject: &str, options: &Options, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Vec<String>, Error> {
    let language = options.language.as_str();
    let threads = options.threads.clamp(1, POLICY.maximum_threads);
    let rules = roster::Roster::new();
    let store = root.join(&POLICY.names_directory);
    let (file, key) = (store.join(&POLICY.names_file), memo::key(&rules));
    let pick = |names: memo::Names| if subject == "projects" { names.projects } else { names.targets };
    if cancelled() { return Err(Error::Cancelled); }
    if options.cache {
        if let Some(names) = memo::recall(root, &file, &key, &rules, threads, cancelled) { return Ok(pick(names)); }
    }
    let pacer = Pacer::new(options.pace);
    let periodic = |line: &str| if pacer.admits(Instant::now()) { progress(line) };
    let directories_file = store.join(&POLICY.directories_file);
    let directories = if options.cache { walk::DirectoryStamps::load(&directories_file, &rules) } else { walk::DirectoryStamps::default() };
    let walked = walk::walk(root, &rules, &directories, threads, cancelled, &|files| periodic(&message(language, "discovering", &[&files]))).ok_or(Error::Cancelled)?;
    let (project_files, cargo_files) = rules.candidates(walked.roster.iter().map(String::as_str));
    let (roots, with_project) = infer::roots_of(&project_files, &cargo_files);
    let stamps_file = store.join(&POLICY.stamps_file);
    let mut stamps = if options.cache { Stamps::load(&stamps_file) } else { Stamps::default() };
    let counts = (AtomicUsize::new(0), AtomicUsize::new(0));
    let (configs, learned) = configs_of(root, &roots, &stamps, (&counts.0, &counts.1), language, threads, cancelled, &periodic)?;
    let set = infer::project_set(&roots, &with_project, &configs);
    let empty = RootConfig::default();
    let owners = owners_of(&set);
    let targets: BTreeSet<String> = owners.iter().flat_map(|(directory, _)| {
        let config = configs.get(*directory).unwrap_or(&empty);
        infer::target_names(&infer::project_node(directory, config), config)
    }).collect();
    let projects: BTreeSet<String> = owners.values().map(|name| (*name).to_owned()).collect();
    let names = memo::Names { projects: projects.into_iter().collect(), targets: targets.into_iter().collect() };
    if options.cache {
        let _ = memo::remember(&file, &key, &names, &walked.learned, &configs, &learned);
        if walked.listed > 0 || directories.len() != walked.learned.len() { let _ = walked.learned.store(&directories_file, &rules); }
        if stamps.replace(learned) { let _ = stamps.store(&stamps_file); }
    }
    Ok(pick(names))
}

'''+t[b:]
t=t.replace('''    let directories_file = native_directory(root).join(&POLICY.directories_file);
    let directories = if options.cache { walk::DirectoryStamps::load(&directories_file, &rules) } else { walk::DirectoryStamps::default() };
    let walked = walk::walk(root, &rules, &directories, threads, cancelled, &|files| progress(&message''','''    let pacer = Pacer::new(options.pace);
    let periodic = |line: &str| if pacer.admits(Instant::now()) { progress(line) };
    let directories_file = native_directory(root).join(&POLICY.directories_file);
    let directories = if options.cache { walk::DirectoryStamps::load(&directories_file, &rules) } else { walk::DirectoryStamps::default() };
    let walked = walk::walk(root, &rules, &directories, threads, cancelled, &|files| periodic(&message''')
lib.write_text(t)
sub(lib,'&mut reused, read), language, threads, cancelled, progress)?;' if False else '(&reused, &read), language, threads, cancelled, progress)?;','(&reused, &read), language, threads, cancelled, &periodic)?;')
sub(lib,'progress(&message(language, "scanning", &[&seen, &scannable.len()]));','periodic(&message(language, "scanning", &[&seen, &scannable.len()]));')

q=L/"🏗️build/🗂️queries/🦀️.rs"
sub(q,'let options=producer::Options{language:language.to_string(),..producer::Options::default()};',
'''let pace=std::time::Duration::from_millis(if std::io::IsTerminal::is_terminal(&std::io::stderr()){0}else{producer::policy::POLICY.progress_interval_milliseconds});
                        let options=producer::Options{language:language.to_string(),pace,..producer::Options::default()};''')
ng=M/"⌨️cli/🧭️repo-cli/🏃️script-runtime/native_graph.rs"
sub(ng,'registry_source: Some(inputs.2), ..Options::default()','registry_source: Some(inputs.2), pace: pace(), ..Options::default()')
sub(ng,'fn seal(root: &Path,','''fn pace() -> std::time::Duration {
    let terminal = std::io::IsTerminal::is_terminal(&std::io::stderr());
    std::time::Duration::from_millis(if terminal { 0 } else { semio_framework_repo_graph_producer::policy::POLICY.progress_interval_milliseconds })
}

fn seal(root: &Path,''')

(N/"🧪️tests/declared-names-memo.json").write_text(json.dumps({
 "files":{"a/📋️project.json":"{\"name\":\"@semio/a\",\"targets\":{\"test\":{}}}","a/src/x.ts":"export const x = 1;\n","b/📋️project.json":"{\"name\":\"@semio/b\"}","README.md":"# root\n"},
 "cases":[
  {"name":"unchanged","remembered":True},
  {"name":"a source is added","write":{"a/src/y.ts":"export const y = 2;\n"},"remembered":True},
  {"name":"a manifest is written again unchanged","write":{"b/📋️project.json":"{\"name\":\"@semio/b\"}"},"remembered":True},
  {"name":"a manifest is renamed","write":{"b/📋️project.json":"{\"name\":\"@semio/c\"}"},"remembered":False},
  {"name":"a project is added","write":{"d/📋️project.json":"{\"name\":\"@semio/d\"}"},"remembered":False},
  {"name":"a configuration joins a project","write":{"a/package.json":"{\"name\":\"@semio/a\",\"scripts\":{\"lint\":\"x\"}}"},"remembered":False},
  {"name":"a project is removed","remove":["d"],"remembered":False}],
 "paced":{"intervalMilliseconds":1000,"offeredAt":[0,10,999,1000,1500,2100],"written":[True,False,False,True,False,True]}
},ensure_ascii=False,indent=2)+"\n")

tests=N/"🧪️tests/🦀️.rs"
sub(tests,'fn declared_names_come_from_the_declarations_alone_and_write_nothing() {','fn declared_names_come_from_the_declarations_alone_and_seal_nothing() {')
tests.write_text(tests.read_text()+'''
/// 🧠️ Every change the shared cases name is either proven harmless or derives again, and the answer always equals an uncached derivation.
#[test]
fn remembered_names_hold_exactly_while_the_declarations_do() {
    let case: Value = serde_json::from_str(include_str!("declared-names-memo.json")).unwrap();
    let root = workspace("remembered", case["files"].as_object().unwrap());
    let rules = super::roster::Roster::new();
    let file = root.join(&super::policy::POLICY.names_directory).join(&super::policy::POLICY.names_file);
    let recalled = || super::memo::recall(&root, &file, &super::memo::key(&rules), &rules, 4, &|| false);
    let derived = |cache: bool| ["projects", "targets"].map(|subject| super::declared_names(&root, subject, &Options { cache, threads: 4, ..Options::default() }, &|| false, &|_| {}).unwrap());
    assert!(recalled().is_none());
    derived(true);
    for row in case["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        for (path, text) in row["write"].as_object().into_iter().flatten() {
            let target = root.join(path);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, text.as_str().unwrap()).unwrap();
        }
        for path in row["remove"].as_array().into_iter().flatten() { std::fs::remove_dir_all(root.join(path.as_str().unwrap())).unwrap(); }
        assert_eq!(recalled().is_some(), row["remembered"].as_bool().unwrap(), "{name}");
        assert_eq!(derived(true), derived(false), "{name}");
        assert_eq!(recalled().map(|names| [names.projects, names.targets]), Some(derived(false)), "{name}");
    }
    assert!(!super::native_directory(&root).exists());
    std::fs::remove_dir_all(root).unwrap();
}

/// 🚰️ A pipe receives at most one periodic line per interval.
#[test]
fn periodic_lines_are_paced_on_the_shared_case() {
    let case: Value = serde_json::from_str(include_str!("declared-names-memo.json")).unwrap();
    let paced = &case["paced"];
    let pacer = super::policy::Pacer::new(std::time::Duration::from_millis(paced["intervalMilliseconds"].as_u64().unwrap()));
    let start = std::time::Instant::now();
    let written: Vec<bool> = paced["offeredAt"].as_array().unwrap().iter().map(|at| pacer.admits(start + std::time::Duration::from_millis(at.as_u64().unwrap()))).collect();
    assert_eq!(json!(written), paced["written"]);
}
''')
