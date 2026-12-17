//! 📏 Implicit artboard bounds in source-funded traversal order.
use std::{mem::size_of, ptr::NonNull};
use crate::{DocumentVectorJob, store::os_store::snapshot_read::SnapshotRead};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity;
use semio_framework_value_paged_list::PagedList;
use semio_s_artifact_draw_drawing_geometry::{segment_bounds, shape_path_segment};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment, affine::drawing_transform_to_matrix, layer_base, snapshot::DrawingSnapshot};

const DEPTH: usize = 32;
type Layers = PagedList<DrawingLayerNode, { usize::MAX }>;
type Read = SnapshotRead<DrawingSnapshot>;

#[derive(Clone, Copy)]
struct Frame { rows: NonNull<Layers>, next: usize }

#[derive(Default)]
struct PathBounds { segment: usize, pen: [f64; 2], origin: [f64; 2], has_bounds: bool }

struct TextBounds {
    index: usize,
    bytes: Option<NonNull<[u8]>>,
    offset: usize,
    column: usize,
    width: usize,
    lines: usize,
    carriage: bool,
}

impl Default for TextBounds {
    fn default() -> Self {
        Self { index: 0, bytes: None, offset: 0, column: 0, width: 0, lines: 1, carriage: false }
    }
}

enum Content { Inspect, Path(PathBounds), Text(TextBounds) }

struct Active { layer: NonNull<DrawingLayerNode>, matrix: [f64; 6], content: Content }

pub(super) struct ArtboardWork {
    read: Option<Read>,
    issuer: OriginalSourceTurnIssuerIdentity,
    frames: [Option<Frame>; DEPTH],
    depth: usize,
    active: Option<Active>,
    extent: [f64; 2],
}

enum Lookup<T> { Pending, Found(T) }

fn get<'a, T, const N: usize>(
    rows: &'a PagedList<T, N>, index: usize, extra: u64, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<Lookup<&'a T>, ValueError> {
    let quote = rows.get_source_work_demand(index).map_err(ValueError::from)?;
    let depth = rows.next_get_depth_demand(index).map_err(ValueError::from)?;
    let total = quote.checked_add(extra).ok_or_else(|| ValueError::invariant("artboard work quote overflow"))?;
    if effect.grant().maximum_depth < depth || effect.remaining_work_units()? < total {
        return Ok(Lookup::Pending);
    }
    let turn = rows.get_source_step(index, quote);
    if !effect.performed(u64::try_from(turn.work).map_err(|_| ValueError::invariant("artboard Work overflow"))?)? {
        return Err(ValueError::invariant("artboard source lookup exceeded Work"));
    }
    let item = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("artboard source element missing"))?;
    Ok(Lookup::Found(item))
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, units: u64) -> Result<bool, ValueError> {
    if effect.remaining_work_units()? < units { return Ok(false); }
    effect.performed(units)
}

impl ArtboardWork {
    /// 🌱 Owns the original immutable snapshot lease until all traversal pointers are cleared.
    pub(super) fn new(read: Read, issuer: OriginalSourceTurnIssuerIdentity) -> Self {
        let mut frames = [None; DEPTH];
        frames[0] = Some(Frame { rows: NonNull::from(&read.get().layers), next: 0 });
        Self { read: Some(read), issuer, frames, depth: 1, active: None, extent: [0.0; 2] }
    }

    pub(super) fn has_read(&self) -> bool { self.read.is_some() }

    pub(super) fn authority_matches(&self, generation: u64, revision: [u8; 32]) -> bool {
        self.read.as_ref().is_some_and(|read| read.commit_authority_matches(generation, revision))
    }

    /// 📥 Clears pointers before offering the exact captured lease back to its vector owner.
    pub(super) fn return_to(&mut self, producer: &mut DocumentVectorJob<'_>, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let extra = Self::return_bytes() - DocumentVectorJob::snapshot_hydration_return_bytes();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < Self::return_bytes() {
            return Ok(None);
        }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
        self.clear_borrows();
        let progress = producer.return_snapshot_from_hydration(&mut self.read, child).map_err(|_| ValueError::invariant("drawing artboard snapshot return refused"))?;
        Ok(progress.map(|mut progress| { progress.copied_bytes += extra; progress }))
    }

    pub(super) fn return_bytes() -> usize {
        DocumentVectorJob::snapshot_hydration_return_bytes() + size_of::<[Option<Frame>; DEPTH]>() + size_of::<Option<Active>>() + size_of::<usize>()
    }

    fn clear_borrows(&mut self) {
        self.active = None;
        self.frames[..self.depth].fill(None);
        self.depth = 0;
    }

    #[cfg(test)]
    pub(super) fn take_test_read(&mut self) -> Read {
        self.clear_borrows();
        self.read.take().unwrap()
    }

    pub(super) fn done(&self) -> bool { self.depth == 0 }

    pub(super) fn dimensions(&self) -> Option<[f64; 2]> {
        self.done().then_some(if self.extent[0] <= 0.0 || self.extent[1] <= 0.0 { [1024.0, 1024.0] } else { self.extent })
    }

    /// 🔒 Traverses only pointers derived from the exact immutable lease this owner retains.
    /// The lease keeps the snapshot allocation stable across turns and is never replaced.
    /// Returning the lease first clears every stored pointer. No pointer leaves this owner.
    pub(super) fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() };
        if self.done() || !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 || !pay(effect, 1)? {
            return Ok(Default::default());
        }
        if self.read.is_none() || effect.work_source_turn().is_none_or(|turn| turn.issuer() != self.issuer) {
            return Err(ValueError::invariant("artboard Source turn changed"));
        }

        let complete = match self.active.as_mut() {
            Some(active) => Self::step_layer(active, &mut self.extent, &mut self.frames, &mut self.depth, effect)?,
            None => {
                let frame = self.frames[self.depth - 1].as_mut().ok_or_else(|| ValueError::invariant("artboard layer frame missing"))?;
                let rows = unsafe { frame.rows.as_ref() };
                if frame.next == rows.len() {
                    self.depth -= 1;
                    self.frames[self.depth] = None;
                } else {
                    let Lookup::Found(layer) = get(rows, frame.next, 0, effect)? else { return Ok(Default::default()); };
                    frame.next += 1;
                    self.active = Some(Active { layer: NonNull::from(layer), matrix: [0.0; 6], content: Content::Inspect });
                }
                return Ok(progress);
            }
        };
        if let Some(done) = complete {
            if done { self.active = None; }
            return Ok(progress);
        }
        Ok(Default::default())
    }

    /// 🧱 Advances one layer operation and reports whether the active layer can be released.
    fn step_layer(active: &mut Active, extent: &mut [f64; 2], frames: &mut [Option<Frame>; DEPTH], depth: &mut usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<bool>, ValueError> {
        let node = unsafe { active.layer.as_ref() };
        match &mut active.content {
            Content::Inspect => {
                if !pay(effect, 1)? { return Ok(None); }
                match node {
                    DrawingLayerNode::Group(group) => {
                        if !group.children.is_empty() {
                            if *depth == DEPTH {
                                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "drawing.viewer.artboard-depth"));
                            }
                            frames[*depth] = Some(Frame { rows: NonNull::from(&group.children), next: 0 });
                            *depth += 1;
                        }
                        return Ok(Some(true));
                    }
                    DrawingLayerNode::Boolean(_) | DrawingLayerNode::Trace(_) => return Ok(Some(true)),
                    _ => {}
                }
                active.matrix = drawing_transform_to_matrix(&layer_base(node).transform);
                active.content = if matches!(node, DrawingLayerNode::Text(_)) { Content::Text(TextBounds::default()) } else { Content::Path(PathBounds::default()) };
                Ok(Some(false))
            }
            Content::Path(path) => {
                let segment = match node {
                    DrawingLayerNode::Path(layer) if path.segment < layer.segments.len() => {
                        let Lookup::Found(segment) = get(&layer.segments, path.segment, 1, effect)? else { return Ok(None); };
                        Some(segment.clone())
                    }
                    DrawingLayerNode::Shape(shape) if shape.shape_kind.eq_str("polygon") => {
                        if let Some(polygon) = &shape.polygon {
                            if path.segment < polygon.points.len() {
                                let Lookup::Found(&to) = get(&polygon.points, path.segment, 1, effect)? else { return Ok(None); };
                                Some(if path.segment == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } })
                            } else {
                                (!polygon.points.is_empty() && path.segment == polygon.points.len()).then_some(PathSegment::Close)
                            }
                        } else { None }
                    }
                    DrawingLayerNode::Shape(shape) => {
                        if effect.remaining_work_units()? < 1 { return Ok(None); }
                        shape_path_segment(shape, path.segment)
                    }
                    DrawingLayerNode::Image(image) => {
                        if !pay(effect, 1)? { return Ok(None); }
                        rectangle(extent, 0.0, 0.0, image.width, image.height, active.matrix);
                        return Ok(Some(true));
                    }
                    _ => None,
                };
                if !pay(effect, 1)? { return Ok(None); }
                let Some(segment) = segment else { return Ok(Some(true)); };
                path.push(&segment, active.matrix, extent);
                Ok(Some(false))
            }
            Content::Text(text) => {
                let DrawingLayerNode::Text(layer) = node else { return Err(ValueError::invariant("artboard text layer changed")); };
                if let Some(bytes) = text.bytes {
                    let bytes = unsafe { bytes.as_ref() };
                    let units = effect.remaining_work_units()?.min(64).min((bytes.len() - text.offset) as u64);
                    if units == 0 || !effect.performed(units)? { return Ok(None); }
                    let end = text.offset + units as usize;
                    for &byte in &bytes[text.offset..end] { text.push(byte); }
                    text.offset = end;
                    if end == bytes.len() { text.bytes = None; text.offset = 0; text.index += 1; }
                    return Ok(Some(false));
                }
                if text.index < layer.content.chunks.len() {
                    let Lookup::Found(chunk) = get(&layer.content.chunks, text.index, 0, effect)? else { return Ok(None); };
                    if chunk.is_empty() { text.index += 1; } else { text.bytes = Some(NonNull::from(chunk.as_bytes())); }
                    return Ok(Some(false));
                }
                if !pay(effect, 1)? { return Ok(None); }
                let width = (text.width.max(text.column) as f64 * layer.size * 0.6).max(8.0);
                let height = (text.lines as f64 * layer.size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT).max(8.0);
                rectangle(extent, layer.x, layer.y, width, height, active.matrix);
                Ok(Some(true))
            }
        }
    }
}

impl PathBounds {
    fn push(&mut self, segment: &PathSegment, matrix: [f64; 6], extent: &mut [f64; 2]) {
        if self.has_bounds || !matches!(segment, PathSegment::Close) {
            let bounds = segment_bounds(segment, self.pen, self.origin, matrix);
            extent[0] = extent[0].max(bounds[0] + bounds[2]);
            extent[1] = extent[1].max(bounds[1] + bounds[3]);
            self.has_bounds = true;
        }
        match *segment {
            PathSegment::Move { to } => { self.pen = to; self.origin = to; }
            PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => self.pen = to,
            PathSegment::Close => self.pen = self.origin,
        }
        self.segment += 1;
    }
}

impl TextBounds {
    fn push(&mut self, byte: u8) {
        if byte == b'\n' && self.carriage { self.carriage = false; return; }
        if byte == b'\n' || byte == b'\r' {
            self.width = self.width.max(self.column);
            self.column = 0;
            self.lines += 1;
        } else if byte & 0xc0 != 0x80 {
            self.column += 1;
        }
        self.carriage = byte == b'\r';
    }
}

fn rectangle(extent: &mut [f64; 2], x: f64, y: f64, w: f64, h: f64, matrix: [f64; 6]) {
    for [px, py] in [[x, y], [x + w, y], [x + w, y + h], [x, y + h]] {
        extent[0] = extent[0].max(matrix[0] * px + matrix[2] * py + matrix[4]);
        extent[1] = extent[1].max(matrix[1] * px + matrix[3] * py + matrix[5]);
    }
}
