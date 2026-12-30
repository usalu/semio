//! 🧭️ Ticket-only continuation with explicit owner handback and sticky cancellation.
use super::{Cells, SparseThumbnailCursor};
use std::sync::Arc;

/// 🚦️ A continuation never exposes an incomplete result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparseStep { Running(usize), Ready, Cancelled, Closed }

/// 📦️ Original owners and the optional current result transfer together to the caller.
pub struct SparseHandback<O, I> { pub owner: Arc<O>, pub image: Arc<I>, pub cells: Option<Cells> }

/// 🖼️ Owns both immutable sources until a scheduler explicitly receives them back.
pub struct SparseContinuation<O, I> {
    owner: Option<Arc<O>>, image: Option<Arc<I>>, read: fn(&I) -> &[u8],
    cursor: SparseThumbnailCursor, state: SparseStep,
}
impl<O, I> SparseContinuation<O, I> {
    /// 🎟️ Starts only against the source actually owned by this continuation.
    pub fn new(owner: Arc<O>, image: Arc<I>, read: fn(&I) -> &[u8], width: usize, height: usize) -> Result<Self, (Arc<O>, Arc<I>)> {
        let Some(cursor) = SparseThumbnailCursor::new(&owner, &image, read(&image), width, height) else { return Err((owner, image)) };
        Ok(Self { owner: Some(owner), image: Some(image), read, cursor, state: SparseStep::Running(0) })
    }
    fn current(&self, owner: &Arc<O>, image: &Arc<I>) -> bool {
        self.owner.as_ref().is_some_and(|held| Arc::ptr_eq(held, owner)) && self.image.as_ref().is_some_and(|held| Arc::ptr_eq(held, image))
    }
    /// ⏭️ Revalidates current owners before each bounded turn.
    pub fn advance(&mut self, owner: &Arc<O>, image: &Arc<I>, budget: usize) -> SparseStep {
        if matches!(self.state, SparseStep::Closed | SparseStep::Cancelled) { return self.state }
        if !self.current(owner, image) { self.state = SparseStep::Cancelled; return self.state }
        if self.state == SparseStep::Ready { return self.state }
        self.state = match self.cursor.advance(owner, image, (self.read)(image), budget) {
            Ok(progress) if progress.done => SparseStep::Ready,
            Ok(progress) => SparseStep::Running(progress.work),
            Err(_) => SparseStep::Cancelled,
        };
        self.state
    }
    /// 🛑️ Cancels even a ready result before its final scoped handback.
    pub fn cancel(&mut self) -> SparseStep { if self.state != SparseStep::Closed { self.state = SparseStep::Cancelled } self.state }
    /// 📬️ Returns both originals exactly once; a stale result is suppressed.
    pub fn close(&mut self, owner: &Arc<O>, image: &Arc<I>) -> Option<SparseHandback<O, I>> {
        let valid = self.state == SparseStep::Ready && self.current(owner, image) && self.cursor.advance(owner, image, (self.read)(image), 0).is_ok();
        let cells = if valid { self.cursor.cells().copied() } else { None };
        let owner = self.owner.take()?; let image = self.image.take()?;
        self.state = SparseStep::Closed;
        Some(SparseHandback { owner, image, cells })
    }
}
impl<O, I> Drop for SparseContinuation<O, I> { fn drop(&mut self) { assert!((self.owner.is_none() && self.image.is_none()) || std::thread::panicking(), "thumbnail continuation abandoned its owners") } }
