//! 🖼️ Fixed-state sparse thumbnail work over a scheduler-retained source.
use super::{sample, Cells, SIDE};
use std::sync::Arc;

/// 🎚️ A sampled-blank occupied cell uses at most this much of its most opaque pixel's alpha.
pub const SPARSE_THUMBNAIL_ALPHA_CAP: u8 = 64;
/// ⛽️ No step inspects more source pixels or skips more cells than this.
pub const SPARSE_THUMBNAIL_TURN_WORK: usize = 4096;
/// 📊️ Work in one turn and the monotonic completed-cell frontier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SparseThumbnailProgress { pub work: usize, pub scanned_pixels: u64, pub completed_cells: usize, pub total_cells: usize, pub done: bool }

/// 🧭️ Fixed coordinates reborrowed against the scheduler's exact retained snapshot and image.
/// The caller must keep both owners live and lend the image's actual immutable bytes on every turn.
pub struct SparseThumbnailCursor {
    owner: usize, image: usize, address: usize, extent: usize,
    width: usize, height: usize, columns: usize, rows: usize, left: usize, top: usize,
    cells: Cells, cell: usize, x: usize, y: usize, best: [u8; 4], started: bool, scanned: u64,
}
impl SparseThumbnailCursor {
    /// 🎟️ Binds to two currently retained owners without cloning either one.
    pub fn new<O, I>(owner: &Arc<O>, image: &Arc<I>, bytes: &[u8], width: usize, height: usize) -> Option<Self> {
        Self::begin_bound(Arc::as_ptr(owner) as usize, Arc::as_ptr(image) as usize, bytes, width, height)
    }
    pub(super) fn begin_bound(owner: usize, image: usize, bytes: &[u8], width: usize, height: usize) -> Option<Self> {
        let valid = width > 0 && height > 0 && width.checked_mul(height).and_then(|n| n.checked_mul(4)).is_some_and(|n| bytes.len() >= n)
            && width.checked_mul(SIDE * 2).and_then(|n| n.checked_add(width.max(height))).is_some()
            && height.checked_mul(SIDE * 2).and_then(|n| n.checked_add(width.max(height))).is_some();
        if !valid { return None }
        let cells = sample(bytes, width, height)?; let long = width.max(height);
        let fit = |side: usize| ((side * SIDE * 2 + long) / (long * 2)).clamp(1, SIDE);
        let (columns, rows) = (fit(width), fit(height));
        Some(Self { owner, image, address: bytes.as_ptr() as usize, extent: bytes.len(), width, height, columns, rows, left: (SIDE - columns) / 2, top: (SIDE - rows) / 2, cells, cell: 0, x: 0, y: 0, best: [0; 4], started: false, scanned: 0 })
    }
    pub fn done(&self) -> bool { self.cell == self.columns * self.rows }
    /// ⏭️ Reborrows the exact live owners and inspects no more than the given work budget.
    pub fn advance<O, I>(&mut self, owner: &Arc<O>, image: &Arc<I>, bytes: &[u8], budget: usize) -> Result<SparseThumbnailProgress, &'static str> {
        self.advance_bound(Arc::as_ptr(owner) as usize, Arc::as_ptr(image) as usize, bytes, budget)
    }
    pub(super) fn advance_bound(&mut self, owner: usize, image: usize, bytes: &[u8], budget: usize) -> Result<SparseThumbnailProgress, &'static str> {
        if owner != self.owner || image != self.image || bytes.as_ptr() as usize != self.address || bytes.len() != self.extent { return Err("thumbnail source changed") }
        let mut work = 0; let limit = budget.min(SPARSE_THUMBNAIL_TURN_WORK);
        while work < limit && !self.done() {
            let column = self.cell % self.columns; let row = self.cell / self.columns;
            let target = (self.top + row) * SIDE + self.left + column;
            if self.cells[target][3] != 0 { self.cell += 1; self.started = false; work += 1; continue }
            let x0 = column * self.width / self.columns; let x1 = ((column + 1) * self.width).div_ceil(self.columns);
            let y0 = row * self.height / self.rows; let y1 = ((row + 1) * self.height).div_ceil(self.rows);
            if !self.started { self.x = x0; self.y = y0; self.best = [0; 4]; self.started = true }
            let at = (self.y * self.width + self.x) * 4; let pixel = &bytes[at..at + 4];
            self.scanned = self.scanned.saturating_add(1); work += 1;
            if pixel[3] > self.best[3] { self.best.copy_from_slice(pixel) }
            self.x += 1; if self.x == x1 { self.x = x0; self.y += 1 }
            if self.y == y1 { if self.best[3] != 0 { self.best[3] = self.best[3].min(SPARSE_THUMBNAIL_ALPHA_CAP); self.cells[target] = self.best } self.cell += 1; self.started = false }
        }
        Ok(SparseThumbnailProgress { work, scanned_pixels: self.scanned, completed_cells: self.cell, total_cells: self.columns * self.rows, done: self.done() })
    }
    /// 🎁️ Yields only complete cells; the scheduler still owns both original source loans.
    pub fn cells(&self) -> Option<&Cells> { self.done().then_some(&self.cells) }
}
