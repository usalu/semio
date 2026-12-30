//! 🔺️ Bounded, caller-funded convex section-cap traversal.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::IconSvgContourPaths;

/// 🔺️ A cap triangle and its originating contour, with fan vertex indices in path order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgCapTriangle { pub points: [[f64; 3]; 3], pub body: u64, pub path: usize, pub vertices: [usize; 3] }

/// 👣️ A bounded cap traversal result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSvgCapRead { Working, Triangle(IconSvgCapTriangle), Done, Cancelled }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bodies, Validate, Emit, Done }

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { std::array::from_fn(|i| a[i] - b[i]) }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { (0..3).map(|i| a[i]*b[i]).sum() }
fn length(a: [f64; 3]) -> f64 { a[0].hypot(a[1]).hypot(a[2]) }

/// 📖️ Validates one loop before emitting its convex fan, without allocating or changing the graph.
pub struct IconSvgFundedCap<'a, 'pieces, 'model> {
    paths: &'a IconSvgContourPaths<'pieces, 'model>, path: usize, body: u64, count: usize,
    origin: [f64; 3], normal: [f64; 3], tolerance: f64, phase: Phase,
    scan: usize, edge: usize, vertex: usize, fan: usize, cancelled: bool, receipt: RetainedCloneProgress,
}

impl<'a, 'pieces, 'model> IconSvgFundedCap<'a, 'pieces, 'model> {
    /// 🎫️ Selects one closed loop; open chains remain available on the borrowed graph.
    pub fn new(paths: &'a IconSvgContourPaths<'pieces, 'model>, path: usize) -> Result<Self, String> {
        let selected = paths.path(path).ok_or("icon SVG cap path was missing")?;
        if !selected.closed || selected.edges < 3 { return Err("icon SVG caps require a closed contour".into()) }
        let point = |i| paths.edge(path, i).map(|edge| edge.points[0]).ok_or("icon SVG cap edge was missing");
        let origin = point(0)?; let a = sub(point(1)?, origin); let b = sub(point(2)?, origin);
        let n = cross(a, b); let magnitude = length(n); let tolerance = paths.pieces().tolerance() * 4.0;
        if !magnitude.is_finite() || !tolerance.is_finite() || tolerance <= 0.0 || magnitude <= tolerance * tolerance { return Err("icon SVG cap initial vertices were degenerate".into()) }
        let normal = n.map(|value| value / magnitude);
        Ok(Self { paths, path, body: selected.body, count: selected.edges, origin, normal, tolerance, phase: Phase::Bodies, scan: 0, edge: 0, vertex: 0, fan: 1, cancelled: false, receipt: Default::default() })
    }
    /// 📊️ Reports the phase, path scan, edge and vertex validation cursors and loop size.
    pub fn progress(&self) -> (u8, usize, usize, usize, usize) { (self.phase as u8, self.scan, self.edge, self.vertex, self.count) }
    /// 📏️ Quotes the next bounded validation or triangle-copy turn.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG cap receipt must be collected".into()) }
        if self.cancelled || self.phase == Phase::Done { return Ok(Default::default()) }
        Ok(RetirementDemand { copy_bytes: 512.max(size_of::<IconSvgCapTriangle>()), depth: 1, ..Default::default() })
    }
    /// 🧾️ Transfers the last receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }
    /// 🛑️ Cancels without altering the borrowed paths.
    pub fn cancel(&mut self) { self.cancelled = true; }
    /// 👣️ Checks one path or edge-vertex pair, or emits one triangle.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<IconSvgCapRead, String> {
        let demand = self.demand()?;
        if self.cancelled { return Ok(IconSvgCapRead::Cancelled) }
        if self.phase == Phase::Done { return Ok(IconSvgCapRead::Done) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(IconSvgCapRead::Working) }
        self.receipt.copied_items = 1;
        self.receipt.copied_bytes = match self.phase { Phase::Bodies => size_of::<super::IconSvgContourPath>(), Phase::Validate | Phase::Emit => 3 * size_of::<super::IconSvgContourEdge>() + size_of::<IconSvgCapTriangle>(), Phase::Done => 0 };
        match self.phase {
            Phase::Bodies => {
                if self.scan == self.paths.len() { self.phase = Phase::Validate; }
                else {
                    let other = self.paths.path(self.scan).ok_or("icon SVG cap path was missing")?;
                    if self.scan != self.path && other.body == self.body { return Err("icon SVG caps do not yet support additional paths or holes in one body".into()) }
                    self.scan += 1;
                }
            }
            Phase::Validate => {
                if self.edge == self.count { self.phase = Phase::Emit; }
                else {
                    let edge = self.paths.edge(self.path, self.edge).ok_or("icon SVG cap edge was missing")?;
                    let next = (self.edge + 1) % self.count;
                    let expected = self.paths.edge(self.path, next).ok_or("icon SVG cap edge was missing")?.points[0];
                    if edge.points[1] != expected { return Err("icon SVG cap path was disconnected".into()) }
                    let point = self.paths.edge(self.path, self.vertex).ok_or("icon SVG cap vertex was missing")?.points[0];
                    let direction = sub(edge.points[1], edge.points[0]);
                    let span = length(direction);
                    let offset = sub(point, edge.points[0]);
                    let plane = dot(sub(point, self.origin), self.normal);
                    let side = dot(cross(direction, offset), self.normal);
                    if !span.is_finite() || span <= self.tolerance || !plane.is_finite() || plane.abs() > self.tolerance || !side.is_finite() { return Err("icon SVG cap contour was degenerate or nonplanar".into()) }
                    if self.vertex != self.edge && self.vertex != next && side <= self.tolerance * span { return Err("icon SVG cap contour is not strictly convex and simple".into()) }
                    self.vertex += 1;
                    if self.vertex == self.count { self.vertex = 0; self.edge += 1; }
                }
            }
            Phase::Emit => {
                if self.fan + 1 == self.count { self.phase = Phase::Done; }
                else {
                    let vertices = [0, self.fan, self.fan + 1];
                    let mut points = [[0.0; 3]; 3];
                    for i in 0..3 { points[i] = self.paths.edge(self.path, vertices[i]).ok_or("icon SVG cap vertex was missing")?.points[0]; }
                    self.fan += 1;
                    return Ok(IconSvgCapRead::Triangle(IconSvgCapTriangle { points, body: self.body, path: self.path, vertices }));
                }
            }
            Phase::Done => unreachable!(),
        }
        Ok(IconSvgCapRead::Working)
    }
}

/// 🏷️ Exact retained-face provenance or a generated cap's contour identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSvgSectionSurfaceOrigin {
    Kept { piece: usize, crossed: bool, provenance: super::IconSvgSectionProvenance },
    Cap { body: u64, path: usize, vertices: [usize; 3] },
}

/// 🔺️ A section surface triangle with its original or generated identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgSectionSurfaceTriangle { pub points: [[f64; 3]; 3], pub origin: IconSvgSectionSurfaceOrigin }

/// 👣️ A bounded section-surface traversal result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSvgSectionSurfaceRead { Working, Triangle(IconSvgSectionSurfaceTriangle), Done, Cancelled }

/// 🧩️ Streams kept triangles and validated caps while retaining the complete contour graph.
pub struct IconSvgFundedSectionSurface<'a, 'pieces, 'model> {
    paths: &'a IconSvgContourPaths<'pieces, 'model>, piece: usize, path: usize,
    cap: Option<IconSvgFundedCap<'a, 'pieces, 'model>>, cancelled: bool, receipt: RetainedCloneProgress,
}

impl<'a, 'pieces, 'model> IconSvgFundedSectionSurface<'a, 'pieces, 'model> {
    /// 🎫️ Binds the graph and its exact section pieces without transferring or flattening them.
    pub fn new(paths: &'a IconSvgContourPaths<'pieces, 'model>) -> Self {
        Self { paths, piece: 0, path: 0, cap: None, cancelled: false, receipt: Default::default() }
    }
    /// 🪢️ Borrows the graph used to resolve cap vertices, edges and all source occurrences.
    pub fn paths(&self) -> &'a IconSvgContourPaths<'pieces, 'model> { self.paths }
    /// 📊️ Reports piece and path cursors together with the active cap validation progress.
    pub fn progress(&self) -> (usize, usize, usize, usize, Option<(u8, usize, usize, usize, usize)>) { (self.piece, self.paths.pieces().len(), self.path, self.paths.len(), self.cap.as_ref().map(IconSvgFundedCap::progress)) }
    /// 📏️ Quotes the next piece, path, or delegated cap turn.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG section surface receipt must be collected".into()) }
        if self.cancelled || self.piece == self.paths.pieces().len() && self.path == self.paths.len() && self.cap.is_none() { return Ok(Default::default()) }
        if let Some(cap) = &self.cap { let mut demand = cap.demand()?; if cap.phase != Phase::Done { demand.copy_bytes += size_of::<IconSvgSectionSurfaceTriangle>(); } return Ok(demand) }
        Ok(RetirementDemand { copy_bytes: 512.max(size_of::<IconSvgSectionSurfaceTriangle>()), depth: 1, ..Default::default() })
    }
    /// 🧾️ Transfers the last section or cap receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }
    /// 🛑️ Cancels traversal without altering the borrowed section or paths.
    pub fn cancel(&mut self) { self.cancelled = true; if let Some(cap) = &mut self.cap { cap.cancel(); } }
    /// 👣️ Reads one kept triangle or advances one validated cap turn. A later error invalidates the whole stream.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<IconSvgSectionSurfaceRead, String> {
        let demand = self.demand()?;
        if self.cancelled { return Ok(IconSvgSectionSurfaceRead::Cancelled) }
        if let Some(cap) = &mut self.cap {
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(IconSvgSectionSurfaceRead::Working) }
            let result = cap.step(effect); self.receipt = cap.take_receipt();
            if matches!(&result, Ok(IconSvgCapRead::Triangle(_))) { self.receipt.copied_bytes += size_of::<IconSvgSectionSurfaceTriangle>(); }
            return match result? {
                IconSvgCapRead::Working => Ok(IconSvgSectionSurfaceRead::Working),
                IconSvgCapRead::Triangle(t) => Ok(IconSvgSectionSurfaceRead::Triangle(IconSvgSectionSurfaceTriangle { points: t.points, origin: IconSvgSectionSurfaceOrigin::Cap { body: t.body, path: t.path, vertices: t.vertices } })),
                IconSvgCapRead::Done => { self.cap = None; self.path += 1; Ok(IconSvgSectionSurfaceRead::Working) },
                IconSvgCapRead::Cancelled => Ok(IconSvgSectionSurfaceRead::Cancelled),
            };
        }
        if self.piece == self.paths.pieces().len() && self.path == self.paths.len() { return Ok(IconSvgSectionSurfaceRead::Done) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(IconSvgSectionSurfaceRead::Working) }
        self.receipt.copied_items = 1;
        if self.piece < self.paths.pieces().len() {
            let index = self.piece;
            let piece = *self.paths.pieces().get(index).ok_or("icon SVG section surface piece was missing")?;
            self.piece += 1; self.receipt.copied_bytes = size_of::<super::IconSvgSectionPiece>();
            if let super::IconSvgSectionPiece::Kept { points, crossed, provenance } = piece {
                self.receipt.copied_bytes += size_of::<IconSvgSectionSurfaceTriangle>();
                return Ok(IconSvgSectionSurfaceRead::Triangle(IconSvgSectionSurfaceTriangle { points, origin: IconSvgSectionSurfaceOrigin::Kept { piece: index, crossed, provenance } }));
            }
        } else {
            let path = self.paths.path(self.path).ok_or("icon SVG section surface path was missing")?;
            self.receipt.copied_bytes = size_of::<super::IconSvgContourPath>();
            if path.closed { self.cap = Some(IconSvgFundedCap::new(self.paths, self.path)?); } else { self.path += 1; }
        }
        Ok(IconSvgSectionSurfaceRead::Working)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{IconSvgFundedContourWeld, IconSvgSectionPiece, IconSvgSectionProvenance};
    use super::super::funded_section::fixture_pieces;
    use super::super::model::{IconSvgModel, Triangle};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn shared_cap_cases_preserve_paths_and_refuse_unsupported_loops() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🔺️section-caps/🔣️.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let mut input = Vec::new();
            for ring in case["loops"].as_array().unwrap() {
                let ring = ring.as_array().unwrap();
                for i in 0..ring.len() {
                    let points = [serde_json::from_value(ring[i].clone()).unwrap(), serde_json::from_value(ring[(i+1)%ring.len()].clone()).unwrap()];
                    let face = input.len();
                    input.push(IconSvgSectionPiece::Contour { points, provenance: IconSvgSectionProvenance { tint: [1.0; 4], primitive: 0, source: 0, material_source: face, source_face: face, model_face: face } });
                }
            }
            if let Some(chain) = case["open"].as_array() {
                for pair in chain.windows(2) {
                    let face = input.len();
                    input.push(IconSvgSectionPiece::Contour { points: [serde_json::from_value(pair[0].clone()).unwrap(), serde_json::from_value(pair[1].clone()).unwrap()], provenance: IconSvgSectionProvenance { tint: [1.0; 4], primitive: 0, source: 0, material_source: face, source_face: face, model_face: face } });
                }
            }
            if let Some(kept) = case.get("kept") {
                input.push(IconSvgSectionPiece::Kept { points: serde_json::from_value(kept["points"].clone()).unwrap(), crossed: true, provenance: IconSvgSectionProvenance { tint: [0.5; 4], primitive: kept["primitive"].as_u64().unwrap() as u32, source: kept["source"].as_u64().unwrap() as usize, material_source: kept["materialSource"].as_u64().unwrap() as usize, source_face: kept["sourceFace"].as_u64().unwrap() as usize, model_face: kept["modelFace"].as_u64().unwrap() as usize } });
            }
            let mut model = IconSvgModel::default();
            model.origin = Some([0.0; 3]);
            model.triangles = vec![Triangle { points: [[0.0; 3]; 3], tint: [1.0; 4], primitive: 0 }; input.len()];
            let bodies = vec![1; input.len()];
            let pieces = fixture_pieces(&model, input, fixture["tolerance"].as_f64().unwrap());
            let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1<<27, maximum_capacity_bytes: 1<<27, maximum_release_bytes: 1<<27, maximum_depth: 64 };
            let mut wallet = AuthoringWallet::new(stock, 1<<28);
            let mut weld = IconSvgFundedContourWeld::new(&pieces, &bodies).unwrap();
            loop {
                let d = weld.demand().unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                let done = wallet.run(grant, 1, |effect| weld.step(effect)).unwrap().unwrap().output.unwrap();
                wallet.post(weld.take_receipt()).unwrap();
                if done { break }
            }
            let mut paths = weld.finish().ok().unwrap();
            let selected = (0..paths.len()).find(|&i| paths.path(i).unwrap().closed);
            if let Some(index) = selected {
                let points = [0,1,2].map(|i| paths.edge(index, i).unwrap().points[0]);
                let origin = IconSvgSectionSurfaceOrigin::Cap { body: 1, path: index, vertices: [0,1,2] };
                assert!(super::super::section_projection::verify(&paths, IconSvgSectionSurfaceTriangle { points, origin }).is_ok());
                assert!(super::super::section_projection::verify(&paths, IconSvgSectionSurfaceTriangle { points, origin: IconSvgSectionSurfaceOrigin::Cap { body: 2, path: index, vertices: [0,1,2] } }).is_err());
                let mut forged = points; forged[0][0] += 1.0;
                assert!(super::super::section_projection::verify(&paths, IconSvgSectionSurfaceTriangle { points: forged, origin }).is_err());
                assert!(super::super::section_projection::verify(&paths, IconSvgSectionSurfaceTriangle { points, origin: IconSvgSectionSurfaceOrigin::Cap { body: 1, path: index, vertices: [0,2,1] } }).is_err());
                let mut cap = IconSvgFundedCap::new(&paths, index).unwrap();
                let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                assert_eq!(wallet.run(denied, 1, |effect| cap.step(effect)).unwrap().unwrap().output.unwrap(), IconSvgCapRead::Working);
                assert_eq!(cap.take_receipt(), Default::default());
                let mut area = 0.0; let mut rejected = false; let mut count = 0;
                loop {
                    let d = cap.demand().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: d.depth };
                    let result = wallet.run(grant, 1, |effect| cap.step(effect)).unwrap().unwrap().output;
                    let receipt = cap.take_receipt(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
                    match result {
                        Ok(IconSvgCapRead::Working) => {},
                        Ok(IconSvgCapRead::Triangle(t)) => { assert_eq!(t.path, index); assert_eq!(t.body, 1); area += length(cross(sub(t.points[1],t.points[0]),sub(t.points[2],t.points[0]))) / 2.0; count += 1; },
                        Ok(IconSvgCapRead::Done) => break,
                        Ok(IconSvgCapRead::Cancelled) => panic!("unexpected cancellation"),
                        Err(_) => { rejected = true; break; },
                    }
                }
                assert_eq!(!rejected, case["accepted"].as_bool().unwrap(), "{}", case["name"]);
                if rejected { assert_eq!(count, 0); } else { assert!((area-case["area"].as_f64().unwrap()).abs() < 1e-9); }
                cap.cancel();
                assert_eq!(wallet.run(denied, 1, |effect| cap.step(effect)).unwrap().unwrap().output.unwrap(), IconSvgCapRead::Cancelled);
            } else { assert!(IconSvgFundedCap::new(&paths, 0).is_err()); }
            for i in 0..paths.occurrence_count() { assert_eq!(paths.occurrence(i).unwrap().provenance.material_source, i); }
            let mut surface = IconSvgFundedSectionSurface::new(&paths);
            let mut caps = 0; let mut kept_count = 0; let mut surface_rejected = false;
            let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
            let before = surface.progress();
            assert_eq!(wallet.run(denied, 1, |effect| surface.step(effect)).unwrap().unwrap().output.unwrap(), IconSvgSectionSurfaceRead::Working);
            assert_eq!(surface.progress(), before); assert_eq!(surface.take_receipt(), Default::default());
            loop {
                let d = surface.demand().unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                let result = wallet.run(grant, 1, |effect| surface.step(effect)).unwrap().unwrap().output;
                let receipt = surface.take_receipt(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
                match result {
                    Ok(IconSvgSectionSurfaceRead::Working) => {},
                    Ok(IconSvgSectionSurfaceRead::Triangle(t)) => match t.origin {
                        IconSvgSectionSurfaceOrigin::Kept { piece, crossed, provenance } => {
                            let expected = &case["kept"]; assert!(crossed); assert_eq!(piece, pieces.len()-1);
                            assert_eq!((provenance.source, provenance.material_source, provenance.source_face, provenance.model_face, provenance.primitive), (expected["source"].as_u64().unwrap() as usize, expected["materialSource"].as_u64().unwrap() as usize, expected["sourceFace"].as_u64().unwrap() as usize, expected["modelFace"].as_u64().unwrap() as usize, expected["primitive"].as_u64().unwrap() as u32));
                            assert!((length(cross(sub(t.points[1],t.points[0]),sub(t.points[2],t.points[0]))) / 2.0 - expected["area"].as_f64().unwrap()).abs() < 1e-9); kept_count += 1;
                        },
                        IconSvgSectionSurfaceOrigin::Cap { body, path, vertices } => {
                            assert_eq!(body, 1);
                            for i in 0..3 { assert_eq!(t.points[i], paths.edge(path, vertices[i]).unwrap().points[0]); }
                            let edge = paths.edge(path, 0).unwrap().edge;
                            assert!((0..paths.occurrence_count()).any(|i| paths.occurrence(i).unwrap().edge == Some(edge))); caps += 1;
                        },
                    },
                    Ok(IconSvgSectionSurfaceRead::Done) => break,
                    Ok(IconSvgSectionSurfaceRead::Cancelled) => panic!("unexpected cancellation"),
                    Err(_) => { surface_rejected = true; break; },
                }
            }
            assert_eq!(kept_count, usize::from(case.get("kept").is_some()));
            let unsupported = !case["accepted"].as_bool().unwrap() && !case["loops"].as_array().unwrap().is_empty();
            assert_eq!(surface_rejected, unsupported);
            if unsupported { assert_eq!(caps, 0); } else if selected.is_some() { assert_eq!(caps, paths.path(selected.unwrap()).unwrap().edges - 2); }
            surface.cancel();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
            assert_eq!(wallet.run(grant, 1, |effect| surface.step(effect)).unwrap().unwrap().output.unwrap(), IconSvgSectionSurfaceRead::Cancelled);
            drop(surface);
            let request = serde_json::json!({"sources":[],"format":"svg","width":256,"height":256,"camera":{"position":[0,-10,0],"target":[0,0,0],"up":[0,0,1],"fov":50,"zoom":1,"projection":"perspective"}}).to_string();
            let mut projection = super::super::IconSvgFundedSectionProjection::new(&paths, &request).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
            let before = projection.progress();
            assert!(!wallet.run(grant, 1, |effect| projection.step(effect)).unwrap().unwrap().output.unwrap());
            assert_eq!(projection.progress(), before); assert_eq!(projection.take_receipt(), Default::default());
            let mut failed = false;
            loop {
                let d = projection.demand().unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                let result = wallet.run(grant, 1, |effect| projection.step(effect)).unwrap().unwrap().output;
                let receipt = projection.take_receipt(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
                match result { Ok(true) => break, Ok(false) => {}, Err(_) => { failed = true; break } }
            }
            assert_eq!(failed, unsupported);
            if failed {
                let mut projection = match projection.finish() { Ok(_) => panic!("failed projection finished"), Err(owner) => owner };
                projection.begin_close();
                loop {
                    let d = projection.demand().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                    let done = wallet.run(grant, 1, |effect| projection.close_step(effect)).unwrap().unwrap().output.unwrap(); wallet.post(projection.take_receipt()).unwrap(); if done { break }
                }
                assert!(projection.terminal_is_empty());
            } else {
                let mut projected = projection.finish().ok().unwrap();
                assert_eq!(projected.len(), caps + kept_count);
                for i in 0..projected.len() {
                    let face = projected.get(i).unwrap();
                    match face.origin {
                        IconSvgSectionSurfaceOrigin::Kept { piece, provenance, .. } => { assert_eq!(piece, pieces.len()-1); assert_eq!(provenance.material_source, 7); },
                        IconSvgSectionSurfaceOrigin::Cap { body, path, vertices } => { assert_eq!(body, 1); assert!(paths.path(path).unwrap().closed); assert_eq!(vertices[0], 0); },
                    }
                }
                projected.begin_close();
                loop {
                    let d = projected.retirement_demand();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                    let (done, receipt) = wallet.run(grant, 1, |effect| projected.close_step(effect)).unwrap().unwrap().output.unwrap(); wallet.post(receipt).unwrap(); if done { break }
                }
                assert!(projected.terminal_is_empty());
            }
            paths.begin_close();
            loop {
                let d = paths.retirement_demand();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                let (done, receipt) = wallet.run(grant, 1, |effect| paths.close_step(effect)).unwrap().unwrap().output.unwrap();
                wallet.post(receipt).unwrap(); if done { break }
            }
        }
    }
}
