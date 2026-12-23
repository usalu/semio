//! 🪟️ Resize and free transform of one output tile from bounded source windows. A tile whose source would pass
//! [`WINDOW_PIXELS`] is cut into pieces, one per unit, so a strong reduction never holds the whole input.
use crate::cache::Cache;
use crate::schema::{Action, Derived, Filter, MaterializeError, Matrix, Selection};
use crate::selection::spread;
use semio_framework_pixels_resample::{drop_floating, invert, Rect as Window, ResizeJob, SampleKind, TransformJob};
use semio_framework_pixels_tiles::{ReadJob, Rect, TileError, TiledImageRef, TILE_SIDE};

/// 🔢️ The most source pixels one piece of an output tile reads.
pub(crate) const WINDOW_PIXELS: u64 = 1 << 20;

/// 📖️ A window that is being read; what it has read stays, so a window wider than the cache still completes.
pub(crate) struct Reading {
    job: ReadJob,
    pixels: Vec<u8>,
}

/// 📖️ The pixels of `rect` through `slot`, which keeps them until the caller empties it.
pub(crate) fn read_into<'a>(slot: &'a mut Option<Reading>, cache: &Cache, image: TiledImageRef, rect: Rect) -> Result<&'a [u8], TileError> {
    let reading = match slot {
        Some(reading) => reading,
        None => slot.insert(Reading { job: ReadJob::new(image, rect)?, pixels: vec![0; rect.width as usize * rect.height as usize * 4] }),
    };
    reading.job.step(&mut reading.pixels, cache, usize::MAX)?;
    Ok(&reading.pixels)
}

/// 🎭️ One coverage byte per pixel of `rect`, all zero where nothing is selected.
pub(crate) fn mask_into(slot: &mut Option<Reading>, cache: &Cache, selection: &Selection, width: u32, rect: Rect) -> Result<Vec<u8>, TileError> {
    Ok(match selection {
        Selection::Spans(spans) => spread(spans, width, rect).unwrap_or_else(|| vec![0; rect.width as usize * rect.height as usize]),
        Selection::Mask(mask) => read_into(slot, cache, *mask, rect)?.chunks_exact(4).map(|pixel| pixel[3]).collect(),
    })
}

/// 📐️ The sides of the pieces of one output tile: halved until the source window of a piece is small enough.
fn sides(action: &Action, (width, height): (u32, u32), (node_width, node_height): (u32, u32)) -> (u32, u32) {
    let span = |along: f64, across: f64, stretch: f64, limit: u32| (along + across + 6.0 * stretch + 2.0).min(f64::from(limit));
    let affine = |matrix: &Matrix, columns: u32, rows: u32| {
        let Ok([a, b, c, d, _, _]) = invert(*matrix) else { return (0.0, 0.0) };
        let (columns, rows) = (f64::from(columns), f64::from(rows));
        let stretch = |x: f64, y: f64| (x * x + y * y).sqrt().clamp(1.0, 16.0);
        (span(a.abs() * columns, c.abs() * rows, stretch(a, c), width), span(b.abs() * columns, d.abs() * rows, stretch(b, d), height))
    };
    let source = |columns: u32, rows: u32| match action {
        Action::Resize { .. } => {
            let (x, y) = (f64::from(width) / f64::from(node_width), f64::from(height) / f64::from(node_height));
            (span(f64::from(columns) * x, 0.0, x.max(1.0), width), span(f64::from(rows) * y, 0.0, y.max(1.0), height))
        }
        Action::Transform { matrix, .. } | Action::TransformSelection { matrix, .. } => affine(matrix, columns, rows),
        _ => (0.0, 0.0),
    };
    let (mut columns, mut rows) = (TILE_SIDE, TILE_SIDE);
    loop {
        let (x, y) = source(columns, rows);
        if x * y <= WINDOW_PIXELS as f64 || (columns == 1 && rows == 1) {
            return (columns, rows);
        }
        if columns > rows || rows == 1 {
            columns /= 2;
        } else {
            rows /= 2;
        }
    }
}

/// 🔢️ How many pieces the tile `tile` of the node takes.
pub(crate) fn count(node: &Derived, input: (u32, u32), tile: Rect) -> usize {
    let (columns, rows) = sides(&node.intent.action, input, (node.width, node.height));
    (tile.width.div_ceil(columns) * tile.height.div_ceil(rows)) as usize
}

/// 🧩️ One output tile under construction.
pub(crate) struct Pieces {
    sides: (u32, u32),
    at: u32,
    bytes: Vec<u8>,
    slots: [Option<Reading>; 4],
}

impl Pieces {
    pub fn new(node: &Derived, input: (u32, u32), tile: Rect) -> Self {
        Self { sides: sides(&node.intent.action, input, (node.width, node.height)), at: 0, bytes: vec![0; tile.width as usize * tile.height as usize * 4], slots: [None, None, None, None] }
    }

    /// 👣️ Computes one piece; the tile's bytes once it was the last. A missing blob keeps what was read.
    pub fn step(&mut self, cache: &Cache, node: &Derived, input: TiledImageRef, tile: Rect) -> Result<Option<Vec<u8>>, MaterializeError> {
        let across = tile.width.div_ceil(self.sides.0);
        let (x, y) = (self.at % across * self.sides.0, self.at / across * self.sides.1);
        let piece = Rect { x: tile.x + x, y: tile.y + y, width: self.sides.0.min(tile.width - x), height: self.sides.1.min(tile.height - y) };
        let pixels = self.render(cache, node, input, piece)?;
        for (row, line) in pixels.chunks_exact(piece.width as usize * 4).enumerate() {
            let at = ((y as usize + row) * tile.width as usize + x as usize) * 4;
            self.bytes[at..at + line.len()].copy_from_slice(line);
        }
        self.slots = [None, None, None, None];
        self.at += 1;
        Ok((self.at == across * tile.height.div_ceil(self.sides.1)).then(|| std::mem::take(&mut self.bytes)))
    }

    fn render(&mut self, cache: &Cache, node: &Derived, input: TiledImageRef, piece: Rect) -> Result<Vec<u8>, MaterializeError> {
        let extent = (input.width, input.height);
        let window = |x: i32, y: i32| Window { x, y, width: piece.width, height: piece.height };
        let mut output = vec![0; piece.width as usize * piece.height as usize * 4];
        let [source_slot, mask_slot, base_slot, under_slot] = &mut self.slots;
        match &node.intent.action {
            Action::Resize { filter, .. } => {
                let mut job = ResizeJob::new(extent, (node.width, node.height), *filter, window(piece.x as i32, piece.y as i32))?;
                let from = job.source_rect();
                let source = read_into(source_slot, cache, input, Rect { x: from.x as u32, y: from.y as u32, width: from.width, height: from.height })?;
                job.step(source, &mut output, usize::MAX)?;
            }
            Action::Transform { matrix, filter, .. } => {
                let mut job = TransformJob::new(extent, *matrix, *filter, SampleKind::Pixels, window(piece.x as i32, piece.y as i32))?;
                let source = match job.source_rect() {
                    Some(from) => read_into(source_slot, cache, input, Rect { x: from.x as u32, y: from.y as u32, width: from.width, height: from.height })?,
                    None => &[],
                };
                job.step(source, &[], &mut output, usize::MAX)?;
            }
            Action::TransformSelection { x, y, matrix, filter, .. } => {
                let selection = node.intent.selection.as_ref().ok_or(MaterializeError::Unsupported)?;
                let (left, top) = (x + piece.x as i32, y + piece.y as i32);
                lift(cache, input, selection, *matrix, *filter, window(left, top), (source_slot, mask_slot), &mut output)?;
                let clamp = |at: i32, limit: u32| at.clamp(0, limit as i32) as u32;
                let (from_x, from_y) = (clamp(left, input.width), clamp(top, input.height));
                let under = Rect { x: from_x, y: from_y, width: clamp(left + piece.width as i32, input.width) - from_x, height: clamp(top + piece.height as i32, input.height) - from_y };
                let mut base = vec![0; output.len()];
                let mut selected = vec![0; output.len() / 4];
                if under.width > 0 && under.height > 0 {
                    let pixels = read_into(base_slot, cache, input, under)?;
                    let coverage = mask_into(under_slot, cache, selection, input.width, under)?;
                    for (row, (line, amounts)) in pixels.chunks_exact(under.width as usize * 4).zip(coverage.chunks_exact(under.width as usize)).enumerate() {
                        let at = (under.y as i32 - top) as usize * piece.width as usize + row * piece.width as usize + (under.x as i32 - left) as usize;
                        base[at * 4..at * 4 + line.len()].copy_from_slice(line);
                        selected[at..at + amounts.len()].copy_from_slice(amounts);
                    }
                }
                drop_floating(&base, &selected, &mut output)?;
            }
            _ => return Err(MaterializeError::Unsupported),
        }
        Ok(output)
    }
}

/// 🫳️ The selected pixels of `window` (input coordinates) after `matrix`, their alpha scaled by the coverage.
#[allow(clippy::too_many_arguments)]
fn lift(cache: &Cache, input: TiledImageRef, selection: &Selection, matrix: Matrix, filter: Filter, window: Window, (source_slot, mask_slot): (&mut Option<Reading>, &mut Option<Reading>), output: &mut [u8]) -> Result<(), MaterializeError> {
    let mut job = TransformJob::new((input.width, input.height), matrix, filter, SampleKind::Pixels, window)?;
    let Some(from) = job.source_rect() else { return Ok(()) };
    let from = Rect { x: from.x as u32, y: from.y as u32, width: from.width, height: from.height };
    let mask = mask_into(mask_slot, cache, selection, input.width, from)?;
    let source = read_into(source_slot, cache, input, from)?;
    job.step(source, &mask, output, usize::MAX)?;
    Ok(())
}
