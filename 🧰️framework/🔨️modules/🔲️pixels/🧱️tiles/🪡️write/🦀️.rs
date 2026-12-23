//! 🪡️ Rewrites the tiles of a rectangle one at a time, so no caller ever holds more than one tile of the result.
use crate::schema::{Entry, Rect, TileError, TiledImageRef};
use crate::tree::{classify, file_root, load_node, load_root, load_tile, seal, Grid, TileBlobs, Walk};

/// 🚦️ What one turn of a [`TileWriter`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// ⚙️ One node or root was read or filed.
    Advanced,
    /// 🔲️ The tile at these pixels waits for [`TileWriter::write`].
    Tile(Rect),
    /// 🏁️ The new reference.
    Done(TiledImageRef),
}

/// 🧵️ A resumable writer over the tiles a rectangle touches. A turn that fails leaves the writer where it was.
#[derive(Clone, Debug)]
pub struct TileWriter {
    base: TiledImageRef,
    grid: Grid,
    walk: Walk,
    blank: bool,
    root: Option<Vec<Entry>>,
    node: Option<Vec<Entry>>,
    result: Option<TiledImageRef>,
}

impl TileWriter {
    /// ✍️ Writes into `base`; tiles that are not written stay shared with it.
    pub fn over(base: TiledImageRef, rect: Rect) -> Result<Self, TileError> {
        let grid = Grid::new(base.width, base.height)?;
        Ok(Self { base, grid, walk: Walk::new(grid, rect)?, blank: false, root: None, node: None, result: None })
    }

    /// 🫥️ Builds a new image that starts all zero.
    pub fn blank(width: u32, height: u32) -> Result<Self, TileError> {
        let grid = Grid::new(width, height)?;
        let walk = Walk::new(grid, Rect { x: 0, y: 0, width, height })?;
        Ok(Self { base: TiledImageRef { width, height, root: [0; 32] }, grid, walk, blank: true, root: Some(vec![Entry::Empty; grid.blocks()]), node: None, result: None })
    }

    /// 🔢️ The turns this writer takes: one per tile, two per block and the root.
    pub fn turns(&self) -> usize {
        self.walk.tile_count() + 2 * self.walk.blocks.len() + if self.blank { 1 } else { 2 }
    }

    /// 👣️ Advances by one node or root, or names the tile that waits.
    pub fn turn(&mut self, blobs: &mut impl TileBlobs) -> Result<Turn, TileError> {
        if let Some(result) = self.result {
            return Ok(Turn::Done(result));
        }
        let Some(root) = self.root.as_mut() else {
            self.root = Some(load_root(blobs, self.base.root, self.grid)?);
            return Ok(Turn::Advanced);
        };
        let Some(&block) = self.walk.blocks.get(self.walk.at) else {
            let result = TiledImageRef { root: file_root(blobs, self.grid, root), ..self.base };
            self.result = Some(result);
            return Ok(Turn::Done(result));
        };
        let Some(node) = self.node.as_ref() else {
            let tiles = self.grid.block(block);
            self.node = Some(load_node(blobs, root[block], (tiles.width * tiles.height) as usize)?);
            return Ok(Turn::Advanced);
        };
        let Some((column, row, _)) = self.walk.current(self.grid) else {
            root[block] = seal(blobs, node);
            self.node = None;
            self.walk.next_block();
            return Ok(Turn::Advanced);
        };
        Ok(Turn::Tile(self.grid.tile(column, row)))
    }

    /// 🔎️ The bytes the waiting tile holds now.
    pub fn current(&self, blobs: &impl TileBlobs) -> Result<Vec<u8>, TileError> {
        let (node, index, tile) = self.waiting()?;
        load_tile(blobs, node[index], (tile.width * tile.height) as usize)
    }

    /// 📥️ Replaces the waiting tile with `bytes`, or keeps it on `None`.
    pub fn write(&mut self, blobs: &mut impl TileBlobs, bytes: Option<Vec<u8>>) -> Result<(), TileError> {
        let (_, index, tile) = self.waiting()?;
        if let Some(bytes) = bytes {
            if bytes.len() != (tile.width * tile.height) as usize * 4 {
                return Err(TileError::Samples);
            }
            if let Some(node) = self.node.as_mut() {
                node[index] = classify(blobs, bytes);
            }
        }
        self.walk.tile += 1;
        Ok(())
    }

    fn waiting(&self) -> Result<(&[Entry], usize, Rect), TileError> {
        let (Some(node), Some((column, row, index))) = (self.node.as_deref(), self.walk.current(self.grid)) else { return Err(TileError::Region) };
        Ok((node, index, self.grid.tile(column, row)))
    }
}
