//! 📦️ Encodes a contiguous image into blobs, one tile, node or root per work unit.
use crate::schema::{Entry, Progress, TileError, TiledImageRef};
use crate::tree::{classify, file_root, offset, seal, Grid, TileBlobs};
use crate::Rect;

/// 🏗️ A resumable encoding; it holds one block of entries at a time.
#[derive(Clone, Debug)]
pub struct EncodeJob {
    grid: Grid,
    node: Vec<Entry>,
    root: Vec<Entry>,
    completed: usize,
    result: Option<TiledImageRef>,
}

impl EncodeJob {
    pub fn new(width: u32, height: u32) -> Result<Self, TileError> {
        Ok(Self { grid: Grid::new(width, height)?, node: Vec::new(), root: Vec::new(), completed: 0, result: None })
    }

    /// 🏁️ The reference once the job is done.
    pub fn result(&self) -> Option<TiledImageRef> {
        self.result
    }

    pub fn progress(&self) -> Progress {
        Progress { completed: self.completed, total: self.grid.tiles() + self.grid.blocks() + 1, done: self.result.is_some() }
    }

    /// 👣️ Advances by at most `units`; `pixels` is the whole image and must be the same on every step.
    pub fn step(&mut self, pixels: &[u8], blobs: &mut impl TileBlobs, units: usize) -> Result<Progress, TileError> {
        if pixels.len() != self.grid.bytes() {
            return Err(TileError::Samples);
        }
        for _ in 0..units {
            if self.result.is_some() {
                break;
            }
            self.unit(pixels, blobs);
            self.completed += 1;
        }
        Ok(self.progress())
    }

    fn unit(&mut self, pixels: &[u8], blobs: &mut impl TileBlobs) {
        if self.root.len() == self.grid.blocks() {
            self.result = Some(TiledImageRef { width: self.grid.width, height: self.grid.height, root: file_root(blobs, self.grid, &self.root) });
            return;
        }
        let block = self.grid.block(self.root.len());
        let index = self.node.len() as u32;
        if index < block.width * block.height {
            let tile = self.grid.tile(block.x + index % block.width, block.y + index / block.width);
            let image = Rect { x: 0, y: 0, width: self.grid.width, height: self.grid.height };
            let mut bytes = Vec::with_capacity((tile.width * tile.height * 4) as usize);
            for y in tile.y..tile.y + tile.height {
                let at = offset(image, tile.x, y);
                bytes.extend_from_slice(&pixels[at..at + tile.width as usize * 4]);
            }
            self.node.push(classify(blobs, bytes));
            return;
        }
        self.root.push(seal(blobs, &self.node));
        self.node.clear();
    }
}
