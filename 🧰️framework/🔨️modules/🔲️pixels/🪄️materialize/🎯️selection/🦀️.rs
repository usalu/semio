//! 🎯️ A selection limits an edit to per-pixel coverage over spans that run row-major over the image, as raster states
//! one: few spans travel inside the edit, more travel as a tiled mask whose alpha is the coverage.
use crate::cache::Cache;
use crate::schema::{BlobHost, MaterializeError, Selection, Span, MAXIMUM_INLINE_SPANS};
use semio_framework_pixels::editing::PixelEditError;
use semio_framework_pixels_tiles::{Progress, ReadJob, Rect, TileBlobs, TileError, TileHash, TileWriter, TiledImageRef, Turn};
use std::sync::Arc;

fn end(span: &Span) -> u64 {
    u64::from(span.start) + u64::from(span.length)
}

fn ordered(spans: &[Span], width: u32, height: u32) -> Result<(), MaterializeError> {
    let mut covered = 0;
    for span in spans {
        if u64::from(span.start) < covered {
            return Err(PixelEditError::Invalid("Invalid selection spans").into());
        }
        covered = end(span);
    }
    if covered > u64::from(width) * u64::from(height) {
        return Err(PixelEditError::Invalid("Selection extent does not match image").into());
    }
    Ok(())
}

/// 🚦️ Whether `selection` can limit an edit of a `width × height` image.
pub(crate) fn check(selection: &Selection, width: u32, height: u32) -> Result<(), MaterializeError> {
    match selection {
        Selection::Spans(spans) if spans.len() > MAXIMUM_INLINE_SPANS => Err(PixelEditError::Invalid("A selection of this many spans travels as a mask").into()),
        Selection::Spans(spans) => ordered(spans, width, height),
        Selection::Mask(mask) if mask.width != width || mask.height != height => Err(PixelEditError::Invalid("Selection extent does not match image").into()),
        Selection::Mask(_) => Ok(()),
    }
}

pub(crate) fn spread(spans: &[Span], width: u32, rect: Rect) -> Option<Vec<u8>> {
    let mut coverage = vec![0; (rect.width * rect.height) as usize];
    let mut any = false;
    for row in 0..rect.height {
        let low = u64::from(rect.y + row) * u64::from(width) + u64::from(rect.x);
        let high = low + u64::from(rect.width);
        let first = spans.partition_point(|span| end(span) <= low);
        for span in spans[first..].iter().take_while(|span| u64::from(span.start) < high) {
            let (from, to) = (u64::from(span.start).max(low), end(span).min(high));
            if span.coverage > 0 && to > from {
                let line = u64::from(row) * u64::from(rect.width);
                coverage[(line + from - low) as usize..(line + to - low) as usize].fill(span.coverage);
                any = true;
            }
        }
    }
    any.then_some(coverage)
}

/// 🎭️ One coverage byte per pixel of `rect`, `None` when nothing there is selected.
pub(crate) fn coverage(cache: &Cache, selection: &Selection, width: u32, rect: Rect) -> Result<Option<Vec<u8>>, TileError> {
    match selection {
        Selection::Spans(spans) => Ok(spread(spans, width, rect)),
        Selection::Mask(mask) => {
            let mut pixels = vec![0; (rect.width * rect.height) as usize * 4];
            ReadJob::new(*mask, rect)?.step(&mut pixels, cache, usize::MAX)?;
            let coverage: Vec<u8> = pixels.chunks_exact(4).map(|pixel| pixel[3]).collect();
            Ok(coverage.iter().any(|amount| *amount > 0).then_some(coverage))
        }
    }
}

/// 📦️ A rectangle holding every selected pixel; a mask is not read for it and answers the whole image.
pub(crate) fn bounds(selection: &Selection, width: u32, height: u32) -> Option<Rect> {
    let Selection::Spans(spans) = selection else { return Some(Rect { x: 0, y: 0, width, height }) };
    let mut found: Option<(u64, u64, u64, u64)> = None;
    for span in spans.iter().filter(|span| span.length > 0 && span.coverage > 0) {
        let (first, last, across) = (u64::from(span.start), end(span) - 1, u64::from(width));
        let (top, bottom) = (first / across, last / across);
        let (left, right) = if top == bottom { (first % across, last % across) } else { (0, across - 1) };
        found = Some(found.map_or((left, top, right, bottom), |(l, t, r, b)| (l.min(left), t.min(top), r.max(right), b.max(bottom))));
    }
    found.map(|(left, top, right, bottom)| Rect { x: left as u32, y: top as u32, width: (right - left + 1) as u32, height: (bottom - top + 1) as u32 })
}

struct Sink<'a>(&'a mut dyn BlobHost);

impl TileBlobs for Sink<'_> {
    fn get(&self, _: &TileHash) -> Option<&[u8]> {
        None
    }

    fn put(&mut self, hash: TileHash, bytes: Vec<u8>) {
        self.0.store(hash, bytes);
    }
}

/// 🧵️ Writes spans as the tiled mask of a [`Selection::Mask`], one tile per unit; dropping it cancels it.
pub struct MaskJob {
    writer: TileWriter,
    width: u32,
    spans: Arc<[Span]>,
    completed: usize,
    result: Option<TiledImageRef>,
}

impl MaskJob {
    pub fn new(width: u32, height: u32, spans: Arc<[Span]>) -> Result<Self, MaterializeError> {
        ordered(&spans, width, height)?;
        Ok(Self { writer: TileWriter::blank(width, height)?, width, spans, completed: 0, result: None })
    }

    pub fn progress(&self) -> Progress {
        Progress { completed: self.completed, total: self.writer.turns(), done: self.result.is_some() }
    }

    /// 👣️ Advances by at most `units`; the mask once it is complete.
    pub fn step(&mut self, host: &mut dyn BlobHost, units: usize) -> Result<Option<TiledImageRef>, MaterializeError> {
        let mut sink = Sink(host);
        for _ in 0..units {
            if self.result.is_some() {
                break;
            }
            match self.writer.turn(&mut sink)? {
                Turn::Advanced => {}
                Turn::Done(result) => self.result = Some(result),
                Turn::Tile(tile) => {
                    let bytes = spread(&self.spans, self.width, tile).map(|coverage| coverage.iter().flat_map(|amount| [0, 0, 0, *amount]).collect());
                    self.writer.write(&mut sink, bytes)?;
                }
            }
            self.completed += 1;
        }
        Ok(self.result)
    }
}
