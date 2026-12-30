//! ✂️ Caller-funded triangle clipping and raw planar-section segments.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use semio_renderer_projected_linework::section::{Frame, Plane};
use super::{IconSvgModel, IconSvgProjectionCursor, IconSvgProjectionRead, IconSvgProjectionTriangle};

const PAGE: usize = 64;
const CHUNK: usize = 128;
const RELATIVE_TOLERANCE: f64 = 1e-6;
const POSITION_NOISE: f64 = 1.0 / (1u64 << 22) as f64;
const NOISE_REACH: f64 = 4096.0;

/// 🏷️ Identity and material of a triangle before sectioning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgSectionProvenance {
    pub tint: [f32; 4],
    pub primitive: u32,
    pub source: usize,
    pub material_source: usize,
    pub source_face: usize,
    pub model_face: usize,
}

/// ✂️ A kept triangle or an unassembled cut contour segment in model-local coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSvgSectionPiece {
    Kept { points: [[f64; 3]; 3], crossed: bool, provenance: IconSvgSectionProvenance },
    Contour { points: [[f64; 3]; 2], provenance: IconSvgSectionProvenance },
}

#[derive(Default)]
struct Pages {
    chunks: Vec<Vec<Vec<IconSvgSectionPiece>>>,
    len: usize,
    limit: usize,
    initialized: bool,
    failed: bool,
}

impl Pages {
    fn new(limit: usize) -> Self { Self { limit, ..Default::default() } }
    fn get(&self, index: usize) -> Option<&IconSvgSectionPiece> {
        let page = index / PAGE;
        self.chunks.get(page / CHUNK)?.get(page % CHUNK)?.get(index % PAGE)
    }
    fn demand(&self) -> Result<RetirementDemand, String> {
        if self.failed { return Err("icon SVG section allocation failed; close the work".into()) }
        if self.len >= self.limit { return Err("icon SVG section pieces exceeded their source bound".into()) }
        let capacity_bytes = if !self.initialized {
            self.limit.div_ceil(PAGE).div_ceil(CHUNK) * size_of::<Vec<Vec<IconSvgSectionPiece>>>()
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            CHUNK * size_of::<Vec<IconSvgSectionPiece>>()
        } else if self.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|page| page.len() == PAGE) {
            PAGE * size_of::<IconSvgSectionPiece>()
        } else { 0 };
        Ok(RetirementDemand { capacity_bytes, copy_bytes: if capacity_bytes == 0 { size_of::<IconSvgSectionPiece>() } else { 0 }, depth: 1, ..Default::default() })
    }
    fn prepare(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        let demand = self.demand()?;
        if demand.capacity_bytes == 0 { return Ok(true) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        let (actual, okay) = if !self.initialized {
            let count = self.limit.div_ceil(PAGE).div_ceil(CHUNK);
            let result = self.chunks.try_reserve_exact(count);
            self.initialized = true;
            (self.chunks.capacity() * size_of::<Vec<Vec<IconSvgSectionPiece>>>(), result.is_ok())
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            if self.chunks.len() == self.chunks.capacity() { self.failed = true; return Err("icon SVG section index was exceeded".into()) }
            let mut chunk = Vec::new();
            let result = chunk.try_reserve_exact(CHUNK);
            let actual = chunk.capacity() * size_of::<Vec<IconSvgSectionPiece>>();
            self.chunks.push(chunk);
            (actual, result.is_ok())
        } else {
            let mut page = Vec::new();
            let result = page.try_reserve_exact(PAGE);
            let actual = page.capacity() * size_of::<IconSvgSectionPiece>();
            self.chunks.last_mut().expect("section chunk").push(page);
            (actual, result.is_ok())
        };
        *effect.actual() = Some(actual);
        receipt.retained_capacity_bytes = actual;
        if !okay || actual != demand.capacity_bytes { self.failed = true; return Err("icon SVG section allocation refused or differed from its quote".into()) }
        Ok(false)
    }
    fn push(&mut self, piece: IconSvgSectionPiece) -> Result<(), String> {
        if self.failed || self.len >= self.limit { return Err("icon SVG section pieces exceeded their source bound".into()) }
        let page = self.chunks.last_mut().and_then(|chunk| chunk.last_mut()).ok_or("icon SVG section page was not admitted")?;
        if page.len() == page.capacity() { return Err("icon SVG section page was not admitted".into()) }
        page.push(piece); self.len += 1; Ok(())
    }
    fn retirement_demand(&self) -> RetirementDemand {
        let bytes = if let Some(chunk) = self.chunks.last() {
            chunk.last().map_or(chunk.capacity() * size_of::<Vec<IconSvgSectionPiece>>(), |page| page.capacity() * size_of::<IconSvgSectionPiece>())
        } else { self.chunks.capacity() * size_of::<Vec<Vec<IconSvgSectionPiece>>>() };
        RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() }
    }
    fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        if self.chunks.is_empty() && self.chunks.capacity() == 0 { return Ok(true) }
        let demand = self.retirement_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        if let Some(chunk) = self.chunks.last_mut() {
            if let Some(page) = chunk.pop() {
                self.len -= page.len(); receipt.released_bytes = page.capacity() * size_of::<IconSvgSectionPiece>(); drop(page);
            } else {
                let chunk = self.chunks.pop().unwrap(); receipt.released_bytes = chunk.capacity() * size_of::<Vec<IconSvgSectionPiece>>(); drop(chunk);
            }
        } else {
            let chunks = std::mem::take(&mut self.chunks); receipt.released_bytes = chunks.capacity() * size_of::<Vec<Vec<IconSvgSectionPiece>>>(); drop(chunks);
        }
        Ok(false)
    }
}

fn subtract(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { std::array::from_fn(|i| a[i] - b[i]) }
fn length(a: [f64; 3]) -> f64 { a[0].hypot(a[1]).hypot(a[2]) }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]] }
fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] { std::array::from_fn(|i| a[i] + (b[i]-a[i])*t) }

fn clip(frame: &Frame, tolerance: f64, triangle: IconSvgProjectionTriangle) -> Result<([Option<IconSvgSectionPiece>; 3], usize), String> {
    let points = triangle.points.map(|point| point.map(f64::from));
    if points.iter().flatten().any(|value| !value.is_finite()) { return Err("icon SVG section triangle was not finite".into()) }
    let distance = points.map(|point| frame.distance(point));
    if distance.iter().any(|value| !value.is_finite()) { return Err("icon SVG section distance was not finite".into()) }
    let provenance = IconSvgSectionProvenance { tint: triangle.tint, primitive: triangle.primitive, source: triangle.source, material_source: triangle.material_source, source_face: triangle.source_face, model_face: triangle.model_face };
    let mut result = [None; 3];
    let above = distance.iter().filter(|&&value| value > tolerance).count();
    if above == 3 { return Ok((result, 0)) }
    if above == 0 { result[0] = Some(IconSvgSectionPiece::Kept { points, crossed: false, provenance }); return Ok((result, 1)) }
    let mut polygon = [[0.0; 3]; 4];
    let mut vertices = 0;
    let mut ends = [[0.0; 3]; 3];
    let mut found = 0;
    for index in 0..3 {
        let next = (index + 1) % 3;
        let keeps = distance[index] <= tolerance;
        if keeps { polygon[vertices] = points[index]; vertices += 1; }
        if keeps == (distance[next] <= tolerance) { continue }
        let (below, over) = if keeps { (index, next) } else { (next, index) };
        let depth = distance[below].min(0.0);
        let t = depth / (depth - distance[over]);
        let point = mix(points[below], points[over], t);
        if !t.is_finite() || point.iter().any(|value| !value.is_finite()) { return Err("icon SVG section crossing was not finite".into()) }
        ends[found] = point; found += 1;
        if t > 0.0 { polygon[vertices] = point; vertices += 1; }
    }
    let mut used = 0;
    for index in 1..vertices.saturating_sub(1) {
        let points = [polygon[0], polygon[index], polygon[index+1]];
        if length(cross(subtract(points[1], points[0]), subtract(points[2], points[0]))) <= tolerance * tolerance { continue }
        result[used] = Some(IconSvgSectionPiece::Kept { points, crossed: true, provenance }); used += 1;
    }
    if found == 2 && length(subtract(ends[0], ends[1])) > tolerance {
        result[used] = Some(IconSvgSectionPiece::Contour { points: [ends[0], ends[1]], provenance }); used += 1;
    }
    Ok((result, used))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bounds, Clip, Done }

/// 🗂️ Kept triangles and raw contour pieces retaining their exact source-model borrow.
pub struct IconSvgSectionPieces<'a> { model: &'a IconSvgModel, pages: Pages, tolerance: f64, closing: bool }
impl<'a> IconSvgSectionPieces<'a> {
    pub(super) fn is_open(&self) -> bool { !self.closing }
    /// 🗿️ The model supplying every source and material identity.
    pub fn model(&self) -> &'a IconSvgModel { self.model }
    /// 📏️ The scale-aware section tolerance used for these pieces.
    pub fn tolerance(&self) -> f64 { self.tolerance }
    /// 🔢️ The number of retained pieces.
    pub fn len(&self) -> usize { self.pages.len }
    /// 🫙️ Whether this owner contains no pieces.
    pub fn is_empty(&self) -> bool { self.pages.len == 0 }
    /// 🔎️ Borrows one piece while the owner is open.
    pub fn get(&self, index: usize) -> Option<&IconSvgSectionPiece> { if self.closing { None } else { self.pages.get(index) } }
    /// 📏️ Quotes the next page or index retirement.
    pub fn retirement_demand(&self) -> RetirementDemand { self.pages.retirement_demand() }
    /// 🛑️ Stops reads and starts retirement.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🧹️ Retires one funded allocation and returns its receipt.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), String> {
        if !self.closing { return Err("icon SVG section pieces close was not started".into()) }
        let mut receipt = Default::default(); let done = self.pages.retire(effect, &mut receipt)?; Ok((done, receipt))
    }
}

/// ✂️ Two bounded source passes for scale-aware planar clipping and raw contour collection.
pub struct IconSvgFundedSection<'a> {
    model: &'a IconSvgModel,
    cursor: IconSvgProjectionCursor<'a>,
    frame: Frame,
    phase: Phase,
    low: [f64; 3],
    high: [f64; 3],
    reach: f64,
    tolerance: f64,
    input: Option<IconSvgProjectionTriangle>,
    pending: [Option<IconSvgSectionPiece>; 3],
    next: usize,
    count: usize,
    pages: Pages,
    receipt: RetainedCloneProgress,
    closing: bool,
}

impl<'a> IconSvgFundedSection<'a> {
    /// 🎫️ Binds a world-space plane to a funded merged model; the positive normal side is removed.
    pub fn new(model: &'a IconSvgModel, origin: [f64; 3], normal: [f64; 3]) -> Result<Self, String> {
        let cursor = IconSvgProjectionCursor::new(model)?;
        let world_origin = cursor.origin();
        let local = std::array::from_fn(|axis| origin[axis] - world_origin[axis]);
        let frame = Frame::new(Plane { origin: local, normal }).ok_or("icon SVG section plane was unusable")?;
        let limit = model.triangle_count().checked_mul(3).ok_or("icon SVG section piece extent overflow")?;
        Ok(Self { model, cursor, frame, phase: Phase::Bounds, low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3], reach: 0.0, tolerance: 0.0, input: None, pending: [None; 3], next: 0, count: 0, pages: Pages::new(limit), receipt: Default::default(), closing: false })
    }
    /// 📊️ Reports the current pass and visited versus total triangles.
    pub fn progress(&self) -> (u8, usize, usize) { let (done, total) = self.cursor.progress(); (match self.phase { Phase::Bounds => 0, Phase::Clip => 1, Phase::Done => 2 }, done, total) }
    /// 📏️ Quotes one source read, clip, piece allocation, append, or retirement turn.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG section receipt must be collected".into()) }
        if self.closing { return Ok(self.pages.retirement_demand()) }
        if self.phase == Phase::Done { return Ok(Default::default()) }
        if self.next < self.count { return self.pages.demand() }
        if self.input.is_some() { return Ok(RetirementDemand { copy_bytes: 3 * size_of::<IconSvgSectionPiece>(), depth: 1, ..Default::default() }) }
        self.cursor.demand()
    }
    /// 🧾️ Transfers the last bounded section receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }
    /// 👣️ Advances one admitted source or output operation.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.closing { return Err("icon SVG section is closing".into()) }
        let demand = self.demand()?;
        if self.phase == Phase::Done { return Ok(true) }
        if self.next < self.count {
            if !self.pages.prepare(effect, &mut self.receipt)? { return Ok(false) }
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
            self.pages.push(self.pending[self.next].expect("pending section piece"))?;
            self.pending[self.next] = None; self.next += 1;
            self.receipt.copied_items = 1; self.receipt.copied_bytes = size_of::<IconSvgSectionPiece>();
            return Ok(false);
        }
        if self.input.is_some() {
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
            let (pending, count) = clip(&self.frame, self.tolerance, self.input.expect("section input"))?;
            self.input = None; self.pending = pending; self.next = 0; self.count = count;
            self.receipt.copied_items = 1; self.receipt.copied_bytes = count * size_of::<IconSvgSectionPiece>();
            return Ok(false);
        }
        let result = self.cursor.step(effect);
        self.receipt = self.cursor.take_receipt();
        match result? {
            IconSvgProjectionRead::Triangle(triangle) => match self.phase {
                Phase::Bounds => for point in triangle.points {
                    for axis in 0..3 {
                        let value = f64::from(point[axis]);
                        if !value.is_finite() { return Err("icon SVG section point was not finite".into()) }
                        self.low[axis] = self.low[axis].min(value); self.high[axis] = self.high[axis].max(value); self.reach = self.reach.max(value.abs());
                    }
                },
                Phase::Clip => self.input = Some(triangle),
                Phase::Done => unreachable!(),
            },
            IconSvgProjectionRead::Done if self.phase == Phase::Bounds => {
                let diagonal = if self.model.triangle_count() == 0 { 0.0 } else { length(subtract(self.high, self.low)) };
                self.tolerance = (RELATIVE_TOLERANCE * diagonal).max(POSITION_NOISE * self.reach.min(NOISE_REACH)).max(1e-12);
                if !self.tolerance.is_finite() { return Err("icon SVG section tolerance was not finite".into()) }
                self.cursor = IconSvgProjectionCursor::new(self.model)?;
                self.phase = Phase::Clip;
            }
            IconSvgProjectionRead::Done => self.phase = Phase::Done,
            IconSvgProjectionRead::Working => {},
            IconSvgProjectionRead::Cancelled => return Err("icon SVG section reader was cancelled".into()),
        }
        Ok(self.phase == Phase::Done)
    }
    /// 📤️ Takes complete section pieces while retaining the exact model borrow.
    #[expect(clippy::result_large_err, reason = "Unfinished section work retains output pages for funded retirement.")]
    pub fn finish(mut self) -> Result<IconSvgSectionPieces<'a>, Self> {
        if self.closing || self.phase != Phase::Done || self.receipt != Default::default() || self.input.is_some() || self.next < self.count { return Err(self) }
        Ok(IconSvgSectionPieces { model: self.model, pages: std::mem::take(&mut self.pages), tolerance: self.tolerance, closing: false })
    }
    /// 🛑️ Stops sectioning and selects retirement demands.
    pub fn begin_close(&mut self) { self.closing = true; self.cursor.cancel(); }
    /// 🧹️ Cancels and retires one funded output allocation.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.closing { return Err("icon SVG section close was not started".into()) }
        if self.receipt != Default::default() { return Err("icon SVG section receipt must be collected".into()) }
        if self.input.take().is_some() { return Ok(false) }
        if self.next < self.count { self.pending[self.next] = None; self.next += 1; return Ok(false) }
        self.pages.retire(effect, &mut self.receipt)
    }
    /// ✅️ Whether cancelled section work retired its retained output.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.input.is_none() && self.next == self.count && self.pages.chunks.is_empty() && self.pages.chunks.capacity() == 0 && self.receipt == Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_renderer_projected_linework::section::SectionCut;

    #[test]
    fn bounded_triangle_clip_matches_existing_section_kernel_on_shared_faces() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🔪️section-cut/🔣️.json")).unwrap();
        let mut compared = 0;
        assert!(PAGE * size_of::<IconSvgSectionPiece>() <= 16_384);
        for case in fixture["cases"].as_array().unwrap() {
            for part in case["mesh"].as_array().unwrap() {
                let Some(raw) = part.get("triangles") else { continue };
                let original: Vec<[[f64; 3]; 3]> = serde_json::from_value(raw.clone()).unwrap();
                let points: Vec<[[f32; 3]; 3]> = original.iter().map(|triangle| triangle.map(|point| point.map(|value| value as f32))).collect();
                let precise: Vec<[[f64; 3]; 3]> = points.iter().map(|triangle| triangle.map(|point| point.map(f64::from))).collect();
                let plane = Plane { origin: serde_json::from_value(case["origin"].clone()).unwrap(), normal: serde_json::from_value(case["normal"].clone()).unwrap() };
                let reference = SectionCut::new(plane, precise, vec![0; points.len()]).unwrap().finish();
                let frame = Frame::new(plane).unwrap();
                let mut actual = Vec::new();
                for (face, points) in points.into_iter().enumerate() {
                    let triangle = IconSvgProjectionTriangle { points, tint: [1.0; 4], primitive: 4, source: 2, material_source: 5, source_face: face, model_face: face };
                    let (pieces, count) = clip(&frame, reference.tolerance, triangle).unwrap();
                    for piece in pieces.into_iter().take(count).flatten() {
                        match piece {
                            IconSvgSectionPiece::Kept { points, provenance, .. } => {
                                assert_eq!((provenance.source, provenance.material_source, provenance.source_face), (2, 5, face));
                                actual.push((face, points));
                            }
                            IconSvgSectionPiece::Contour { points, provenance } => {
                                assert_eq!(provenance.model_face, face);
                                assert!(points.iter().all(|point| frame.distance(*point).abs() <= reference.tolerance * 2.0));
                                assert!(length(subtract(points[0], points[1])) > reference.tolerance);
                            }
                        }
                    }
                }
                assert_eq!(actual.len(), reference.corners.len(), "{}", case["name"]);
                for (index, (face, triangle)) in actual.iter().enumerate() {
                    assert_eq!(*face, reference.sources[index]);
                    for corner in 0..3 { for axis in 0..3 { assert!((triangle[corner][axis] - reference.corners[index][corner][axis]).abs() < 1e-10); } }
                }
                compared += 1;
            }
        }
        assert!(compared >= 5);
    }
}

#[cfg(test)]
pub(super) fn fixture_pieces<'a>(model: &'a IconSvgModel, pieces: Vec<IconSvgSectionPiece>, tolerance: f64) -> IconSvgSectionPieces<'a> {
    let len = pieces.len();
    IconSvgSectionPieces { model, pages: Pages { chunks: vec![vec![pieces]], len, limit: len, initialized: true, failed: false }, tolerance, closing: false }
}
