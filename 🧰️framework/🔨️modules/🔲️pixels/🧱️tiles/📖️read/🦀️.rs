//! 📖️ Reads a rectangle of a tiled image into a caller buffer, one tile or node per work unit.
use crate::schema::{Entry, Progress, Rect, TileError, TiledImageRef};
use crate::tree::{load_node, load_root, load_tile, offset, shared, Grid, TileBlobs, Walk};

/// 🔎️ A resumable region read; a failed step can be repeated.
#[derive(Clone, Debug)]
pub struct ReadJob {
    base: TiledImageRef,
    grid: Grid,
    rect: Rect,
    walk: Walk,
    root: Option<Vec<Entry>>,
    node: Option<Vec<Entry>>,
    completed: usize,
}

impl ReadJob {
    pub fn new(base: TiledImageRef, rect: Rect) -> Result<Self, TileError> {
        let grid = Grid::new(base.width, base.height)?;
        Ok(Self { base, grid, rect, walk: Walk::new(grid, rect)?, root: None, node: None, completed: 0 })
    }

    pub fn progress(&self) -> Progress {
        Progress { completed: self.completed, total: self.walk.tile_count() + 2 * self.walk.blocks.len() + 1, done: self.root.is_some() && self.walk.at == self.walk.blocks.len() }
    }

    /// 👣️ Advances by at most `units`; `output` holds the whole rectangle and must be the same on every step.
    pub fn step(&mut self, output: &mut [u8], blobs: &impl TileBlobs, units: usize) -> Result<Progress, TileError> {
        if output.len() != self.rect.width as usize * self.rect.height as usize * 4 {
            return Err(TileError::Samples);
        }
        for _ in 0..units {
            if self.progress().done {
                break;
            }
            self.unit(output, blobs)?;
            self.completed += 1;
        }
        Ok(self.progress())
    }

    fn unit(&mut self, output: &mut [u8], blobs: &impl TileBlobs) -> Result<(), TileError> {
        let Some(root) = self.root.as_ref() else {
            self.root = Some(load_root(blobs, self.base.root, self.grid)?);
            return Ok(());
        };
        let block = self.walk.blocks[self.walk.at];
        let Some(node) = self.node.as_ref() else {
            let tiles = self.grid.block(block);
            self.node = Some(load_node(blobs, root[block], (tiles.width * tiles.height) as usize)?);
            return Ok(());
        };
        let Some((column, row, index)) = self.walk.current(self.grid) else {
            self.node = None;
            self.walk.next_block();
            return Ok(());
        };
        let tile = self.grid.tile(column, row);
        if let Some(part) = shared(tile, self.rect) {
            let bytes = load_tile(blobs, node[index], (tile.width * tile.height) as usize)?;
            for y in part.y..part.y + part.height {
                let (from, to, length) = (offset(tile, part.x, y), offset(self.rect, part.x, y), part.width as usize * 4);
                output[to..to + length].copy_from_slice(&bytes[from..from + length]);
            }
        }
        self.walk.tile += 1;
        Ok(())
    }
}
