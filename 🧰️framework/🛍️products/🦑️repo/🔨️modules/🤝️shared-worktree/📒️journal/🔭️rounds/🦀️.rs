//! 🔭️ The reading rounds of a replica: every origin of a store read behind its cursor, up to 16 at once, on a thread of its own while the replica serves.
//! @see ../📖️read/🦀️.rs

use crate::{Cancelled, Error};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

pub type Read = (String, Option<crate::event::Cursor>, Result<crate::read::Spans, Error>);

/// 🧱️ How many events one round holds in memory at most, over all origins together: the cap per origin is this share of it (at least 1000, at most the `readEvents` policy), so a store with many origins is read in more and smaller rounds instead of one round of every origin at its full cap.
const ROUND_EVENTS: usize = 100_000;

pub fn round_limit(origins: usize, cap: usize) -> usize { (ROUND_EVENTS / origins.max(1)).clamp(1_000, cap) }

/// 📖️ Reads the new events of every origin of the store behind its cursor, up to 16 origins at once: the heads sit on a share whose every stat is slow, so the rounds overlap.
pub fn read_all(store: &Path, cursors: BTreeMap<String, crate::event::Cursor>, cap: usize) -> Result<Vec<Read>, Error> {
    let origins = crate::store::list_origins(store)?;
    let limit = round_limit(origins.len(), cap);
    let jobs: Vec<(String, Option<crate::event::Cursor>)> = origins.into_iter().map(|origin| { let cursor = cursors.get(&origin).copied(); (origin, cursor) }).collect();
    let slots: Vec<std::sync::Mutex<Option<Result<crate::read::Spans, Error>>>> = jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs.len().clamp(1, 16) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((origin, cursor)) = jobs.get(index) else { break };
                *slots[index].lock().unwrap() = Some(crate::read::read_event_spans(store, origin, *cursor, None, None, Some(limit), &(|| false) as Cancelled<'_>));
            });
        }
    });
    Ok(jobs.into_iter().zip(slots).map(|((origin, cursor), slot)| (origin, cursor, slot.into_inner().unwrap().expect("every origin was read"))).collect())
}

struct Mailbox { request: std::sync::Mutex<Option<BTreeMap<String, crate::event::Cursor>>>, wake: std::sync::Condvar, ready: std::sync::Mutex<Option<Result<Vec<Read>, Error>>>, stop: std::sync::atomic::AtomicBool }

/// 🔭️ The thread that reads the journals of the store while the replica serves: it reads one round per request and keeps its result until the replica takes it.
pub struct Reader { mailbox: std::sync::Arc<Mailbox>, pub asked: bool }

impl Reader {
    pub fn start(store: PathBuf, cap: usize) -> Self {
        let mailbox = std::sync::Arc::new(Mailbox { request: std::sync::Mutex::new(None), wake: std::sync::Condvar::new(), ready: std::sync::Mutex::new(None), stop: std::sync::atomic::AtomicBool::new(false) });
        let own = mailbox.clone();
        std::thread::spawn(move || loop {
            let cursors = {
                let mut held = own.request.lock().unwrap();
                loop {
                    if own.stop.load(std::sync::atomic::Ordering::Relaxed) { return; }
                    if let Some(cursors) = held.take() { break cursors; }
                    held = own.wake.wait(held).unwrap();
                }
            };
            let round = read_all(&store, cursors, cap);
            *own.ready.lock().unwrap() = Some(round);
        });
        Self { mailbox, asked: false }
    }

    pub fn take(&mut self) -> Option<Result<Vec<Read>, Error>> { self.mailbox.ready.lock().unwrap().take() }

    /// 🙋️ Asks for the next round behind `cursors`: called after the fold of the round just taken, with the cursors that fold produced, so the round that comes back is read behind the cursors it is folded against.
    pub fn ask(&mut self, cursors: &BTreeMap<String, crate::event::Cursor>) {
        self.asked = true;
        *self.mailbox.request.lock().unwrap() = Some(cursors.clone());
        self.mailbox.wake.notify_one();
    }
}

impl Drop for Reader {
    fn drop(&mut self) { self.mailbox.stop.store(true, std::sync::atomic::Ordering::Relaxed); self.mailbox.wake.notify_one(); }
}
