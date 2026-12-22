//! 🔐️ Publishes a built generation into the graph custody store with the protocol of the original writer: the scope lease, a structural slice claim with its progress, content-addressed documents with member index rows, a fenced compare-and-swap of the pointer under the facts lease and the retention sweep.
//! @see ../🕰️generations/🔐️custody/🧬️schema/🔣️.json
//! @see ../🕰️generations/🧬️schema/🔣️.json

use super::policy::message;
use super::seal::{self, Built, Leaf, Sealed, Sealing};
use super::parallel;
use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static SERIAL: AtomicU64 = AtomicU64::new(0);

/// 📏️ The declared custody constants: the generation policy, the custody policy and the member index protocol.
struct Rules { grace: u64, ask_grace: u64, claims: String, buckets: u64, index_file: String, header: String, append: usize }

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let runtime = super::policy::runtime();
    let (generations, custody, members) = (&runtime["generations"]["definitions"]["Policy"]["const"], &runtime["custody"]["definitions"]["Policy"]["const"], &runtime["members"]["definitions"]["Protocol"]["const"]);
    Rules { grace: generations["graceMilliseconds"].as_u64().expect("grace"), ask_grace: custody["askGraceMilliseconds"].as_u64().expect("ask grace"), claims: custody["directory"].as_str().expect("claims").to_owned(),
        buckets: runtime["writers"]["definitions"]["GraphScopeWriterProtocol"]["const"]["buckets"].as_u64().expect("buckets"), index_file: members["file"].as_str().expect("index").to_owned(),
        header: members["header"].as_str().expect("header").to_owned(), append: members["maximumAppendBytes"].as_u64().expect("append") as usize }
});

/// 🛑️ Why a publication produced nothing.
#[derive(Debug)]
pub enum Failure { Cancelled, Io(io::Error) }

impl From<io::Error> for Failure { fn from(error: io::Error) -> Self { Self::Io(error) } }

impl From<super::Error> for Failure {
    fn from(error: super::Error) -> Self {
        match error { super::Error::Cancelled => Self::Cancelled, super::Error::Io(error) => Self::Io(error) }
    }
}

fn other(text: &str) -> Failure { Failure::Io(io::Error::other(text.to_owned())) }

/// 🔒️ A held lease; dropping it gives the resource back.
pub trait Hold {
    /// 🧷️ Whether the lease still covers the original named resource.
    fn original(&self) -> bool { true }
}

/// 🏪️ The custody store a generation is published into: its generation directory, the names its leases are keyed by and the exclusive lease port.
pub trait Store {
    /// 📁️ The `generations` directory of the graph store.
    fn directory(&self) -> &Path;
    /// 💽️ The mounted root of the graph store as the lease resources name it.
    fn root(&self) -> &str;
    /// 🗂️ The absolute workspace root as the facts lease names it.
    fn workspace(&self) -> &str;
    /// 🔁️ Rechecks the physical identity of the store.
    fn recheck(&self) -> io::Result<()>;
    /// 🔑️ Takes the exclusive lease of a resource now, or answers `None` while another holder has it.
    fn try_hold(&self, resource: &str) -> io::Result<Option<Box<dyn Hold + '_>>>;
    /// 🪞️ Retains the given files of the mounted store, which are exactly the current sealed generation, where readers find them without the mount; stores without a retained copy do nothing.
    fn retain(&self, _stamp: &str, _files: &[String]) -> io::Result<()> { Ok(()) }
}

fn hold<'a>(store: &'a dyn Store, resource: &str, language: &str, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Box<dyn Hold + 'a>, Failure> {
    let mut noticed: Option<Instant> = None;
    let mut delay = 2u64;
    loop {
        if cancelled() { return Err(Failure::Cancelled); }
        if let Some(held) = store.try_hold(resource)? { return Ok(held); }
        if noticed.is_none_or(|at| at.elapsed() >= Duration::from_secs(1)) { progress(&message(language, "waiting", &[&resource])); noticed = Some(Instant::now()); }
        std::thread::sleep(Duration::from_millis(delay));
        delay = (delay * 2).min(250);
    }
}

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🏷️ The scope writer resource every builder of the generation namespace queues on.
pub fn scope_resource(root: &str) -> String {
    let scope = sha256_hex(b"semio-graph-generations-v1");
    let digest = sha256_hex(format!("scope:{scope}").as_bytes());
    let bucket = u64::from_str_radix(&digest[..4], 16).unwrap_or(0) % RULES.buckets;
    format!("build-graph-state:{root}:scope:{bucket}")
}

fn facts_resource(workspace: &str) -> String { format!("repository-graph-facts:{workspace}") }

/// 🏷️ The lease resource of one slice claim of a generation directory.
pub fn claim_resource_of(directory: &Path, token: &str) -> String { claim_resource(directory, token) }

fn claim_resource(directory: &Path, token: &str) -> String { format!("graph-custody:{}:{token}", directory.display()) }

fn admission_resource(directory: &Path) -> String { format!("graph-custody-admission:{}", directory.display()) }

fn is_token(name: &str) -> bool { name.len() == 24 && name.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

struct Claim<'a> { directory: PathBuf, token: String, started: u64, beats: u64, _lease: Box<dyn Hold + 'a> }

impl<'a> Claim<'a> {
    fn document(&self, state: &str, ticket: u64) -> Value {
        json!({"version": 1, "token": self.token, "ticket": ticket, "owners": [], "structural": true, "state": state, "queuedMs": self.started,
            "holder": {"pid": std::process::id(), "command": "repo graph", "startedMs": self.started, "digest": ""}})
    }

    fn write(&self, name: &str, value: &Value) -> io::Result<()> { seal::write_atomic(&self.directory.join(name), &serde_json::to_vec(value)?) }

    fn progress(&mut self, phase: &str, done: u64, total: u64) {
        self.beats += 1;
        let at = now_ms();
        let _ = self.write(&format!("{}.progress.json", self.token), &json!({"phase": phase, "done": done, "total": total, "advancedMs": at, "beats": self.beats, "beatMs": at, "finishDone": 0, "finishTotal": 0}));
    }

    fn enter(store: &'a dyn Store, language: &str, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Self, Failure> {
        let directory = store.directory().join(&RULES.claims);
        std::fs::create_dir_all(&directory)?;
        let stamp = format!("{}:{}:{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos()), SERIAL.fetch_add(1, Ordering::Relaxed));
        let token = sha256_hex(stamp.as_bytes())[..24].to_owned();
        let lease = store.try_hold(&claim_resource(store.directory(), &token))?.ok_or_else(|| other("A fresh custody lease is free"))?;
        let mut claim = Self { directory, token, started: now_ms(), beats: 0, _lease: lease };
        let mut ticket = 0;
        loop {
            let admission = hold(store, &admission_resource(store.directory()), language, cancelled, progress)?;
            let live = claim.live(store)?;
            ticket = if ticket == 0 { live.iter().max().map_or(0, |top| *top) + 1 } else { ticket };
            let ahead = live.iter().any(|other| *other != 0);
            claim.write(&format!("{}.json", claim.token), &claim.document(if ahead { "waiting" } else { "held" }, ticket))?;
            drop(admission);
            if !ahead { claim.progress("start", 0, 0); return Ok(claim); }
            if cancelled() { return Err(Failure::Cancelled); }
            progress(&message(language, "waiting", &[&"graph-custody"]));
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    fn live(&self, store: &dyn Store) -> io::Result<Vec<u64>> {
        let mut tickets = Vec::new();
        for entry in std::fs::read_dir(&self.directory)?.flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            let Some(name) = file.strip_suffix(".json").filter(|name| is_token(name)) else { continue; };
            if name == self.token { continue; }
            if store.try_hold(&claim_resource(store.directory(), name))?.is_none() {
                tickets.push(std::fs::read(entry.path()).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|claim| claim["ticket"].as_u64()).unwrap_or(1));
            } else {
                for suffix in ["json", "progress.json", "ask.json"] { let _ = std::fs::remove_file(self.directory.join(format!("{name}.{suffix}"))); }
            }
        }
        Ok(tickets)
    }

    fn deposed(&self) -> bool {
        let Ok(bytes) = std::fs::read(self.directory.join(format!("{}.ask.json", self.token))) else { return false; };
        serde_json::from_slice::<Value>(&bytes).ok().and_then(|ask| ask["atMs"].as_u64()).is_some_and(|at| now_ms().saturating_sub(at) >= RULES.ask_grace)
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) { for suffix in ["json", "progress.json", "ask.json"] { let _ = std::fs::remove_file(self.directory.join(format!("{}.{suffix}", self.token))); } }
}

fn member_check(bare: &Value) -> String { sha256_hex(&serde_json::to_vec(bare).unwrap_or_default())[..16].to_owned() }

#[cfg(unix)]
fn stamp_of(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.nlink() != 1 { return None; }
    Some(format!("{}:{}:{}", meta.ino(), meta.size(), meta.mtime() as i128 * 1_000_000_000 + meta.mtime_nsec() as i128))
}

#[cfg(not(unix))]
fn stamp_of(_: &Path) -> Option<String> { None }

fn member_row(leaf: &Leaf, path: &Path) -> Option<String> {
    let bare = json!({"n": format!("{}/{}", leaf.directory, leaf.name), "b": leaf.bytes.len(), "h": sha256_hex(&leaf.bytes), "k": leaf.kind, "s": stamp_of(path)?});
    let check = member_check(&bare);
    let mut row = bare;
    row["c"] = json!(check);
    serde_json::to_string(&row).ok()
}

fn append_members(directory: &Path, rows: &[String]) -> io::Result<()> {
    if rows.is_empty() { return Ok(()); }
    let path = directory.join(&RULES.index_file);
    let header = serde_json::to_string(&json!({"group": "generations", "semio": RULES.header, "version": 1}))?;
    let mut file = std::fs::OpenOptions::new().read(true).append(true).create(true).open(&path)?;
    let size = file.metadata()?.len();
    let mut prefix = String::new();
    if size == 0 { prefix = format!("{header}\n"); } else {
        let mut last = [0u8; 1];
        std::fs::File::open(&path).and_then(|mut reader| { std::io::Seek::seek(&mut reader, io::SeekFrom::Start(size - 1))?; reader.read_exact(&mut last) })?;
        if last[0] != b'\n' { prefix = "\n".to_owned(); }
    }
    let mut text = prefix;
    for row in rows {
        if text.len() + row.len() + 1 > RULES.append { file.write_all(text.as_bytes())?; text.clear(); }
        text.push_str(row);
        text.push('\n');
    }
    file.write_all(text.as_bytes())
}

fn write_leaves(store: &dyn Store, built: &Built, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<String>, Failure> {
    let directory = store.directory();
    let outcomes = parallel::map(&built.leaves, threads, cancelled, &|leaf: &Leaf| -> io::Result<Option<String>> {
        let path = directory.join(leaf.directory).join(&leaf.name);
        if std::fs::metadata(&path).is_ok_and(|meta| meta.len() == leaf.bytes.len() as u64) { return Ok(None); }
        seal::write_atomic(&path, &leaf.bytes)?;
        Ok(if leaf.kind.is_empty() { None } else { member_row(leaf, &path) })
    }).ok_or(Failure::Cancelled)?;
    let mut rows = Vec::new();
    for outcome in outcomes { rows.extend(outcome?); }
    Ok(rows)
}

/// 🪞️ The last step of a seal, still inside its grant: the files of the current generation are retained beside the image; a failure leaves the previous copy and is reported, because the seal itself has succeeded.
fn retain(store: &dyn Store, manifest: &Value, digest: &str, language: &str, progress: &(dyn Fn(&str) + Sync)) {
    if let Err(error) = store.retain(digest, &seal::serving_files(manifest, digest)) { progress(&message(language, "servingFailed", &[&error])); }
}

/// 🔏️ Publishes a sealing into the custody store, or reports the head that already says the same.
pub fn publish(store: &dyn Store, sealing: &Sealing, language: &str, threads: usize, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync)) -> Result<Sealed, Failure> {
    let mut built = seal::build(sealing, threads, cancelled)?;
    let scope = hold(store, &scope_resource(store.root()), language, cancelled, progress)?;
    let mut claim = Claim::enter(store, language, cancelled, progress)?;
    let directory = store.directory();
    let head = seal::read_current(directory);
    let tombstone = if head.is_none() { seal::read_pointer(directory) } else { None };
    if cancelled() { return Err(Failure::Cancelled); }
    if let Some((generation, manifest)) = seal::advance(&mut built.manifest, head.as_ref().map(|(pointer, held)| (pointer, held)), tombstone.as_ref()) {
        let held = head.map(|(_, held)| held).unwrap_or(Value::Null);
        retain(store, &held, &manifest, language, progress);
        return Ok(Sealed { generation, manifest, unchanged: true, manifest_document: held });
    }
    let expected = head.as_ref().map(|(pointer, _)| pointer.clone()).or(tombstone.clone());
    store.recheck()?;
    claim.progress("publish", 0, built.leaves.len() as u64);
    let rows = write_leaves(store, &built, threads, cancelled)?;
    store.recheck()?;
    let (digest, bytes) = seal::manifest_bytes(&built.manifest)?;
    let manifest_path = directory.join(seal::MANIFESTS).join(format!("{digest}.json"));
    let mut rows = rows;
    if !manifest_path.exists() {
        seal::write_atomic(&manifest_path, &bytes)?;
        rows.extend(member_row(&Leaf { directory: seal::MANIFESTS, name: format!("{digest}.json"), bytes, kind: "generation-manifest" }, &manifest_path));
    }
    append_members(directory, &rows)?;
    claim.progress("publish", built.leaves.len() as u64, built.leaves.len() as u64);
    {
        let facts = hold(store, &facts_resource(store.workspace()), language, cancelled, progress)?;
        if cancelled() { return Err(Failure::Cancelled); }
        if claim.deposed() { return Err(other(&message(language, "deposed", &[]))); }
        if !facts.original() || !scope.original() { return Err(other("The graph lease no longer covers its resource")); }
        if seal::read_pointer(directory) != expected { return Err(other("The graph pointer changed while the generation was built")); }
        store.recheck()?;
        seal::write_pointer(directory, &seal::pointer_bytes(&built.manifest, &digest)?, cancelled)?;
    }
    if claim.live(store)?.is_empty() { seal::retire(directory, Some(&digest), RULES.grace, &|sub, name| { let _ = std::fs::remove_file(directory.join(sub).join(name)); })?; }
    retain(store, &built.manifest, &digest, language, progress);
    Ok(Sealed { generation: built.manifest["generation"].as_u64().unwrap_or(0), manifest: digest, unchanged: false, manifest_document: built.manifest })
}

/// ♻️ Runs the purge of retained graph leaves and then marks the generation invalid with a tombstone pointer under the state and facts leases; returns the tombstone generation, `None` when no pointer existed.
pub fn reset(store: &dyn Store, language: &str, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(&str) + Sync), purge: &dyn Fn() -> io::Result<()>) -> Result<Option<u64>, Failure> {
    let state = hold(store, &format!("build-graph-state:{}", store.root()), language, cancelled, progress)?;
    store.recheck()?;
    purge()?;
    let facts = hold(store, &facts_resource(store.workspace()), language, cancelled, progress)?;
    if !state.original() || !facts.original() { return Err(other("The graph lease no longer covers its resource")); }
    store.recheck()?;
    Ok(seal::invalidate(store.directory(), "reset")?)
}

/// 🧪️ A plain directory store with file locks, for fixture runs and scratch copies of the custody store.
pub struct DirectoryStore { directory: PathBuf, root: String, workspace: String, leases: PathBuf }

struct FileHold { path: PathBuf }

impl Hold for FileHold {}

impl Drop for FileHold { fn drop(&mut self) { let _ = std::fs::remove_file(&self.path); } }

impl DirectoryStore {
    /// 🧪️ Opens `root/generations` with its lock files in `leases`.
    pub fn new(root: &Path, leases: &Path, workspace: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(root.join("generations"))?;
        std::fs::create_dir_all(leases)?;
        Ok(Self { directory: root.join("generations"), root: root.display().to_string(), workspace: workspace.display().to_string(), leases: leases.to_path_buf() })
    }
}

impl Store for DirectoryStore {
    fn directory(&self) -> &Path { &self.directory }
    fn root(&self) -> &str { &self.root }
    fn workspace(&self) -> &str { &self.workspace }
    fn recheck(&self) -> io::Result<()> { if self.directory.is_dir() { Ok(()) } else { Err(io::Error::other("The graph store disappeared")) } }
    fn try_hold(&self, resource: &str) -> io::Result<Option<Box<dyn Hold + '_>>> {
        let path = self.leases.join(format!("{}.lock", sha256_hex(resource.as_bytes())));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => Ok(Some(Box::new(FileHold { path }))),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(None),
            Err(error) => Err(error),
        }
    }
}
