//! 🏷️ File claims folded from the shared append-only origin journals.

use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::fs::{self, OpenOptions};
use std::hash::BuildHasher;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use semio_framework_store_gate as store_gate;

pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("file claims schema"));

pub fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

fn limit(key: &str) -> u64 { policy()[key].as_u64().expect("file claims limit") }

pub fn valid_name(name: &str, maximum: usize) -> bool {
    name.len() <= maximum && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

#[derive(Debug)]
pub struct Unsupported;

pub fn normalize(raw: &str) -> Result<Option<String>, Unsupported> {
    let slashed = nfc(raw)?.replace('\\', "/");
    if slashed.contains('\0') || slashed.starts_with('/')
        || slashed.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && slashed.as_bytes().get(1) == Some(&b':') {
        return Ok(None);
    }
    let parts: Vec<_> = slashed.split('/').filter(|part| !matches!(*part, "" | ".")).collect();
    if parts.is_empty() || parts.contains(&"..") { return Ok(None); }
    let mut path = parts.join("/");
    if slashed.ends_with('/') { path.push('/'); }
    Ok((path.chars().count() <= limit("maximumPathLength") as usize).then_some(path))
}

fn nfc(raw: &str) -> Result<String, Unsupported> {
    if raw.chars().all(|character| matches!(character, '\u{0}'..='\u{ff}' | '\u{200d}' | '\u{fe0e}'..='\u{fe0f}' | '\u{1f000}'..='\u{1faff}')) {
        return Ok(raw.into());
    }
    platform_nfc(raw)
}

#[cfg(target_os = "macos")]
fn platform_nfc(raw: &str) -> Result<String, Unsupported> {
    use std::ffi::c_void;
    type Cf = *mut c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCharacters(allocator: Cf, characters: *const u16, count: isize) -> Cf;
        fn CFStringCreateMutableCopy(allocator: Cf, maximum: isize, string: Cf) -> Cf;
        fn CFStringNormalize(string: Cf, form: isize);
        fn CFStringGetLength(string: Cf) -> isize;
        fn CFStringGetCharacterAtIndex(string: Cf, index: isize) -> u16;
        fn CFRelease(value: *const c_void);
    }
    let utf16: Vec<_> = raw.encode_utf16().collect();
    let default = std::ptr::null_mut();
    let copy = unsafe {
        let original = CFStringCreateWithCharacters(default, utf16.as_ptr(), utf16.len() as isize);
        if original.is_null() { return Err(Unsupported); }
        let copy = CFStringCreateMutableCopy(default, 0, original);
        CFRelease(original);
        copy
    };
    if copy.is_null() { return Err(Unsupported); }
    let text: Vec<_> = unsafe {
        CFStringNormalize(copy, 2);
        let text = (0..CFStringGetLength(copy)).map(|index| CFStringGetCharacterAtIndex(copy, index)).collect();
        CFRelease(copy);
        text
    };
    String::from_utf16(&text).map_err(|_| Unsupported)
}

#[cfg(windows)]
fn platform_nfc(raw: &str) -> Result<String, Unsupported> {
    #[link(name = "normaliz")]
    unsafe extern "system" {
        fn NormalizeString(form: i32, source: *const u16, length: i32, destination: *mut u16, capacity: i32) -> i32;
    }
    let source: Vec<_> = raw.encode_utf16().collect();
    let length = i32::try_from(source.len()).map_err(|_| Unsupported)?;
    let capacity = unsafe { NormalizeString(1, source.as_ptr(), length, std::ptr::null_mut(), 0) };
    if capacity <= 0 { return Err(Unsupported); }
    let mut destination = vec![0; capacity as usize];
    let count = unsafe { NormalizeString(1, source.as_ptr(), length, destination.as_mut_ptr(), capacity) };
    if count <= 0 { return Err(Unsupported); }
    String::from_utf16(&destination[..count as usize]).map_err(|_| Unsupported)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn platform_nfc(_: &str) -> Result<String, Unsupported> { Err(Unsupported) }

#[derive(Debug)]
pub struct Event {
    pub id: String,
    pub kind: String,
    pub agent: String,
    pub path: String,
    pub at: u64,
    pub ticket: Option<String>,
    pub note: Option<String>,
}

impl Event {
    pub fn parse(value: &Value) -> Result<Option<Self>, Unsupported> {
        let fields = (value["id"].as_str(), value["kind"].as_str(), value["agent"].as_str(), value["path"].as_str(),
            value["atMs"].as_u64().or_else(|| value["atMs"].as_f64()
                .filter(|number| *number >= 0.0 && *number < u64::MAX as f64 && number.fract() == 0.0).map(|number| number as u64)));
        let (Some(id), Some(kind), Some(agent), Some(path), Some(at)) = fields else { return Ok(None); };
        if value["version"].as_f64() != Some(1.0) || id.len() != 8 || !id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            || !policy()["kinds"].as_array().is_some_and(|kinds| kinds.iter().any(|entry| entry == kind))
            || !valid_name(agent, 40) || ["ticket", "note"].iter().any(|key| value.get(key).is_some_and(|entry| !entry.is_string())) {
            return Ok(None);
        }
        if normalize(path)?.as_deref() != Some(path) { return Ok(None); }
        Ok(Some(Self {
            id: id.into(), kind: kind.into(), agent: agent.into(), path: path.into(), at,
            ticket: value["ticket"].as_str().map(str::to_owned), note: value["note"].as_str().map(str::to_owned),
        }))
    }
}

#[path = "🗃️read-model/🦀️.rs"]
mod model;

pub use model::{Query, Status};

pub struct Directories {
    pub write: PathBuf,
    pub origins: Option<PathBuf>,
    pub offline: bool,
    pub model: Option<PathBuf>,
    pub skipped: Option<Value>,
}

impl Directories {
    /// 📖️ Reads the events of every origin through the local read model, bounded in time and parallelism.
    pub fn observe(&self, query: &Query<'_>) -> Result<(Vec<Event>, Status), Unsupported> {
        let mut listed = vec![self.write.clone()];
        let mut replay = self.offline;
        if let Some(origins) = &self.origins {
            let leaf = policy()["fleetClaimsDirectory"].as_str().expect("fleet claims directory");
            let deadline = std::time::Instant::now() + std::time::Duration::from_millis(limit("readDeadlineMilliseconds"));
            let (found, complete) = model::gather(vec![origins.clone()], deadline, query, false, |origins| {
                fs::read_dir(&origins).map(|entries| (origins, entries.filter_map(Result::ok).map(|entry| entry.file_name()).collect::<Vec<_>>()))
            });
            match found.into_iter().next() {
                Some(Ok((origins, names))) if complete => listed.extend(names.into_iter().map(|name| origins.join(name).join(leaf)).filter(|path| *path != self.write)),
                _ => replay = true,
            }
        }
        model::observe(self.model.as_deref(), listed, replay, self.offline, query)
    }

    /// 🧭️ Resolves the claim journals of `root`: the local folder, or the shared fleet origins when the store answers, with the read model and the reason a store was skipped.
    pub fn resolve(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Self {
        let parts = |key: &str| policy()[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();
        let machine = |parts: Vec<&str>| machine_state::path(root, parts, env);
        let local = machine(parts("localDirectory"));
        let configuration: Value = fs::read(machine(vec![".cache", "f", "machine.json"])).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        let declared = |variable: &str, key: &str| env(variable).filter(|value| !value.is_empty()).or_else(|| configuration[key].as_str().filter(|value| !value.is_empty()).map(str::to_owned));
        let store = declared("SEMIO_FLEET_STORE_ROOT", "storeRoot");
        let origin = declared("SEMIO_FLEET_ORIGIN", "originId").filter(|origin| valid_name(origin, 64));
        let Some((store, origin)) = store.zip(origin) else { return Self { write: local, origins: None, offline: false, model: None, skipped: None } };
        let model = Some(machine(parts("modelDirectory").into_iter().chain(policy()["modelFile"].as_str()).collect()));
        let path = Path::new(&store);
        let access = store_gate::probe(path);
        if access != "ok" {
            let text = |language| store_gate::skip_text(access, language);
            return Self { write: local, origins: None, offline: true, model, skipped: Some(json!({"access":access,"en":text("en"),"de":text("de")})) };
        }
        let origins = path.join(parts("fleetOriginsDirectory").into_iter().collect::<PathBuf>());
        let write = origins.join(origin).join(policy()["fleetClaimsDirectory"].as_str().expect("fleet claims directory"));
        Self { write, origins: Some(origins), offline: false, model, skipped: None }
    }

    /// 👀️ The folders to watch with how many levels below them hold journal files: the shared origins two levels deep, or the local folder.
    pub fn watched(&self) -> Vec<(PathBuf, usize)> {
        match &self.origins {
            Some(origins) if self.write.starts_with(origins) => vec![(origins.clone(), 2)],
            Some(origins) => vec![(origins.clone(), 2), (self.write.clone(), 0)],
            None => vec![(self.write.clone(), 0)],
        }
    }

    pub fn read(&self) -> Result<Vec<Event>, Unsupported> {
        self.observe(&Query { now: now(), cancelled: &|| false, progress: &|_, _| {} }).map(|(events, _)| events)
    }
}

/// 🧾️ Whether a file name is a finished journal event and not a temporary write.
pub fn is_journal_file(path: &Path) -> bool {
    path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.ends_with(".json") && !name.starts_with('.'))
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

pub fn append(directory: &Path, kind: &str, agent: &str, path: &str, at: u64, ticket: Option<&str>, note: Option<&str>) -> io::Result<()> {
    let nonce = RandomState::new().hash_one((at, std::process::id(), agent, path));
    let id = format!("{:08x}", nonce as u32);
    let mut row = json!({"version":1,"id":id,"kind":kind,"agent":agent,"path":path,"atMs":at});
    if let Some(ticket) = ticket { row["ticket"] = json!(ticket); }
    if let Some(note) = note { row["note"] = json!(note); }
    let file = format!("{at:013}-{agent}-{id}.json");
    let destination = directory.join(&file);
    let temporary = directory.join(format!(".{file}.{}.tmp", std::process::id()));
    fs::create_dir_all(directory)?;
    let mut output = OpenOptions::new().create_new(true).write(true).open(&temporary)?;
    let result = output.write_all(row.to_string().as_bytes());
    drop(output);
    let result = result.and_then(|()| {
        if destination.exists() { return Err(io::Error::from(io::ErrorKind::AlreadyExists)); }
        fs::rename(&temporary, &destination)
    });
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

#[derive(Clone, Debug)]
pub struct Claim<'a> {
    pub path: &'a str,
    pub agent: &'a str,
    pub since: u64,
    pub at: u64,
}

pub struct State<'a> {
    pub claims: Vec<Claim<'a>>,
    pub conflicts: Vec<Value>,
}

fn overlaps(left: &str, right: &str) -> bool {
    left == right || left.ends_with('/') && right.starts_with(left) || right.ends_with('/') && left.starts_with(right)
}

fn holder<'a, 'b>(claims: &'a [Claim<'b>], agent: &str, path: &str) -> Option<&'a Claim<'b>> {
    claims.iter().filter(|claim| claim.agent != agent && overlaps(claim.path, path)).min_by(|left, right| {
        left.since.cmp(&right.since).then_with(|| left.path.encode_utf16().cmp(right.path.encode_utf16())).then_with(|| left.agent.cmp(right.agent))
    })
}

pub fn fold(events: &[Event], now: u64) -> State<'_> {
    let mut ordered: Vec<_> = events.iter().collect();
    ordered.sort_by(|left, right| (left.at, &left.id).cmp(&(right.at, &right.id)));
    let mut state = State { claims: Vec::<Claim<'_>>::new(), conflicts: Vec::new() };
    let ttl = limit("timeToLiveMilliseconds");
    for event in ordered {
        state.claims.retain(|claim| event.at.saturating_sub(claim.at) < ttl);
        if event.kind != "claimed" {
            state.claims.retain(|claim| claim.agent != event.agent || claim.path != event.path);
        } else if let Some(held) = holder(&state.claims, &event.agent, &event.path) {
            state.conflicts.push(json!({"path":event.path,"agent":event.agent,"atMs":event.at,"heldBy":held.agent,"heldPath":held.path}));
        } else if let Some(claim) = state.claims.iter_mut().find(|claim| claim.agent == event.agent && claim.path == event.path) {
            claim.at = event.at;
        } else {
            state.claims.push(Claim { path: &event.path, agent: &event.agent, since: event.at, at: event.at });
        }
    }
    state.claims.retain(|claim| now.saturating_sub(claim.at) < ttl);
    state.claims.sort_by(|left, right| left.path.encode_utf16().cmp(right.path.encode_utf16()).then_with(|| left.agent.cmp(right.agent)));
    state
}

pub fn verdict(state: &State<'_>, agent: &str, path: &str) -> Value {
    if let Some(held) = holder(&state.claims, agent, path) {
        return json!({"path":path,"granted":false,"reason":"held","holder":held.agent,"heldPath":held.path});
    }
    let reason = if state.claims.iter().any(|claim| claim.agent == agent && claim.path == path) { "refreshed" } else { "granted" };
    json!({"path":path,"granted":true,"reason":reason})
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
