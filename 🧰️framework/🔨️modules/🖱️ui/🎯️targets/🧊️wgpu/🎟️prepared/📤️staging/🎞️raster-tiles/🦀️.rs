//! 🧩️ Padded RGBA tiles shared by retained window and canvas raster upload.

const EDGE: u32 = 510;
const CHANNELS: usize = 4;

#[derive(Clone, Copy)]
pub struct RasterTileLayout {
    width: u32,
    height: u32,
    columns: usize,
    count: usize,
    pitch: usize,
    source_bytes: usize,
}

impl RasterTileLayout {
    /// 📏️ Checks source and grid extents before producing tile coordinates.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let pitch = (width as usize).checked_mul(CHANNELS)?;
        let source_bytes = pitch.checked_mul(height as usize)?;
        let columns = width.div_ceil(EDGE) as usize;
        let count = columns.checked_mul(height.div_ceil(EDGE) as usize)?;
        Some(Self { width, height, columns, count, pitch, source_bytes })
    }

    pub fn width(self) -> u32 { self.width }
    pub fn height(self) -> u32 { self.height }
    pub fn count(self) -> usize { self.count }

    /// 🧱️ Quotes the visible extent and its one-pixel sampling halo.
    pub fn tile(self, index: usize) -> Option<RasterTile> {
        if index >= self.count {
            return None;
        }
        let left = (index % self.columns) as u32 * EDGE;
        let top = (index / self.columns) as u32 * EDGE;
        let width = EDGE.min(self.width - left);
        let height = EDGE.min(self.height - top);
        let padded_left = left.saturating_sub(1);
        let padded_top = top.saturating_sub(1);
        let padded_width = (left + width).saturating_add(1).min(self.width) - padded_left;
        let padded_height = (top + height).saturating_add(1).min(self.height) - padded_top;
        Some(RasterTile {
            left, top, width, height, padded_left, padded_top, padded_width, padded_height,
            pitch: self.pitch, source_bytes: self.source_bytes,
        })
    }

    /// 📍️ Places visible tile bounds in an image rectangle by mapping their common edges.
    pub fn presentation(self, index: usize, bounds: [f32; 4]) -> Option<([f32; 4], [f32; 4])> {
        let tile = self.tile(index)?;
        let [x, y, width, height] = bounds;
        let scale_x = width / self.width as f32;
        let scale_y = height / self.height as f32;
        let left = x + tile.left as f32 * scale_x;
        let top = y + tile.top as f32 * scale_y;
        let right = x + (tile.left + tile.width) as f32 * scale_x;
        let bottom = y + (tile.top + tile.height) as f32 * scale_y;
        Some(([left, top, right - left, bottom - top], tile.uv()))
    }
}

pub struct RasterTile {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    pub padded_left: u32,
    pub padded_top: u32,
    pub padded_width: u32,
    pub padded_height: u32,
    pitch: usize,
    source_bytes: usize,
}

impl RasterTile {
    pub fn rgba_bytes(&self) -> usize {
        self.padded_width as usize * self.padded_height as usize * CHANNELS
    }

    /// 📋️ Copies the tile only into already reserved backing.
    pub fn fill_reserved(&self, pixels: &[u8], target: &mut Vec<u8>) -> bool {
        if pixels.len() != self.source_bytes || target.capacity() < self.rgba_bytes() {
            return false;
        }
        let row_bytes = self.padded_width as usize * CHANNELS;
        target.clear();
        for row in self.padded_top..self.padded_top + self.padded_height {
            let start = row as usize * self.pitch + self.padded_left as usize * CHANNELS;
            target.extend_from_slice(&pixels[start..start + row_bytes]);
        }
        true
    }

    /// 🎚️ Selects the visible extent while filtering across real neighbour pixels.
    pub fn uv(&self) -> [f32; 4] {
        let left = (self.left - self.padded_left) as f32;
        let top = (self.top - self.padded_top) as f32;
        let width = self.padded_width as f32;
        let height = self.padded_height as f32;
        [left / width, top / height, (left + self.width as f32) / width, (top + self.height as f32) / height]
    }
}

pub enum RasterTileUploadError<E> {
    Backing,
    Sink(E),
}

/// 📦️ Retains the exact image and at most one prepared tile until upload accepts it.
pub struct RasterTileBatch {
    layout: RasterTileLayout,
    pixels: Vec<u8>,
    pending: Vec<u8>,
    completed: usize,
}

impl RasterTileBatch {
    /// 💳️ Keeps invalid input with its caller instead of admitting partial pixels.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, Vec<u8>> {
        let Some(layout) = RasterTileLayout::new(width, height) else { return Err(pixels) };
        if pixels.len() != layout.source_bytes {
            return Err(pixels);
        }
        Ok(Self { layout, pixels, pending: Vec::new(), completed: 0 })
    }

    pub fn layout(&self) -> RasterTileLayout { self.layout }
    pub fn count(&self) -> usize { self.layout.count() }
    pub fn completed(&self) -> usize { self.completed }

    /// ↪️ Reopens the last submitted tile when its sole in-flight attempt failed.
    pub fn retry_last(&mut self) -> bool {
        if self.completed == 0 || !self.pending.is_empty() {
            return false;
        }
        self.completed -= 1;
        true
    }

    /// 📬️ Offers one padded tile and advances only when the sink takes its backing.
    pub fn stage_next<T, E>(&mut self, submit: impl FnOnce(usize, RasterTile, &mut Vec<u8>) -> Result<T, E>) -> Result<Option<T>, RasterTileUploadError<E>> {
        let Some(tile) = self.layout.tile(self.completed) else { return Ok(None) };
        if self.pending.is_empty()
            && (self.pending.try_reserve_exact(tile.rgba_bytes()).is_err() || !tile.fill_reserved(&self.pixels, &mut self.pending)) {
            return Err(RasterTileUploadError::Backing);
        }
        let result = submit(self.completed, tile, &mut self.pending).map_err(RasterTileUploadError::Sink)?;
        if self.pending.capacity() != 0 {
            return Err(RasterTileUploadError::Backing);
        }
        self.completed += 1;
        Ok(Some(result))
    }
}
