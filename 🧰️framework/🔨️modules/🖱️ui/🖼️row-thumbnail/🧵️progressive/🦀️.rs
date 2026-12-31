//! 🧵️ Fixed-state, resumable sparse thumbnail work over one immutable source borrow.
use super::{Cells, CELLS, SAMPLES, SIDE, fitted};

/// ⛽️ Maximum pixel inspections or completed-cell skips in one advance.
pub const SPARSE_THUMBNAIL_MAX_WORK: usize = 4096;
/// 🎚️ Fallback cells preserve visibility without amplifying faint source alpha.
pub const SPARSE_THUMBNAIL_ALPHA_CAP: u8 = 64;

/// 🪆️ Lends immutable RGBA bytes from the same retained source until it is handed back.
pub trait SparseThumbnailSource {
    fn rgba(&self) -> &[u8];
}
impl SparseThumbnailSource for &[u8] {
    fn rgba(&self) -> &[u8] { self }
}

/// ✅️ Cells produced by a completed scan remain paired with their exact source.
pub struct CompletedThumbnail<S> { source: S, cells: Cells }

impl<S> CompletedThumbnail<S> {
    /// 🔎️ Borrows the source retained by the completed scan.
    pub fn source(&self) -> &S { &self.source }
    /// 🎨️ Borrows the completed cells.
    pub fn cells(&self) -> &Cells { &self.cells }
    /// 📤️ Transfers both the source and its completed cells to their next owner.
    pub fn into_parts(self) -> (S, Cells) { (self.source, self.cells) }
}

/// 🖼️ Owns one exact immutable source until handback and withholds cells until completion.
pub struct SparseThumbnailWork<S: SparseThumbnailSource> {
    source: Option<S>, width: usize, height: usize,
    columns: usize, rows: usize, left: usize, top: usize,
    cells: Cells, cell: usize, sample_x: usize, sample_y: usize,
    color: [u32; 3], alpha: u32, count: u32,
    fallback: bool, x: usize, y: usize, best: [u8; 4], started: bool,
}

impl<S: SparseThumbnailSource> SparseThumbnailWork<S> {
    /// 🎟️ Takes the exact immutable source without allocating or cloning it; invalid input is returned untouched.
    pub fn new(source: S, width: usize, height: usize) -> Result<Self, S> {
        let long = width.max(height);
        let valid = width.checked_mul(height).and_then(|n| n.checked_mul(4)).is_some_and(|bytes| bytes != 0 && source.rgba().len() >= bytes)
            && width.checked_mul(SIDE * 2).and_then(|n| n.checked_add(long)).is_some()
            && height.checked_mul(SIDE * 2).and_then(|n| n.checked_add(long)).is_some()
            && long.checked_mul(2).is_some();
        if !valid { return Err(source); }
        let (columns, rows) = fitted(width, height);
        Ok(Self { source: Some(source), width, height, columns, rows, left: (SIDE - columns) / 2, top: (SIDE - rows) / 2,
            cells: [[0; 4]; CELLS], cell: 0, sample_x: 0, sample_y: 0, color: [0; 3], alpha: 0, count: 0,
            fallback: false, x: 0, y: 0, best: [0; 4], started: false })
    }

    fn target(&self) -> usize { (self.top + self.cell / self.columns) * SIDE + self.left + self.cell % self.columns }
    fn bounds(&self) -> (usize, usize, usize, usize) {
        let column = self.cell % self.columns; let row = self.cell / self.columns;
        (column * self.width / self.columns, ((column + 1) * self.width).div_ceil(self.columns),
         row * self.height / self.rows, ((row + 1) * self.height).div_ceil(self.rows))
    }

    pub(super) fn sampling_done(&self) -> bool { self.fallback }
    pub(super) fn sampled_cells(&self) -> &Cells { &self.cells }
    pub(super) fn advance_sampling(&mut self, budget: usize) -> usize {
        let mut work = 0;
        while work < budget && !self.fallback {
            let (x0, x1, y0, y1) = self.bounds();
            let (nx, ny) = ((x1 - x0).min(SAMPLES), (y1 - y0).min(SAMPLES));
            let x = x0 + (2 * self.sample_x + 1) * (x1 - x0) / (2 * nx);
            let y = y0 + (2 * self.sample_y + 1) * (y1 - y0) / (2 * ny);
            let at = (y * self.width + x) * 4;
            let pixel: [u8; 4] = self.source.as_ref().expect("thumbnail source is retained").rgba()[at..at + 4].try_into().expect("validated pixel extent");
            let weight = u32::from(pixel[3]);
            for i in 0..3 { self.color[i] += u32::from(pixel[i]) * weight; }
            self.alpha += weight; self.count += 1; work += 1;
            self.sample_x += 1;
            if self.sample_x == nx { self.sample_x = 0; self.sample_y += 1; }
            if self.sample_y == ny {
                if self.alpha != 0 {
                    let channel = |i| ((self.color[i] + self.alpha / 2) / self.alpha) as u8;
                    let color = [channel(0), channel(1), channel(2), ((self.alpha + self.count / 2) / self.count) as u8];
                    let target = self.target();
                    self.cells[target] = color;
                }
                self.color = [0; 3]; self.alpha = 0; self.count = 0; self.sample_y = 0; self.cell += 1;
                if self.cell == self.columns * self.rows { self.cell = 0; self.fallback = true; }
            }
        }
        work
    }

    /// ⏭️ Inspects at most the caller budget and fixed turn ceiling; zero work never changes state.
    pub fn advance(&mut self, budget: usize) -> usize {
        if self.source.is_none() { return 0; }
        let limit = budget.min(SPARSE_THUMBNAIL_MAX_WORK);
        let mut work = self.advance_sampling(limit);
        while work < limit && self.cell < self.columns * self.rows {
            let target = self.target();
            if self.cells[target][3] != 0 { self.cell += 1; work += 1; continue; }
            let (x0, x1, y0, y1) = self.bounds();
            if !self.started { self.x = x0; self.y = y0; self.best = [0; 4]; self.started = true; }
            let at = (self.y * self.width + self.x) * 4;
            let pixel: [u8; 4] = self.source.as_ref().expect("thumbnail source is retained").rgba()[at..at + 4].try_into().expect("validated pixel extent");
            if pixel[3] > self.best[3] { self.best = pixel; }
            self.x += 1; work += 1;
            if self.x == x1 { self.x = x0; self.y += 1; }
            if self.y == y1 {
                if self.best[3] != 0 { self.best[3] = self.best[3].min(SPARSE_THUMBNAIL_ALPHA_CAP); self.cells[target] = self.best; }
                self.cell += 1; self.started = false;
            }
        }
        work
    }

    /// 🪆️ Reports whether the original source still requires handback.
    pub fn has_source(&self) -> bool { self.source.is_some() }
    /// 🔎️ Tests the retained immutable source without transferring its custody.
    pub fn source_matches(&self, current: impl FnOnce(&S) -> bool) -> bool { self.source.as_ref().is_some_and(current) }
    /// ✅️ Reports completion without exposing cells before owner validation.
    pub fn is_complete(&self) -> bool { self.source.is_some() && self.fallback && self.cell == self.columns * self.rows }
    /// 📤️ Returns complete cells and the original source only if the caller validates its current owner.
    pub fn take_if(&mut self, current: impl FnOnce(&S) -> bool) -> Option<CompletedThumbnail<S>> {
        if !self.is_complete() || !current(self.source.as_ref()?) { return None; }
        self.source.take().map(|source| CompletedThumbnail { source, cells: self.cells })
    }
    /// 🛑️ Returns the original source without publishing partial cells.
    pub fn cancel(&mut self) -> Option<S> { self.source.take() }
}
impl<S: SparseThumbnailSource> Drop for SparseThumbnailWork<S> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.source.is_none(), "thumbnail work requires source handback"); }
}
