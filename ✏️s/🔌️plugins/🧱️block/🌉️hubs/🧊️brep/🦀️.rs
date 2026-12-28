//! 🧊️ Admission of an exact Semio BRep source with explicit frame and unit metadata.

use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{body::body_from_snapshot_with_face_ids, BrepCurve, BrepSurface, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
pub use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::SemioBrepSnapshot;
use std::collections::{HashMap, HashSet};

pub use semio_s_artifact_stdio_semio_brep_schema::OriginalBrepReceiving;

#[path = "📦️carrier/🦀️.rs"]
mod carrier;
pub use carrier::{BrepSourceCarrier, SOURCE_CARRIER_HEADER_BYTES, SourceCarrierHeader, encode_source_carrier, parse_source_carrier, parse_source_header};

#[path = "📥️inline-carrier/🦀️.rs"]
mod inline_carrier;
pub use inline_carrier::{parse_inline_carrier, CapturedClaim, ClaimCapture, InvalidInlineCarrier, INLINE_CARRIER_MAX_BYTES};

#[path = "🧰️carrier-preparation/🦀️.rs"]
mod carrier_preparation;
pub use carrier_preparation::{PreparedSourceCarrier, SourceCarrierPreparation};

#[path = "🛬️inline-receiving/🦀️.rs"]
mod inline_receiving;
pub use inline_receiving::InlineBrepReceiving;

#[path = "🖼️inline-preview/🦀️.rs"]
mod inline_preview;
pub use inline_preview::InlineBrepPreview;

#[path = "📏️inline-budget/🦀️.rs"]
mod inline_budget;
pub use inline_budget::{admit_inline_source_and_event, InlineAdmissionRefusal, INLINE_SOURCE_MAX_DECODED_BYTES};

/// 📏️ Units admitted for a retained BRep source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Metre, Millimetre }

/// 🧭️ Source frames with an explicit conversion to the Block world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame { YUp, ZUp }

/// 🚫️ The input cannot be retained for this admission path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal { SourceId, Unit, Frame, Topology, Tessellation, Encoding, Face { source_id: String, kind: FaceFailure }, Cancelled, Unfinished }

/// 🚫️ Why one source face could not produce a complete preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FaceFailure { Kernel, InvalidMesh, Incomplete { unconverged_faces: u32, capped_edges: u32, skipped_holes: u32 } }

/// 📦️ The unmodified source and metadata that must accompany any derived preview.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedBrep {
    source_id: String,
    unit: Unit,
    frame: Frame,
    snapshot: SemioBrepSnapshot,
}

impl AdmittedBrep {
    /// 🏷️ Source identity supplied by its owning artifact.
    pub fn source_id(&self) -> &str { &self.source_id }
    /// 📏️ The source length unit.
    pub fn unit(&self) -> Unit { self.unit }
    /// 🧭️ The source coordinate frame.
    pub fn frame(&self) -> Frame { self.frame }
    /// 🧊️ The exact, unmodified source snapshot.
    pub fn snapshot(&self) -> &SemioBrepSnapshot { &self.snapshot }
}

/// 📦️ A Semio BRep pack and its independently retained source metadata.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct PackedBrepSource {
    pub source_id: String,
    pub unit: String,
    pub frame: String,
    pub snapshot_pack: Vec<u8>,
}

/// 📏️ The maximum native source pack accepted by this bounded seam.
pub const MAX_SOURCE_PACK_BYTES: usize = 4 * 1024 * 1024;

fn encode_snapshot_pack(source: &AdmittedBrep) -> Result<Vec<u8>, Refusal> {
    use crate::pack::snapshot::ArtifactPack;
    if source.source_id.chars().count() > 256 || source.snapshot.vertices.iter().any(|row| row.id.len() > 1024) || source.snapshot.edges.iter().any(|row| row.id.len() > 1024 || row.start_vertex.len() > 1024 || row.end_vertex.len() > 1024) || source.snapshot.loops.iter().any(|row| row.id.len() > 1024 || row.edges.iter().any(|edge| edge.edge.len() > 1024)) || source.snapshot.faces.iter().any(|row| row.id.len() > 1024 || row.outer_loop.len() > 1024) { return Err(Refusal::Encoding); }
    let snapshot_pack = source.snapshot.encode_pack();
    if snapshot_pack.is_empty() || snapshot_pack.len() > MAX_SOURCE_PACK_BYTES { return Err(Refusal::Encoding); }
    Ok(snapshot_pack)
}

/// 📤️ Encode the unchanged source with the owned Semio BRep pack codec.
pub fn pack_source(source: &AdmittedBrep) -> Result<PackedBrepSource, Refusal> {
    let snapshot_pack = encode_snapshot_pack(source)?;
    let unit = match source.unit { Unit::Metre => "m", Unit::Millimetre => "mm" }.into();
    let frame = match source.frame { Frame::YUp => "right-handed-y-up", Frame::ZUp => "right-handed-z-up" }.into();
    Ok(PackedBrepSource { source_id: source.source_id.clone(), unit, frame, snapshot_pack })
}

/// 📥️ Decode and revalidate a source pack and its explicit metadata.
pub fn unpack_source(source: &PackedBrepSource) -> Result<AdmittedBrep, Refusal> {
    use crate::pack::snapshot::ArtifactPack;
    if source.source_id.chars().count() > 256 || source.snapshot_pack.is_empty() || source.snapshot_pack.len() > MAX_SOURCE_PACK_BYTES { return Err(Refusal::Encoding); }
    let snapshot = SemioBrepSnapshot::decode_pack(&source.snapshot_pack).map_err(|_| Refusal::Encoding)?;
    admit(&source.source_id, &source.unit, &source.frame, snapshot)
}

/// 📎️ Packs the exact admitted source and its coordinate metadata into the owned raw binary artifact.
pub fn source_to_binary(source: &AdmittedBrep) -> Result<semio_s_artifact_stdio_binary_snapshot::BinarySnapshot, Refusal> {
    let pack = encode_snapshot_pack(source)?;
    let bytes = encode_source_carrier(source.source_id(), source.unit(), source.frame(), &pack)?;
    Ok(semio_s_artifact_stdio_binary_snapshot::BinarySnapshot { schema: semio_s_artifact_stdio_binary_snapshot::STDIO_BINARY_DOCUMENT_SCHEMA.into(), bytes })
}

/// 📬️ Reopens a bounded binary source after its owning artifact has been authenticated.
pub fn source_from_binary(binary: &semio_s_artifact_stdio_binary_snapshot::BinarySnapshot, expected_source_id: &str) -> Result<AdmittedBrep, Refusal> {
    use crate::pack::snapshot::ArtifactPack;
    if binary.schema != semio_s_artifact_stdio_binary_snapshot::STDIO_BINARY_DOCUMENT_SCHEMA { return Err(Refusal::Encoding); }
    let carrier = parse_source_carrier(&binary.bytes)?;
    if carrier.claimed_source_id != expected_source_id { return Err(Refusal::SourceId); }
    let snapshot = SemioBrepSnapshot::decode_pack(carrier.pack).map_err(|_| Refusal::Encoding)?;
    admit_snapshot(carrier.claimed_source_id, carrier.unit, carrier.frame, snapshot)
}

/// 🪪️ The owned archive member identity used for an exact BRep source.
pub use semio_os_store_envelope::owner::OwnerRef as BrepSourceOwner;

fn binary_member_identity(expected: &semio_framework_artifact_reference::ArtifactRef, owner: &BrepSourceOwner) -> bool {
    expected.dialect.artifact_kind == "s.stdio.binary" && expected.dialect.standard == "raw" && expected.dialect.subset == "*" && !expected.artifact_id.is_empty() && !owner.slot.is_empty() && !owner.child_id.is_empty()
}

/// 📦️ Creates a genesis member envelope using the existing owned-document writer.
pub async fn write_source_member(source: &AdmittedBrep, expected: &semio_framework_artifact_reference::ArtifactRef, owner: &BrepSourceOwner) -> Result<Vec<u8>, Refusal> {
    if !binary_member_identity(expected, owner) { return Err(Refusal::Encoding); }
    let binary = source_to_binary(source)?;
    semio_os_store_text_io::text_format::genesis_member_envelope_pack(semio_s_artifact_stdio_binary_snapshot::STDIO_BINARY_DOCUMENT_SCHEMA, expected, owner, &binary.bytes).await.map_err(|_| Refusal::Encoding)
}

/// 📥️ Opens a genesis-only member after checking the complete inner artifact and owner identity.
pub async fn reopen_source_member(envelope: &[u8], expected: &semio_framework_artifact_reference::ArtifactRef, owner: &BrepSourceOwner, expected_source_id: &str) -> Result<AdmittedBrep, Refusal> {
    if !binary_member_identity(expected, owner) || envelope.len() > MAX_SOURCE_PACK_BYTES + 1024 * 1024 { return Err(Refusal::Encoding); }
    let (bytes, spr) = semio_os_store_text_io::decode_document_pack_bytes(envelope).await.map_err(|_| Refusal::Encoding)?;
    let history = semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default()).await.map_err(|_| Refusal::Encoding)?;
    semio_os_store_space::lifted_store::validate_member_history_identity(&history, semio_s_artifact_stdio_binary_snapshot::STDIO_BINARY_DOCUMENT_SCHEMA, expected, Some(owner)).map_err(|_| Refusal::Encoding)?;
    if !history.edits.is_empty() || !history.transitions.is_empty() || !history.conflicts.is_empty() || history.viewer_line.is_some() || history.viewer_checkpoint.is_some() { return Err(Refusal::Encoding); }
    let binary = semio_s_artifact_stdio_binary_snapshot::BinarySnapshot { schema: semio_s_artifact_stdio_binary_snapshot::STDIO_BINARY_DOCUMENT_SCHEMA.into(), bytes };
    source_from_binary(&binary, expected_source_id)
}

/// 🗃️ Reopens one archive member only when its outer and inner ownership identities agree.
pub async fn reopen_archived_source(member: &semio_os_channel::OwnedDocumentMemberPackEntry, expected: &semio_framework_artifact_reference::ArtifactRef, owner: &BrepSourceOwner, expected_source_id: &str) -> Result<AdmittedBrep, Refusal> {
    let same = |archive: &semio_os_channel::DocumentArchiveArtifactRef, artifact: &semio_framework_artifact_reference::ArtifactRef| archive.artifact_id == artifact.artifact_id && archive.artifact_kind == artifact.dialect.artifact_kind && archive.standard == artifact.dialect.standard && archive.subset == artifact.dialect.subset;
    if !same(&member.reference, expected) || !same(&member.owner.parent, &owner.parent) || member.owner.slot != owner.slot || member.owner.child_id != owner.child_id { return Err(Refusal::Encoding); }
    reopen_source_member(&member.envelope_pack, expected, owner, expected_source_id).await
}

#[path = "🕸️topology/🦀️.rs"]
mod topology;

/// 📥️ Admit bounded planar faces with linear edges as a surface or a closed solid, retaining the exact source.
pub fn admit(source_id: &str, unit: &str, frame: &str, snapshot: SemioBrepSnapshot) -> Result<AdmittedBrep, Refusal> {
    if source_id.trim().is_empty() { return Err(Refusal::SourceId); }
    let unit = match unit { "m" => Unit::Metre, "mm" => Unit::Millimetre, _ => return Err(Refusal::Unit) };
    let frame = match frame { "right-handed-y-up" => Frame::YUp, "right-handed-z-up" => Frame::ZUp, _ => return Err(Refusal::Frame) };
    admit_snapshot(source_id, unit, frame, snapshot)
}

fn admit_snapshot(source_id: &str, unit: Unit, frame: Frame, snapshot: SemioBrepSnapshot) -> Result<AdmittedBrep, Refusal> {
    let total = snapshot.vertices.len();
    if !(1..=16).contains(&snapshot.faces.len()) || total > 1024 || snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA
        || snapshot.edges.len() > 1024 || snapshot.loops.len() != snapshot.faces.len() || snapshot.coedges.len() > 1024
        || snapshot.shells.len() > snapshot.faces.len() || snapshot.solids.len() > snapshot.shells.len()
        || snapshot.next_label > u64::MAX - 5000
    {
        return Err(Refusal::Topology);
    }
    let body_ids = snapshot.vertices.iter().map(|item| item.id.as_str())
        .chain(snapshot.edges.iter().map(|item| item.id.as_str()))
        .chain(snapshot.faces.iter().map(|item| item.id.as_str()))
        .chain(snapshot.shells.iter().map(|item| item.id.as_str()))
        .chain(snapshot.solids.iter().map(|item| item.id.as_str()));
    let mut labels = HashSet::new();
    let mut numeric_labels = HashSet::new();
    for id in body_ids {
        if id.is_empty() || !labels.insert(id) || id.parse::<u64>().is_ok_and(|value| value > u64::MAX - 5000 || !numeric_labels.insert(value)) {
            return Err(Refusal::Topology);
        }
    }
    let vertices: HashMap<_, _> = snapshot.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex)).collect();
    if vertices.len() != total || snapshot.vertices.iter().any(|vertex| vertex.id.is_empty() || ![vertex.point.x, vertex.point.y, vertex.point.z, vertex.tol].iter().all(|value| value.is_finite()) || vertex.tol <= 0.0) { return Err(Refusal::Topology); }
    let edges: HashMap<_, _> = snapshot.edges.iter().map(|edge| (edge.id.as_str(), edge)).collect();
    let loops: HashMap<_, _> = snapshot.loops.iter().map(|ring| (ring.id.as_str(), ring)).collect();
    if edges.len() != snapshot.edges.len() || loops.len() != snapshot.faces.len() { return Err(Refusal::Topology); }
    let mut used: HashMap<&str, (bool, u8)> = HashMap::new();
    let mut used_vertices = HashSet::new();
    let mut used_loops = HashSet::new();
    let mut solid_rings = HashMap::new();
    for face in &snapshot.faces {
        let ring = loops.get(face.outer_loop.as_str()).ok_or(Refusal::Topology)?;
        let count = ring.edges.len();
        if !(3..=64).contains(&count) || !used_loops.insert(ring.id.as_str()) { return Err(Refusal::Topology); }
        let BrepSurface::Plane { origin, normal } = &face.surface else { return Err(Refusal::Topology) };
        let normal = [normal.x, normal.y, normal.z];
        let origin = [origin.x, origin.y, origin.z];
        let normal_squared = normal.iter().map(|value| value * value).sum::<f64>();
        if face.id.is_empty() || face.outer_loop != ring.id || !face.inner_loops.is_empty() || !face.tol.is_finite() || face.tol <= 0.0 || !origin.iter().chain(&normal).all(|value| value.is_finite()) || !normal_squared.is_finite() || normal_squared <= f64::EPSILON { return Err(Refusal::Topology); }
        if ring.id.is_empty() { return Err(Refusal::Topology); }
        let mut chain = Vec::new();
        let mut face_edges = HashSet::new();
        let mut face_vertices = HashSet::new();
        for link in &ring.edges {
            let edge = edges.get(link.edge.as_str()).ok_or(Refusal::Topology)?;
            if edge.id.is_empty() || !face_edges.insert(edge.id.as_str()) || edge.start_vertex == edge.end_vertex || !vertices.contains_key(edge.start_vertex.as_str()) || !vertices.contains_key(edge.end_vertex.as_str()) || !edge.tol.is_finite() || edge.tol <= 0.0 { return Err(Refusal::Topology); }
            let orientation = link.orientation == face.orientation;
            match used.get_mut(edge.id.as_str()) {
                None => { used.insert(edge.id.as_str(), (orientation, 1)); }
                Some((first, count)) if *count == 1 && *first != orientation => *count = 2,
                Some(_) => return Err(Refusal::Topology),
            }
            let BrepCurve::Line { origin, direction } = &edge.curve else { return Err(Refusal::Topology) };
            if ![origin.x, origin.y, origin.z, direction.x, direction.y, direction.z].iter().all(|value| value.is_finite()) || direction.x * direction.x + direction.y * direction.y + direction.z * direction.z <= f64::EPSILON { return Err(Refusal::Topology); }
            let vector = [direction.x, direction.y, direction.z];
            let line_origin = [origin.x, origin.y, origin.z];
            let line_length = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
            if !line_length.is_finite() { return Err(Refusal::Topology); }
            for vertex_id in [&edge.start_vertex, &edge.end_vertex] {
                let point = &vertices[vertex_id.as_str()].point;
                let offset = [point.x - line_origin[0], point.y - line_origin[1], point.z - line_origin[2]];
                let cross = [offset[1] * vector[2] - offset[2] * vector[1], offset[2] * vector[0] - offset[0] * vector[2], offset[0] * vector[1] - offset[1] * vector[0]];
                let distance = cross.iter().map(|value| value * value).sum::<f64>().sqrt() / line_length;
                let parameter = (0..3).map(|i| offset[i] * vector[i]).sum::<f64>() / (line_length * line_length);
                if !distance.is_finite() || distance > edge.tol || !parameter.is_finite() || parameter.abs() >= 1e6 { return Err(Refusal::Topology); }
            }
            let start = if link.orientation { edge.start_vertex.as_str() } else { edge.end_vertex.as_str() };
            if !face_vertices.insert(start) { return Err(Refusal::Topology); }
            used_vertices.insert(start);
            chain.push(if link.orientation { (&edge.start_vertex, &edge.end_vertex) } else { (&edge.end_vertex, &edge.start_vertex) });
        }
        if (0..count).any(|index| chain[index].1 != chain[(index + 1) % count].0) { return Err(Refusal::Topology); }
        let points: Vec<[f64; 3]> = chain.iter().map(|(start, _)| { let point = &vertices[start.as_str()].point; [point.x, point.y, point.z] }).collect();
        if points.iter().any(|point| (0..3).map(|i| (point[i] - origin[i]) * normal[i]).sum::<f64>().abs() > face.tol * normal_squared.sqrt()) { return Err(Refusal::Topology); }
        let mut sign = 0.0_f64;
        for i in 0..count {
            let edge: [f64; 3] = std::array::from_fn(|axis| points[(i + 1) % count][axis] - points[i][axis]);
            for j in 0..count {
                if j == i || j == (i + 1) % count { continue; }
                let offset: [f64; 3] = std::array::from_fn(|axis| points[j][axis] - points[i][axis]);
                let cross = [edge[1] * offset[2] - edge[2] * offset[1], edge[2] * offset[0] - edge[0] * offset[2], edge[0] * offset[1] - edge[1] * offset[0]];
                let side = (0..3).map(|axis| cross[axis] * normal[axis]).sum::<f64>();
                if !side.is_finite() || side.abs() <= f64::EPSILON { return Err(Refusal::Topology); }
                if sign == 0.0 { sign = side.signum(); } else if side.signum() != sign { return Err(Refusal::Topology); }
            }
        }
        if !snapshot.solids.is_empty() { solid_rings.insert(face.id.as_str(), points); }
    }
    if used.len() != edges.len() || used_vertices.len() != total || used_loops.len() != snapshot.faces.len() { return Err(Refusal::Topology); }
    topology::check_coedges(&snapshot, &loops)?;
    topology::check_closed_solids(&snapshot, &loops, &solid_rings)?;
    let (body, _) = body_from_snapshot_with_face_ids(&snapshot).map_err(|_| Refusal::Topology)?;
    if body.shells.len() != snapshot.shells.len() || body.solids.len() != snapshot.solids.len() { return Err(Refusal::Topology); }
    topology::check_planar_trims(&body)?;
    Ok(AdmittedBrep { source_id: source_id.into(), unit, frame, snapshot })
}

/// 🧭️ The phase of a bounded preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Collecting, Sampling, Meshing, Packing, FaceComplete, Complete, Cancelled }

/// ⏱️ Progress from a budgeted BRep preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress { pub done: usize, pub total: usize, pub face_index: usize, pub faces_total: usize, pub phase: Phase }

/// 📣️ The mandatory approximation notice in the source length unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approximation { pub unit: Unit, pub requested_deflection: f64, pub maximum_chordal: f64, pub single_precision: bool }

/// 🔺️ A derived preview and its unchanged source. Coordinates are metres in glTF Y-up space.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    source: AdmittedBrep,
    positions: Vec<[f64; 3]>,
    normals: Vec<[f64; 3]>,
    indices: Vec<u32>,
    approximation: Approximation,
}

impl Preview {
    /// 🧊️ The admitted source retained by this preview.
    pub fn source(&self) -> &AdmittedBrep { &self.source }
    /// 📍️ Positions in glTF coordinates.
    pub fn positions(&self) -> &[[f64; 3]] { &self.positions }
    /// 🧭️ Normals in glTF coordinates.
    pub fn normals(&self) -> &[[f64; 3]] { &self.normals }
    /// 🔺️ Triangle indices.
    pub fn indices(&self) -> &[u32] { &self.indices }
    /// 📣️ The unavoidable approximation.
    pub fn approximation(&self) -> Approximation { self.approximation }
}

/// 🧵️ A bounded preview job over the admitted source.
pub struct PreviewJob {
    source: AdmittedBrep,
    body: semio_framework_3d_brep_representation::topology::Body,
    faces: Vec<(String, semio_framework_3d_brep_representation::arena::FaceId)>,
    current: usize,
    job: Option<semio_framework_3d_brep_tessellation::TessellationJob>,
    positions: Vec<[f64; 3]>,
    normals: Vec<[f64; 3]>,
    indices: Vec<u32>,
    maximum_chordal: f64,
    cancelled: bool,
    failure: Option<Refusal>,
}

const MAX_PREVIEW_VERTICES: usize = 1_000_000;
const MAX_PREVIEW_INDICES: usize = 3_000_000;

fn within_mesh_limits(vertices: usize, added_vertices: usize, indices: usize, added_indices: usize) -> bool {
    vertices.checked_add(added_vertices).is_some_and(|count| count <= MAX_PREVIEW_VERTICES) && indices.checked_add(added_indices).is_some_and(|count| count <= MAX_PREVIEW_INDICES)
}

impl PreviewJob {
    fn fail(&mut self, index: usize, kind: FaceFailure) -> Refusal {
        let error = Refusal::Face { source_id: self.faces[index].0.clone(), kind };
        self.failure = Some(error.clone());
        error
    }

    /// 🚀️ Start one preview with 0.01 source-unit chordal deflection.
    pub fn start(source: AdmittedBrep) -> Result<Self, Refusal> {
        let (body, faces) = body_from_snapshot_with_face_ids(&source.snapshot).map_err(|_| Refusal::Topology)?;
        if faces.is_empty() { return Err(Refusal::Topology); }
        Ok(Self { source, body, faces, current: 0, job: Some(semio_framework_3d_brep_tessellation::TessellationJob::new(0.01)), positions: Vec::new(), normals: Vec::new(), indices: Vec::new(), maximum_chordal: 0.0, cancelled: false, failure: None })
    }

    /// 🪪️ Source identity of the face at a progress index.
    pub fn source_face_id(&self, index: usize) -> Option<&str> { self.faces.get(index).map(|face| face.0.as_str()) }

    /// ⏱️ Spend at most one face job budget and report its progress.
    pub fn step(&mut self, budget: usize) -> Result<Progress, Refusal> {
        use semio_framework_3d_brep_tessellation::{TessellationInput, TessellationPhase, TessellationStep};
        if let Some(error) = &self.failure { return Err(error.clone()); }
        let index = self.current.min(self.faces.len() - 1);
        if self.cancelled { return Ok(Progress { done: 0, total: 0, face_index: index, faces_total: self.faces.len(), phase: Phase::Cancelled }); }
        let Some(job) = self.job.as_mut() else { return Ok(Progress { done: 0, total: 0, face_index: index, faces_total: self.faces.len(), phase: Phase::Complete }); };
        let result = match job.step(&self.body, TessellationInput::Face(self.faces[index].1), budget) {
            Ok(result) => result,
            Err(_) => return Err(self.fail(index, FaceFailure::Kernel)),
        };
        let progress = match result { TessellationStep::Working(progress) | TessellationStep::Done(progress) | TessellationStep::Cancelled(progress) => progress };
        let phase = match progress.phase { TessellationPhase::CollectingTopology => Phase::Collecting, TessellationPhase::SamplingEdges => Phase::Sampling, TessellationPhase::MeshingFaces => Phase::Meshing, TessellationPhase::PackingEdges => Phase::Packing, TessellationPhase::Complete => Phase::Complete, TessellationPhase::Cancelled => Phase::Cancelled };
        if phase == Phase::Complete {
            let Some((mesh, report)) = self.job.take().unwrap().into_mesh() else { return Err(self.fail(index, FaceFailure::Kernel)); };
            self.failure = Some(Refusal::Face { source_id: self.faces[index].0.clone(), kind: FaceFailure::InvalidMesh });
            if report.unconverged_faces != 0 || report.capped_edges != 0 || report.skipped_holes != 0 { let error = Refusal::Face { source_id: self.faces[index].0.clone(), kind: FaceFailure::Incomplete { unconverged_faces: report.unconverged_faces, capped_edges: report.capped_edges, skipped_holes: report.skipped_holes } }; self.failure = Some(error.clone()); return Err(error); }
            if !report.deflection.is_finite() || report.deflection <= 0.0 || !report.max_chordal.is_finite() || mesh.index.is_empty() || mesh.index.len() % 3 != 0 || mesh.position.len() % 3 != 0 || (!mesh.normal.is_empty() && mesh.normal.len() != mesh.position.len()) || mesh.index.iter().any(|id| *id as usize >= mesh.position.len() / 3) || mesh.position.iter().chain(&mesh.normal).any(|value| !value.is_finite()) { return Err(Refusal::Face { source_id: self.faces[index].0.clone(), kind: FaceFailure::InvalidMesh }); }
            if !self.positions.is_empty() && self.normals.is_empty() != mesh.normal.is_empty() { return Err(Refusal::Face { source_id: self.faces[index].0.clone(), kind: FaceFailure::InvalidMesh }); }
            if !within_mesh_limits(self.positions.len(), mesh.position.len() / 3, self.indices.len(), mesh.index.len()) { return Err(Refusal::Face { source_id: self.faces[index].0.clone(), kind: FaceFailure::InvalidMesh }); }
            let invalid = || Refusal::Face { source_id: self.faces[index].0.clone(), kind: FaceFailure::InvalidMesh };
            let offset = u32::try_from(self.positions.len()).map_err(|_| invalid())?;
            let indices: Vec<u32> = mesh.index.iter().map(|id| id.checked_add(offset).ok_or_else(|| invalid())).collect::<Result<_, _>>()?;
            let scale = match self.source.unit { Unit::Metre => 1.0, Unit::Millimetre => 0.001 };
            let convert = |values: &[f32], scale: f64| values.chunks_exact(3).map(|point| {
                let [x, y, z] = [f64::from(point[0]) * scale, f64::from(point[1]) * scale, f64::from(point[2]) * scale];
                match self.source.frame { Frame::YUp => [x, y, z], Frame::ZUp => [x, z, -y] }
            }).collect::<Vec<_>>();
            self.positions.extend(convert(&mesh.position, scale));
            self.normals.extend(convert(&mesh.normal, 1.0));
            self.indices.extend(indices);
            self.maximum_chordal = self.maximum_chordal.max(report.max_chordal);
            self.failure = None;
            self.current += 1;
            if self.current < self.faces.len() { self.job = Some(semio_framework_3d_brep_tessellation::TessellationJob::new(0.01)); }
        }
        let effective = if phase == Phase::Complete && self.job.is_some() { Phase::FaceComplete } else { phase };
        Ok(Progress { done: progress.units_done, total: progress.units_total, face_index: index, faces_total: self.faces.len(), phase: effective })
    }

    /// 🛑️ Stop an unfinished preview; the source itself remains unchanged.
    pub fn cancel(&mut self) { if self.failure.is_none() { if let Some(job) = self.job.as_mut() { job.cancel(); self.cancelled = true; } } }

    /// 📦️ Retire the job and return a complete, explicitly approximate preview.
    pub fn finish(mut self) -> Result<Preview, Refusal> {
        let failure = self.failure.take();
        if let Some(job) = self.job.take() { let _ = job.into_mesh(); }
        if let Some(error) = failure { return Err(error); }
        if self.cancelled { return Err(Refusal::Cancelled); }
        if self.current != self.faces.len() { return Err(Refusal::Unfinished); }
        let approximation = Approximation { unit: self.source.unit, requested_deflection: 0.01, maximum_chordal: self.maximum_chordal, single_precision: true };
        Ok(Preview { source: self.source, positions: self.positions, normals: self.normals, indices: self.indices, approximation })
    }
}

/// 📦️ A GLB preview with its exact in-memory source and mandatory approximation notice.
#[cfg(feature = "mesh")]
pub struct EncodedPreview {
    pub source: AdmittedBrep,
    pub approximation: Approximation,
    pub bytes: Vec<u8>,
}

/// 🧊️ Encode a completed bounded preview through the shared Semio mesh and glTF codecs.
#[cfg(feature = "mesh")]
pub fn preview_glb(preview: Preview) -> Result<EncodedPreview, Refusal> {
    use semio_plugin::ArtifactSerializer;
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
    use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
    use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;
    let point = |[x, y, z]: [f64; 3]| SemioPoint3 { x, y, z };
    let primitive = SemioPrimitive { id: "preview-face".into(), topology: SemioTopology::Triangles, positions: preview.positions.into_iter().map(point).collect(), normals: preview.normals.into_iter().map(point).collect(), indices: preview.indices, ..SemioPrimitive::default() };
    let mesh = SemioMeshSnapshot { meshes: vec![SemioMesh { id: "brep-preview".into(), primitives: vec![primitive] }], ..SemioMeshSnapshot::default() };
    let gltf = semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&mesh)).map_err(|_| Refusal::Encoding)?;
    let bytes = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&gltf).map_err(|_| Refusal::Encoding)?;
    Ok(EncodedPreview { source: preview.source, approximation: preview.approximation, bytes })
}

#[path = "🏷️labels/🦀️.rs"]
pub mod bounded_labels;

#[path = "🔁️ring-census/🦀️.rs"]
mod bounded_ring_census;

#[path = "🔺️direct-glb/🦀️.rs"]
mod bounded_direct_glb;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
