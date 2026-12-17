//! 🪪️ Fences each native snapshot worker to its exact enrolled actor lifetime.
use super::native_snapshot_route::{Admission, NativeSnapshotRoute, PageReply, PageRequest};
use super::native_snapshot_scope::{PageRead, Root};
use semio_framework::kernel::{Effect, Event};
use semio_os_store_sync_native::{BlobClosureProgress, FolderEventLogStorage};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::sync::{Arc, Mutex, Weak, atomic::{AtomicBool, Ordering}};

#[derive(Default)]
pub struct NativeSnapshotActors {
    actors: BTreeMap<u32, Arc<NativeSnapshotActor>>,
    live: std::collections::BTreeSet<u32>,
}

pub struct NativeSnapshotActor {
    store: Arc<FolderEventLogStorage>,
    alive: AtomicBool,
    archive_claimed: AtomicBool,
    route: Mutex<NativeSnapshotRoute>,
    progress: Mutex<Option<(PageRead, BlobClosureProgress)>>,
}

pub enum ActorAdmission {
    Pass(Effect),
    Reply(Event),
    Page(ActorPage),
}

pub struct ActorPage { actor: Weak<NativeSnapshotActor>, request: PageRequest }
pub struct ActorPageReply { actor: Weak<NativeSnapshotActor>, reply: PageReply }

struct WorkCancellation { actor: Weak<NativeSnapshotActor>, request: PageRead, stopped: Arc<AtomicBool>, settled: bool }

impl Drop for WorkCancellation {
    fn drop(&mut self) {
        if self.settled { return; }
        self.stopped.store(true, Ordering::Release);
        if let Some(actor) = self.actor.upgrade() {
            if let Ok(mut route) = actor.bounded_route() { route.abandon(self.request); }
        }
    }
}

fn revoked() -> io::Error { io::Error::from(ErrorKind::Interrupted) }

impl NativeSnapshotActors {
    pub fn open(&mut self, instance: u32) -> io::Result<()> {
        if self.live.insert(instance) { Ok(()) } else { Err(io::Error::from(ErrorKind::AlreadyExists)) }
    }

    pub fn contains_instance(&self, instance: u32) -> bool { self.live.contains(&instance) }

    pub fn bind(&mut self, instance: u32, store: Arc<FolderEventLogStorage>) -> io::Result<Arc<NativeSnapshotActor>> {
        if !self.contains_instance(instance) { return Err(revoked()); }
        let std::collections::btree_map::Entry::Vacant(slot) = self.actors.entry(instance) else {
            return Err(io::Error::from(ErrorKind::AlreadyExists));
        };
        let actor = Arc::new(NativeSnapshotActor { store, alive: AtomicBool::new(true), archive_claimed: AtomicBool::new(false), route: Mutex::default(), progress: Mutex::default() });
        slot.insert(actor.clone());
        Ok(actor)
    }

    pub fn actor(&self, instance: u32) -> Option<Arc<NativeSnapshotActor>> {
        self.actors.get(&instance).cloned()
    }

    pub fn retire_instance(&mut self, instance: u32) -> io::Result<()> {
        self.live.remove(&instance);
        if let Some(actor) = self.actors.remove(&instance) { actor.retire()?; }
        Ok(())
    }

    pub fn retire(&mut self, instance: u32, actor: &Arc<NativeSnapshotActor>) -> io::Result<()> {
        let held = self.actors.get(&instance).filter(|held| Arc::ptr_eq(held, actor)).ok_or_else(revoked)?;
        held.retire()?;
        self.actors.remove(&instance);
        self.live.remove(&instance);
        Ok(())
    }
}

impl Drop for NativeSnapshotActors {
    fn drop(&mut self) {
        for actor in self.actors.values() { let _ = actor.retire(); }
    }
}

impl NativeSnapshotActor {
    pub fn store_is(&self, store: &FolderEventLogStorage) -> bool {
        self.store.event_path() == store.event_path()
    }

    pub(super) fn claim_archive(&self) -> io::Result<()> {
        let route = self.bounded_route()?;
        if route.active() { return Err(io::Error::from(ErrorKind::WouldBlock)); }
        self.archive_claimed.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ()).map_err(|_| io::Error::from(ErrorKind::WouldBlock))
    }

    pub(super) fn release_archive(&self) { self.archive_claimed.store(false, Ordering::Release); }

    pub fn record_progress(&self, request: PageRead, progress: BlobClosureProgress) {
        let Ok(route) = self.bounded_route() else { return };
        if !route.pending(request) { return; }
        if let Ok(mut held) = self.progress.lock() { *held = Some((request, progress)); }
    }

    pub fn take_progress(&self) -> Option<BlobClosureProgress> {
        let route = self.bounded_route().ok()?;
        let (request, progress) = self.progress.lock().ok()?.take()?;
        route.pending(request).then_some(progress)
    }

    pub(super) fn current(&self) -> bool { self.alive.load(Ordering::Acquire) }

    fn bounded_route(&self) -> io::Result<std::sync::MutexGuard<'_, NativeSnapshotRoute>> {
        let route = self.route.lock().map_err(|_| io::Error::other("native snapshot route unavailable"))?;
        if self.current() { Ok(route) } else { Err(revoked()) }
    }

    fn retire(&self) -> io::Result<()> {
        self.alive.store(false, Ordering::Release);
        let mut route = self.route.lock().map_err(|_| io::Error::other("native snapshot route unavailable"))?;
        *route = NativeSnapshotRoute::default();
        Ok(())
    }

    pub fn remember(&self, roots: &[Root]) -> io::Result<()> {
        self.bounded_route()?.remember(roots)
    }

    pub fn admit(self: &Arc<Self>, effect: Effect, fault: impl FnOnce(io::Error) -> Vec<u8>) -> io::Result<ActorAdmission> {
        let mut route = self.bounded_route()?;
        let admission = if self.archive_claimed.load(Ordering::Acquire) {
            NativeSnapshotRoute::while_loading_archive(effect, fault)
        } else {
            route.admit(effect, fault)
        };
        Ok(match admission {
            Admission::Pass(effect) => ActorAdmission::Pass(effect),
            Admission::Reply(event) => ActorAdmission::Reply(event),
            Admission::Page(request) => ActorAdmission::Page(ActorPage { actor: Arc::downgrade(self), request }),
        })
    }

    pub fn finish(self: &Arc<Self>, response: ActorPageReply, fault: impl FnOnce(io::Error) -> Vec<u8>) -> io::Result<Event> {
        if !response.actor.ptr_eq(&Arc::downgrade(self)) { return Err(revoked()); }
        Ok(self.bounded_route()?.finish(response.reply, fault))
    }
}

impl ActorPage {
    pub fn key(&self) -> PageRead { self.request.key() }

    /// ⏳️ Waits for the bounded native IO lane while preserving the original page request.
    pub async fn read_on(self, pool: &semio_framework_async::WorkerPool,
        mut progress: impl FnMut(BlobClosureProgress) + Send + 'static) -> io::Result<Option<ActorPageReply>> {
        use semio_framework_async::{Lane, WorkerSubmitErrorKind, yield_once};
        use semio_framework_async_sync::oneshot;
        let actor = self.actor.clone();
        let stopped = Arc::new(AtomicBool::new(false));
        let worker_stop = stopped.clone();
        let mut cancellation = WorkCancellation { actor: actor.clone(), request: self.request.key(), stopped, settled: false };
        let retained = Arc::new(Mutex::new(Some(self)));
        let handoff = retained.clone();
        let (send, receive) = oneshot::channel();
        let mut job: semio_framework_async::Job = Box::new(move || {
            let request = handoff.lock().ok().and_then(|mut slot| slot.take());
            let _ = send.send(request.and_then(|request| request.read_while(&|| !worker_stop.load(Ordering::Acquire), &mut progress)));
        });
        let recover = |kind| retained.lock().map_err(|_| io::Error::other("native page worker custody unavailable"))?
            .take().map(|request| request.refused(io::Error::from(kind)))
            .ok_or_else(|| io::Error::other("native page worker lost its original request"));
        loop {
            if !actor.upgrade().is_some_and(|actor| actor.current()) { return Ok(None); }
            match pool.try_submit(Lane::Io, job) {
                Ok(()) => break,
                Err(refused) => {
                    let terminal = matches!(refused.kind(), WorkerSubmitErrorKind::Poisoned | WorkerSubmitErrorKind::Shutdown);
                    job = refused.into_job();
                    if terminal {
                        let reply = recover(ErrorKind::BrokenPipe)?;
                        cancellation.settled = true;
                        return Ok(Some(reply));
                    }
                    yield_once().await;
                }
            }
        }
        let reply = match receive.await {
            Ok(reply) => reply,
            Err(_) => Some(recover(ErrorKind::BrokenPipe)?),
        };
        cancellation.settled = true;
        Ok(reply)
    }

    pub fn read(self, progress: &mut impl FnMut(BlobClosureProgress)) -> Option<ActorPageReply> {
        self.read_while(&|| true, progress)
    }

    fn read_while(self, current: &impl Fn() -> bool, progress: &mut impl FnMut(BlobClosureProgress)) -> Option<ActorPageReply> {
        let actor = self.actor.upgrade().filter(|actor| actor.current() && current())?;
        let reply = self.request.read(&actor.store, &|| actor.current() && current(), progress);
        (actor.current() && current()).then_some(ActorPageReply { actor: self.actor, reply })
    }

    pub fn refused(self, error: io::Error) -> ActorPageReply {
        ActorPageReply { actor: self.actor, reply: self.request.refused(error) }
    }
}
