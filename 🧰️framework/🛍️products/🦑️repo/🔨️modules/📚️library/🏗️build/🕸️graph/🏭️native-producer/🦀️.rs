//! 🏭️ Native parallel incremental project graph producer: roster discovery, manifest inference, edge resolution and generation sealing without any installed dependency.
//! @see ./🧬️schema/🔣️.json

pub mod assembly;
pub mod custody;
pub mod facts;
pub mod imports;
pub mod infer;
pub mod manifest;
pub mod native;
pub mod parallel;
pub mod policy;
pub mod resolve;
pub mod roster;
pub mod seal;
pub mod stamps;
pub mod targets;
pub mod walk;

use infer::{Read, RootConfig};
use policy::{message, POLICY};
use resolve::{Edge, ProjectImports, World};
use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use stamps::{stamp_of, Stamp, Stamps};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// ⚙️ What one production run is asked to do.
pub struct Options { pub threads: usize, pub language: String, pub output: Option<PathBuf>, pub identity: Option<String>, pub registry_source: Option<String>, pub implementation: Option<String>, pub cache: bool, pub closure_root: Option<PathBuf> }

impl Default for Options {
    fn default() -> Self { Self { threads: parallel::default_threads(), language: "en".to_owned(), output: None, identity: None, registry_source: None, implementation: None, cache: true, closure_root: None } }
}

/// 📋️ What one production run sealed.
#[derive(Debug)]
pub struct Report { pub generation: u64, pub manifest: String, pub unchanged: bool, pub projects: usize, pub targets: usize, pub edges: usize, pub reused: usize, pub read: usize, pub milliseconds: u128, pub phases: Vec<(&'static str, u128)>, pub graph: Value }

/// 🛑️ Why a run produced nothing.
#[derive(Debug)]
pub enum Error { Cancelled, Io(std::io::Error) }

impl From<std::io::Error> for Error { fn from(error: std::io::Error) -> Self { Self::Io(error) } }

/// 📁️ The directory that holds the native generations and stamps of a workspace.
pub fn native_directory(root: &Path) -> PathBuf { root.join(&POLICY.cache_directory) }

fn generations(options: &Options, root: &Path) -> PathBuf { options.output.clone().unwrap_or_else(|| native_directory(root)).join(&POLICY.generation_directory) }

fn read_file(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > POLICY.maximum_file_bytes { return None; }
    Some(String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned())
}

fn read_config(file: &str, path: &str, text: &str) -> Read {
    let manifest = manifest::parse_manifest(path, text);
    let (ok, name) = match file {
        "Cargo.toml" => manifest::config_name(file, text).map_or((false, None), |name| (true, name)),
        "go.mod" => (true, None),
        _ => manifest::config_name(file, text).map_or((false, None), |name| (true, name)),
    };
    Read { ok, name, manifest, sha256: sha256_hex(text.as_bytes()) }
}

type Learned = Vec<(String, Stamp, Value)>;

/// 🏭️ Discovers and infers the project graph of a workspace in parallel; only inputs whose stamp changed are read again.
pub fn prepare(root: &Path, options: &Options, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Prepared, Error> {
    let started = Instant::now();
    let mut timings: Vec<(&'static str, u128)> = Vec::new();
    let mark = Instant::now();
    let language = options.language.as_str();
    let threads = options.threads.clamp(1, POLICY.maximum_threads);
    let rules = roster::Roster::new();
    let directories_file = native_directory(root).join(&POLICY.directories_file);
    let directories = if options.cache { walk::DirectoryStamps::load(&directories_file, &rules) } else { walk::DirectoryStamps::default() };
    let walked = walk::walk(root, &rules, &directories, threads, cancelled, &|files| progress(&message(language, "discovering", &[&files]))).ok_or(Error::Cancelled)?;
    timings.push(("walk", mark.elapsed().as_millis()));
    let mark = Instant::now();
    let (project_files, cargo_files) = rules.candidates(walked.roster.iter().map(String::as_str));
    let (roots, with_project) = infer::roots_of(&project_files, &cargo_files);
    let cache = native_directory(root).join(&POLICY.stamps_file);
    let mut stamps = if options.cache { Stamps::load(&cache) } else { Stamps::default() };
    let (reused, read) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let done = AtomicUsize::new(0);
    let loaded = parallel::map(&roots, threads, cancelled, &|directory: &String| {
        let mut config = RootConfig::default();
        let mut learned: Learned = Vec::new();
        for file in &POLICY.config_files {
            let path = if directory.is_empty() { file.clone() } else { format!("{directory}/{file}") };
            let absolute = root.join(&path);
            let Some(stamp) = stamp_of(&absolute) else { continue; };
            let cached = stamps.reuse(&path, stamp).and_then(Read::from_value);
            let value = match cached {
                Some(value) => { reused.fetch_add(1, Ordering::Relaxed); value }
                None => {
                    read.fetch_add(1, Ordering::Relaxed);
                    let Some(text) = read_file(&absolute) else { continue; };
                    read_config(file, &path, &text)
                }
            };
            learned.push((path, stamp, value.to_value()));
            config.files.push((file.clone(), value));
        }
        let seen = done.fetch_add(1, Ordering::Relaxed) + 1;
        if seen % POLICY.progress_stride == 0 { progress(&message(language, "reading", &[&seen, &roots.len()])); }
        (config, learned)
    }).ok_or(Error::Cancelled)?;
    let mut configs: BTreeMap<String, RootConfig> = BTreeMap::new();
    let mut learned: Learned = Vec::new();
    for (root_name, (config, rows)) in roots.iter().zip(loaded) { configs.insert(root_name.clone(), config); learned.extend(rows); }
    timings.push(("read", mark.elapsed().as_millis()));
    let mark = Instant::now();
    let set = infer::project_set(&roots, &with_project, &configs);
    let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
    for row in set["projects"].as_array().into_iter().flatten() {
        let (Some(name), Some(directory)) = (row["name"].as_str(), row["root"].as_str()) else { continue; };
        if set["names"][name] == directory { owners.insert(directory, name); }
    }
    let world = World { owners, configs: &configs };
    let scannable: Vec<(&String, &str)> = walked.sources.iter().filter_map(|file| world.owner_of(file).filter(|name| *name != POLICY.ownerless_project).map(|name| (file, name))).collect();
    let scanned = AtomicUsize::new(0);
    let scans = parallel::map(&scannable, threads, cancelled, &|(file, _): &(&String, &str)| {
        let Some(stamp) = stamp_of(&root.join(file.as_str())) else { return None; };
        let specifiers: Vec<String> = match stamps.reuse(file, stamp).and_then(|value| value.as_array()) {
            Some(held) => { reused.fetch_add(1, Ordering::Relaxed); held.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect() }
            None => { read.fetch_add(1, Ordering::Relaxed); imports::specifiers(&read_file(&root.join(file.as_str())).unwrap_or_default()) }
        };
        let seen = scanned.fetch_add(1, Ordering::Relaxed) + 1;
        if seen % (POLICY.progress_stride * 16) == 0 { progress(&message(language, "scanning", &[&seen, &scannable.len()])); }
        Some((file.to_string(), stamp, specifiers))
    }).ok_or(Error::Cancelled)?;
    let mut by_project: BTreeMap<String, ProjectImports> = BTreeMap::new();
    for ((file, project), scan) in scannable.iter().zip(scans) {
        let Some((_, stamp, specifiers)) = scan else { continue; };
        learned.push(((*file).clone(), stamp, json!(specifiers)));
        let test = is_test(file);
        let facts = by_project.entry((*project).to_owned()).or_default();
        for specifier in specifiers {
            if specifier.starts_with('.') {
                let target = resolve::join(roster::dir_of(file), &specifier).and_then(|path| world.owner_of(&path).map(str::to_owned));
                if let Some(target) = target { (if test { &mut facts.relative_test } else { &mut facts.relative_production }).insert(target); }
            } else {
                (if test { &mut facts.test } else { &mut facts.production }).insert(specifier);
            }
        }
    }
    timings.push(("scan", mark.elapsed().as_millis()));
    let mark = Instant::now();
    let (edges, externals) = resolve::edges(&world, &by_project, &POLICY.ownerless_project);
    let scripts: BTreeSet<&str> = walked.sources.iter().filter(|file| file.rsplit('/').next() == Some(targets::script_basename())).map(|file| roster::dir_of(file)).collect();
    let sealing = assemble(&world, &set, &edges, &externals, &roots, &scripts, &root.to_string_lossy(), options)?;
    let graph = json!({"version": 1, "set": set, "nodes": sealing.owners.iter().map(|owner| (owner.name.clone(), owner.node.clone())).collect::<BTreeMap<_, _>>(),
        "edges": edges.iter().map(|edge| json!({"from": edge.from, "to": edge.to, "kind": edge.kind})).collect::<Vec<_>>(),
        "externals": externals.iter().map(|(name, list)| (name.clone(), list.iter().cloned().collect::<Vec<_>>())).collect::<BTreeMap<_, _>>()});
    timings.push(("assemble", mark.elapsed().as_millis()));
    let mark = Instant::now();
    if options.cache && stamps.replace(learned) { stamps.store(&cache)?; }
    if options.cache && (walked.listed > 0 || directories.len() != walked.learned.len()) { walked.learned.store(&directories_file, &rules)?; }
    timings.push(("stamps", mark.elapsed().as_millis()));
    let (reused, read) = (reused.load(Ordering::Relaxed), read.load(Ordering::Relaxed));
    Ok(Prepared { sealing, graph, edges: edges.len(), reused, read, started, timings })
}

/// 📋️ Everything one production run learned before it seals.
pub struct Prepared { pub sealing: seal::Sealing, pub graph: Value, pub edges: usize, pub reused: usize, pub read: usize, started: Instant, timings: Vec<(&'static str, u128)> }

impl Prepared {
    fn report(self, sealed: seal::Sealed, mark: Instant, language: &str, progress: &(dyn Fn(&str) + Sync)) -> Report {
        let mut timings = self.timings;
        timings.push(("seal", mark.elapsed().as_millis()));
        let milliseconds = self.started.elapsed().as_millis();
        let projects = self.sealing.owners.len();
        let targets: usize = self.sealing.owners.iter().map(|owner| owner.targets.len()).sum();
        let counts: [&dyn std::fmt::Display; 7] = [&sealed.generation, &projects, &targets, &self.edges, &self.reused, &self.read, &milliseconds];
        progress(&if sealed.unchanged { message(language, "unchanged", &[counts[0], counts[1], counts[2], counts[3], counts[6]]) } else { message(language, "sealed", &counts) });
        Report { generation: sealed.generation, manifest: sealed.manifest, unchanged: sealed.unchanged, projects, targets, edges: self.edges, reused: self.reused, read: self.read, milliseconds, phases: timings, graph: self.graph }
    }
}

/// 🏭️ Discovers, infers and seals the project graph into the native generation directory.
pub fn produce(root: &Path, options: &Options, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Report, Error> {
    seal_native(prepare(root, options, cancelled, progress)?, root, options, cancelled, progress)
}

/// 🔏️ Seals a prepared graph into the native generation directory of the workspace.
pub fn seal_native(prepared: Prepared, root: &Path, options: &Options, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Report, Error> {
    let mark = Instant::now();
    progress(&message(options.language.as_str(), "sealing", &[&"…"]));
    let sealed = seal::seal(&generations(options, root), &prepared.sealing, options.threads.clamp(1, POLICY.maximum_threads), cancelled)?;
    Ok(prepared.report(sealed, mark, options.language.as_str(), progress))
}

/// 🔏️ Seals a prepared graph into the custody store of the repository: claim, leases, documents, member index and pointer follow the protocol of the original writer.
pub fn publish(prepared: Prepared, store: &dyn custody::Store, options: &Options, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Report, Error> {
    let mark = Instant::now();
    progress(&message(options.language.as_str(), "sealing", &[&"…"]));
    let sealed = custody::publish(store, &prepared.sealing, options.language.as_str(), options.threads.clamp(1, POLICY.maximum_threads), cancelled, progress).map_err(|error| match error { custody::Failure::Cancelled => Error::Cancelled, custody::Failure::Io(error) => Error::Io(error) })?;
    Ok(prepared.report(sealed, mark, options.language.as_str(), progress))
}

fn is_test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    POLICY.test_infixes.iter().any(|infix| name.contains(infix.as_str())) || path.split('/').rev().skip(1).any(|part| POLICY.test_directories.iter().any(|directory| directory == part))
}

fn display_root(root: &str) -> String { if root.is_empty() { ".".to_owned() } else { root.to_owned() } }

fn native_project(world: &World<'_>, root: &str, config: &RootConfig) -> bool {
    let native_root = config.files.iter().find_map(|(_, read)| read.manifest["nativeRoot"].as_str().filter(|path| !path.is_empty())).unwrap_or(root);
    world.configs.get(native_root).and_then(|at| at.get("Cargo.toml")).is_some_and(|read| read.manifest["name"].is_string())
}

#[allow(clippy::too_many_arguments)]
fn assemble(world: &World<'_>, set: &Value, edges: &[Edge], externals: &BTreeMap<String, BTreeSet<String>>, roots: &[String], scripts: &BTreeSet<&str>, workspace: &str, options: &Options) -> Result<seal::Sealing, Error> {
    let mut owners = Vec::new();
    let mut unavailable = Vec::new();
    let empty = RootConfig::default();
    let mut outgoing: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
    for edge in edges { outgoing.entry(edge.from.as_str()).or_default().push(edge); }
    let natives = native::Native::new(Path::new(workspace), world.owners.iter().map(|(root, name)| ((*root).to_owned(), (*name).to_owned())).collect());
    let mut locks: BTreeMap<String, String> = BTreeMap::new();
    for (root, name) in &world.owners {
        let config = world.configs.get(*root).unwrap_or(&empty);
        let node = infer::project_node(root, config);
        let facts: Vec<(String, String)> = config.files.iter().map(|(file, read)| (if root.is_empty() { file.clone() } else { format!("{root}/{file}") }, read.sha256.clone())).collect();
        let targets = infer::target_names(&node, config);
        let configuration = config.files.iter().find(|(file, _)| file == roster::PROJECT_BASENAME).or_else(|| config.files.iter().find(|(file, _)| file == "Cargo.toml")).map(|(file, read)| (if root.is_empty() { file.clone() } else { format!("{root}/{file}") }, read.sha256.clone()));
        let cargo = config.get("Cargo.toml").filter(|read| read.manifest["name"].is_string()).map(|_| if root.is_empty() { "Cargo.toml".to_owned() } else { format!("{root}/Cargo.toml") });
        let shown = display_root(root);
        let native_root = config.files.iter().find_map(|(_, read)| read.manifest["nativeRoot"].as_str().filter(|path| !path.is_empty())).map_or_else(|| shown.clone(), str::to_owned);
        let session = std::cell::RefCell::new(native::Session::default());
        let stage = targets::Stage { native: &natives, session: &session, native_root: &native_root };
        let owner = targets::Owner { name, root: &shown, workspace, owns_script: scripts.contains(*root), native: native_project(world, root, config), stage: Some(stage) };
        let order = native::ordered_keys(&std::fs::read_to_string(Path::new(workspace).join(if root.is_empty() { roster::PROJECT_BASENAME.to_owned() } else { format!("{root}/{}", roster::PROJECT_BASENAME) })).unwrap_or_default(), "targets");
        let project = match assembly::project_document(&owner, &node, config.files.iter().find(|(_, read)| read.manifest["format"] == "project.json").map_or(&Value::Null, |(_, read)| &read.manifest["declared"]), cargo.as_deref(), &order) {
            Ok(mut project) => {
                let held = session.borrow().locks.clone();
                if let Err(reason) = assembly::expand_locks(&mut project, &held) {
                    let (source, sha256) = configuration.unwrap_or_default();
                    unavailable.push(json!({"root": display_root(root), "source": source, "sha256": sha256, "reason": reason}));
                    continue;
                }
                locks.extend(held);
                project
            }
            Err(reason) => {
                let (source, sha256) = configuration.unwrap_or_default();
                unavailable.push(json!({"root": display_root(root), "source": source, "sha256": sha256, "reason": reason}));
                continue;
            }
        };
        let edge_rows = outgoing.get(*name).into_iter().flatten().map(|edge| json!({"source": name, "target": edge.to, "type": edge.kind})).collect();
        owners.push(seal::Owner { name: (*name).to_owned(), root: display_root(root), targets, node, project, edges: edge_rows, config: configuration.map(|row| row.0), facts });
    }
    let kept: BTreeSet<&str> = owners.iter().map(|owner| owner.name.as_str()).collect();
    let kept: BTreeSet<String> = kept.into_iter().map(str::to_owned).collect();
    for owner in &mut owners { owner.edges.retain(|edge| edge["target"].as_str().is_some_and(|target| kept.contains(target))); }
    owners.sort_by(|left, right| left.name.cmp(&right.name));
    for row in set["projects"].as_array().into_iter().flatten().filter(|row| row["unavailable"] == true) {
        let root = row["root"].as_str().unwrap_or("");
        let config = world.configs.get(root).unwrap_or(&empty);
        let file = if row["files"].as_array().is_some_and(|files| files.iter().any(|file| file == roster::PROJECT_BASENAME)) { roster::PROJECT_BASENAME } else { "Cargo.toml" };
        let Some(read) = config.get(file) else { continue; };
        unavailable.push(json!({"root": display_root(root), "source": if root.is_empty() { file.to_owned() } else { format!("{root}/{file}") }, "sha256": read.sha256, "reason": "unparseable"}));
    }
    unavailable.sort_by(|left, right| left["root"].as_str().cmp(&right["root"].as_str()));
    let closures = options.closure_root.clone().unwrap_or_else(|| native_directory(Path::new(workspace))).join(&POLICY.lock_directory);
    for (environment, text) in &locks {
        let Some(key) = environment.strip_prefix("SEMIO_CARGO_LOCK_") else { continue; };
        let path = closures.join(format!("{key}.json"));
        if !path.exists() { seal::write_atomic(&path, text.as_bytes())?; }
    }
    let package_names: BTreeMap<&str, Vec<&str>> = world.owners.iter().map(|(root, name)| (*name, vec![*root])).collect();
    let digest = |value: &Value| sha256_hex(&serde_json::to_vec(value).unwrap_or_default());
    let membership_rows: Vec<Value> = roots.iter().map(|root| json!([root, world.configs.get(root).map(|config| config.files.iter().map(|(file, read)| json!([file, read.sha256])).collect::<Vec<_>>())])).collect();
    Ok(seal::Sealing {
        identity: options.identity.clone().unwrap_or_else(|| sha256_hex(b"semio-native-graph-producer-v1")),
        registry_source: options.identity.as_ref().and(options.registry_source.clone()),
        implementation: options.implementation.clone().unwrap_or_else(|| digest(&json!([policy::schema(), env!("CARGO_PKG_VERSION")]))),
        env: digest(&json!([package_names, externals.keys().collect::<Vec<_>>()])),
        membership: digest(&json!(membership_rows)),
        owners,
        global: json!({"version": 1, "producer": "native", "set": set, "edges": [], "externalNodes": {}, "unavailable": unavailable, "externals": externals.iter().map(|(name, list)| (name.clone(), list.iter().cloned().collect::<Vec<_>>())).collect::<BTreeMap<_, _>>()}),
        unavailable,
    })
}

/// ♻️ Invalidates the native generation of a workspace and drops its stamps; `None` when nothing was ever sealed.
pub fn reset(root: &Path, output: Option<&Path>) -> Result<Option<u64>, Error> {
    let base = output.map_or_else(|| native_directory(root), Path::to_path_buf);
    let tombstone = seal::invalidate(&base.join(&POLICY.generation_directory), "reset")?;
    let _ = std::fs::remove_file(base.join(&POLICY.stamps_file));
    Ok(tombstone)
}

/// ♻️ Purges and invalidates the custody store of a repository: the tombstone generation, `None` when no pointer existed.
pub fn reset_custody(store: &dyn custody::Store, language: &str, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync), purge: &dyn Fn() -> std::io::Result<()>) -> Result<Option<u64>, Error> {
    custody::reset(store, language, cancelled, progress, purge).map_err(|error| match error { custody::Failure::Cancelled => Error::Cancelled, custody::Failure::Io(error) => Error::Io(error) })
}

/// 📖️ The sealed manifest of the native generation of a workspace, when one is sealed.
pub fn current_manifest(root: &Path, output: Option<&Path>) -> Option<Value> {
    let directory = output.map_or_else(|| native_directory(root), Path::to_path_buf).join(&POLICY.generation_directory);
    seal::read_current(&directory).map(|(_, manifest)| manifest)
}

/// 📇️ The sorted project names or target names of the sealed native generation.
pub fn catalogue_names(root: &Path, subject: &str) -> Option<Vec<String>> {
    let manifest = current_manifest(root, None)?;
    let rows = manifest["owners"].as_object()?;
    let names: BTreeSet<String> = if subject == "projects" { rows.keys().cloned().collect() } else { rows.values().flat_map(|row| row["targets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect() };
    Some(names.into_iter().collect())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
