//! 🧱️ `flood_selection` one tile at a time: the caller hands in the pixels of the tile the flood asks for, and the state
//! is two bitmaps per reached tile instead of a mask, a seen set and a queue over the whole image.
use super::{PixelEditError, PixelRect};
use std::collections::VecDeque;

/// 🔲️ The side of the tiles the flood asks for.
pub const FLOOD_TILE_SIDE: u32 = 128;
/// 🔢️ The most pixels of one flooded image.
pub const TILED_FLOOD_MAXIMUM_PIXELS: u64 = 67_108_864;

const WORDS: usize = (FLOOD_TILE_SIDE * FLOOD_TILE_SIDE / 64) as usize;

type Bits = [u64; WORDS];

fn has(bits: &Option<Box<Bits>>, at: usize) -> bool {
    bits.as_ref().is_some_and(|bits| bits[at / 64] >> (at % 64) & 1 == 1)
}

fn set(bits: &mut Option<Box<Bits>>, at: usize) {
    bits.get_or_insert_with(|| Box::new([0; WORDS]))[at / 64] |= 1 << (at % 64);
}

/// 🌊️ A resumable flood; drop it to cancel.
#[derive(Clone, Debug)]
pub struct TiledFlood {
    width: u32,
    height: u32,
    seed: (u32, u32),
    tolerance: u8,
    target: Option<[u8; 4]>,
    filled: Vec<Option<Box<Bits>>>,
    pending: Vec<Option<Box<Bits>>>,
    queue: VecDeque<usize>,
}

impl TiledFlood {
    pub fn new(width: u32, height: u32, x: u32, y: u32, tolerance: u8) -> Result<Self, PixelEditError> {
        if width == 0 || height == 0 || u64::from(width) * u64::from(height) > TILED_FLOOD_MAXIMUM_PIXELS {
            return Err(PixelEditError::Invalid("Image extent exceeds the pixel budget"));
        }
        if x >= width || y >= height {
            return Err(PixelEditError::Invalid("Invalid flood selection seed or tolerance"));
        }
        let count = (width.div_ceil(FLOOD_TILE_SIDE) * height.div_ceil(FLOOD_TILE_SIDE)) as usize;
        let mut flood = Self { width, height, seed: (x, y), tolerance, target: None, filled: vec![None; count], pending: vec![None; count], queue: VecDeque::new() };
        let at = flood.index(x, y);
        let tile = flood.tile(at);
        flood.queue.push_back(at);
        set(&mut flood.pending[at], ((y - tile.y) * tile.width + x - tile.x) as usize);
        Ok(flood)
    }

    fn across(&self) -> usize {
        self.width.div_ceil(FLOOD_TILE_SIDE) as usize
    }

    fn index(&self, x: u32, y: u32) -> usize {
        (y / FLOOD_TILE_SIDE) as usize * self.across() + (x / FLOOD_TILE_SIDE) as usize
    }

    fn tile(&self, at: usize) -> PixelRect {
        let (x, y) = ((at % self.across()) as u32 * FLOOD_TILE_SIDE, (at / self.across()) as u32 * FLOOD_TILE_SIDE);
        PixelRect { x, y, width: FLOOD_TILE_SIDE.min(self.width - x), height: FLOOD_TILE_SIDE.min(self.height - y) }
    }

    /// 📨️ The tile whose pixels the next [`Self::visit`] takes, `None` once the flood is complete.
    pub fn wanted(&self) -> Option<PixelRect> {
        self.queue.front().map(|at| self.tile(*at))
    }

    /// 🎭️ The coverage of a whole tile: 255 where the flood reached, `None` when it reached nothing there.
    pub fn coverage(&self, tile: PixelRect) -> Option<Vec<u8>> {
        let bits = &self.filled[self.index(tile.x, tile.y)];
        bits.as_ref()?;
        Some((0..(tile.width * tile.height) as usize).map(|pixel| if has(bits, pixel) { 255 } else { 0 }).collect())
    }

    fn spill(&mut self, at: usize, pixel: u32) {
        if has(&self.filled[at], pixel as usize) {
            return;
        }
        if self.pending[at].is_none() {
            self.queue.push_back(at);
        }
        set(&mut self.pending[at], pixel as usize);
    }

    /// 👣️ Spreads through the wanted tile, whose RGBA8 rows `pixels` holds. An unselected pixel of `selection`, one
    /// coverage byte per pixel of the tile, is never taken and blocks the region behind it.
    pub fn visit(&mut self, pixels: &[u8], selection: Option<&[u8]>) -> Result<(), PixelEditError> {
        let Some(&at) = self.queue.front() else { return Ok(()) };
        let rect = self.tile(at);
        if pixels.len() != rect.width as usize * rect.height as usize * 4 || selection.is_some_and(|selection| selection.len() * 4 != pixels.len()) {
            return Err(PixelEditError::Invalid("RGBA8 length does not match image extent"));
        }
        let (seed_x, seed_y) = self.seed;
        let target = *self.target.get_or_insert_with(|| {
            let seed = ((seed_y - rect.y) * rect.width + seed_x - rect.x) as usize * 4;
            [pixels[seed], pixels[seed + 1], pixels[seed + 2], pixels[seed + 3]]
        });
        self.queue.pop_front();
        let seeds = self.pending[at].take();
        let (width, height) = (rect.width, rect.height);
        let mut stack: Vec<u32> = (0..width * height).filter(|pixel| has(&seeds, *pixel as usize)).collect();
        while let Some(pixel) = stack.pop() {
            let index = pixel as usize;
            if has(&self.filled[at], index) || selection.is_some_and(|selection| selection[index] == 0) || pixels[index * 4..index * 4 + 4].iter().zip(target).any(|(channel, seed)| channel.abs_diff(seed) > self.tolerance) {
                continue;
            }
            set(&mut self.filled[at], index);
            let (x, y) = (pixel % width, pixel / width);
            if x > 0 {
                stack.push(pixel - 1);
            } else if rect.x > 0 {
                self.spill(at - 1, y * FLOOD_TILE_SIDE + FLOOD_TILE_SIDE - 1);
            }
            if x + 1 < width {
                stack.push(pixel + 1);
            } else if rect.x + width < self.width {
                self.spill(at + 1, y * FLOOD_TILE_SIDE.min(self.width - rect.x - width));
            }
            if y > 0 {
                stack.push(pixel - width);
            } else if rect.y > 0 {
                self.spill(at - self.across(), (FLOOD_TILE_SIDE - 1) * width + x);
            }
            if y + 1 < height {
                stack.push(pixel + width);
            } else if rect.y + height < self.height {
                self.spill(at + self.across(), x);
            }
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "whitebox-laws"))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
