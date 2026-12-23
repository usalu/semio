//! ⚙️ The resumable materialization of one layer value: inputs first, a witness that fits is the value, everything else
//! is computed one tile per unit.
use crate::blank::{blank_image, BLANK_PIXELS};
use crate::cache::Cache;
use crate::schema::{Action, BlobHost, Derived, LayerImage, MaterializeError, Mismatch, PixelWrite, Retouch, Status, ValueId, MINIMUM_CACHE_BYTES};
use crate::selection::{bounds, coverage};
use crate::smudge::{Smudge, Smudged};
use crate::stroke::{chunks, normalise_mask, Strokes};
use crate::value::adopt;
use crate::windowed::{count, Pieces};
use semio_framework_pixels::editing::tiled::TiledFlood;
use semio_framework_pixels::editing::{fill_in_place, stroke_bounds, PixelEditJob, PixelOperation, PixelRect};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_adjust::{brush_reach, clone_source, stroke_region, BrushJob, BrushWindow, EffectJob, Kernel, SmudgeStroke};
use semio_framework_pixels_tiles::{Progress, ReadJob, Rect, TileError, TileHash, TileWriter, TiledImageRef, Turn, TILE_SIDE};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

enum Work {
    Flood(TiledFlood, TileWriter),
    Write(TileWriter, Option<TiledFlood>),
    Smudge(Smudge),
}

/// 🧵️ One unfinished materialization; dropping it cancels it.
pub struct Job {
    chain: Vec<Arc<Derived>>,
    at: usize,
    work: Option<Work>,
    pieces: Option<Pieces>,
    strokes: Option<Strokes>,
    blanks: Vec<TileHash>,
    verify: bool,
    mismatches: Vec<Mismatch>,
    costs: Vec<usize>,
    finished: usize,
    spent: usize,
    result: Option<TiledImageRef>,
}

impl Job {
    /// 📊️ Work units, one per tile, stroke chunk or piece; a flood that returns to a tile does not count it twice.
    pub fn progress(&self) -> Progress {
        let current = self.costs.get(self.at).map_or(0, |cost| self.spent.min(*cost));
        Progress { completed: self.finished + current, total: self.costs.iter().sum(), done: self.result.is_some() }
    }

    pub fn mismatches(&self) -> &[Mismatch] {
        &self.mismatches
    }
}

/// 🪄️ Turns layer values into stored images over a bounded blob cache, remembering every node it finished.
pub struct Materializer {
    cache: Cache,
    memo: BTreeMap<ValueId, TiledImageRef>,
}

fn full(width: u32, height: u32) -> Rect {
    Rect { x: 0, y: 0, width, height }
}

fn painted(operation: &PixelOperation, width: u32, height: u32) -> Option<Option<Rect>> {
    let (points, size) = match operation {
        PixelOperation::Stroke(brush) => (&brush.points, brush.size),
        PixelOperation::AlphaStroke(brush) => (&brush.points, brush.size),
        _ => return None,
    };
    Some(stroke_bounds(points, size, width, height).map(|bounds| Rect { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height }))
}

fn moves(operation: &PixelOperation) -> bool {
    matches!(operation, PixelOperation::FlipHorizontal | PixelOperation::FlipVertical | PixelOperation::RotateClockwise | PixelOperation::RotateCounterclockwise | PixelOperation::Crop { .. })
}

fn common(left: Rect, right: Rect) -> Option<Rect> {
    let (x, y) = (left.x.max(right.x), left.y.max(right.y));
    let (end_x, end_y) = ((left.x + left.width).min(right.x + right.width), (left.y + left.height).min(right.y + right.height));
    (end_x > x && end_y > y).then(|| Rect { x, y, width: end_x - x, height: end_y - y })
}

/// 🖌️ The brush stroke a node paints, `None` for every other action.
fn painting(action: &Action) -> Option<&PixelOperation> {
    match action {
        Action::Operation(operation) | Action::StrokePart { operation, .. } => operation.stroke_points().map(|_| operation),
        _ => None,
    }
}

/// 🌱️ The second value a node reads besides its input.
fn original(node: &Derived) -> Option<&LayerImage> {
    match &node.intent.action {
        Action::StrokePart { original, .. } => Some(original),
        _ => None,
    }
}

/// 🗺️ Every pixel the node can change of an input it keeps in place, `None` when it can change none.
fn region(node: &Derived, (width, height): (u32, u32)) -> Result<Option<Rect>, MaterializeError> {
    let whole = Some(full(width, height));
    let mut rect = match &node.intent.action {
        Action::Operation(operation) | Action::StrokePart { operation, .. } => painted(operation, width, height).unwrap_or(whole),
        Action::Retouch { stroke, .. } => stroke_region(stroke, width, height)?,
        Action::Write(write) => Some(Rect { x: write.x, y: write.y, width: write.width, height: write.height }),
        _ => whole,
    };
    if let Some(selection) = &node.intent.selection {
        rect = rect.zip(bounds(selection, width, height)).and_then(|(reach, selected)| common(reach, selected));
    }
    Ok(rect)
}

/// 🪡️ The writer over every tile the node can change, `None` when it can change none.
fn writer(node: &Derived, input: TiledImageRef) -> Result<Option<TileWriter>, MaterializeError> {
    if matches!(&node.intent.action, Action::Operation(operation) if moves(operation)) || windowed(&node.intent.action) {
        return Ok(Some(TileWriter::blank(node.width, node.height)?));
    }
    Ok(region(node, (input.width, input.height))?.map(|rect| TileWriter::over(input, rect)).transpose()?)
}

fn windowed(action: &Action) -> bool {
    matches!(action, Action::Resize { .. } | Action::Transform { .. } | Action::TransformSelection { .. })
}

fn smudge(node: &Derived, input: (u32, u32)) -> Result<Option<SmudgeStroke>, MaterializeError> {
    Ok(match &node.intent.action {
        Action::Retouch { retouch: Retouch::Smudge, stroke } => Some(SmudgeStroke::new(stroke, input)?),
        _ => None,
    })
}

fn cost(node: &Derived) -> Result<usize, MaterializeError> {
    let (width, height) = node.input.extent();
    let turns = writer(node, TiledImageRef { width, height, root: [0; 32] })?.map_or(0, |writer| writer.turns());
    let extra = match &node.intent.action {
        Action::Flood { .. } => (width.div_ceil(TILE_SIDE) * height.div_ceil(TILE_SIDE)) as usize,
        action if windowed(action) => {
            let tiles = (0..node.height.div_ceil(TILE_SIDE)).flat_map(|row| (0..node.width.div_ceil(TILE_SIDE)).map(move |column| (column * TILE_SIDE, row * TILE_SIDE)));
            tiles.map(|(x, y)| count(node, (width, height), Rect { x, y, width: TILE_SIDE.min(node.width - x), height: TILE_SIDE.min(node.height - y) }) - 1).sum()
        }
        action => match painting(action).and_then(PixelOperation::stroke_points) {
            Some(points) => region(node, (width, height))?.map_or(0, |rect| {
                let tiles = ((rect.x + rect.width).div_ceil(TILE_SIDE) - rect.x / TILE_SIDE) * ((rect.y + rect.height).div_ceil(TILE_SIDE) - rect.y / TILE_SIDE);
                tiles as usize * (chunks(points.len()) - 1)
            }),
            None => smudge(node, (width, height))?.map_or(0, |stroke| stroke.steps()),
        },
    };
    Ok(turns + extra)
}

fn read(cache: &Cache, base: TiledImageRef, rect: Rect) -> Result<RasterImage, TileError> {
    let mut pixels = vec![0; rect.width as usize * rect.height as usize * 4];
    ReadJob::new(base, rect)?.step(&mut pixels, cache, usize::MAX)?;
    Ok(RasterImage { width: rect.width, height: rect.height, pixels })
}

fn run(source: RasterImage, operation: &PixelOperation, selected: Option<Vec<u8>>) -> Result<RasterImage, MaterializeError> {
    let mut job = PixelEditJob::new(source, operation.clone(), selected)?;
    while !job.advance(65_536)?.done {}
    Ok(job.into_result()?)
}

/// 🧭️ The input pixels a moved output tile comes from.
fn preimage(operation: &PixelOperation, input: TiledImageRef, tile: Rect) -> Rect {
    let turned = |x, y| Rect { x, y, width: tile.height, height: tile.width };
    match *operation {
        PixelOperation::FlipHorizontal => Rect { x: input.width - tile.x - tile.width, ..tile },
        PixelOperation::FlipVertical => Rect { y: input.height - tile.y - tile.height, ..tile },
        PixelOperation::RotateClockwise => turned(tile.y, input.height - tile.x - tile.width),
        PixelOperation::RotateCounterclockwise => turned(input.width - tile.y - tile.height, tile.x),
        PixelOperation::Crop { x, y, .. } => Rect { x: tile.x + x, y: tile.y + y, ..tile },
        _ => tile,
    }
}

/// 📑️ What a clone or heal reads for `tile`, zero where that leaves the image.
fn cloned(cache: &Cache, input: TiledImageRef, tile: Rect, offset: [i32; 2]) -> Result<Vec<u8>, TileError> {
    let [left, top, width, height] = clone_source(tile, offset);
    let mut pixels = vec![0; tile.width as usize * tile.height as usize * 4];
    let inside = common(full(input.width, input.height), Rect { x: left.max(0) as u32, y: top.max(0) as u32, width: (left + width).max(0) as u32 - left.max(0) as u32, height: (top + height).max(0) as u32 - top.max(0) as u32 });
    if let Some(inside) = inside {
        let held = read(cache, input, inside)?;
        for (row, line) in held.pixels.chunks_exact(inside.width as usize * 4).enumerate() {
            let at = ((i64::from(inside.y) - top) as usize + row) * tile.width as usize + (i64::from(inside.x) - left) as usize;
            pixels[at * 4..at * 4 + line.len()].copy_from_slice(line);
        }
    }
    Ok(pixels)
}

/// 🎯️ The selection coverage of `tile`: `Some(None)` without a selection, `None` when nothing there is selected.
fn selection(cache: &Cache, node: &Derived, width: u32, tile: Rect) -> Result<Option<Option<Vec<u8>>>, TileError> {
    Ok(match &node.intent.selection {
        Some(selection) => coverage(cache, selection, width, tile)?.map(Some),
        None => Some(None),
    })
}

/// 🌗️ Blends the grey of the gradient's colour at `x, y` into a mask's coverage, weighted by the colour's alpha and the
/// selection.
fn shade_mask(kernel: &Kernel, pixel: &mut [u8], x: u32, y: u32, coverage: u8) {
    let mut color = [0_u8; 4];
    kernel.apply(&mut color, x, y, 255);
    let grey = (2126 * u32::from(color[0]) + 7152 * u32::from(color[1]) + 722 * u32::from(color[2]) + 5000) / 10_000;
    let weight = (u32::from(color[3]) * u32::from(coverage) + 127) / 255;
    pixel[3] = ((u32::from(pixel[3]) * (255 - weight) + grey * weight + 127) / 255) as u8;
}

/// ✍️ Puts the written samples that fall on `tile` into its bytes.
fn write_samples(write: &PixelWrite, tile: Rect, bytes: &mut [u8]) {
    let area = [crate::schema::Run { start: 0, length: write.width * write.height }];
    let runs = if write.runs.is_empty() { &area[..] } else { &write.runs };
    let mut taken = 0;
    for run in runs {
        let (mut at, end) = (run.start, run.start + run.length);
        while at < end {
            let (column, row) = (at % write.width, at / write.width);
            let length = (end - at).min(write.width - column);
            let (x, y) = (write.x + column, write.y + row);
            let (from, to) = (x.max(tile.x), (x + length).min(tile.x + tile.width));
            if y >= tile.y && y < tile.y + tile.height && from < to {
                let source = (taken + at - run.start + from - x) as usize * 4;
                let target = ((y - tile.y) * tile.width + from - tile.x) as usize * 4;
                let size = (to - from) as usize * 4;
                bytes[target..target + size].copy_from_slice(&write.samples[source..source + size]);
            }
            at += length;
        }
        taken += run.length;
    }
}

/// 🔲️ The new bytes of the waiting output tile, `None` when it keeps the ones it has.
fn render(cache: &Cache, writer: &TileWriter, flood: Option<&TiledFlood>, node: &Derived, input: TiledImageRef, tile: Rect) -> Result<Option<Vec<u8>>, MaterializeError> {
    let held = || writer.current(cache).map(|pixels| RasterImage { width: tile.width, height: tile.height, pixels });
    let Some(selected) = selection(cache, node, input.width, tile)? else { return Ok(None) };
    let operation = match &node.intent.action {
        Action::Operation(operation) => operation,
        Action::Flood { operation, .. } => {
            let Some(mut reached) = flood.and_then(|flood| flood.coverage(PixelRect { x: tile.x, y: tile.y, width: tile.width, height: tile.height })) else { return Ok(None) };
            if let Some(selected) = &selected {
                reached.iter_mut().zip(selected).filter(|(reached, _)| **reached != 0).for_each(|(reached, selected)| *reached = *selected);
            }
            let mut window = held()?;
            return Ok(fill_in_place(&mut window, operation, &reached)?.then_some(window.pixels));
        }
        Action::Effect(effect) => {
            let mut job = EffectJob::new(effect, tile, writer.current(cache)?, selected)?;
            while !job.advance(65_536).done {}
            return Ok(Some(job.into_result()?));
        }
        Action::Retouch { retouch, stroke } => {
            let reach = brush_reach(*retouch, stroke.size, (input.width, input.height), tile);
            let source = match retouch {
                Retouch::Clone { offset } | Retouch::Heal { offset } => Some(cloned(cache, input, reach, *offset)?),
                _ => None,
            };
            let pixels = if reach == tile { writer.current(cache)? } else { read(cache, input, reach)?.pixels };
            let window = BrushWindow { rect: tile, pixels, source, selection: selected };
            let mut job = BrushJob::new(*retouch, stroke, (input.width, input.height), window)?;
            while !job.advance(65_536).done {}
            return Ok(Some(job.into_result()?));
        }
        Action::NormaliseMask => {
            let held = writer.current(cache)?;
            let mut bytes = held.clone();
            normalise_mask(&mut bytes);
            return Ok((bytes != held).then_some(bytes));
        }
        Action::MaskGradient(effect) => {
            let kernel = Kernel::new(effect)?;
            let mut bytes = writer.current(cache)?;
            for (at, pixel) in bytes.chunks_exact_mut(4).enumerate() {
                let (x, y) = (tile.x + at as u32 % tile.width, tile.y + at as u32 / tile.width);
                shade_mask(&kernel, pixel, x, y, selected.as_ref().map_or(255, |selected| selected[at]));
            }
            return Ok(Some(bytes));
        }
        Action::Write(write) => {
            let mut bytes = writer.current(cache)?;
            write_samples(write, tile, &mut bytes);
            return Ok(Some(bytes));
        }
        Action::StrokePart { .. } | Action::Resize { .. } | Action::Transform { .. } | Action::TransformSelection { .. } => return Err(MaterializeError::Unsupported),
    };
    if moves(operation) {
        let window = read(cache, input, preimage(operation, input, tile))?;
        return Ok(Some(if matches!(operation, PixelOperation::Crop { .. }) { window.pixels } else { run(window, operation, None)?.pixels }));
    }
    let halo = match operation {
        PixelOperation::Blur(radius) => u32::from(*radius),
        PixelOperation::Sharpen(_) => 1,
        _ => 0,
    };
    let (x, y) = (tile.x.saturating_sub(halo), tile.y.saturating_sub(halo));
    let around = Rect { x, y, width: (tile.x + tile.width + halo).min(input.width) - x, height: (tile.y + tile.height + halo).min(input.height) - y };
    let selected = selected.or_else(|| (halo > 0).then(|| vec![255; (tile.width * tile.height) as usize])).map(|selected| {
        let mut wide = vec![0; (around.width * around.height) as usize];
        for (row, line) in selected.chunks_exact(tile.width as usize).enumerate() {
            let at = ((tile.y - y) as usize + row) * around.width as usize + (tile.x - x) as usize;
            wide[at..at + line.len()].copy_from_slice(line);
        }
        wide
    });
    let result = run(read(cache, input, around)?, operation, selected)?;
    let row = tile.width as usize * 4;
    let mut bytes = Vec::with_capacity(row * tile.height as usize);
    for line in tile.y - y..tile.y - y + tile.height {
        let from = (line * around.width + tile.x - x) as usize * 4;
        bytes.extend_from_slice(&result.pixels[from..from + row]);
    }
    Ok(Some(bytes))
}

impl Materializer {
    pub fn new(cache_bytes: usize) -> Self {
        Self { cache: Cache::new(cache_bytes.max(MINIMUM_CACHE_BYTES)), memo: BTreeMap::new() }
    }

    /// 📏️ The most blob bytes the cache has held.
    pub fn cache_peak(&self) -> usize {
        self.cache.peak()
    }

    /// 🧠️ The stored image of `image` when it needs no work.
    pub fn known(&self, image: &LayerImage) -> Option<TiledImageRef> {
        image.stored().or_else(|| self.memo.get(&image.id()).copied())
    }

    /// 🚀️ A job for `image`. With `verify` every node is computed and compared with its witness.
    pub fn start(&self, image: &LayerImage, verify: bool) -> Result<Job, MaterializeError> {
        let mut chain = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack = vec![(image, false)];
        while let Some((current, ready)) = stack.pop() {
            let LayerImage::Derived(node) = current else { continue };
            if ready {
                chain.push(node.clone());
            } else if (verify || !self.memo.contains_key(&node.id)) && seen.insert(node.id) {
                stack.push((current, true));
                stack.extend(original(node).map(|original| (original, false)));
                stack.push((&node.input, false));
            }
        }
        let costs = chain.iter().map(|node| cost(node)).collect::<Result<_, _>>()?;
        let result = if chain.is_empty() { self.known(image) } else { None };
        Ok(Job { chain, at: 0, work: None, pieces: None, strokes: None, blanks: Vec::new(), verify, mismatches: Vec::new(), costs, finished: 0, spent: 0, result })
    }

    /// 👣️ Advances by at most `units` work units. A blob the host lacks leaves the job as it was.
    pub fn step(&mut self, job: &mut Job, host: &mut dyn BlobHost, units: usize) -> Result<Status, MaterializeError> {
        let mut left = units;
        while left > 0 && job.result.is_none() {
            match self.unit(job) {
                Ok(()) => {
                    self.cache.flush(host);
                    left -= 1;
                }
                Err(MaterializeError::Tiles(TileError::MissingBlob(hash))) => {
                    if !self.cache.fetch(host, hash) && !(self.restore_blank(job, host, hash)? && self.cache.fetch(host, hash)) {
                        return Ok(Status::Pending(hash));
                    }
                }
                Err(error) => return Err(error),
            }
        }
        Ok(job.result.map_or(Status::Running, Status::Done))
    }

    /// 🫥️ Hands the host the blank image behind the root `hash` when the waiting node reads one; tried once per job.
    fn restore_blank(&self, job: &mut Job, host: &mut dyn BlobHost, hash: TileHash) -> Result<bool, MaterializeError> {
        let node = &job.chain[job.at];
        let read = [Some(&node.input), original(node)].into_iter().flatten().filter_map(|image| self.known(image)).find(|image| image.root == hash);
        let Some(image) = read.filter(|_| !job.blanks.contains(&hash)) else { return Ok(false) };
        job.blanks.push(hash);
        for pixel in BLANK_PIXELS {
            let (blank, blobs) = blank_image(image.width, image.height, pixel)?;
            if blank.root == hash {
                blobs.into_iter().for_each(|(hash, bytes)| host.store(hash, bytes));
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 🧠️ A value an earlier node of the chain has already made.
    fn made(&self, image: &LayerImage) -> Result<TiledImageRef, MaterializeError> {
        self.known(image).ok_or(MaterializeError::Unsupported)
    }

    fn unit(&mut self, job: &mut Job) -> Result<(), MaterializeError> {
        let node = job.chain[job.at].clone();
        let input = self.made(&node.input)?;
        let measured = original(&node).map(|original| self.made(original)).transpose()?;
        let Some(work) = job.work.as_mut() else {
            if !job.verify {
                if let Some(result) = adopt(input.root, node.witness, node.width, node.height) {
                    self.finish(job, &node, input, result);
                    return Ok(());
                }
            }
            let Some(writer) = writer(&node, input)? else {
                self.finish(job, &node, input, input);
                return Ok(());
            };
            job.work = Some(match node.intent.action {
                Action::Flood { x, y, tolerance, .. } => Work::Flood(TiledFlood::new(input.width, input.height, x, y, tolerance)?, writer),
                _ => match smudge(&node, (input.width, input.height))? {
                    Some(stroke) => Work::Smudge(Smudge::new(stroke, input)),
                    None => Work::Write(writer, None),
                },
            });
            return Ok(());
        };
        match work {
            Work::Flood(flood, _) => {
                if let Some(wanted) = flood.wanted() {
                    let rect = Rect { x: wanted.x, y: wanted.y, width: wanted.width, height: wanted.height };
                    let pixels = read(&self.cache, input, rect)?.pixels;
                    let selected = match &node.intent.selection {
                        Some(selection) => Some(coverage(&self.cache, selection, input.width, rect)?.unwrap_or_else(|| vec![0; (rect.width * rect.height) as usize])),
                        None => None,
                    };
                    flood.visit(&pixels, selected.as_deref())?;
                }
                if flood.wanted().is_none() {
                    if let Some(Work::Flood(flood, writer)) = job.work.take() {
                        job.work = Some(Work::Write(writer, Some(flood)));
                    }
                }
            }
            Work::Smudge(run) => match run.unit(&mut self.cache, node.intent.selection.as_ref())? {
                Smudged::Stamp | Smudged::Stored => {}
                Smudged::Done(result) => {
                    self.finish(job, &node, input, result);
                    return Ok(());
                }
            },
            Work::Write(writer, flood) => match writer.turn(&mut self.cache)? {
                Turn::Advanced => {}
                Turn::Tile(tile) if windowed(&node.intent.action) => {
                    let pieces = job.pieces.get_or_insert_with(|| Pieces::new(&node, (input.width, input.height), tile));
                    if let Some(bytes) = pieces.step(&self.cache, &node, input, tile)? {
                        writer.write(&mut self.cache, Some(bytes))?;
                        job.pieces = None;
                    }
                }
                Turn::Tile(tile) if painting(&node.intent.action).is_some() => {
                    let operation = painting(&node.intent.action).ok_or(MaterializeError::Unsupported)?;
                    let bytes = match selection(&self.cache, &node, input.width, tile)? {
                        None => Some(None),
                        Some(selected) => {
                            let strokes = match &mut job.strokes {
                                Some(strokes) => strokes,
                                slot => slot.insert(Strokes::new(&self.cache, writer.current(&self.cache)?, measured, operation, tile)?),
                            };
                            strokes.step(operation, tile, (input.width, input.height), selected.as_deref())?
                        }
                    };
                    if let Some(bytes) = bytes {
                        writer.write(&mut self.cache, bytes)?;
                        job.strokes = None;
                    }
                }
                Turn::Tile(tile) => {
                    let bytes = render(&self.cache, writer, flood.as_ref(), &node, input, tile)?;
                    writer.write(&mut self.cache, bytes)?;
                }
                Turn::Done(result) => {
                    job.spent += 1;
                    self.finish(job, &node, input, result);
                    return Ok(());
                }
            },
        }
        job.spent += 1;
        Ok(())
    }

    fn finish(&mut self, job: &mut Job, node: &Derived, input: TiledImageRef, computed: TiledImageRef) {
        let value = match adopt(input.root, node.witness, node.width, node.height) {
            Some(recorded) if recorded != computed => {
                job.mismatches.push(Mismatch { id: node.id, recorded, computed });
                recorded
            }
            _ => computed,
        };
        self.memo.insert(node.id, value);
        job.finished += job.costs[job.at];
        job.spent = 0;
        job.work = None;
        job.pieces = None;
        job.strokes = None;
        job.at += 1;
        if job.at == job.chain.len() {
            job.result = Some(value);
        }
    }
}
