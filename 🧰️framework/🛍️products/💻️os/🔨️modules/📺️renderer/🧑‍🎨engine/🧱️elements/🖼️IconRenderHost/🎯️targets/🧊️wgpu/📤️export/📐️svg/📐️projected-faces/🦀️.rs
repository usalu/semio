//! 📐️ Bounded, caller-funded clipping and projection of merged assembly faces.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::{IconSvgProjectionCursor, IconSvgProjectionRead, IconSvgProjectionTriangle, IconSvgModel};
use super::request::icon_render_fitted_pose;
use super::view::DrawingView;

const CORNERS: usize = 12;
const PAGE: usize = 32;
const CHUNK: usize = 128;

/// 🔺️ One frustum-clipped polygon in centred pixels, retaining its original identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgProjectedFace {
    points: [[f64; 3]; CORNERS],
    count: usize,
    pub tint: [f32; 4],
    pub primitive: u32,
    pub source: usize,
    pub material_source: usize,
    pub source_face: usize,
    pub model_face: usize,
}

impl IconSvgProjectedFace {
    /// 📍️ The bounded ring of centred pixel coordinates and normalized depth.
    pub fn points(&self) -> &[[f64; 3]] { &self.points[..self.count] }
}

#[derive(Default)]
struct Pages {
    chunks: Vec<Vec<Vec<IconSvgProjectedFace>>>,
    len: usize,
    limit: usize,
    initialized: bool,
    failed: bool,
}

impl Pages {
    fn new(limit: usize) -> Self { Self { limit, ..Default::default() } }
    fn get(&self, index: usize) -> Option<&IconSvgProjectedFace> {
        let page = index / PAGE;
        self.chunks.get(page / CHUNK)?.get(page % CHUNK)?.get(index % PAGE)
    }
    fn demand(&self) -> Result<RetirementDemand, String> {
        if self.failed { return Err("icon SVG projected face allocation failed; close the work".into()) }
        if self.len >= self.limit { return Err("icon SVG projected face count exceeded its source".into()) }
        let capacity_bytes = if !self.initialized {
            self.limit.div_ceil(PAGE).div_ceil(CHUNK) * size_of::<Vec<Vec<IconSvgProjectedFace>>>()
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            CHUNK * size_of::<Vec<IconSvgProjectedFace>>()
        } else if self.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|page| page.len() == PAGE) {
            PAGE * size_of::<IconSvgProjectedFace>()
        } else { 0 };
        Ok(RetirementDemand { capacity_bytes, copy_bytes: if capacity_bytes == 0 { size_of::<IconSvgProjectedFace>() } else { 0 }, depth: 1, ..Default::default() })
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
            (self.chunks.capacity() * size_of::<Vec<Vec<IconSvgProjectedFace>>>(), result.is_ok())
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            if self.chunks.len() == self.chunks.capacity() { self.failed = true; return Err("icon SVG projected face index was exceeded".into()) }
            let mut chunk = Vec::new();
            let result = chunk.try_reserve_exact(CHUNK);
            let actual = chunk.capacity() * size_of::<Vec<IconSvgProjectedFace>>();
            self.chunks.push(chunk);
            (actual, result.is_ok())
        } else {
            let mut page = Vec::new();
            let result = page.try_reserve_exact(PAGE);
            let actual = page.capacity() * size_of::<IconSvgProjectedFace>();
            self.chunks.last_mut().expect("projected face chunk").push(page);
            (actual, result.is_ok())
        };
        *effect.actual() = Some(actual);
        receipt.retained_capacity_bytes = actual;
        if !okay || actual != demand.capacity_bytes { self.failed = true; return Err("icon SVG projected face allocation refused or differed from its quote".into()) }
        Ok(false)
    }
    fn push(&mut self, face: IconSvgProjectedFace) -> Result<(), String> {
        if self.failed || self.len >= self.limit { return Err("icon SVG projected face count exceeded its source".into()) }
        let page = self.chunks.last_mut().and_then(|chunk| chunk.last_mut()).ok_or("icon SVG projected face page was not admitted")?;
        if page.len() == page.capacity() { return Err("icon SVG projected face page was not admitted".into()) }
        page.push(face);
        self.len += 1;
        Ok(())
    }
    fn retirement_demand(&self) -> RetirementDemand {
        let bytes = if let Some(chunk) = self.chunks.last() {
            chunk.last().map_or(chunk.capacity() * size_of::<Vec<IconSvgProjectedFace>>(), |page| page.capacity() * size_of::<IconSvgProjectedFace>())
        } else { self.chunks.capacity() * size_of::<Vec<Vec<IconSvgProjectedFace>>>() };
        RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() }
    }
    fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        if self.chunks.is_empty() && self.chunks.capacity() == 0 { return Ok(true) }
        let demand = self.retirement_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        if let Some(chunk) = self.chunks.last_mut() {
            if let Some(page) = chunk.pop() {
                self.len -= page.len();
                receipt.released_bytes = page.capacity() * size_of::<IconSvgProjectedFace>();
                drop(page);
            } else {
                let chunk = self.chunks.pop().unwrap();
                receipt.released_bytes = chunk.capacity() * size_of::<Vec<IconSvgProjectedFace>>();
                drop(chunk);
            }
        } else {
            let chunks = std::mem::take(&mut self.chunks);
            receipt.released_bytes = chunks.capacity() * size_of::<Vec<Vec<IconSvgProjectedFace>>>();
            drop(chunks);
        }
        Ok(false)
    }
}

fn clipped(view: &DrawingView, triangle: IconSvgProjectionTriangle) -> Result<Option<IconSvgProjectedFace>, String> {
    let mut input = [[0.0; 4]; CORNERS];
    let mut count = 3;
    for (slot, point) in input.iter_mut().zip(triangle.points) {
        *slot = view.clip_single(point);
        if slot.iter().any(|value| !value.is_finite()) { return Err("icon SVG clip coordinate was not finite".into()) }
    }
    for plane in 0..6 {
        let mut output = [[0.0; 4]; CORNERS];
        let mut used = 0;
        for index in 0..count {
            let a = input[index];
            let b = input[(index + 1) % count];
            let distance = |p: [f64; 4]| if plane % 2 == 0 { p[3] + p[plane / 2] } else { p[3] - p[plane / 2] };
            let (da, db) = (distance(a), distance(b));
            if !da.is_finite() || !db.is_finite() { return Err("icon SVG clip distance was not finite".into()) }
            if da >= 0.0 {
                if used == CORNERS { return Err("icon SVG clipped face exceeded its corner budget".into()) }
                output[used] = a; used += 1;
            }
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                if used == CORNERS { return Err("icon SVG clipped face exceeded its corner budget".into()) }
                let t = da / (da - db);
                output[used] = std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * t);
                used += 1;
            }
        }
        input = output;
        count = used;
        if count == 0 { return Ok(None) }
    }
    if count < 3 { return Ok(None) }
    let mut points = [[0.0; 3]; CORNERS];
    for index in 0..count {
        points[index] = view.screen(input[index]);
        if points[index].iter().any(|value| !value.is_finite()) { return Err("icon SVG projected face was not finite".into()) }
    }
    Ok(Some(IconSvgProjectedFace { points, count, tint: triangle.tint, primitive: triangle.primitive, source: triangle.source, material_source: triangle.material_source, source_face: triangle.source_face, model_face: triangle.model_face }))
}

/// 🗂️ Projected face pages that keep their source model immutably borrowed.
pub struct IconSvgProjectedFaces<'a> { model: &'a IconSvgModel, pages: Pages, closing: bool }

impl<'a> IconSvgProjectedFaces<'a> {
    pub(super) fn is_open(&self) -> bool { !self.closing }
    /// 🗿️ The exact model whose source and primitive identities the faces reference.
    pub fn model(&self) -> &'a IconSvgModel { self.model }
    /// 🔢️ The number of projected faces still available.
    pub fn len(&self) -> usize { self.pages.len }
    /// 🫙️ Whether this owner currently contains no projected faces.
    pub fn is_empty(&self) -> bool { self.pages.len == 0 }
    /// 🔎️ Borrows one projected face while the owner is open.
    pub fn get(&self, index: usize) -> Option<&IconSvgProjectedFace> { if self.closing { None } else { self.pages.get(index) } }
    /// 📏️ Quotes the next page or index retirement.
    pub fn retirement_demand(&self) -> RetirementDemand { self.pages.retirement_demand() }
    /// 🛑️ Stops reads and starts retirement.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🧹️ Retires one funded allocation and returns its receipt.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), String> {
        if !self.closing { return Err("icon SVG projected faces close was not started".into()) }
        let mut receipt = Default::default();
        let done = self.pages.retire(effect, &mut receipt)?;
        Ok((done, receipt))
    }
}

/// 📐️ One bounded clipping/projection pass over a funded merged model.
pub struct IconSvgFundedProjection<'a> {
    model: &'a IconSvgModel,
    cursor: IconSvgProjectionCursor<'a>,
    view: DrawingView,
    pages: Pages,
    input: Option<IconSvgProjectionTriangle>,
    face: Option<IconSvgProjectedFace>,
    receipt: RetainedCloneProgress,
    complete: bool,
    closing: bool,
}

impl<'a> IconSvgFundedProjection<'a> {
    /// 🎫️ Binds matching assembly settings and constructs the same fitted drawing camera.
    pub fn new(model: &'a IconSvgModel, request_json: &str) -> Result<Self, String> {
        let cursor = IconSvgProjectionCursor::new(model)?;
        let validated = super::validate_request(request_json)?;
        if validated.format != super::IconExportFormat::Svg || validated.request.sources.as_deref().is_none_or(|sources| sources != model.sources.as_slice()) {
            return Err("icon SVG projection model does not match its request".into());
        }
        let origin = model.origin.expect("merged origin");
        let bounds = (model.bounds.0.map(f64::from), model.bounds.1.map(f64::from));
        let world = (std::array::from_fn(|axis| bounds.0[axis] + origin[axis]), std::array::from_fn(|axis| bounds.1[axis] + origin[axis]));
        let camera = icon_render_fitted_pose(&validated.request, Some(world));
        let view = DrawingView::new(&validated.request, &camera, validated.dimensions, Some(origin));
        Ok(Self { model, cursor, view, pages: Pages::new(model.triangle_count()), input: None, face: None, receipt: Default::default(), complete: false, closing: false })
    }
    /// 📊️ Reports visited and total source triangles.
    pub fn progress(&self) -> (usize, usize) { self.cursor.progress() }
    /// 📏️ Quotes one read, clip, output allocation, append, or retirement turn.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG projection receipt must be collected".into()) }
        if self.closing { return Ok(self.pages.retirement_demand()) }
        if self.complete { return Ok(Default::default()) }
        if self.face.is_some() { return self.pages.demand() }
        if self.input.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<IconSvgProjectedFace>(), depth: 1, ..Default::default() }) }
        self.cursor.demand()
    }
    /// 🧾️ Transfers the last bounded projection receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }
    /// 👣️ Advances one admitted operation; true when all projected faces can be taken.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.closing { return Err("icon SVG projection is closing".into()) }
        let demand = self.demand()?;
        if self.complete { return Ok(true) }
        if self.face.is_some() {
            if !self.pages.prepare(effect, &mut self.receipt)? { return Ok(false) }
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
            self.pages.push(self.face.expect("pending projected face"))?;
            self.face = None;
            self.receipt.copied_items = 1;
            self.receipt.copied_bytes = size_of::<IconSvgProjectedFace>();
            return Ok(false);
        }
        if self.input.is_some() {
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
            let face = clipped(&self.view, self.input.expect("pending source triangle"))?;
            self.input = None;
            self.face = face;
            self.receipt.copied_items = 1;
            self.receipt.copied_bytes = if face.is_some() { size_of::<IconSvgProjectedFace>() } else { 0 };
            return Ok(false);
        }
        let result = self.cursor.step(effect);
        self.receipt = self.cursor.take_receipt();
        match result? {
            IconSvgProjectionRead::Triangle(input) => self.input = Some(input),
            IconSvgProjectionRead::Done => self.complete = true,
            IconSvgProjectionRead::Working => {},
            IconSvgProjectionRead::Cancelled => return Err("icon SVG projection reader was cancelled".into()),
        }
        Ok(self.complete)
    }
    /// 📤️ Takes complete projected pages, retaining the exact source model borrow.
    #[expect(clippy::result_large_err, reason = "Unfinished work retains its projected pages for funded retirement.")]
    pub fn finish(mut self) -> Result<IconSvgProjectedFaces<'a>, Self> {
        if self.closing || !self.complete || self.receipt != Default::default() || self.input.is_some() || self.face.is_some() { return Err(self) }
        Ok(IconSvgProjectedFaces { model: self.model, pages: std::mem::take(&mut self.pages), closing: false })
    }
    /// 🛑️ Stops projection and selects retirement demands.
    pub fn begin_close(&mut self) { self.closing = true; self.cursor.cancel(); }
    /// 🧹️ Cancels and retires one funded output allocation.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.closing { return Err("icon SVG projection close was not started".into()) }
        if self.receipt != Default::default() { return Err("icon SVG projection receipt must be collected".into()) }
        if self.input.take().is_some() || self.face.take().is_some() { return Ok(false) }
        self.pages.retire(effect, &mut self.receipt)
    }
    /// ✅️ Whether cancelled projection has retired its staged owners.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.input.is_none() && self.face.is_none() && self.pages.chunks.is_empty() && self.pages.chunks.capacity() == 0 && self.receipt == Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_renderer_projected_linework::frustum::clip_polygon_precise;

    #[test]
    fn bounded_clipping_matches_the_existing_frustum_for_crossing_faces() {
        let request = serde_json::json!({"sources":[],"format":"svg","width":256,"height":256,"camera":{"position":[0,-10,0],"target":[0,0,0],"up":[0,0,1],"fov":50,"zoom":1,"projection":"perspective"}}).to_string();
        let validated = super::super::validate_request(&request).unwrap();
        let camera = icon_render_fitted_pose(&validated.request, None);
        let view = DrawingView::new(&validated.request, &camera, validated.dimensions, Some([0.0; 3]));
        let samples = [
            [[-8.0,0.0,0.0],[1.0,0.0,-1.0],[1.0,0.0,1.0]],
            [[-1.0,-9.95,0.0],[1.0,0.0,-1.0],[0.0,0.0,1.0]],
            [[100.0,0.0,0.0],[101.0,0.0,1.0],[101.0,0.0,-1.0]],
        ];
        assert!(PAGE * size_of::<IconSvgProjectedFace>() <= 16_384);
        let invalid = IconSvgProjectionTriangle { points: [[f32::NAN,0.0,0.0];3], tint: [1.0;4], primitive: 0, source: 0, material_source: 0, source_face: 0, model_face: 0 };
        assert!(clipped(&view, invalid).is_err());
        for points in samples {
            let input = IconSvgProjectionTriangle { points, tint: [1.0; 4], primitive: 4, source: 2, material_source: 5, source_face: 3, model_face: 7 };
            let reference = clip_polygon_precise(&points.map(|point| view.clip_single(point)));
            let face = clipped(&view, input).unwrap();
            if reference.len() < 3 { assert!(face.is_none()); continue }
            let face = face.unwrap();
            assert_eq!(face.points().len(), reference.len());
            assert_eq!((face.source, face.material_source, face.source_face, face.model_face, face.primitive), (2, 5, 3, 7, 4));
            for (actual, clip) in face.points().iter().zip(reference) {
                let expected = view.screen(clip);
                for axis in 0..3 { assert!((actual[axis] - expected[axis]).abs() < 1e-10); }
            }
        }
    }
}
