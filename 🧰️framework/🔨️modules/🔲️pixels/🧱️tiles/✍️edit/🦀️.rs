//! ✍️ Writes a rectangle into a tiled image, producing a new root that shares every untouched tile and node.
use crate::schema::{Progress, Rect, TileError, TiledImageRef};
use crate::tree::{offset, shared, TileBlobs};
use crate::write::{TileWriter, Turn};

/// 🖌️ A resumable region write. A step that fails leaves the job where it was, so a missing blob can be fetched and the
/// step repeated.
#[derive(Clone, Debug)]
pub struct EditJob {
    writer: TileWriter,
    rect: Rect,
    completed: usize,
    result: Option<TiledImageRef>,
}

impl EditJob {
    pub fn new(base: TiledImageRef, rect: Rect) -> Result<Self, TileError> {
        Ok(Self { writer: TileWriter::over(base, rect)?, rect, completed: 0, result: None })
    }

    /// 🏁️ The new reference once the job is done.
    pub fn result(&self) -> Option<TiledImageRef> {
        self.result
    }

    pub fn progress(&self) -> Progress {
        Progress { completed: self.completed, total: self.writer.turns(), done: self.result.is_some() }
    }

    /// 👣️ Advances by at most `units`; `samples` is the whole rectangle and must be the same on every step.
    pub fn step(&mut self, samples: &[u8], blobs: &mut impl TileBlobs, units: usize) -> Result<Progress, TileError> {
        if samples.len() != self.rect.width as usize * self.rect.height as usize * 4 {
            return Err(TileError::Samples);
        }
        for _ in 0..units {
            if self.result.is_some() {
                break;
            }
            self.unit(samples, blobs)?;
            self.completed += 1;
        }
        Ok(self.progress())
    }

    fn unit(&mut self, samples: &[u8], blobs: &mut impl TileBlobs) -> Result<(), TileError> {
        match self.writer.turn(blobs)? {
            Turn::Advanced => {}
            Turn::Done(result) => self.result = Some(result),
            Turn::Tile(tile) => {
                let Some(part) = shared(tile, self.rect) else { return self.writer.write(blobs, None) };
                let mut bytes = if part == tile { vec![0; (tile.width * tile.height) as usize * 4] } else { self.writer.current(blobs)? };
                for y in part.y..part.y + part.height {
                    let (from, to, length) = (offset(self.rect, part.x, y), offset(tile, part.x, y), part.width as usize * 4);
                    bytes[to..to + length].copy_from_slice(&samples[from..from + length]);
                }
                self.writer.write(blobs, Some(bytes))?;
            }
        }
        Ok(())
    }
}
