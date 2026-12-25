//! 🔗️ Linked reads of artifacts that are not open: a read-only head is opened once, read in pages, shared by its readers
//! and closed with the last one. Behaviour, cases and texts shared with the browser:
//! `👷️worker/🧷️actor-reservation/🔗️linked-read/🪟️closed-target`; paging transcripts: `🧫️fixtures/🔣️.json`.

use std::collections::VecDeque;
use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🗄️folder-source/🦀️.rs"]
mod folder_source;
#[cfg(not(target_arch = "wasm32"))]
pub use folder_source::{FolderHeadReader, FolderHeadSource, FolderOpening, HeadMaterializer};

/// 🧭️ The dialect a link expects and a stored artifact has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialect {
    pub artifact_kind: String,
    pub standard: String,
    pub subset: String,
}

/// 📌️ Which version of the target a link reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    Head,
    Checkpoint(String),
    Snapshot(String),
}

/// 🎯️ What one linked read asks for; equal targets share one open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub artifact_id: String,
    pub dialect: Dialect,
    pub pin: Pin,
}

/// 🗣️ The language of a refusal text; callers always name one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    De,
}

/// 🚫️ Why a linked read ends without bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TargetUnavailable,
    TargetDeleted,
    TargetDialect,
    Cancelled,
    Capacity,
}

impl Refusal {
    pub const ALL: [Self; 5] = [Self::TargetUnavailable, Self::TargetDeleted, Self::TargetDialect, Self::Cancelled, Self::Capacity];

    pub fn code(self) -> &'static str {
        match self {
            Self::TargetUnavailable => "link-read.target-unavailable",
            Self::TargetDeleted => "link-read.target-deleted",
            Self::TargetDialect => "link-read.target-dialect",
            Self::Cancelled => "link-read.cancelled",
            Self::Capacity => "link-read.capacity",
        }
    }

    pub fn text(self, language: Language) -> &'static str {
        let (en, de) = match self {
            Self::TargetUnavailable => ("The linked artifact could not be read.", "Das verknüpfte Artefakt konnte nicht gelesen werden."),
            Self::TargetDeleted => ("The linked artifact was deleted.", "Das verknüpfte Artefakt wurde gelöscht."),
            Self::TargetDialect => ("The linked artifact has a different format than the link expects.", "Das verknüpfte Artefakt hat ein anderes Format, als die Verknüpfung erwartet."),
            Self::Cancelled => ("Reading the linked artifact was cancelled.", "Das Lesen des verknüpften Artefakts wurde abgebrochen."),
            Self::Capacity => ("Too many linked artifacts are being read at once.", "Es werden zu viele verknüpfte Artefakte gleichzeitig gelesen."),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
    }
}

/// 📄️ One page answer: bytes copied, or nothing yet because the open is still loading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Ready(usize),
    Pending,
}

/// 📖️ One read-only open of a fixed revision; dropping it closes it.
pub trait HeadReader {
    fn length(&self) -> u64;
    fn read(&mut self, offset: u64, page: &mut [u8]) -> Result<Page, Refusal>;
}

/// 🪪️ The persisted head of a target as it is now, before anything is opened.
pub struct PersistedHead<O> {
    pub dialect: Dialect,
    pub revision: String,
    pub opening: O,
}

/// 🗄️ Where closed artifacts are opened from.
pub trait HeadSource {
    type Opening;
    type Reader: HeadReader;
    fn head(&mut self, target: &Target) -> Result<PersistedHead<Self::Opening>, Refusal>;
    fn open(&mut self, target: &Target, opening: Self::Opening, cancelled: &dyn Fn() -> bool) -> Result<Self::Reader, Refusal>;
}

/// 🎫️ One pending read: the asking instance and its request id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waiter {
    pub owner: u64,
    pub request: u64,
}

/// ✅️ The one answer a waiter is owed.
#[derive(Clone, Debug, PartialEq)]
pub struct Completion {
    pub waiter: Waiter,
    pub result: Result<Arc<[u8]>, Refusal>,
}

/// 📏️ Bounds of one executor.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub page_bytes: usize,
    pub maximum_bytes: u64,
    pub maximum_pending: usize,
    pub maximum_actors: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { page_bytes: 64 * 1024, maximum_bytes: 32 * 1024 * 1024, maximum_pending: 4, maximum_actors: 4 }
    }
}

enum State<O, R> {
    Admitted(Option<O>),
    Opened(R),
}

struct Open<O, R> {
    target: Target,
    revision: String,
    state: State<O, R>,
    bytes: Vec<u8>,
    waiters: Vec<Waiter>,
}

/// 🔁️ The cooperative executor: each [`Self::step`] opens one target or reads one page of it.
pub struct LinkedReads<S: HeadSource> {
    source: S,
    limits: Limits,
    opens: VecDeque<Open<S::Opening, S::Reader>>,
    ready: Vec<Completion>,
}

impl<S: HeadSource> LinkedReads<S> {
    pub fn new(source: S, limits: Limits) -> Self {
        Self { source, limits, opens: VecDeque::new(), ready: Vec::new() }
    }

    pub fn source_mut(&mut self) -> &mut S {
        &mut self.source
    }

    /// 📨️ Admits one read of the head as it is now; readers of the same revision share one open.
    pub fn request(&mut self, waiter: Waiter, target: Target) {
        if self.opens.iter().any(|open| open.waiters.contains(&waiter)) {
            return;
        }
        if let Err(refusal) = self.admit(waiter, target) {
            self.refuse(waiter, refusal);
        }
    }

    fn admit(&mut self, waiter: Waiter, target: Target) -> Result<(), Refusal> {
        if self.opens.iter().flat_map(|open| &open.waiters).filter(|held| held.owner == waiter.owner).count() >= self.limits.maximum_pending {
            return Err(Refusal::Capacity);
        }
        let head = self.source.head(&target)?;
        if head.dialect != target.dialect {
            return Err(Refusal::TargetDialect);
        }
        match self.opens.iter_mut().find(|open| open.target == target && open.revision == head.revision) {
            Some(open) => open.waiters.push(waiter),
            None if self.opens.len() >= self.limits.maximum_actors => return Err(Refusal::Capacity),
            None => self.opens.push_back(Open { target, revision: head.revision, state: State::Admitted(Some(head.opening)), bytes: Vec::new(), waiters: vec![waiter] }),
        }
        Ok(())
    }

    pub fn refuse(&mut self, waiter: Waiter, refusal: Refusal) {
        self.ready.push(Completion { waiter, result: Err(refusal) });
    }

    pub fn cancel(&mut self, waiter: Waiter) {
        if self.opens.iter().any(|open| open.waiters.contains(&waiter)) {
            self.refuse(waiter, Refusal::Cancelled);
            self.release(|held| held == waiter);
        }
    }

    /// 🗑️ Forgets a closing instance: its reads are owed nothing.
    pub fn retire(&mut self, owner: u64) {
        self.ready.retain(|completion| completion.waiter.owner != owner);
        self.release(|held| held.owner == owner);
    }

    fn release(&mut self, gone: impl Fn(Waiter) -> bool) {
        self.opens.retain_mut(|open| {
            open.waiters.retain(|held| !gone(*held));
            !open.waiters.is_empty()
        });
    }

    pub fn progress(&self, waiter: Waiter) -> Option<(u64, u64)> {
        let open = self.opens.iter().find(|open| open.waiters.contains(&waiter))?;
        match &open.state {
            State::Opened(reader) => Some((open.bytes.len() as u64, reader.length())),
            State::Admitted(_) => None,
        }
    }

    pub fn is_idle(&self) -> bool {
        self.opens.is_empty() && self.ready.is_empty()
    }

    /// 👣️ Advances the read waiting longest and hands out every answer now owed.
    pub fn step(&mut self, cancelled: &dyn Fn() -> bool) -> Vec<Completion> {
        if let Some(mut open) = self.opens.pop_front() {
            match self.advance(&mut open, cancelled) {
                Ok(false) => self.opens.push_back(open),
                Ok(true) => {
                    let bytes: Arc<[u8]> = open.bytes.into();
                    self.ready.extend(open.waiters.into_iter().map(|waiter| Completion { waiter, result: Ok(bytes.clone()) }));
                }
                Err(refusal) => self.ready.extend(open.waiters.into_iter().map(|waiter| Completion { waiter, result: Err(refusal) })),
            }
        }
        std::mem::take(&mut self.ready)
    }

    fn advance(&mut self, open: &mut Open<S::Opening, S::Reader>, cancelled: &dyn Fn() -> bool) -> Result<bool, Refusal> {
        let reader = match &mut open.state {
            State::Opened(reader) => reader,
            State::Admitted(opening) => {
                let opening = opening.take().ok_or(Refusal::TargetUnavailable)?;
                let reader = self.source.open(&open.target, opening, cancelled)?;
                if reader.length() > self.limits.maximum_bytes {
                    return Err(Refusal::TargetUnavailable);
                }
                let complete = reader.length() == 0;
                open.state = State::Opened(reader);
                return Ok(complete);
            }
        };
        let offset = open.bytes.len();
        let length = reader.length() as usize;
        open.bytes.resize(length.min(offset + self.limits.page_bytes), 0);
        let page = reader.read(offset as u64, &mut open.bytes[offset..])?;
        let count = match page {
            Page::Ready(0) => return Err(Refusal::TargetUnavailable),
            Page::Ready(count) if count <= open.bytes.len() - offset => count,
            Page::Ready(_) => return Err(Refusal::TargetUnavailable),
            Page::Pending => 0,
        };
        open.bytes.truncate(offset + count);
        Ok(open.bytes.len() == length)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
