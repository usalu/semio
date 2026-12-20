//! ♻️ Native `repo reset`: purges the retained graph leaves and tombstones the custody pointer under the original leases; the tool-local state is reset by the retained command that follows.
//! @see ../🧬️schema/🔣️.json

use semio_framework_repo_cli_launcher_context::{observe_cancellation, self as version};
use semio_framework_repo_cache_custody::{write_existing_repository_graph, GraphGenerationWriter, GraphLeaseHold, GraphReservationError, ServingCopy};
use semio_framework_repo_graph_producer::custody::{Hold, Store};
use semio_framework_repo_library_build_graph::{project_reset, public_catalogue};
use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CONTRACT: &str = include_str!("../../../🧬️schema/🗑️reset.json");
const MAXIMUM_SECONDS: u64 = 600;

struct Held(GraphLeaseHold);

impl Hold for Held {
    fn original(&self) -> bool { self.0.original() }
}

struct Leased<'a> { writer: &'a GraphGenerationWriter<'a>, directory: PathBuf, root: String, workspace: String, cancelled: &'a (dyn Fn() -> bool + Sync) }

fn failure(error: GraphReservationError) -> io::Error { io::Error::other(format!("graph store refused: {error:?}")) }

impl Store for Leased<'_> {
    fn directory(&self) -> &Path { &self.directory }
    fn root(&self) -> &str { &self.root }
    fn workspace(&self) -> &str { &self.workspace }
    fn recheck(&self) -> io::Result<()> { self.writer.recheck(self.cancelled).map_err(failure) }
    fn try_hold(&self, resource: &str) -> io::Result<Option<Box<dyn Hold + '_>>> {
        Ok(self.writer.try_hold(resource, self.cancelled).map_err(failure)?.map(|held| Box::new(Held(held)) as Box<dyn Hold>))
    }
    fn retain(&self, stamp: &str, files: &[String]) -> io::Result<()> {
        let mount = self.writer.root();
        ServingCopy::beside_mount(mount).publish(mount, stamp, files, self.cancelled).map(|_| ()).map_err(failure)
    }
}

/// 🏪️ Opens the existing graph store of the repository for one native writer and hands the writer's store to the body.
pub fn with_store<R>(root: &Path, env: &dyn Fn(&str) -> Option<String>, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync),
    body: impl FnOnce(&dyn Store, &Path) -> R) -> Result<R, GraphReservationError> {
    let backend = public_catalogue::storage_backend(root, env, cancelled).ok_or(GraphReservationError::Unsupported)?;
    let budget = machine_state::path(root, [".cache/b"], env);
    let deadline = Instant::now() + Duration::from_secs(MAXIMUM_SECONDS);
    write_existing_repository_graph(&budget, backend, deadline, cancelled, progress, |writer| {
        let store = Leased { writer, directory: writer.root().join("generations"), root: writer.root().display().to_string(), workspace: root.display().to_string(), cancelled };
        Ok(body(&store, writer.root()))
    })
}

fn kind(meta: &std::fs::Metadata) -> &'static str {
    if meta.file_type().is_symlink() { "symlink" } else if meta.is_file() { "file" } else if meta.is_dir() { "directory" } else { "other" }
}

#[cfg(unix)]
fn facts(meta: &std::fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.nlink(), meta.dev())
}

#[cfg(not(unix))]
fn facts(_: &std::fs::Metadata) -> (u64, u64) { (1, 0) }

/// 📋️ Plans the retained leaves of the store root that a reset removes with the same plan the retained command uses.
fn purge(store: &dyn Store, mount: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> io::Result<()> {
    let contract: Value = serde_json::from_str(CONTRACT).map_err(io::Error::other)?;
    let device = facts(&std::fs::symlink_metadata(mount)?).1;
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(mount)?.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue; };
        let meta = std::fs::symlink_metadata(entry.path())?;
        let (links, device) = facts(&meta);
        entries.push(json!({"name": name, "kind": kind(&meta), "links": links, "bytes": meta.len(), "device": device}));
    }
    let pointer = semio_framework_repo_graph_producer::seal::read_pointer(store.directory());
    let request = json!({"version": 1, "operation": "reset-plan", "contract": contract, "inventory": {"device": device, "entries": entries}, "pointer": pointer});
    let answer = project_reset(&request.to_string(), 75, cancelled).map_err(|code| io::Error::other(format!("reset plan refused ({code})")))?;
    let plan: Value = serde_json::from_slice(&answer).map_err(io::Error::other)?;
    for name in plan["plan"]["selected"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let path = mount.join(name);
        if std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) { std::fs::remove_file(path)?; }
    }
    Ok(())
}

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if let Some(rest) = word.strip_prefix(flag) {
            if let Some(found) = rest.strip_prefix('=') { return Some(found); }
            if rest.is_empty() { return words.next(); }
        }
    }
    None
}

/// ♻️ Resets the graph custody natively and lets the retained command reset the tool-local state; `None` hands the whole command to the retained one.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let language = if value(argv, "--language").map(str::to_owned).or_else(|| env("LANG")).is_some_and(|text| text.starts_with("de")) { "de" } else { "en" };
    let cancelled = observe_cancellation()?;
    let say = |line: &str| eprintln!("{line}");
    let outcome = with_store(root, &env, &cancelled, &say, |store, mount| {
        semio_framework_repo_graph_producer::reset_custody(store, language, &cancelled, &say, &|| purge(store, mount, &cancelled))
    }).ok()?;
    match outcome {
        Ok(_) => { std::env::set_var(semio_framework_repo_graph_producer::policy::RESET_DONE, "1"); let _ = semio_framework_repo_graph_producer::reset(root, None); None }
        Err(semio_framework_repo_graph_producer::Error::Cancelled) => Some(130),
        Err(semio_framework_repo_graph_producer::Error::Io(error)) => { eprintln!("{error}"); Some(1) }
    }
}
