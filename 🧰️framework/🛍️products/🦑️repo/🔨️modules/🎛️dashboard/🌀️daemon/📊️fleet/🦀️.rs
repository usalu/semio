//! 📊️ Watches the fleet store off the daemon thread and sends bounded snapshots to active views.
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🔣️.json

use super::clients::Client;
use super::ipc::{self, ServerMsg};
use super::transport::Waker;
use dashboard_fleet::{origins_directory, read_snapshot, read_snapshot_with_control, observation, Policy, Reader, Request, Snapshot, StoreState};
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Weak};
use std::time::{Duration, Instant};

/// 🔭️ The environment names that select the shared store and machine state directory.
pub const STORE_ROOT_ENVIRONMENT: &str = "SEMIO_FLEET_STORE_ROOT";
pub const MACHINE_STATE_ENVIRONMENT: &str = "SEMIO_MACHINE_STATE_DIRECTORY";

/// 👁️ What one view watches and the last snapshot it received.
pub struct Watch {
    pub request: Request,
    next: Instant,
    sent: Option<(Instant, Arc<Snapshot>)>,
    pub(super) status_revision: Option<u64>,
}

impl Watch {
    /// 🆕️ Creates a watch due immediately.
    pub fn new(request: Request) -> Self { Self { request, next: Instant::now(), sent: None, status_revision: None } }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Source {
    explicit: Option<String>,
    machine_state: Option<String>,
}

impl Source {
    fn from_environment(environment: &[(String, String)]) -> Self {
        Self { explicit: pick(environment, STORE_ROOT_ENVIRONMENT), machine_state: pick(environment, MACHINE_STATE_ENVIRONMENT) }
    }

    fn state(&self, workspace: &Path) -> PathBuf {
        machine_state::path(workspace, [".cache"], &|name| (name == MACHINE_STATE_ENVIRONMENT).then(|| self.machine_state.clone()).flatten())
    }

    fn origins(&self, workspace: &Path) -> Option<PathBuf> {
        let state = self.state(workspace);
        match self.explicit.as_deref() {
            Some("") => None,
            explicit => origins_directory(workspace, explicit, Some(&state)),
        }
    }
}

struct Pending {
    id: u64,
    request: Request,
    started: Instant,
    saved: Option<Snapshot>,
    preview: Option<Snapshot>,
    cancelled: Arc<AtomicBool>,
}

impl Pending {
    fn overdue(&self, now: Instant, policy: &Policy) -> bool {
        now.saturating_duration_since(self.started) >= Duration::from_millis(policy.store_read_milliseconds)
    }
}

enum Observation {
    Saved(Option<Snapshot>),
    Preview(Snapshot),
    Complete(Reader, Snapshot),
}

/// 🔄️ An independent in-flight read for each watched store, with a global cap on blocked reads.
pub struct Feed {
    sender: mpsc::Sender<(Source, Observation)>,
    results: mpsc::Receiver<(Source, Observation)>,
    pending: BTreeMap<Source, Pending>,
    readers: BTreeMap<Source, Reader>,
}

impl Default for Feed {
    fn default() -> Self {
        let (sender, results) = mpsc::channel();
        Self { sender, results, pending: BTreeMap::new(), readers: BTreeMap::new() }
    }
}

fn pick(environment: &[(String, String)], name: &str) -> Option<String> {
    environment.iter().rev().find(|(key, _)| if cfg!(windows) { key.eq_ignore_ascii_case(name) } else { key == name })
        .map(|(_, value)| value.clone()).or_else(|| std::env::var(name).ok())
}

fn client_source(client: &Client) -> Source { Source::from_environment(client.environment.as_deref().unwrap_or(&[])) }

struct Publication {
    snapshot: Arc<Snapshot>,
    frame: OnceCell<Option<Arc<Vec<u8>>>>,
    comparison: RefCell<Option<(Weak<Snapshot>, bool)>>,
}

impl Publication {
    fn new(snapshot: Snapshot) -> Self {
        Self { snapshot: Arc::new(snapshot), frame: OnceCell::new(), comparison: RefCell::new(None) }
    }

    fn content_changed(&self, last: &Arc<Snapshot>) -> bool {
        if let Some(changed) = self.comparison.borrow().as_ref()
            .filter(|(previous, _)| previous.as_ptr() == Arc::as_ptr(last)).map(|(_, changed)| *changed)
        {
            return changed;
        }
        let changed = !last.same_content(&self.snapshot);
        self.comparison.replace(Some((Arc::downgrade(last), changed)));
        changed
    }

    fn frame(&self) -> Option<Arc<Vec<u8>>> {
        self.frame.get_or_init(|| ipc::control_frame(&ServerMsg::Fleet {
            snapshot: Box::new(Snapshot::clone(&self.snapshot)),
        }).ok().map(Arc::new)).clone()
    }
}

fn deliver(client: &mut Client, publication: &Publication, now: Instant, policy: &Policy) {
    let Some(watch) = client.fleet.as_mut() else { return; };
    watch.next = now + Duration::from_millis(watch.request.range.refresh_ms());
    notify(client, publication, now, policy);
}

fn notify(client: &mut Client, publication: &Publication, now: Instant, policy: &Policy) {
    let Some(watch) = client.fleet.as_mut() else { return; };
    let due = watch.sent.as_ref().is_none_or(|(at, last)|
        now.saturating_duration_since(*at) >= Duration::from_millis(policy.heartbeat_ms) || publication.content_changed(last));
    if due {
        watch.sent = Some((now, Arc::clone(&publication.snapshot)));
        if let Some(frame) = publication.frame() { client.push_shared(frame); }
    }
}

fn saved_unavailable(work: &Pending, request: &Request, now: u64) -> Option<Snapshot> {
    work.saved.as_ref().filter(|snapshot| snapshot.answers(request) && observation::recent(snapshot, now))
        .map(|snapshot| observation::replay(snapshot.clone(), StoreState::SavedUnavailable))
}

fn unavailable(work: &Pending, request: &Request) -> Snapshot {
    let now = ipc::now_ms();
    if let Some(saved) = saved_unavailable(work, request, now) { return saved; }
    if let Some(snapshot) = work.preview.as_ref().filter(|snapshot| snapshot.answers(request) && observation::recent(snapshot, now)) {
        return Snapshot { store: StoreState::Partial, ..snapshot.clone() };
    }
    read_snapshot(None, request, now)
}

impl Feed {
    /// 🔁️ Delivers finished reads and reports an unavailable snapshot whenever a due source exceeds its deadline.
    pub fn pump(&mut self, clients: &mut BTreeMap<u64, Client>, workspace: &Path, waker: &Waker) {
        let policy = Policy::get();
        let now = Instant::now();
        while let Ok((source, event)) = self.results.try_recv() {
            match event {
                Observation::Saved(saved) => {
                    let Some(work) = self.pending.get_mut(&source) else { continue; };
                    if work.cancelled.load(Ordering::Acquire) { continue; }
                    work.saved = saved;
                    if work.saved.is_none() { work.preview = None; }
                    let Some(saved) = &work.saved else { continue; };
                    let publication = Publication::new(observation::replay(saved.clone(), StoreState::SavedRefreshing));
                    for client in clients.values_mut() {
                        if client_source(client) == source && client.fleet.as_ref().is_some_and(|watch|
                            watch.request == work.request && watch.sent.is_none()) {
                            deliver(client, &publication, now, policy);
                        }
                    }
                }
                Observation::Preview(snapshot) => {
                    let Some(work) = self.pending.get_mut(&source) else { continue; };
                    if work.cancelled.load(Ordering::Acquire) || !observation::recent(&snapshot, ipc::now_ms()) { continue; }
                    work.preview = Some(snapshot.clone());
                    let publication = Publication::new(if work.overdue(now, policy) { Snapshot { store: StoreState::Partial, ..snapshot } } else { snapshot });
                    for client in clients.values_mut() {
                        if client_source(client) == source && client.fleet.as_ref().is_some_and(|watch| watch.request == work.request) {
                            deliver(client, &publication, now, policy);
                        }
                    }
                }
                Observation::Complete(reader, snapshot) => {
                    let Some(work) = self.pending.remove(&source) else { continue; };
                    if work.cancelled.load(Ordering::Acquire) { continue; }
                    self.readers.insert(source.clone(), reader);
                    let publication = Publication::new(if snapshot.store == StoreState::Unavailable {
                        unavailable(&work, &work.request)
                    } else if snapshot.store == StoreState::Partial {
                        saved_unavailable(&work, &work.request, ipc::now_ms()).unwrap_or(snapshot)
                    } else { snapshot });
                    for (id, client) in clients.iter_mut() {
                        if client_source(client) == source && client.fleet.as_ref().is_some_and(|watch|
                            watch.request == work.request && (*id == work.id || watch.next <= now
                                || watch.sent.as_ref().is_some_and(|(_, last)| last.store != StoreState::Available))) {
                            deliver(client, &publication, now, policy);
                        }
                    }
                }
            }
        }

        for (source, work) in &self.pending {
            if !clients.values().any(|client|
                client.fleet.as_ref().is_some_and(|watch| watch.request == work.request) && client_source(client) == *source) {
                work.cancelled.store(true, Ordering::Release);
            }
        }
        let active: BTreeSet<_> = clients.values().filter(|client| client.fleet.is_some()).map(client_source).collect();
        self.readers.retain(|source, _| active.contains(source));
        let mut due: Vec<_> = clients.iter().filter_map(|(id, client)| {
            let watch = client.fleet.as_ref().filter(|watch| watch.next <= now)?;
            Some((watch.next, *id))
        }).collect();
        due.sort_unstable();
        let mut overdue_publications = BTreeMap::new();
        for (_, id) in due {
            let client = clients.get_mut(&id).expect("a due fleet view");
            let source = client_source(client);
            let request = client.fleet.as_ref().expect("a due fleet watch").request.clone();
            if let Some(work) = self.pending.get(&source) {
                if work.cancelled.load(Ordering::Acquire) {
                    if work.overdue(now, policy) {
                        notify(client, &Publication::new(read_snapshot(None, &request, ipc::now_ms())), now, policy);
                    }
                    continue;
                }
                if work.overdue(now, policy) {
                    if work.request == request {
                        let publication = overdue_publications.entry(source)
                            .or_insert_with(|| Publication::new(unavailable(work, &request)));
                        deliver(client, publication, now, policy);
                    } else {
                        deliver(client, &Publication::new(unavailable(work, &request)), now, policy);
                    }
                } else if let Some(saved) = work.saved.as_ref().filter(|snapshot| snapshot.answers(&request)
                    && observation::recent(snapshot, ipc::now_ms())
                    && client.fleet.as_ref().is_some_and(|watch| watch.sent.is_none())) {
                    let publication = Publication::new(observation::replay(saved.clone(), StoreState::SavedRefreshing));
                    deliver(client, &publication, now, policy);
                }
                continue;
            }

            if self.pending.len() >= policy.concurrent_store_reads {
                if self.pending.values().all(|work| work.overdue(now, policy)) {
                    deliver(client, &Publication::new(read_snapshot(None, &request, ipc::now_ms())), now, policy);
                }
                continue;
            }

            let mut reader = self.readers.remove(&source).unwrap_or_default();
            let early = client.fleet.as_ref().is_some_and(|watch| watch.sent.is_none());
            let workspace = workspace.to_path_buf();
            let (sender, wake, key, work) = (self.sender.clone(), waker.clone(), source.clone(), request.clone());
            let cancelled = Arc::new(AtomicBool::new(false));
            let stop = Arc::clone(&cancelled);
            let spawned = std::thread::Builder::new().name("dashboard-fleet-read".into()).spawn(move || {
                let origins = key.origins(&workspace);
                let directory = key.state(&workspace).join("f/dashboard-observations");
                let saved = origins.as_ref().and_then(|path|
                    observation::load(&directory, path, &work, ipc::now_ms(), &|| stop.load(Ordering::Acquire)));
                let saved_at = saved.as_ref().map(|snapshot| snapshot.at_ms);
                if sender.send((key.clone(), Observation::Saved(saved))).is_err() { return; }
                wake.wake();
                let mut last = None::<Instant>;
                let mut preview = |snapshot: &Snapshot| {
                    let now = Instant::now();
                    if last.is_none_or(|previous| now.duration_since(previous) >= Duration::from_millis(policy.preview_milliseconds)) && key.origins(&workspace) == origins {
                        last = Some(now);
                        let _ = sender.send((key.clone(), Observation::Preview(snapshot.clone())));
                        wake.wake();
                    }
                };
                let publish = (early && saved_at.is_none()).then_some(&mut preview as &mut dyn FnMut(&Snapshot));
                let mut snapshot = read_snapshot_with_control(&mut reader, origins.as_deref(), &work, ipc::now_ms(), &stop, publish);
                let same_source = key.origins(&workspace) == origins;
                if !same_source {
                    snapshot = read_snapshot(None, &work, ipc::now_ms());
                    let _ = sender.send((key.clone(), Observation::Saved(None)));
                }
                let save = same_source && snapshot.store == StoreState::Available && saved_at.is_none_or(|at|
                    snapshot.at_ms.saturating_sub(at) >= Policy::get().heartbeat_ms);
                let persisted = save.then(|| snapshot.clone());
                let _ = sender.send((key, Observation::Complete(reader, snapshot)));
                wake.wake();
                if let (Some(path), Some(snapshot)) = (origins, persisted) {
                    if !stop.load(Ordering::Acquire) { let _ = observation::save(&directory, &path, &work, &snapshot); }
                }
            });
            if spawned.is_ok() {
                self.pending.insert(source, Pending { id, request, started: now, saved: None, preview: None, cancelled });
            } else {
                deliver(client, &Publication::new(read_snapshot(None, &request, ipc::now_ms())), now, policy);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn fleet_publication_compares_only_needed_prior_snapshots() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/fleet-notification-comparison.json")).unwrap();
        let request = Request { range: dashboard_fleet::Range::Minutes5, columns: 16, origin: None };
        let snapshot = read_snapshot(None, &request, ipc::now_ms());
        let histories: BTreeMap<_, _> = fixture["histories"].as_object().unwrap().iter().map(|(name, same)| {
            let mut previous = snapshot.clone();
            if !same.as_bool().unwrap() { previous.store = StoreState::Partial; }
            (name.as_str(), Arc::new(previous))
        }).collect();
        let publication = Publication::new(snapshot);
        let now = Instant::now();
        let policy = Policy::get();
        for (index, row) in fixture["watches"].as_array().unwrap().iter().enumerate() {
            let (stream, _peer) = super::super::transport::Stream::pair().unwrap();
            let mut client = Client::new(index as u64, stream);
            let mut watch = Watch::new(request.clone());
            if let Some(previous) = row["previous"].as_str() {
                let at = if row["heartbeat"] == true { now - Duration::from_millis(policy.heartbeat_ms) } else { now };
                watch.sent = Some((at, Arc::clone(&histories[previous])));
            }
            client.fleet = Some(watch);
            notify(&mut client, &publication, now, policy);
            assert_eq!(client.last_shared_control_frame().is_some(), row["deliver"] == true, "{row}");
            let comparison = publication.comparison.borrow();
            let compared = comparison.as_ref().and_then(|(prior, _)| histories.iter()
                .find(|(_, value)| prior.as_ptr() == Arc::as_ptr(value)).map(|(name, _)| *name));
            assert_eq!(compared, row["compared"].as_str(), "{row}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn one_read_serves_matching_due_fleet_views() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/📬️delivery.json")).unwrap();
        let sharing = &fixture["fleet"]["sharing"];
        let now = Instant::now();
        let request: Request = serde_json::from_value(sharing["request"].clone()).unwrap();
        let source_key = |row: &serde_json::Value| Source { explicit: Some(row["source"].as_str().unwrap().into()), machine_state: pick(&[], MACHINE_STATE_ENVIRONMENT) };
        let source = source_key(sharing);
        let mut feed = Feed::default();
        let mut clients = BTreeMap::new();
        let mut peers = Vec::new();
        for row in sharing["watches"].as_array().unwrap() {
            let id = row["id"].as_u64().unwrap();
            let (stream, peer) = super::super::transport::Stream::pair().unwrap();
            peers.push(peer);
            let mut client = Client::new(id, stream);
            client.environment = Some(vec![(STORE_ROOT_ENVIRONMENT.into(), source_key(row).explicit.unwrap())]);
            let mut watch = Watch::new(serde_json::from_value(row["request"].clone()).unwrap());
            if !row["due"].as_bool().unwrap() { watch.next = now + Duration::from_secs(60); }
            client.fleet = Some(watch);
            clients.insert(id, client);
        }
        let id = sharing["requester"].as_u64().unwrap();
        feed.pending.insert(source.clone(), Pending { id, request: request.clone(), started: now, saved: None, preview: None, cancelled: Arc::new(AtomicBool::new(false)) });
        feed.sender.send((source, Observation::Complete(Reader::default(), read_snapshot(None, &request, ipc::now_ms())))).unwrap();
        let poller = super::super::transport::Poller::new().unwrap();
        let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        feed.pump(&mut clients, &root, &poller.waker());
        let observed: Vec<_> = clients.iter().filter(|(_, client)| client.fleet.as_ref().unwrap().sent.is_some()).map(|(id, _)| *id).collect();
        assert_eq!(serde_json::to_value(&observed).unwrap(), sharing["receives"]);
        let first = &clients[&1].fleet.as_ref().unwrap().sent.as_ref().unwrap().1;
        let second = &clients[&2].fleet.as_ref().unwrap().sent.as_ref().unwrap().1;
        assert!(Arc::ptr_eq(first, second));
        let frame = clients[&observed[0]].last_shared_control_frame().unwrap();
        let expected = ipc::control_frame(&ServerMsg::Fleet { snapshot: Box::new(Snapshot::clone(first)) }).unwrap();
        assert_eq!(frame.as_slice(), expected.as_slice());
        for id in &observed {
            assert!(Arc::ptr_eq(frame, clients[id].last_shared_control_frame().unwrap()), "client {id}");
        }
        let redundant = Publication::new(Snapshot::clone(first));
        for id in observed {
            let client = clients.get_mut(&id).unwrap();
            let delivered_at = client.fleet.as_ref().unwrap().sent.as_ref().unwrap().0;
            notify(client, &redundant, delivered_at, Policy::get());
        }
        assert!(redundant.frame.get().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn one_overdue_saved_snapshot_serves_matching_due_watches() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/fleet-timeout-publication.json")).unwrap();
        let request: Request = serde_json::from_value(fixture["request"].clone()).unwrap();
        let now = Instant::now();
        let mut feed = Feed::default();
        let mut clients = BTreeMap::new();
        let mut peers = Vec::new();
        for row in fixture["watches"].as_array().unwrap() {
            let id = row["id"].as_u64().unwrap();
            let (stream, peer) = super::super::transport::Stream::pair().unwrap();
            peers.push(peer);
            let mut client = Client::new(id, stream);
            let mut watch = Watch::new(serde_json::from_value(row["request"].clone()).unwrap());
            watch.next = if row["due"] == true { now } else { now + Duration::from_secs(60) };
            client.fleet = Some(watch);
            clients.insert(id, client);
        }
        let source = client_source(&clients[&1]);
        let mut saved = read_snapshot(None, &request, ipc::now_ms());
        saved.store = StoreState::Available;
        saved.rows.push(dashboard_fleet::Row::empty("g1-m01"));
        feed.pending.insert(source, Pending {
            id: 1, request, started: now - Duration::from_millis(Policy::get().store_read_milliseconds),
            saved: Some(saved), preview: None, cancelled: Arc::new(AtomicBool::new(false)),
        });
        let poller = super::super::transport::Poller::new().unwrap();
        let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        feed.pump(&mut clients, &root, &poller.waker());
        let shared_frame = clients[&1].last_shared_control_frame().unwrap();
        for row in fixture["watches"].as_array().unwrap() {
            let client = &clients[&row["id"].as_u64().unwrap()];
            let watch = client.fleet.as_ref().unwrap();
            let store = watch.sent.as_ref().map(|(_, snapshot)| snapshot.store);
            assert_eq!(serde_json::to_value(store).unwrap(), row["store"], "{row}");
            let shares_frame = client.last_shared_control_frame().is_some_and(|frame| Arc::ptr_eq(frame, shared_frame));
            assert_eq!(shares_frame, row["shared"].as_bool().unwrap(), "{row}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn cancelled_fleet_work_cannot_settle_a_replacement_watch() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/fleet-cancellation.json")).unwrap();
        let policy = Policy::get();
        let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        let poller = super::super::transport::Poller::new().unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let now = Instant::now();
            let request = Request { range: dashboard_fleet::Range::Minutes5, columns: 16, origin: None };
            let (stream, _peer) = super::super::transport::Stream::pair().unwrap();
            let mut client = Client::new(1, stream);
            client.environment = Some(vec![(STORE_ROOT_ENVIRONMENT.into(), String::new())]);
            let source = client_source(&client);
            let mut watch = Watch::new(request.clone());
            if row["due"] != true { watch.next = now + Duration::from_secs(60); }
            client.fleet = Some(watch);
            let mut clients = BTreeMap::new();
            let mut feed = Feed::default();
            let started = if row["overdue"] == true { now - Duration::from_millis(policy.store_read_milliseconds) } else { now };
            let cancelled = Arc::new(AtomicBool::new(false));
            let original = Arc::clone(&cancelled);
            let saved = || read_snapshot(None, &request, ipc::now_ms());
            feed.pending.insert(source.clone(), Pending {
                id: 1, request: request.clone(), started, saved: (row["saved"] == true).then(saved), preview: None, cancelled,
            });
            if row["cancelled"] == true {
                feed.pump(&mut clients, &root, &poller.waker());
                assert!(original.load(Ordering::Acquire), "{name}");
            }
            clients.insert(1, client);
            let event = match row["event"].as_str().unwrap() {
                "saved" => Some(Observation::Saved(Some(saved()))),
                "complete" => Some(Observation::Complete(Reader::default(), saved())),
                "preview" => Some(Observation::Preview(saved())),
                _ => None,
            };
            if let Some(event) = event { feed.sender.send((source.clone(), event)).unwrap(); }
            feed.pump(&mut clients, &root, &poller.waker());
            let sent = clients[&1].fleet.as_ref().unwrap().sent.is_some();
            assert_eq!(sent, row["receives"] == true, "{name}");
            if row["receivesUnavailableWhileDue"] == true {
                let watch = clients[&1].fleet.as_ref().unwrap();
                assert_eq!(watch.sent.as_ref().unwrap().1.store, StoreState::Unavailable, "{name}");
                assert!(watch.next <= Instant::now(), "{name}");
            }
            assert_eq!(feed.pending.contains_key(&source), row["pending"] == true, "{name}");
            assert_eq!(feed.readers.contains_key(&source), row["reader"] == true, "{name}");
            if row["fresh"] == true {
                let fresh = &feed.pending[&source].cancelled;
                assert!(!Arc::ptr_eq(&original, fresh) && !fresh.load(Ordering::Acquire), "{name}");
                fresh.store(true, Ordering::Release);
            }
        }
    }
    #[test]
    fn a_delayed_source_has_an_independent_deadline() {
        let now = Instant::now();
        let policy = Policy::get();
        let request = Request { range: dashboard_fleet::Range::Minutes5, columns: 16, origin: None };
        let old = Pending { id: 1, request: request.clone(), started: now - Duration::from_millis(policy.store_read_milliseconds), saved: None, preview: None, cancelled: Arc::new(AtomicBool::new(false)) };
        let fresh = Pending { id: 2, request, started: now, saved: None, preview: None, cancelled: Arc::new(AtomicBool::new(false)) };
        assert!(old.overdue(now, policy));
        assert!(!fresh.overdue(now, policy));
    }

    #[test]
    fn the_declared_machine_state_is_the_state_of_the_workspace() {
        let parent = std::env::temp_dir().join("dashboard-fleet-state");
        let (workspace, state) = (parent.join("tree"), parent.join("live").join(".cache"));
        let source = |state: Option<&Path>| Source { explicit: None, machine_state: state.map(|path| path.to_string_lossy().into_owned()) };
        assert_eq!(source(Some(&state)).state(&workspace), state);
        assert_eq!(source(None).state(&workspace), workspace.join(".cache"));
    }

    #[test]
    fn stored_configuration_recovers_without_restarting_the_feed() {
        let directory = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        let root = PathBuf::from(directory).join(format!("f-{}", std::process::id()));
        let _ = std::fs::create_dir_all(root.join(".cache/f"));
        let machine = root.join(".cache/f/machine.json");
        let source = Source::default();
        assert_eq!(source.origins(&root), None);
        let store = root.join("remote");
        std::fs::write(&machine, serde_json::json!({"storeRoot":store}).to_string()).unwrap();
        assert_eq!(source.origins(&root), Some(store.join("v1/origins")));
        std::fs::remove_file(&machine).unwrap();
        assert_eq!(source.origins(&root), None);
        let override_off = Source { explicit: Some("".into()), machine_state: None };
        assert_eq!(override_off.origins(&root), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
