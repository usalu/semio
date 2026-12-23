//! 🫳️ A smudge is sequential: every stamp reads what the one before it wrote. The tiles under the stroke are held as a
//! working copy and written to the store only when they pass [`WORKING_BYTES`], so stamps leave no garbage blobs.
use crate::cache::Cache;
use crate::schema::{MaterializeError, Selection};
use crate::windowed::{mask_into, Reading};
use semio_framework_pixels_adjust::SmudgeStroke;
use semio_framework_pixels_tiles::{ReadJob, Rect, TileError, TileWriter, TiledImageRef, Turn, TILE_SIDE};
use std::collections::BTreeMap;

/// 📦️ The most bytes of working tiles kept before they are written.
const WORKING_BYTES: usize = 6 * 1024 * 1024;

pub(crate) struct Smudge {
    stroke: SmudgeStroke,
    image: TiledImageRef,
    tiles: BTreeMap<(u32, u32), Vec<u8>>,
    bytes: usize,
    step: usize,
    mask: Option<Reading>,
    commit: Option<TileWriter>,
}

/// 🚦️ What one unit of a smudge did.
pub(crate) enum Smudged {
    /// 👣️ A stamp was applied.
    Stamp,
    /// 💾️ A working tile, node or root was written.
    Stored,
    Done(TiledImageRef),
}

fn tile(image: TiledImageRef, column: u32, row: u32) -> Rect {
    let (x, y) = (column * TILE_SIDE, row * TILE_SIDE);
    Rect { x, y, width: TILE_SIDE.min(image.width - x), height: TILE_SIDE.min(image.height - y) }
}

/// ✂️ The part of a tile inside `window`: the byte offsets of each of its rows in the window and in the tile.
fn rows(window: Rect, tile: Rect) -> impl Iterator<Item = (usize, usize, usize)> {
    let (left, top) = (window.x.max(tile.x), window.y.max(tile.y));
    let (right, bottom) = ((window.x + window.width).min(tile.x + tile.width), (window.y + window.height).min(tile.y + tile.height));
    (top..bottom).map(move |y| (((y - window.y) * window.width + left - window.x) as usize * 4, ((y - tile.y) * tile.width + left - tile.x) as usize * 4, (right - left) as usize * 4))
}

impl Smudge {
    pub fn new(stroke: SmudgeStroke, image: TiledImageRef) -> Self {
        Self { stroke, image, tiles: BTreeMap::new(), bytes: 0, step: 0, mask: None, commit: None }
    }

    /// 👣️ One stamp, or one unit of writing the working tiles. A missing blob keeps everything done so far.
    pub fn unit(&mut self, cache: &mut Cache, selection: Option<&Selection>) -> Result<Smudged, MaterializeError> {
        if let Some(writer) = self.commit.as_mut() {
            match writer.turn(cache)? {
                Turn::Advanced => {}
                Turn::Tile(at) => {
                    let bytes = self.tiles.remove(&(at.x / TILE_SIDE, at.y / TILE_SIDE));
                    writer.write(cache, bytes)?;
                }
                Turn::Done(image) => {
                    self.image = image;
                    self.commit = None;
                    self.bytes = 0;
                    self.tiles.clear();
                }
            }
            return Ok(Smudged::Stored);
        }
        let window = (self.step < self.stroke.steps()).then(|| self.stroke.window(self.step));
        let columns = |window: Rect| window.x / TILE_SIDE..=(window.x + window.width - 1) / TILE_SIDE;
        let lines = |window: Rect| window.y / TILE_SIDE..=(window.y + window.height - 1) / TILE_SIDE;
        let full = window.flatten().is_some_and(|window| {
            let new = lines(window).flat_map(|row| columns(window).map(move |column| (column, row))).filter(|at| !self.tiles.contains_key(at)).count();
            !self.tiles.is_empty() && self.bytes + new * (TILE_SIDE * TILE_SIDE * 4) as usize > WORKING_BYTES
        });
        if full || (window.is_none() && !self.tiles.is_empty()) {
            let tiles = self.tiles.keys().map(|&(column, row)| tile(self.image, column, row));
            let bounds = tiles.fold((u32::MAX, u32::MAX, 0, 0), |(l, t, r, b), at| (l.min(at.x), t.min(at.y), r.max(at.x + at.width), b.max(at.y + at.height)));
            self.commit = Some(TileWriter::over(self.image, Rect { x: bounds.0, y: bounds.1, width: bounds.2 - bounds.0, height: bounds.3 - bounds.1 })?);
            return Ok(Smudged::Stored);
        }
        let Some(window) = window else { return Ok(Smudged::Done(self.image)) };
        if let Some(window) = window {
            self.stamp(cache, selection, window, lines(window).flat_map(|row| columns(window).map(move |column| (column, row))).collect())?;
        }
        self.step += 1;
        Ok(Smudged::Stamp)
    }

    fn stamp(&mut self, cache: &Cache, selection: Option<&Selection>, window: Rect, under: Vec<(u32, u32)>) -> Result<(), MaterializeError> {
        for &(column, row) in &under {
            if !self.tiles.contains_key(&(column, row)) {
                let rect = tile(self.image, column, row);
                let mut pixels = vec![0; rect.width as usize * rect.height as usize * 4];
                ReadJob::new(self.image, rect)?.step(&mut pixels, cache, usize::MAX)?;
                self.bytes += pixels.len();
                self.tiles.insert((column, row), pixels);
            }
        }
        let selected = match selection {
            Some(selection) => Some(mask_into(&mut self.mask, cache, selection, self.image.width, window)?),
            None => None,
        };
        self.mask = None;
        let mut pixels = vec![0; window.width as usize * window.height as usize * 4];
        for &(column, row) in &under {
            let held = self.tiles.get(&(column, row)).ok_or(TileError::Region)?;
            rows(window, tile(self.image, column, row)).for_each(|(in_window, in_tile, length)| pixels[in_window..in_window + length].copy_from_slice(&held[in_tile..in_tile + length]));
        }
        self.stroke.apply(self.step, &mut pixels, selected.as_deref())?;
        for &(column, row) in &under {
            let rect = tile(self.image, column, row);
            let held = self.tiles.get_mut(&(column, row)).ok_or(TileError::Region)?;
            rows(window, rect).for_each(|(in_window, in_tile, length)| held[in_tile..in_tile + length].copy_from_slice(&pixels[in_window..in_window + length]));
        }
        Ok(())
    }
}
