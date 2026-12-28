//! 🫙️ The blob port: a job, a render or a command says which stored bytes it needs or has made, and the app instance that
//! owns the host carries that out. [`BlobMailbox`] is `Send`, holds no host and never blocks: a caller reads an answer as
//! pending, present or missing and asks again at its next step. Chunk addresses are those of `ByteTreeWriter`.

use semio_framework_replication_mutation::{address_text, ByteReference, ByteTreeError, ByteTreeKind, ByteTreeReader, ByteTreeWriter, BYTE_CHUNK_BYTES};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

#[path = "🔐️scoped-byte-read.rs"]
pub mod scoped_byte_read;

/// 🔏️ The address of one blob.
pub type BlobHash = [u8; 32];
/// 🧺️ Most blob bytes kept for reuse.
pub const BLOB_CACHE_MAXIMUM_BYTES: usize = 128 << 20;
/// 🔭️ Blobs one file read asks for ahead.
pub const BLOB_READ_AHEAD: usize = 16;
/// 🔤️ The address a host names a blob by.
pub fn address(hash: &BlobHash) -> String {
    address_text(hash)
}

/// 🌐️ What a view says for bytes that are nowhere, per language tag.
pub const BLOB_MISSING_TEXT: [(&str, &str); 2] = [("en", "This content is not on this device yet."), ("de", "Dieser Inhalt ist noch nicht auf diesem Gerät.")];

/// 📤️ One thing the instance has to ask its host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobRequest {
    Write { hash: BlobHash, bytes: Arc<[u8]> },
    Load { hash: BlobHash },
}

impl BlobRequest {
    /// 🔏️ The blob the request is about.
    pub fn hash(&self) -> BlobHash {
        match self {
            Self::Write { hash, .. } | Self::Load { hash } => *hash,
        }
    }
}

/// 📥️ One stored blob as a caller sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobState {
    Pending,
    Present(Arc<[u8]>),
    Missing,
}

/// 🔔️ Who learns that an asked blob was answered: a surface to draw again or a parked step.
#[derive(Clone, Debug)]
pub enum BlobWaiter {
    Surface(String),
    Task(Waker),
}

#[derive(Default)]
struct State {
    queued: VecDeque<BlobRequest>,
    writing: BTreeSet<BlobHash>,
    loading: BTreeSet<BlobHash>,
    refused: BTreeSet<BlobHash>,
    missing: BTreeSet<BlobHash>,
    cache: BTreeMap<BlobHash, (Arc<[u8]>, u64)>,
    cached_bytes: usize,
    clock: u64,
    surfaces: BTreeMap<BlobHash, BTreeSet<String>>,
    tasks: BTreeMap<BlobHash, Vec<Waker>>,
    redraw: BTreeSet<String>,
}

impl State {
    fn keep(&mut self, hash: BlobHash, bytes: Arc<[u8]>) {
        self.clock += 1;
        self.cached_bytes += bytes.len();
        if let Some((old, _)) = self.cache.insert(hash, (bytes, self.clock)) {
            self.cached_bytes -= old.len();
        }
        while self.cached_bytes > BLOB_CACHE_MAXIMUM_BYTES {
            let Some(oldest) = self.cache.iter().min_by_key(|(_, (_, used))| *used).map(|(hash, _)| *hash) else { break };
            if let Some((bytes, _)) = self.cache.remove(&oldest) {
                self.cached_bytes -= bytes.len();
            }
        }
    }

    fn wait(&mut self, hash: BlobHash, waiter: Option<&BlobWaiter>) {
        match waiter {
            Some(BlobWaiter::Surface(surface)) => {
                self.surfaces.entry(hash).or_default().insert(surface.clone());
            }
            Some(BlobWaiter::Task(waker)) => {
                let wakers = self.tasks.entry(hash).or_default();
                if !wakers.iter().any(|held| held.will_wake(waker)) {
                    wakers.push(waker.clone());
                }
            }
            None => {}
        }
    }

    fn wake(&mut self, hash: BlobHash) -> Vec<Waker> {
        self.redraw.extend(self.surfaces.remove(&hash).unwrap_or_default());
        self.tasks.remove(&hash).unwrap_or_default()
    }
}

/// 📮️ The shared mailbox of one app instance. Clones are the same mailbox.
#[derive(Clone, Default)]
pub struct BlobMailbox(Arc<Mutex<State>>);

impl BlobMailbox {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// ✍️ Queues the write of one blob whose address is `hash`; an equal write still under way is not repeated.
    pub fn write(&self, hash: BlobHash, bytes: impl Into<Arc<[u8]>>) {
        let (mut state, bytes) = (self.state(), bytes.into());
        state.refused.remove(&hash);
        state.missing.remove(&hash);
        state.keep(hash, bytes.clone());
        if state.writing.insert(hash) {
            state.queued.push_back(BlobRequest::Write { hash, bytes });
        }
    }

    /// 👁️ The blob `hash`; asking for one that is not here queues its load and registers `waiter` for the answer.
    pub fn read(&self, hash: BlobHash, waiter: Option<&BlobWaiter>) -> BlobState {
        let mut state = self.state();
        state.clock += 1;
        let now = state.clock;
        if let Some((bytes, used)) = state.cache.get_mut(&hash) {
            *used = now;
            return BlobState::Present(bytes.clone());
        }
        if state.missing.contains(&hash) {
            return BlobState::Missing;
        }
        state.wait(hash, waiter);
        if state.loading.insert(hash) {
            state.queued.push_back(BlobRequest::Load { hash });
        }
        BlobState::Pending
    }

    /// ♻️ Forgets every missing blob, so that the next read asks again; call when content may have arrived.
    pub fn retry_missing(&self) {
        self.state().missing.clear();
    }

    /// 🚚️ Writes and loads not yet answered.
    pub fn backlog(&self) -> usize {
        let state = self.state();
        state.writing.len() + state.loading.len()
    }

    /// 📨️ Whether requests wait to be sent.
    pub fn has_requests(&self) -> bool {
        !self.state().queued.is_empty()
    }

    /// 📤️ The requests to send now, keeping at most `maximum` under way.
    pub fn take_requests(&self, maximum: usize) -> Vec<BlobRequest> {
        let mut state = self.state();
        let under_way = state.writing.len() + state.loading.len() - state.queued.len();
        let count = maximum.saturating_sub(under_way).min(state.queued.len());
        state.queued.drain(..count).collect()
    }

    /// ✅️ The host's answer to a write: stored, or refused.
    pub fn written(&self, hash: BlobHash, stored: bool) {
        let wakers = {
            let mut state = self.state();
            state.writing.remove(&hash);
            if !stored {
                state.refused.insert(hash);
            }
            state.wake(hash)
        };
        wakers.into_iter().for_each(Waker::wake);
    }

    /// 📥️ The host's answer to a load: the verified bytes, or `None` when it has none.
    pub fn loaded(&self, hash: BlobHash, bytes: Option<Vec<u8>>) {
        let wakers = {
            let mut state = self.state();
            state.loading.remove(&hash);
            match bytes {
                Some(bytes) => state.keep(hash, bytes.into()),
                None => {
                    state.missing.insert(hash);
                }
            }
            state.wake(hash)
        };
        wakers.into_iter().for_each(Waker::wake);
    }

    /// 🎨️ The surfaces whose asked blobs were answered since the last call.
    pub fn take_redraw(&self) -> Vec<String> {
        std::mem::take(&mut self.state().redraw).into_iter().collect()
    }
}

/// 📇️ The mailbox of every app instance of this process. Blobs are content-addressed; the instance owns what is queued,
/// waited for and cached, and drives it through its own host.
static INSTANCES: Mutex<BTreeMap<u32, BlobMailbox>> = Mutex::new(BTreeMap::new());

impl BlobMailbox {
    /// 📮️ The mailbox of `instance`, made on first use.
    pub fn of_instance(instance: u32) -> Self {
        INSTANCES.lock().unwrap_or_else(PoisonError::into_inner).entry(instance).or_default().clone()
    }

    /// 📋️ Every instance that has a mailbox.
    pub fn instances() -> Vec<(u32, Self)> {
        INSTANCES.lock().unwrap_or_else(PoisonError::into_inner).iter().map(|(instance, mailbox)| (*instance, mailbox.clone())).collect()
    }

    /// 🚮️ Forgets the mailbox of a closed instance.
    pub fn release_instance(instance: u32) {
        INSTANCES.lock().unwrap_or_else(PoisonError::into_inner).remove(&instance);
    }
}

thread_local! {
    static SCOPE: RefCell<Option<(BlobMailbox, BlobWaiter)>> = const { RefCell::new(None) };
}

/// 🔭️ Lends one mailbox to the code of one synchronous pass, such as the render of one surface, without passing it
/// through every signature. Dropping the scope restores the one before it.
pub struct BlobScope(Option<(BlobMailbox, BlobWaiter)>);

impl BlobScope {
    /// 🚪️ Makes `mailbox` current on this thread.
    pub fn enter(mailbox: BlobMailbox, waiter: BlobWaiter) -> Self {
        Self(SCOPE.replace(Some((mailbox, waiter))))
    }

    /// 👁️ The current mailbox and who waits on what it is asked for; `None` outside a scope.
    pub fn current() -> Option<(BlobMailbox, BlobWaiter)> {
        SCOPE.with_borrow(Clone::clone)
    }
}

impl Drop for BlobScope {
    fn drop(&mut self) {
        SCOPE.set(self.0.take());
    }
}

/// 📊️ Where a file write or read stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlobProgress {
    pub completed: u64,
    pub total: u64,
}

/// 🧾️ Whether the host has stored every blob of a written file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobReceipt {
    Pending(BlobProgress),
    Stored,
    Refused,
}

/// ✍️ One file being written in pieces, so that the caller shows progress and stops between them.
#[derive(Default)]
pub struct BlobFileWrite {
    writer: ByteTreeWriter,
    blobs: Vec<BlobHash>,
}

impl BlobFileWrite {
    /// ➕️ Appends one piece.
    pub fn push(&mut self, mailbox: &BlobMailbox, piece: &[u8]) -> Result<(), ByteTreeError> {
        let blobs = &mut self.blobs;
        self.writer.push(piece, &mut |hash, bytes| {
            blobs.push(hash);
            mailbox.write(hash, bytes);
        })
    }

    /// ✅️ Closes the file: the reference an edit may name once [`BlobWritten::receipt`] answers stored.
    pub fn finish(self, mailbox: &BlobMailbox) -> Result<BlobWritten, ByteTreeError> {
        let mut blobs = self.blobs;
        let file = self.writer.finish(&mut |hash, bytes| {
            blobs.push(hash);
            mailbox.write(hash, bytes);
        })?;
        Ok(BlobWritten { file, blobs })
    }
}

/// 🔗️ A closed file and the blobs it consists of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlobWritten {
    pub file: ByteReference,
    blobs: Vec<BlobHash>,
}

impl BlobWritten {
    /// 🧾️ The host's receipts so far; `waiter` is woken at the next one.
    pub fn receipt(&self, mailbox: &BlobMailbox, waiter: Option<&BlobWaiter>) -> BlobReceipt {
        let mut state = mailbox.state();
        if self.blobs.iter().any(|hash| state.refused.contains(hash)) {
            return BlobReceipt::Refused;
        }
        let open: Vec<BlobHash> = self.blobs.iter().filter(|hash| state.writing.contains(*hash)).copied().collect();
        if open.is_empty() {
            return BlobReceipt::Stored;
        }
        for hash in &open {
            state.wait(*hash, waiter);
        }
        BlobReceipt::Pending(BlobProgress { completed: (self.blobs.len() - open.len()) as u64, total: self.blobs.len() as u64 })
    }
}

/// 🚦️ Writes one import has under way before it stops cutting more, which bounds the bytes held twice.
pub const BLOB_IMPORT_BACKLOG: usize = 64;

/// 📊️ Where an import stands after one step: what is new, and whether it goes on.
#[derive(Debug, PartialEq, Eq)]
pub struct BlobImportStep {
    /// 🆕️ Files the host stored since the last step, with their place in the offered order; an edit or a provisional view
    /// may name them.
    pub stored: Vec<(usize, ByteReference)>,
    pub bytes: BlobProgress,
    pub state: BlobImportState,
}

/// 🚥️ Whether an import goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobImportState {
    Working,
    Done,
    /// 🚫️ The file at this place is empty, too large or refused by the host.
    Failed(usize),
}

/// 🛅️ The core of an import run: offered files become stored blobs in bounded steps. It holds no edit, so dropping it
/// cancels the import and leaves only unreferenced blobs behind.
#[derive(Default)]
pub struct BlobImport {
    offered: VecDeque<Vec<u8>>,
    cutting: Option<(BlobFileWrite, Vec<u8>, usize)>,
    closed: VecDeque<(usize, BlobWritten)>,
    next: usize,
    bytes: BlobProgress,
    failed: Option<usize>,
}

impl BlobImport {
    /// ➕️ Appends one file.
    pub fn offer(&mut self, file: Vec<u8>) {
        self.bytes.total += file.len() as u64;
        self.offered.push_back(file);
    }

    /// 👣️ Cuts at most `budget` bytes, then reports what the host has stored. `waiter` is woken when a write is answered.
    pub fn step(&mut self, mailbox: &BlobMailbox, waiter: Option<&BlobWaiter>, mut budget: usize) -> BlobImportStep {
        while self.failed.is_none() && budget > 0 && mailbox.backlog() < BLOB_IMPORT_BACKLOG {
            if self.cutting.is_none() {
                let Some(file) = self.offered.pop_front() else { break };
                self.cutting = Some((BlobFileWrite::default(), file, 0));
            }
            let Some((write, file, at)) = self.cutting.as_mut() else { break };
            let end = file.len().min(*at + budget.min(BYTE_CHUNK_BYTES));
            if write.push(mailbox, &file[*at..end]).is_err() {
                self.failed = Some(self.next);
                break;
            }
            budget -= end - *at;
            self.bytes.completed += (end - *at) as u64;
            *at = end;
            if end == file.len() {
                match self.cutting.take().map(|(write, ..)| write.finish(mailbox)) {
                    Some(Ok(written)) => self.closed.push_back((self.next, written)),
                    _ => self.failed = Some(self.next),
                }
                self.next += 1;
            }
        }
        let mut stored = Vec::new();
        while let Some((place, written)) = self.closed.front() {
            match written.receipt(mailbox, waiter) {
                BlobReceipt::Stored => stored.push((*place, written.file)),
                BlobReceipt::Refused => {
                    self.failed = Some(*place);
                    break;
                }
                BlobReceipt::Pending(_) => break,
            }
            self.closed.pop_front();
        }
        let state = match self.failed {
            Some(place) => BlobImportState::Failed(place),
            None if self.offered.is_empty() && self.cutting.is_none() && self.closed.is_empty() => BlobImportState::Done,
            None => BlobImportState::Working,
        };
        BlobImportStep { stored, bytes: self.bytes, state }
    }
}

/// 📖️ A file as a read step leaves it.
#[derive(Debug, PartialEq, Eq)]
pub enum BlobFileState {
    Pending(BlobProgress),
    Ready(Vec<u8>),
    Missing,
}

/// 📖️ One file being read. Progress counts bytes.
pub struct BlobFileRead {
    reader: ByteTreeReader,
    progress: BlobProgress,
}

impl BlobFileRead {
    /// 🚪️ A read of `file`.
    pub fn new(file: &ByteReference) -> Result<Self, ByteTreeError> {
        Ok(Self { reader: ByteTreeReader::new(file)?, progress: BlobProgress { completed: 0, total: file.byte_size } })
    }

    /// 👣️ Takes what is here, at most `maximum` blobs, and asks for what comes next. A damaged blob counts as missing.
    /// After `Ready` the read is empty.
    pub fn step(&mut self, mailbox: &BlobMailbox, waiter: Option<&BlobWaiter>, maximum: usize) -> BlobFileState {
        for _ in 0..maximum {
            let Some(link) = self.reader.next() else { break };
            let ahead: Vec<BlobHash> = self.reader.upcoming(BLOB_READ_AHEAD).skip(1).map(|link| link.hash).collect();
            let state = mailbox.read(link.hash, waiter);
            ahead.into_iter().for_each(|hash| {
                mailbox.read(hash, waiter);
            });
            match state {
                BlobState::Pending => return BlobFileState::Pending(self.progress),
                BlobState::Missing => return BlobFileState::Missing,
                BlobState::Present(bytes) => {
                    if self.reader.accept(&bytes).is_err() {
                        return BlobFileState::Missing;
                    }
                    if matches!(link.kind, ByteTreeKind::Chunk { .. }) {
                        self.progress.completed += bytes.len() as u64;
                    }
                }
            }
        }
        if self.reader.next().is_some() {
            return BlobFileState::Pending(self.progress);
        }
        std::mem::replace(&mut self.reader, ByteTreeReader::done()).into_bytes().map_or(BlobFileState::Missing, BlobFileState::Ready)
    }
}

/// 🚚️ The instance side: sends the mailbox's requests through the host and gives the answers back. `F` is one host call: a
/// write answers the address text of what it stored, a load answers the bytes. Dropping the driver drops its calls.
pub struct BlobDriver<F> {
    under_way: Vec<(BlobRequest, Pin<Box<F>>)>,
}

impl<F> Default for BlobDriver<F> {
    fn default() -> Self {
        Self { under_way: Vec::new() }
    }
}

impl<F> BlobDriver<F> {
    /// 🚚️ Host calls not yet answered.
    pub fn under_way(&self) -> usize {
        self.under_way.len()
    }
}

impl<F: Future<Output = Result<Vec<u8>, E>>, E> BlobDriver<F> {
    /// 🔁️ One turn of the instance: takes the answers that are in, then sends what may run, at most `maximum` at once.
    /// `context` is woken when an answer arrives.
    pub fn turn(&mut self, mailbox: &BlobMailbox, maximum: usize, context: &mut Context<'_>, mut send: impl FnMut(&BlobRequest) -> F) {
        let mut open = Vec::with_capacity(self.under_way.len());
        for (request, mut call) in std::mem::take(&mut self.under_way) {
            match call.as_mut().poll(context) {
                Poll::Ready(answer) => Self::answer(mailbox, &request, answer),
                Poll::Pending => open.push((request, call)),
            }
        }
        for request in mailbox.take_requests(maximum) {
            let mut call = Box::pin(send(&request));
            match call.as_mut().poll(context) {
                Poll::Ready(answer) => Self::answer(mailbox, &request, answer),
                Poll::Pending => open.push((request, call)),
            }
        }
        self.under_way = open;
    }

    fn answer(mailbox: &BlobMailbox, request: &BlobRequest, answer: Result<Vec<u8>, E>) {
        match request {
            BlobRequest::Write { hash, .. } => mailbox.written(*hash, answer.is_ok_and(|address| address == address_text(hash).as_bytes())),
            BlobRequest::Load { hash } => mailbox.loaded(*hash, answer.ok()),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
