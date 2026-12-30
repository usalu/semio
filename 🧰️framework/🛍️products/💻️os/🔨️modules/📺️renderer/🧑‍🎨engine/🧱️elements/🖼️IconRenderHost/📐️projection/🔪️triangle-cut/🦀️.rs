//! 🔪️ Retained triangle-input difference with per-face renderer provenance.

use crate::topology::TrianglePolygonInput;
use semio_framework_3d_mesh_clipping::MeshConvexDifference;
use semio_framework_3d_mesh_document::reserve_polygon_backing;
use semio_framework_3d_mesh_reconstruction::MeshAuthoredIntersection;
use semio_framework_mesh_engine::{HistoryFoldIndex, MeshAttribute, MeshAttributeDomain, MeshAttributeInterpolation, MeshAttributeSemantic, PolygonMeshSource};
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use std::mem::size_of;

/// 🧬️ Face attribute whose scalar is the operand in the upper 32 bits and the input triangle index in the lower 32 bits.
pub const SOURCE_FACE: &str = "renderSourceFace";

/// 🔎️ Resolves a projected face back to its stock (0) or tool (1) triangle.
pub fn source_face(source: &PolygonMeshSource, face: usize) -> Option<(u8, u32)> {
    let value = source.attributes.get(SOURCE_FACE)?.value_at(face)?.as_f64()?;
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value >= 8589934592.0 { return None; }
    let value = value as u64;
    Some(((value >> 32) as u8, value as u32))
}

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }
fn empty() -> PolygonMeshSource {
    PolygonMeshSource { vertices: Vec::new(), faces: Vec::new(), surface: Vec::new(), attributes: HistoryFoldIndex::new(), materials: HistoryFoldIndex::new(), textures: HistoryFoldIndex::new() }
}

#[derive(semio_framework_value_derive::RetireOwned)]
struct Source {
    source: Option<PolygonMeshSource>,
    faces: Vec<u32>,
    key: Option<String>,
    attribute: Option<MeshAttribute>,
    owner: u8,
    cursor: usize,
    phase: u8,
}

impl Source {
    fn new(input: TrianglePolygonInput, owner: u8) -> Self {
        let TrianglePolygonInput { vertices, faces, source_faces } = input;
        let mut source = empty();
        source.vertices = vertices;
        source.faces = faces;
        Self { source: Some(source), faces: source_faces, key: None, attribute: None, owner, cursor: 0, phase: 0 }
    }

    fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        let mut demand = RetirementDemand { depth: 1, ..Default::default() };
        match self.phase {
            0 => { demand.capacity_bytes = SOURCE_FACE.len(); demand.copy_bytes = SOURCE_FACE.len(); }
            1 => demand.capacity_bytes = self.faces.len().checked_mul(size_of::<DslValue>()).ok_or_else(|| invalid("triangle provenance extent overflow"))?,
            2 if self.cursor < self.faces.len() => demand.copy_bytes = size_of::<DslValue>(),
            3 => {
                let attributes = &self.source.as_ref().unwrap().attributes;
                let key = self.key.as_ref().unwrap();
                demand.capacity_bytes = attributes.next_insert_capacity_byte_demand(key, copy)?;
                demand.depth = attributes.next_insert_depth_demand(key)?;
            }
            _ => {}
        }
        Ok(demand)
    }

    fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<Option<PolygonMeshSource>, ValueError> {
        let source = self.source.as_mut().ok_or_else(|| invalid("triangle source already transferred"))?;
        if source.faces.len() != self.faces.len() || source.faces.is_empty() || source.faces.len() > 100_000 || source.vertices.len() > 100_000 { return Err(invalid("triangle source extent is invalid")); }
        let demand = self.demand(effect.grant().maximum_copy_bytes)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        *receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.phase {
            0 => {
                let mut key = String::new();
                key.try_reserve_exact(SOURCE_FACE.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "triangle provenance key allocation refused"))?;
                *effect.actual() = Some(key.capacity());
                receipt.retained_capacity_bytes = key.capacity();
                key.push_str(SOURCE_FACE);
                self.key = Some(key);
                self.attribute = Some(MeshAttribute { domain: MeshAttributeDomain::Face, semantic: MeshAttributeSemantic::Custom, interpolation: MeshAttributeInterpolation::Constant, values: Vec::new(), indices: None });
                self.phase = 1;
            }
            1 => { receipt.retained_capacity_bytes = reserve_polygon_backing(&mut self.attribute.as_mut().unwrap().values, self.faces.len(), effect)?; self.phase = 2; }
            2 => {
                if let Some(face) = self.faces.get(self.cursor) {
                    self.attribute.as_mut().unwrap().values.push(DslValue::float(((u64::from(self.owner) << 32) | u64::from(*face)) as f64));
                    self.cursor += 1;
                } else { self.phase = 3; }
            }
            3 => {
                let grant = effect.grant();
                let attributes = &mut self.source.as_mut().unwrap().attributes;
                if demand.capacity_bytes != 0 {
                    *receipt = match attributes.reserve_insert_step(self.key.as_ref().unwrap(), grant) {
                        Ok(progress) => progress,
                        Err((error, progress)) => { *receipt = progress; return Err(error.with_retained_progress(progress)); }
                    };
                } else {
                    let key = self.key.take().unwrap();
                    let attribute = self.attribute.take().unwrap();
                    match attributes.insert_reserved(key, attribute, grant) {
                        Ok((old, progress)) => { if old.is_some() { return Err(invalid("duplicate triangle provenance")); } *receipt = progress; self.phase = 4; }
                        Err((error, key, attribute)) => { self.key = Some(key); self.attribute = Some(attribute); return Err(error); }
                    }
                }
            }
            4 => { self.phase = 5; return Ok(self.source.take()); }
            _ => return Err(invalid("triangle source already settled")),
        }
        Ok(None)
    }
}

type Difference = MeshAuthoredIntersection<MeshConvexDifference>;

/// 🧵️ Converts two closed triangle inputs and advances the first-party authored difference.
/// Output provenance addresses the original input triangle; the caller owns its material and other style data.
/// UVs, per-corner colors and textures are not reconstructed by this adapter.
#[derive(semio_framework_value_derive::RetireOwned)]
pub struct TriangleDifference {
    sources: [Source; 2],
    prepared: [Option<PolygonMeshSource>; 2],
    difference: Option<Difference>,
    phase: u8,
    cancelled: bool,
    receipt: [usize; 4],
}

impl TriangleDifference {
    /// 🌱️ Takes ownership of prepared stock and tool without traversing either mesh.
    pub fn new(stock: TrianglePolygonInput, tool: TrianglePolygonInput) -> Self {
        Self { sources: [Source::new(stock, 0), Source::new(tool, 1)], prepared: [None, None], difference: None, phase: 0, cancelled: false, receipt: [0; 4] }
    }

    /// 🛑️ Prevents publication and retains all pending ownership for retirement.
    pub fn cancel(&mut self) { self.cancelled = true; if let Some(job) = &mut self.difference { job.cancel(); } }

    /// 📈️ Estimates progress across source preparation and the retained Boolean.
    pub fn progress(&self) -> f32 {
        match self.phase { 0 | 1 => (f32::from(self.phase) + f32::from(self.sources[self.phase as usize].phase.min(4)) / 5.0) * 0.1, 2 => 0.2 + 0.8 * self.difference.as_ref().map_or(0.0, Difference::progress), _ => 1.0 }
    }

    /// 🎟️ Quotes the next retained allocation or copy event.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.cancelled { return Ok(Default::default()); }
        match self.phase { 0 | 1 => self.sources[self.phase as usize].demand(copy), 2 => self.difference.as_ref().unwrap().demand(copy), _ => Ok(Default::default()) }
    }

    /// 🧾️ Transfers the last event's accounting receipt.
    pub fn take_progress(&mut self) -> RetainedCloneProgress {
        let [copied_items, copied_bytes, retained_capacity_bytes, released_bytes] = std::mem::take(&mut self.receipt);
        RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes }
    }

    /// 🪜️ Advances one admitted event and publishes the authored result once.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<PolygonMeshSource>, ValueError> {
        self.receipt = [0; 4];
        if self.cancelled { return Err(ValueError::literal(ValueRefusalKind::Canceled, "triangle difference cancelled")); }
        let mut receipt = RetainedCloneProgress::default();
        let result = match self.phase {
            0 | 1 => {
                let side = self.phase as usize;
                match self.sources[side].step(effect, &mut receipt) {
                    Ok(Some(source)) => {
                        self.prepared[side] = Some(source);
                        self.phase += 1;
                        if self.phase == 2 {
                            self.difference = Some(Difference::new(self.prepared[0].take().unwrap(), self.prepared[1].take().unwrap()));
                        }
                        Ok(None)
                    }
                    other => other.map(|_| None),
                }
            }
            2 => {
                let job = self.difference.as_mut().unwrap();
                let output = job.step(effect);
                receipt = job.take_progress();
                if matches!(&output, Ok(Some(_))) { self.phase = 3; }
                output
            }
            _ => Err(invalid("triangle difference already settled")),
        };
        self.receipt = [receipt.copied_items, receipt.copied_bytes, receipt.retained_capacity_bytes, receipt.released_bytes];
        result
    }
}

/// 🔺️ One triangulated result face and its original operand triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutTriangle {
    pub points: [[f32; 3]; 3],
    pub operand: u8,
    pub source_face: u32,
}

/// 🪜️ One bounded result-reader event.
pub enum TriangleOutputStep { Working, Triangle(CutTriangle), Done, Cancelled }

/// 📤️ Triangulates retained difference faces without losing their renderer source.
/// Faces above 64 corners are refused so a single triangulation turn remains bounded.
#[derive(semio_framework_value_derive::RetireOwned)]
pub struct TriangleOutput {
    source: Option<PolygonMeshSource>,
    face: usize,
    pending: [[u32; 3]; 62],
    remaining: usize,
    copied: usize,
    owner: u8,
    original: u32,
    cancelled: bool,
}

impl TriangleOutput {
    /// 🌱️ Takes the completed difference for incremental reading and eventual retained retirement.
    pub fn new(source: PolygonMeshSource) -> Self {
        Self { source: Some(source), face: 0, pending: [[0; 3]; 62], remaining: 0, copied: 0, owner: 0, original: 0, cancelled: false }
    }

    /// 🛑️ Prevents further publication while retaining the source for retirement.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 📈️ Reports the current source polygon and total source polygons.
    pub fn progress(&self) -> (usize, usize) {
        let count = self.source.as_ref().map_or(0, |source| source.faces.len());
        (self.face.saturating_sub(usize::from(self.remaining != 0)), count)
    }

    /// 🧾️ Transfers the copied index bytes of the last reader event.
    pub fn take_copied_bytes(&mut self) -> usize { std::mem::take(&mut self.copied) }

    /// 🪜️ Reads at most one polygon or publishes one result triangle.
    pub fn step(&mut self) -> Result<TriangleOutputStep, ValueError> {
        self.copied = 0;
        if self.cancelled { return Ok(TriangleOutputStep::Cancelled); }
        let source = self.source.as_ref().ok_or_else(|| invalid("triangle output source already transferred"))?;
        if self.remaining != 0 {
            self.remaining -= 1;
            let triangle = self.pending[self.remaining];
            let ring = &source.faces[self.face - 1];
            let points = triangle.map(|corner| source.vertices[ring[corner as usize] as usize]);
            return Ok(TriangleOutputStep::Triangle(CutTriangle { points, operand: self.owner, source_face: self.original }));
        }
        let Some(ring) = source.faces.get(self.face) else { return Ok(TriangleOutputStep::Done); };
        if !(3..=64).contains(&ring.len()) { return Err(invalid("cut polygon extent is unsupported")); }
        let (owner, original) = source_face(source, self.face).ok_or_else(|| invalid("cut polygon lost source provenance"))?;
        let mut points = Vec::with_capacity(ring.len());
        for &vertex in ring {
            let point = source.vertices.get(vertex as usize).ok_or_else(|| invalid("cut polygon vertex is missing"))?;
            if point.iter().any(|value| !value.is_finite()) { return Err(invalid("cut polygon vertex is not finite")); }
            points.push(point.map(f64::from));
        }
        let triangles = semio_framework_mesh_engine::face_triangulation::triangulate_face(&points, &[])
            .map_err(|_| invalid("cut polygon cannot be triangulated"))?;
        if triangles.len() > self.pending.len() { return Err(invalid("cut polygon triangulation exceeded its extent")); }
        self.pending[..triangles.len()].copy_from_slice(&triangles);
        self.copied = triangles.len() * size_of::<[u32; 3]>();
        self.remaining = triangles.len();
        self.owner = owner;
        self.original = original;
        self.face += 1;
        Ok(TriangleOutputStep::Working)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::{FundedSolidStep, FundedSolidTopology};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    fn input(bounds: [[f32; 3]; 2], faces: &[Vec<u32>]) -> TrianglePolygonInput {
        let [[x,y,z],[a,b,c]] = bounds;
        let points = [[x,y,z],[a,y,z],[a,b,z],[x,b,z],[x,y,c],[a,y,c],[a,b,c],[x,b,c]];
        let triangles: Vec<[[f32;3];3]> = faces.iter().flat_map(|face| {
            (1..face.len()-1).map(|i| [points[face[0] as usize], points[face[i] as usize], points[face[i+1] as usize]]).collect::<Vec<_>>()
        }).collect();
        let mut input = FundedSolidTopology::new(triangles.len()).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 128 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut cursor = 0;
        loop {
            let demand = if input.needs_triangle() { FundedSolidTopology::offer_demand() } else { input.demand(256).unwrap() };
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            if input.needs_triangle() {
                assert!(wallet.run(grant, 32, |effect| input.offer(triangles[cursor], effect)).unwrap().unwrap().output.unwrap());
                cursor += 1;
                wallet.post(input.take_progress()).unwrap();
            } else {
                let step = wallet.run(grant, 32, |effect| input.step(effect)).unwrap().unwrap().output.unwrap();
                wallet.post(input.take_progress()).unwrap();
                if let FundedSolidStep::Done(output) = step { break output; }
            }
        }
    }

    #[test]
    fn retained_difference_matches_box_oracle_and_maps_both_material_owners() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/➖️convex-difference.json")).unwrap();
        let faces: Vec<Vec<u32>> = serde_json::from_value(law["faces"].clone()).unwrap();
        let stock = input(serde_json::from_value(law["left"].clone()).unwrap(), &faces);
        let tool = input(serde_json::from_value(law["cases"][0]["right"].clone()).unwrap(), &faces);
        let mut job = TriangleDifference::new(stock, tool);
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<27, maximum_capacity_bytes: 1<<27, maximum_release_bytes: 1<<27, maximum_depth: 256 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let output = (0..100_000).find_map(|_| {
            let demand = job.demand(256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let result = wallet.run(grant, 32, |effect| job.step(effect)).unwrap().unwrap().output.unwrap();
            let receipt = job.take_progress();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
            result
        }).expect("difference settles");
        let mut area = 0.0f64;
        let mut volume = 0.0f64;
        let mut owners = [false; 2];
        for (face, ring) in output.faces.iter().enumerate() {
            let (owner, triangle) = source_face(&output, face).expect("source face");
            assert!(triangle < 12);
            owners[owner as usize] = true;
            let a = output.vertices[ring[0] as usize].map(f64::from);
            for i in 1..ring.len()-1 {
                let b = output.vertices[ring[i] as usize].map(f64::from);
                let c = output.vertices[ring[i+1] as usize].map(f64::from);
                let sub = |x: [f64;3], y: [f64;3]| -> [f64;3] { std::array::from_fn(|j| x[j]-y[j]) };
                let cross = |x: [f64;3], y: [f64;3]| [x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]];
                let n = cross(sub(b,a), sub(c,a));
                area += n.iter().map(|x| x*x).sum::<f64>().sqrt()/2.0;
                volume += a.iter().zip(cross(b,c)).map(|(x,y)| x*y).sum::<f64>()/6.0;
            }
        }
        assert_eq!(owners, [true, true]);
        assert!((area-law["cases"][0]["area"].as_f64().unwrap()).abs() < 1e-5);
        assert!((volume.abs()-law["cases"][0]["volume"].as_f64().unwrap()).abs() < 1e-5);
        let mut reader = TriangleOutput::new(output);
        let mut read_owners = [false; 2];
        let mut count = 0;
        loop {
            match reader.step().unwrap() {
                TriangleOutputStep::Working => {},
                TriangleOutputStep::Triangle(triangle) => {
                    assert!(triangle.source_face < 12);
                    assert!(triangle.points.iter().flatten().all(|value| value.is_finite()));
                    read_owners[triangle.operand as usize] = true;
                    count += 1;
                },
                TriangleOutputStep::Done => break,
                TriangleOutputStep::Cancelled => panic!("reader cancelled"),
            }
        }
        assert!(count > 0 && read_owners == [true, true]);
        reader.cancel();
        assert!(matches!(reader.step().unwrap(), TriangleOutputStep::Cancelled));
        let stock_input = input(serde_json::from_value(law["left"].clone()).unwrap(), &faces);
        let tool_input = input(serde_json::from_value(law["cases"][0]["right"].clone()).unwrap(), &faces);
        let mut cancelled = TriangleDifference::new(stock_input, tool_input);
        cancelled.cancel();
        let grant = RetainedCloneGrant { maximum_items: 1, ..wallet.remaining() };
        assert!(wallet.run(grant, 1, |effect| cancelled.step(effect)).unwrap().unwrap().output.is_err());
    }
}
