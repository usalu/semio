//! 🖼️ Resumable sparse-cell fallback for the existing bounded thumbnail sampler.
use super::{sample, Cells, SIDE};
#[path = "sparse-thumbnail-cursor.rs"]
mod cursor;
pub use cursor::{SparseThumbnailCursor, SparseThumbnailProgress, SPARSE_THUMBNAIL_ALPHA_CAP, SPARSE_THUMBNAIL_TURN_WORK};

/// 🧺️ Owns the immutable source until completion or cancellation.
pub struct SparseThumbnailJob<S> {
    source: Option<S>, read: fn(&S) -> &[u8], key: usize, cursor: SparseThumbnailCursor,
}
impl<S> SparseThumbnailJob<S> {
    /// 🎟️ Starts from the existing bounded sampler and returns invalid input untouched.
    pub fn new(source: S, read: fn(&S) -> &[u8], width: usize, height: usize) -> Result<Self, S> {
        let bytes = read(&source); let key = bytes.as_ptr() as usize;
        let Some(cursor) = SparseThumbnailCursor::begin_bound(key, key, bytes, width, height) else { return Err(source) };
        Ok(Self { source: Some(source), read, key, cursor })
    }
    pub fn done(&self) -> bool { self.cursor.done() }
    /// ⏭️ Inspects bounded work while retaining the original source.
    pub fn advance(&mut self, budget: usize) -> Result<SparseThumbnailProgress, &'static str> {
        let source = self.source.as_ref().ok_or("thumbnail source was returned")?;
        self.cursor.advance_bound(self.key, self.key, (self.read)(source), budget)
    }
    /// 🎁️ Returns completed cells together with the original source.
    pub fn take(&mut self) -> Option<(Cells, S)> { let cells = *self.cursor.cells()?; self.source.take().map(|source| (cells, source)) }
    /// 🛑️ Returns the source without publishing partial cells.
    pub fn cancel(&mut self) -> Option<S> { self.source.take() }
}
impl<S> Drop for SparseThumbnailJob<S> { fn drop(&mut self) { assert!(self.source.is_none() || std::thread::panicking(), "thumbnail job abandoned its source owner") } }
