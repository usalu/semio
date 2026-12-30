//! 🔄️ The fleet facts of this machine, local first: the local copy is read at once and says its age; a refresh reads the group store and probes the published endpoints on its own thread, so a caller waits for it only as long as it chooses and may cancel it. It creates no identity: it only publishes the registration this machine already has.
//!
//! @see ../🟦️.ts `refreshFleetCacheFactsV1`
use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value};
use semio_framework_repo_fleet_http::{self as http, tls};
use semio_framework_repo_fleet_identity::registration;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, LazyLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[path = "🧭️addresses/🦀️.rs"]
mod addresses;

const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");
/// ⏲️ How long a checked copy counts as current.
pub const TIME_TO_LIVE_MILLISECONDS: u64 = 30_000;
const KEPT_MILLISECONDS: u64 = 7 * 86_400_000;
const STORE: Duration = Duration::from_millis(1500);
const PROBE: Duration = Duration::from_millis(700);
const MOUNTS: [&str; 4] = ["/Volumes/semio-store", "/mnt/semio-store", "S:\\", "S:/"];

fn parse(bytes: &[u8]) -> Option<Value> { json::parse_bytes(bytes, JsonMemberPolicy::Reject).ok() }

fn definition(name: &str) -> OwnedJsonSchemaValidator {
    let schema = parse(SCHEMA.as_bytes()).expect("fleet schema");
    let mut root = json::Object::new();
    root.insert("definitions".to_owned(), schema["definitions"].clone());
    root.insert("$ref".to_owned(), format!("#/definitions/{name}").into());
    OwnedJsonSchemaValidator::compile_value(&Value::Object(root)).expect("authored fleet schema")
}

static FACTS: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| definition("Facts"));
static COPY: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| definition("LocalCopy"));

fn valid(schema: &OwnedJsonSchemaValidator, value: &Value) -> bool { schema.validate_value_observing(value, &ValidationControl::default(), &|| false).is_ok() }

/// 🕰️ The wall clock in milliseconds since 1970.
pub fn now_milliseconds() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as u64) }

/// 🗃️ One validated local copy of the facts (`LocalCopy` of the fleet schema).
#[derive(Clone, Debug, PartialEq)]
pub struct LocalCopy(Value);

impl LocalCopy {
    /// 🔣️ The whole document.
    pub fn value(&self) -> &Value { &self.0 }
    /// 📇️ The facts the group published.
    pub fn facts(&self) -> &Value { &self.0["facts"] }
    /// 🔢️ The generation of the facts.
    pub fn generation(&self) -> u64 { self.0["facts"]["generation"].as_u64().unwrap_or(0) }
    /// ⏳️ How long ago the store was last asked.
    pub fn age_milliseconds(&self, now: u64) -> u64 { now.saturating_sub(self.0["checkedAtMs"].as_u64().unwrap_or(0)) }
    /// 🚪️ The cache endpoint that answered at the last check.
    pub fn selected_endpoint(&self) -> Option<&str> { self.0["selectedEndpoint"].as_str() }
}

/// 📍️ A file of this machine's `.cache/f`.
fn machine(root: &Path, environment: &BTreeMap<String, String>, name: &str) -> PathBuf {
    machine_state::path(root, [".cache", "f", name], &|key: &str| environment.get(key).cloned())
}

/// 🗃️ Reads the local copy and nothing else; `None` when it is absent, invalid or older than seven days.
pub fn local(root: &Path, environment: &BTreeMap<String, String>, now: u64) -> Option<LocalCopy> {
    let value = parse(&std::fs::read(machine(root, environment, "cache-facts.json")).ok()?)?;
    (valid(&COPY, &value) && now.saturating_sub(value["fetchedAtMs"].as_u64().unwrap_or(0)) <= KEPT_MILLISECONDS).then_some(LocalCopy(value))
}

/// 🚦️ How a refresh ended: the copy is current without asking, asked and unchanged, replaced, kept because the store or the fleet gave nothing better, or there is none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Fresh, Checked, Updated, Stale, Absent }

impl State {
    /// 🔤️ The word the reports use.
    pub fn name(self) -> &'static str { match self { Self::Fresh => "fresh", Self::Checked => "checked", Self::Updated => "updated", Self::Stale => "stale", Self::Absent => "absent" } }
}

/// 🚨️ Why a refresh kept what it had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault { NoStoreRoot, StoreUnreachable, StoreSilent, InvalidFacts, NoEndpoint, Unwritable, Cancelled, StillRunning }

/// 🧾️ The outcome of one refresh and the copy to work with.
#[derive(Clone, Debug, PartialEq)]
pub struct Refresh { pub state: State, pub copy: Option<LocalCopy>, pub fault: Option<Fault> }

impl Refresh {
    fn kept(copy: Option<LocalCopy>, fault: Fault) -> Self { Self { state: if copy.is_some() { State::Stale } else { State::Absent }, copy, fault: Some(fault) } }
}

/// 📨️ What a refresh is asked: the checkout, the environment of the caller and whether the time to live is ignored.
#[derive(Clone, Debug)]
pub struct Request { pub root: PathBuf, pub environment: Arc<BTreeMap<String, String>>, pub force: bool }

fn within<T: Send + 'static>(limit: Duration, work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || { let _ = sender.send(work()); });
    receiver.recv_timeout(limit).ok()
}

/// 💾️ Replaces a file by renaming a staged one over it, so a reader never sees half a file; Windows refuses the rename while a reader holds the target, so it is tried again.
fn replace(path: &Path, bytes: &[u8], mode: u32) -> std::io::Result<()> {
    std::fs::create_dir_all(path.parent().unwrap_or(path))?;
    let staged = path.with_extension(format!("{}-{}.tmp", std::process::id(), now_milliseconds()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    #[cfg(not(unix))]
    let _ = mode;
    let result = options.open(&staged).and_then(|mut file| file.write_all(bytes)).and_then(|()| {
        let mut attempt = 0;
        loop {
            match std::fs::rename(&staged, path) {
                Err(_) if cfg!(windows) && attempt < 5 => { attempt += 1; std::thread::sleep(Duration::from_millis(20 * attempt)); }
                result => return result,
            }
        }
    });
    if result.is_err() { let _ = std::fs::remove_file(&staged); }
    result
}

fn answers(endpoint: &str, limit: Duration, cancelled: &dyn Fn() -> bool) -> bool {
    let url = format!("{endpoint}/healthz");
    http::get_via(&http::Request { url: &url, headers: &[], deadline: Instant::now() + limit, cancelled, maximum_bytes: 64 * 1024 }, tls::system(), &tls::Trust::default()).is_ok_and(|response| response.status == 200)
}

fn connects(endpoint: &str, limit: Duration) -> bool {
    let authority = endpoint.split_once("://").map_or(endpoint, |(_, rest)| rest).split('/').next().unwrap_or("");
    authority.to_socket_addrs().ok().and_then(|mut found| found.next()).is_some_and(|address| TcpStream::connect_timeout(&address, limit).is_ok())
}

/// 🆔️ What `.cache/f/machine.json` says about this machine.
struct Machine { store: Option<PathBuf>, group: Option<String>, origin: Option<String> }

fn declared(request: &Request) -> Machine {
    let value = std::fs::read(machine(&request.root, &request.environment, "machine.json")).ok().and_then(|bytes| parse(&bytes)).unwrap_or(Value::Null);
    let word = |key: &str| value[key].as_str().filter(|text| !text.is_empty()).map(str::to_owned);
    let name = |key: &str| word(key).filter(|text| addresses::is_origin(text));
    Machine { store: word("storeRoot").map(PathBuf::from), group: name("groupId"), origin: name("originId") }
}

fn publish_registration(request: &Request, store: &Path, origin: &str) {
    let own = machine(&request.root, &request.environment, "identity").join("registration.json");
    let Ok(wanted) = std::fs::read(own) else { return };
    if parse(&wanted).is_none_or(|value| value["originId"].as_str() != Some(origin)) { return; }
    let target = registration::path(store, origin);
    within(STORE, move || {
        let current = match std::fs::read(&target) { Ok(bytes) => bytes, Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(), Err(_) => return };
        if current != wanted { let _ = replace(&target, &wanted, 0o644); }
    });
}

/// 🔄️ One refresh on the calling thread; `start` keeps the caller free.
pub fn refresh(request: &Request, cancelled: &dyn Fn() -> bool) -> Refresh {
    let now = now_milliseconds();
    let known = local(&request.root, &request.environment, now);
    if !request.force && known.as_ref().is_some_and(|copy| copy.age_milliseconds(now) < TIME_TO_LIVE_MILLISECONDS) { return Refresh { state: State::Fresh, copy: known, fault: None }; }
    match ask(request, known.as_ref(), now, cancelled) {
        Ok((state, copy)) => Refresh { state, copy: Some(copy), fault: None },
        Err(fault) => Refresh::kept(known, if cancelled() { Fault::Cancelled } else { fault }),
    }
}

fn ask(request: &Request, known: Option<&LocalCopy>, now: u64, cancelled: &dyn Fn() -> bool) -> Result<(State, LocalCopy), Fault> {
    let go = || if cancelled() { Err(Fault::Cancelled) } else { Ok(()) };
    let declared = declared(request);
    let store = declared.store.ok_or(Fault::NoStoreRoot)?;
    let resolver = |store: Option<&Path>, origin: &str, service: &str, port: u16, probe: &dyn Fn(&str, Duration) -> bool| {
        addresses::resolve(&addresses::Search { root: &request.root, environment: &request.environment, store, origin, service, port, limit: PROBE, cancelled }, probe)
    };
    if MOUNTS.iter().any(|mount| store == Path::new(mount)) {
        if let Some(server) = declared.group.as_ref().map(|group| format!("{group}-server")).filter(|server| addresses::mirrored(&request.root, server).is_some()) {
            resolver(None, &server, "store", 2049, &connects).ok_or(Fault::StoreUnreachable)?;
        }
    }
    go()?;
    if semio_framework_store_gate::probe_observed(&store, Some(cancelled)) != "ok" { return Err(Fault::StoreUnreachable); }
    if let Some(origin) = declared.origin.as_deref() { publish_registration(request, &store, origin); }
    go()?;
    let path = store.join("v1").join("fleet").join("cache.json");
    let bytes = within(STORE, move || std::fs::read(path)).ok_or(Fault::StoreSilent)?.map_err(|_| Fault::StoreUnreachable)?;
    let facts = parse(&bytes).filter(|value| valid(&FACTS, value)).ok_or(Fault::InvalidFacts)?;
    let origin = facts["publisher"]["origin"].as_str().ok_or(Fault::InvalidFacts)?.to_owned();
    let port = facts["publisher"]["port"].as_u64().and_then(|port| u16::try_from(port).ok()).ok_or(Fault::InvalidFacts)?;
    let unchanged = known.is_some_and(|copy| *copy.facts() == facts);
    let selected = resolver(Some(&store), &origin, "cache", port, &|endpoint: &str, limit: Duration| answers(endpoint, limit, cancelled));
    go()?;
    if selected.is_none() && !unchanged && known.is_some_and(|copy| copy.selected_endpoint().is_some()) { return Err(Fault::NoEndpoint); }
    let execution = (!facts["execution"].is_null()).then(|| (facts["execution"]["origin"].as_str().unwrap_or("").to_owned(), facts["execution"]["port"].as_u64().and_then(|port| u16::try_from(port).ok()).unwrap_or(0)));
    let found_execution = execution.as_ref().and_then(|(origin, port)| resolver(Some(&store), origin, "execution", *port, &connects));
    let kept_execution = known.filter(|copy| found_execution.is_none() && execution.as_ref().is_some_and(|(origin, port)| {
        copy.facts()["execution"]["origin"].as_str() == Some(origin) && copy.facts()["execution"]["port"].as_u64() == Some(u64::from(*port))
    })).and_then(|copy| copy.value()["selectedExecution"].as_str().map(str::to_owned));
    let remembered = selected.clone().or_else(|| addresses::last_good(&request.root, &format!("{origin}/cache")));
    let mut candidates: Vec<Value> = Vec::new();
    for endpoint in remembered.into_iter().chain(addresses::published(&store, &origin).map(|set| set.endpoints(port, false)).unwrap_or_default()) {
        if !candidates.iter().any(|row| row.as_str() == Some(&endpoint)) { candidates.push(endpoint.into()); }
    }
    let fetched = known.filter(|_| unchanged).and_then(|copy| copy.value()["fetchedAtMs"].as_u64()).unwrap_or(now);
    let mut document = json::Object::new();
    for (key, value) in [
        ("version", 1u64.into()), ("fetchedAtMs", fetched.into()), ("checkedAtMs", now.into()), ("selectedEndpoint", selected.into()),
        ("candidates", Value::Array(candidates)), ("selectedExecution", found_execution.or(kept_execution).into()), ("facts", facts),
    ] { document.insert(key.to_owned(), value); }
    let document = Value::Object(document);
    replace(&machine(&request.root, &request.environment, "cache-facts.json"), format!("{}\n", json::to_string(&document)).as_bytes(), 0o600).map_err(|_| Fault::Unwritable)?;
    Ok((if unchanged { State::Checked } else { State::Updated }, LocalCopy(document)))
}

/// 🧵️ A refresh that runs beside its caller.
pub struct Pending { receiver: mpsc::Receiver<Refresh>, stop: Arc<AtomicBool> }

impl Pending {
    /// ⏳️ Waits at most `bound`; `None` while it still runs or once the caller cancelled, which also stops it.
    pub fn wait(&self, bound: Duration, cancelled: &dyn Fn() -> bool) -> Option<Refresh> {
        let deadline = Instant::now() + bound;
        loop {
            if cancelled() { self.stop.store(true, Ordering::Release); return None; }
            match self.receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()).min(Duration::from_millis(50))) {
                Ok(refresh) => return Some(refresh),
                Err(mpsc::RecvTimeoutError::Disconnected) => return None,
                Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() >= deadline => return None,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

/// 🚀️ Starts a refresh in the background.
pub fn start(request: Request) -> Pending {
    let (sender, receiver) = mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    std::thread::spawn(move || { let _ = sender.send(refresh(&request, &|| stopped.load(Ordering::Acquire))); });
    Pending { receiver, stop }
}

/// 📥️ The refresh if it ends within `bound`, else the local copy with the reason `StillRunning` or `Cancelled`.
pub fn refresh_within(request: Request, bound: Duration, cancelled: &dyn Fn() -> bool) -> Refresh {
    let (root, environment) = (request.root.clone(), request.environment.clone());
    start(request).wait(bound, cancelled).unwrap_or_else(|| Refresh::kept(local(&root, &environment, now_milliseconds()), if cancelled() { Fault::Cancelled } else { Fault::StillRunning }))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
