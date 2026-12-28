//! 🌊️ Encodes a picture that arrives one stored row at a time, turned upright by its EXIF orientation: one band of
//! [`TILE_SIDE`] rows is held, every tile is filed once, and a preview is averaged while the rows come.
use crate::schema::{Entry, Progress, Rect, TileError, TiledImageRef, TILE_SIDE};
use crate::tree::{classify, file_root, offset, seal, Grid, TileBlobs};

/// 🖼️ A downscaled upright picture, straight RGBA8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowPreview {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// 🧵️ A resumable encoding fed by rows; cancel it by dropping it.
#[derive(Clone, Debug)]
pub struct RowEncodeJob {
    width: u32,
    height: u32,
    orientation: u8,
    grid: Grid,
    tiles: Vec<Entry>,
    root: Vec<Entry>,
    band: Vec<u8>,
    sums: Vec<[u64; 4]>,
    counts: Vec<u32>,
    scale: u32,
    preview_width: u32,
    preview_height: u32,
    top: u32,
    filled: u32,
    placed: u32,
    completed: usize,
    result: Option<TiledImageRef>,
}

impl RowEncodeJob {
    /// 🌱️ `width` and `height` are the stored extent; the result has the upright one.
    pub fn new(width: u32, height: u32, orientation: u8, preview_side: u32) -> Result<Self, TileError> {
        if !(1..=8).contains(&orientation) || preview_side == 0 {
            return Err(TileError::Region);
        }
        let grid = if orientation >= 5 { Grid::new(height, width)? } else { Grid::new(width, height)? };
        let scale = grid.width.max(grid.height).div_ceil(preview_side).max(1);
        let (preview_width, preview_height) = (grid.width.div_ceil(scale), grid.height.div_ceil(scale));
        let cells = preview_width as usize * preview_height as usize;
        Ok(Self {
            width,
            height,
            orientation,
            grid,
            tiles: vec![Entry::Empty; grid.tiles()],
            root: Vec::new(),
            band: vec![0; width as usize * height.min(TILE_SIDE) as usize * 4],
            sums: vec![[0; 4]; cells],
            counts: vec![0; cells],
            scale,
            preview_width,
            preview_height,
            top: 0,
            filled: 0,
            placed: 0,
            completed: 0,
            result: None,
        })
    }

    /// 🏁️ The reference once the job is done.
    pub fn result(&self) -> Option<TiledImageRef> {
        self.result
    }

    pub fn progress(&self) -> Progress {
        Progress { completed: self.completed, total: self.grid.tiles() + self.grid.blocks() + 1, done: self.result.is_some() }
    }

    /// ❓️ Whether the next stored row is taken now; otherwise a band waits for [`Self::step`].
    pub fn wants_row(&self) -> bool {
        self.filled < self.band_rows()
    }

    /// 📥️ Takes the next stored row, `width * 4` bytes.
    pub fn accept(&mut self, row: &[u8]) -> Result<(), TileError> {
        if row.len() != self.width as usize * 4 || !self.wants_row() {
            return Err(TileError::Samples);
        }
        let at = self.filled as usize * row.len();
        self.band[at..at + row.len()].copy_from_slice(row);
        self.average(row, self.top + self.filled);
        self.filled += 1;
        Ok(())
    }

    /// 👣️ Files at most `units` tiles, nodes or the root; does nothing while rows are still wanted.
    pub fn step(&mut self, blobs: &mut impl TileBlobs, units: usize) -> Progress {
        for _ in 0..units {
            if self.result.is_some() {
                break;
            }
            if self.top < self.height {
                if self.wants_row() {
                    break;
                }
                self.place(blobs);
            } else {
                self.close(blobs);
            }
            self.completed += 1;
        }
        self.progress()
    }

    /// 🔎️ The average of the rows taken so far; cells without any are transparent.
    pub fn preview(&self) -> RowPreview {
        let mut pixels = vec![0; self.counts.len() * 4];
        for ((pixel, sum), count) in pixels.chunks_exact_mut(4).zip(&self.sums).zip(&self.counts) {
            let alpha = sum[3];
            if alpha == 0 {
                continue;
            }
            for channel in 0..3 {
                pixel[channel] = ((sum[channel] + alpha / 2) / alpha) as u8;
            }
            let count = u64::from(*count);
            pixel[3] = ((alpha + count / 2) / count) as u8;
        }
        RowPreview { width: self.preview_width, height: self.preview_height, pixels }
    }

    fn reversed(&self) -> bool {
        matches!(self.orientation, 3 | 4 | 6 | 7)
    }

    fn band_rows(&self) -> u32 {
        let left = self.height - self.top;
        if left == 0 {
            0
        } else if self.reversed() {
            left - (left - 1) / TILE_SIDE * TILE_SIDE
        } else {
            left.min(TILE_SIDE)
        }
    }

    fn average(&mut self, row: &[u8], sy: u32) {
        let (width, height) = (self.width, self.height);
        for (sx, pixel) in (0..width).zip(row.chunks_exact(4)) {
            let x = match self.orientation {
                1 | 4 => sx,
                2 | 3 => width - 1 - sx,
                5 | 8 => sy,
                _ => height - 1 - sy,
            };
            let y = match self.orientation {
                1 | 2 => sy,
                3 | 4 => height - 1 - sy,
                5 | 6 => sx,
                _ => width - 1 - sx,
            };
            let cell = (y / self.scale) as usize * self.preview_width as usize + (x / self.scale) as usize;
            let alpha = u64::from(pixel[3]);
            for channel in 0..3 {
                self.sums[cell][channel] += u64::from(pixel[channel]) * alpha;
            }
            self.sums[cell][3] += alpha;
            self.counts[cell] += 1;
        }
    }

    fn place(&mut self, blobs: &mut impl TileBlobs) {
        let (width, height, rows) = (self.width, self.height, self.band_rows());
        let swapped = self.orientation >= 5;
        let from = if self.reversed() { height - self.top - rows } else { self.top };
        let line = from / TILE_SIDE;
        let (column, row) = if swapped { (line, self.placed) } else { (self.placed, line) };
        let tile: Rect = self.grid.tile(column, row);
        let mut bytes = vec![0; (tile.width * tile.height) as usize * 4];
        for y in tile.y..tile.y + tile.height {
            for x in tile.x..tile.x + tile.width {
                let sx = match self.orientation {
                    1 | 4 => x,
                    2 | 3 => width - 1 - x,
                    5 | 6 => y,
                    _ => width - 1 - y,
                };
                let sy = match self.orientation {
                    1 | 2 => y,
                    3 | 4 => height - 1 - y,
                    5 | 8 => x,
                    _ => height - 1 - x,
                };
                let source = ((sy - self.top) as usize * width as usize + sx as usize) * 4;
                let at = offset(tile, x, y);
                bytes[at..at + 4].copy_from_slice(&self.band[source..source + 4]);
            }
        }
        let across = self.grid.width.div_ceil(TILE_SIDE);
        self.tiles[(row * across + column) as usize] = classify(blobs, bytes);
        self.placed += 1;
        if self.placed == if swapped { self.grid.height.div_ceil(TILE_SIDE) } else { across } {
            self.top += rows;
            self.filled = 0;
            self.placed = 0;
        }
    }

    fn close(&mut self, blobs: &mut impl TileBlobs) {
        if self.root.len() == self.grid.blocks() {
            self.result = Some(TiledImageRef { width: self.grid.width, height: self.grid.height, root: file_root(blobs, self.grid, &self.root) });
            return;
        }
        let block = self.grid.block(self.root.len());
        let across = self.grid.width.div_ceil(TILE_SIDE);
        let entries: Vec<Entry> = (0..block.width * block.height).map(|index| self.tiles[((block.y + index / block.width) * across + block.x + index % block.width) as usize]).collect();
        self.root.push(seal(blobs, &entries));
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
