//! 📐️ Caller-funded projection of validated section surfaces and generated caps.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::{IconSvgContourPaths, IconSvgFundedSectionSurface, IconSvgSectionPiece, IconSvgSectionSurfaceOrigin, IconSvgSectionSurfaceRead, IconSvgSectionSurfaceTriangle};
use super::request::icon_render_fitted_pose;
use super::view::DrawingView;

const CORNERS: usize = 12;
const PAGE: usize = 32;
const CHUNK: usize = 128;
const MAX_FACES: usize = 1_000_000;

/// 🔺️ A clipped section face with its exact kept-piece or generated-cap identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgProjectedSectionFace { points: [[f64; 3]; CORNERS], count: usize, pub origin: IconSvgSectionSurfaceOrigin }
impl IconSvgProjectedSectionFace {
    /// 📍️ The projected polygon in centred pixels and normalized depth.
    pub fn points(&self) -> &[[f64; 3]] { &self.points[..self.count] }
}

#[derive(Default)]
struct Pages { chunks: Vec<Vec<Vec<IconSvgProjectedSectionFace>>>, len: usize, limit: usize, initialized: bool, failed: bool }
impl Pages {
    fn new(limit: usize) -> Self { Self { limit, ..Default::default() } }
    fn get(&self, index: usize) -> Option<&IconSvgProjectedSectionFace> { let page = index / PAGE; self.chunks.get(page / CHUNK)?.get(page % CHUNK)?.get(index % PAGE) }
    fn empty(&self) -> bool { self.chunks.is_empty() && self.chunks.capacity() == 0 }
    fn demand(&self) -> Result<RetirementDemand, String> {
        if self.failed || self.len >= self.limit { return Err("icon SVG section projection page extent exceeded".into()) }
        let capacity_bytes = if !self.initialized { self.limit.div_ceil(PAGE).div_ceil(CHUNK) * size_of::<Vec<Vec<IconSvgProjectedSectionFace>>>() }
        else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) { CHUNK * size_of::<Vec<IconSvgProjectedSectionFace>>() }
        else if self.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|page| page.len() == PAGE) { PAGE * size_of::<IconSvgProjectedSectionFace>() }
        else { 0 };
        Ok(RetirementDemand { capacity_bytes, copy_bytes: if capacity_bytes == 0 { size_of::<IconSvgProjectedSectionFace>() } else { 0 }, depth: 1, ..Default::default() })
    }
    fn prepare(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        let demand = self.demand()?;
        if demand.capacity_bytes == 0 { return Ok(true) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        let (actual, okay) = if !self.initialized {
            let result = self.chunks.try_reserve_exact(self.limit.div_ceil(PAGE).div_ceil(CHUNK)); self.initialized = true;
            (self.chunks.capacity() * size_of::<Vec<Vec<IconSvgProjectedSectionFace>>>(), result.is_ok())
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            if self.chunks.len() == self.chunks.capacity() { self.failed = true; return Err("icon SVG section projection index exceeded".into()) }
            let mut chunk = Vec::new(); let result = chunk.try_reserve_exact(CHUNK); let actual = chunk.capacity() * size_of::<Vec<IconSvgProjectedSectionFace>>(); self.chunks.push(chunk); (actual, result.is_ok())
        } else {
            let mut page = Vec::new(); let result = page.try_reserve_exact(PAGE); let actual = page.capacity() * size_of::<IconSvgProjectedSectionFace>(); self.chunks.last_mut().expect("section projection chunk").push(page); (actual, result.is_ok())
        };
        *effect.actual() = Some(actual); receipt.retained_capacity_bytes = actual;
        if !okay || actual != demand.capacity_bytes { self.failed = true; return Err("icon SVG section projection allocation differed from its quote".into()) }
        Ok(false)
    }
    fn push(&mut self, value: IconSvgProjectedSectionFace) -> Result<(), String> {
        if self.failed || self.len >= self.limit { return Err("icon SVG section projection extent exceeded".into()) }
        let page = self.chunks.last_mut().and_then(|chunk| chunk.last_mut()).ok_or("icon SVG section projection page was not admitted")?;
        if page.len() == page.capacity() { return Err("icon SVG section projection page was not admitted".into()) }
        page.push(value); self.len += 1; Ok(())
    }
    fn retirement_demand(&self) -> RetirementDemand {
        let bytes = if let Some(chunk) = self.chunks.last() { chunk.last().map_or(chunk.capacity() * size_of::<Vec<IconSvgProjectedSectionFace>>(), |page| page.capacity() * size_of::<IconSvgProjectedSectionFace>()) } else { self.chunks.capacity() * size_of::<Vec<Vec<IconSvgProjectedSectionFace>>>() };
        RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() }
    }
    fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        if self.empty() { return Ok(true) }
        let demand = self.retirement_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        if let Some(chunk) = self.chunks.last_mut() {
            if let Some(page) = chunk.pop() { self.len -= page.len(); receipt.released_bytes = page.capacity() * size_of::<IconSvgProjectedSectionFace>(); drop(page); }
            else { let chunk = self.chunks.pop().unwrap(); receipt.released_bytes = chunk.capacity() * size_of::<Vec<IconSvgProjectedSectionFace>>(); drop(chunk); }
        } else { let chunks = std::mem::take(&mut self.chunks); receipt.released_bytes = chunks.capacity() * size_of::<Vec<Vec<IconSvgProjectedSectionFace>>>(); drop(chunks); }
        Ok(false)
    }
}

pub(super) fn verify(paths: &IconSvgContourPaths<'_, '_>, triangle: IconSvgSectionSurfaceTriangle) -> Result<(), String> {
    match triangle.origin {
        IconSvgSectionSurfaceOrigin::Kept { piece, crossed, provenance } => {
            if paths.pieces().get(piece) != Some(&IconSvgSectionPiece::Kept { points: triangle.points, crossed, provenance }) { return Err("icon SVG projected section piece provenance did not match".into()) }
        }
        IconSvgSectionSurfaceOrigin::Cap { body, path, vertices } => {
            let contour = paths.path(path).ok_or("icon SVG projected cap path was missing")?;
            if !contour.closed || contour.body != body || vertices[0] != 0 || vertices[1] == 0 || vertices[1].checked_add(1) != Some(vertices[2]) || vertices[2] >= contour.edges { return Err("icon SVG projected cap identity was invalid".into()) }
            for i in 0..3 { if paths.edge(path, vertices[i]).ok_or("icon SVG projected cap vertex was missing")?.points[0] != triangle.points[i] { return Err("icon SVG projected cap vertex did not match its path".into()) } }
        }
    }
    Ok(())
}

fn clipped(view: &DrawingView, triangle: IconSvgSectionSurfaceTriangle) -> Result<Option<IconSvgProjectedSectionFace>, String> {
    let mut input = [[0.0; 4]; CORNERS]; let mut count = 3;
    for (slot, point) in input.iter_mut().zip(triangle.points) {
        *slot = view.clip(point);
        if slot.iter().any(|value| !value.is_finite()) { return Err("icon SVG section clip coordinate was not finite".into()) }
    }
    for plane in 0..6 {
        let mut output = [[0.0; 4]; CORNERS]; let mut used = 0;
        for index in 0..count {
            let a = input[index]; let b = input[(index + 1) % count];
            let distance = |p: [f64; 4]| if plane % 2 == 0 { p[3] + p[plane / 2] } else { p[3] - p[plane / 2] };
            let (da, db) = (distance(a), distance(b));
            if !da.is_finite() || !db.is_finite() { return Err("icon SVG section clip distance was not finite".into()) }
            if da >= 0.0 { if used == CORNERS { return Err("icon SVG section clipped face exceeded its corner budget".into()) } output[used] = a; used += 1; }
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                if used == CORNERS { return Err("icon SVG section clipped face exceeded its corner budget".into()) }
                let t = da / (da - db); output[used] = std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * t); used += 1;
            }
        }
        input = output; count = used;
        if count == 0 { return Ok(None) }
    }
    if count < 3 { return Ok(None) }
    let mut points = [[0.0; 3]; CORNERS];
    for i in 0..count { points[i] = view.screen(input[i]); if points[i].iter().any(|value| !value.is_finite()) { return Err("icon SVG projected section face was not finite".into()) } }
    Ok(Some(IconSvgProjectedSectionFace { points, count, origin: triangle.origin }))
}

/// 🗂️ Projected section pages borrowing the exact graph and its provenance inventory.
pub struct IconSvgProjectedSectionFaces<'a, 'pieces, 'model> { paths: &'a IconSvgContourPaths<'pieces, 'model>, pages: Pages, closing: bool }
impl<'a, 'pieces, 'model> IconSvgProjectedSectionFaces<'a, 'pieces, 'model> {
    /// 🪢️ The graph that resolves generated cap entities and source occurrences.
    pub fn paths(&self) -> &'a IconSvgContourPaths<'pieces, 'model> { self.paths }
    /// 🔢️ The number of retained projected faces.
    pub fn len(&self) -> usize { self.pages.len }
    /// 🫙️ Whether this owner contains no projected faces.
    pub fn is_empty(&self) -> bool { self.pages.len == 0 }
    /// 🔎️ Borrows one projected face while open.
    pub fn get(&self, index: usize) -> Option<&IconSvgProjectedSectionFace> { if self.closing { None } else { self.pages.get(index) } }
    /// 📏️ Quotes the next page or index retirement.
    pub fn retirement_demand(&self) -> RetirementDemand { self.pages.retirement_demand() }
    /// 🛑️ Stops reads and selects retirement.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🧹️ Retires one funded output allocation.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), String> {
        if !self.closing { return Err("icon SVG projected section close was not started".into()) }
        let mut receipt = Default::default(); let done = self.pages.retire(effect, &mut receipt)?; Ok((done, receipt))
    }
    /// ✅️ Whether closing has retired all output allocations.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.pages.empty() }
}

/// 📐️ Transactionally projects the funded section surface into its own retained pages.
pub struct IconSvgFundedSectionProjection<'a, 'pieces, 'model> {
    paths: &'a IconSvgContourPaths<'pieces, 'model>, surface: IconSvgFundedSectionSurface<'a, 'pieces, 'model>, view: DrawingView,
    pages: Pages, input: Option<IconSvgSectionSurfaceTriangle>, face: Option<IconSvgProjectedSectionFace>, receipt: RetainedCloneProgress, complete: bool, closing: bool,
}
impl<'a, 'pieces, 'model> IconSvgFundedSectionProjection<'a, 'pieces, 'model> {
    /// 🎫️ Binds matching assembly settings, section graph, and fitted drawing camera.
    pub fn new(paths: &'a IconSvgContourPaths<'pieces, 'model>, request_json: &str) -> Result<Self, String> {
        let model = paths.pieces().model(); let validated = super::validate_request(request_json)?;
        if validated.format != super::IconExportFormat::Svg || validated.request.sources.as_deref().is_none_or(|sources| sources != model.sources.as_slice()) { return Err("icon SVG section projection model does not match its request".into()) }
        let origin = model.origin.ok_or("icon SVG section projection needs a merged model origin")?;
        let limit = paths.pieces().len().checked_add(paths.occurrence_count()).filter(|limit| *limit <= MAX_FACES).ok_or("icon SVG section projection extent exceeded")?;
        let bounds = (model.bounds.0.map(f64::from), model.bounds.1.map(f64::from));
        let world = (std::array::from_fn(|axis| bounds.0[axis] + origin[axis]), std::array::from_fn(|axis| bounds.1[axis] + origin[axis]));
        let camera = icon_render_fitted_pose(&validated.request, Some(world));
        let view = DrawingView::new(&validated.request, &camera, validated.dimensions, Some(origin));
        Ok(Self { paths, surface: IconSvgFundedSectionSurface::new(paths), view, pages: Pages::new(limit), input: None, face: None, receipt: Default::default(), complete: false, closing: false })
    }
    /// 📊️ Reports the underlying section surface traversal progress.
    pub fn progress(&self) -> (usize, usize, usize, usize, Option<(u8, usize, usize, usize, usize)>) { self.surface.progress() }
    /// 📏️ Quotes one section read, clipping, page allocation, append, or retirement.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG section projection receipt must be collected".into()) }
        if self.closing { return Ok(self.pages.retirement_demand()) }
        if self.complete { return Ok(Default::default()) }
        if self.face.is_some() { return self.pages.demand() }
        if self.input.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<IconSvgProjectedSectionFace>() + size_of::<IconSvgSectionSurfaceTriangle>() + 3 * size_of::<super::IconSvgContourEdge>() + size_of::<super::IconSvgContourPath>() + size_of::<IconSvgSectionPiece>(), depth: 1, ..Default::default() }) }
        let mut demand = self.surface.demand()?;
        if demand.depth > 0 { demand.copy_bytes += size_of::<IconSvgSectionSurfaceTriangle>(); }
        Ok(demand)
    }
    /// 🧾️ Transfers the last projection receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }
    /// 👣️ Advances one admitted operation. Errors require cancellation and retirement; no partial owner can be finished.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.closing { return Err("icon SVG section projection is closing".into()) }
        let demand = self.demand()?;
        if self.complete { return Ok(true) }
        if self.face.is_some() {
            if !self.pages.prepare(effect, &mut self.receipt)? { return Ok(false) }
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
            self.pages.push(self.face.expect("section projected face"))?; self.face = None;
            self.receipt.copied_items = 1; self.receipt.copied_bytes = size_of::<IconSvgProjectedSectionFace>(); return Ok(false);
        }
        if let Some(input) = self.input {
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
            self.receipt.copied_items = 1; self.receipt.copied_bytes = demand.copy_bytes;
            verify(self.paths, input)?; self.face = clipped(&self.view, input)?; self.input = None; return Ok(false);
        }
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(false) }
        let result = self.surface.step(effect); self.receipt = self.surface.take_receipt();
        match result? {
            IconSvgSectionSurfaceRead::Working => {},
            IconSvgSectionSurfaceRead::Triangle(input) => { self.receipt.copied_bytes += size_of::<IconSvgSectionSurfaceTriangle>(); self.input = Some(input); },
            IconSvgSectionSurfaceRead::Done => self.complete = true,
            IconSvgSectionSurfaceRead::Cancelled => return Err("icon SVG section surface was cancelled".into()),
        }
        Ok(self.complete)
    }
    /// 📤️ Takes complete projected pages only after all caps and pieces were validated.
    #[expect(clippy::result_large_err, reason = "Unfinished work retains its projected pages for funded retirement.")]
    pub fn finish(mut self) -> Result<IconSvgProjectedSectionFaces<'a, 'pieces, 'model>, Self> {
        if self.closing || !self.complete || self.receipt != Default::default() || self.input.is_some() || self.face.is_some() { return Err(self) }
        Ok(IconSvgProjectedSectionFaces { paths: self.paths, pages: std::mem::take(&mut self.pages), closing: false })
    }
    /// 🛑️ Cancels traversal and selects incremental retirement.
    pub fn begin_close(&mut self) { self.closing = true; self.surface.cancel(); }
    /// 🧹️ Retires one pending value or output allocation.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.closing { return Err("icon SVG section projection close was not started".into()) }
        if self.receipt != Default::default() { return Err("icon SVG section projection receipt must be collected".into()) }
        if self.input.take().is_some() || self.face.take().is_some() { return Ok(false) }
        self.pages.retire(effect, &mut self.receipt)
    }
    /// ✅️ Whether cancellation retired all staged output.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.input.is_none() && self.face.is_none() && self.pages.empty() && self.receipt == Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_renderer_projected_linework::frustum::clip_polygon_precise;

    #[test]
    fn section_face_clipping_preserves_generated_entity_and_matches_reference() {
        let request = serde_json::json!({"sources":[],"format":"svg","width":256,"height":256,"camera":{"position":[0,-10,0],"target":[0,0,0],"up":[0,0,1],"fov":50,"zoom":1,"projection":"perspective"}}).to_string();
        let validated = super::super::validate_request(&request).unwrap();
        let camera = icon_render_fitted_pose(&validated.request, None);
        let view = DrawingView::new(&validated.request, &camera, validated.dimensions, Some([0.0; 3]));
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🎥️projection/🔣️.json")).unwrap();
        let points: [[f64; 3]; 3] = serde_json::from_value(fixture["perspective"]["points"].clone()).unwrap();
        let expected: [[f64; 3]; 3] = serde_json::from_value(fixture["perspective"]["screen"].clone()).unwrap();
        let origin = IconSvgSectionSurfaceOrigin::Cap { body: 9, path: 3, vertices: [0,1,2] };
        let face = clipped(&view, IconSvgSectionSurfaceTriangle { points, origin }).unwrap().unwrap();
        assert_eq!(face.origin, origin); assert_eq!(face.points().len(), 3);
        for (actual, expected) in face.points().iter().zip(expected) { for axis in 0..3 { assert!((actual[axis] - expected[axis]).abs() < 1e-9); } }
        let crossing = [[-8.0,0.0,0.0],[1.0,0.0,-1.0],[1.0,0.0,1.0]];
        let reference = clip_polygon_precise(&crossing.map(|point| view.clip(point)));
        let face = clipped(&view, IconSvgSectionSurfaceTriangle { points: crossing, origin }).unwrap().unwrap();
        assert_eq!(face.points().len(), reference.len());
        for (actual, clip) in face.points().iter().zip(reference) { let expected = view.screen(clip); for axis in 0..3 { assert!((actual[axis]-expected[axis]).abs() < 1e-10); } }
        assert!(PAGE * size_of::<IconSvgProjectedSectionFace>() <= 16_384);
        assert!(MAX_FACES.div_ceil(PAGE).div_ceil(CHUNK) * size_of::<Vec<Vec<IconSvgProjectedSectionFace>>>() <= 16_384);
    }
}
