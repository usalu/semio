//! 🧊️ Admission of an exact Semio BRep source with explicit frame and unit metadata.

use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{body::{body_from_snapshot_with_face_ids, bounded_spline_polyline}, BrepCurve, BrepSurface, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
pub use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::SemioBrepSnapshot;
use std::collections::{HashMap, HashSet};

pub use semio_s_artifact_stdio_semio_brep_schema::OriginalBrepReceiving;

#[path = "📦️carrier/🦀️.rs"]
mod carrier;
pub use carrier::{BrepSourceCarrier, SOURCE_CARRIER_HEADER_BYTES, SourceCarrierHeader, encode_source_carrier, parse_source_carrier, parse_source_header};

pub use semio_s_artifact_stdio_semio_brep_schema::schema::canonical_source::canonical_box_source_matches_topology;

#[path = "📥️inline-carrier/🦀️.rs"]
mod inline_carrier;
pub use inline_carrier::{parse_inline_carrier, parse_inline_header, CapturedClaim, ClaimCapture, InlineCarrierRefusal, INLINE_CARRIER_MAX_BYTES};

#[cfg(feature = "brep-picker")]
#[path = "📥️natural-header/🦀️.rs"]
mod natural_header;
#[cfg(feature = "brep-picker")]
pub use natural_header::NaturalBrepHeader;

#[cfg(feature = "brep-picker")]
#[path = "📦️natural-archive/🦀️.rs"]
mod natural_archive;
#[cfg(feature = "brep-picker")]
pub use natural_archive::NaturalBrepArchive;

#[path = "🧰️carrier-preparation/🦀️.rs"]
mod carrier_preparation;
pub use carrier_preparation::{PreparedSourceCarrier, SourceCarrierPreparation};

#[path = "🛬️inline-receiving/🦀️.rs"]
mod inline_receiving;
pub use inline_receiving::InlineBrepReceiving;

#[cfg(feature = "brep-picker")]
#[path = "📥️picker-pages/🦀️.rs"]
mod picker_pages;
#[cfg(feature = "brep-picker")]
pub use picker_pages::BrepPickerPages;

#[cfg(feature = "brep-picker")]
#[path = "🖼️picker-preview/🦀️.rs"]
mod picker_preview;
#[cfg(feature = "brep-picker")]
pub use picker_preview::BrepPickerPreview;

#[path = "📐️inline-planar/🦀️.rs"]
mod inline_planar;

#[path = "🖼️inline-preview/🦀️.rs"]
mod inline_preview;
pub use inline_preview::InlineBrepPreview;

#[path = "📏️inline-budget/🦀️.rs"]
mod inline_budget;
pub use inline_budget::{admit_inline_source_and_event, InlineAdmissionRefusal, INLINE_SOURCE_MAX_DECODED_BYTES};

pub use semio_s_artifact_stdio_semio_brep_schema::carrier::{Frame, Unit, MAX_SOURCE_PACK_BYTES};

/// 🚫️ The input cannot be retained for this admission path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal { SourceId, Unit, Frame, Topology, Tessellation, Encoding, PackLimit { bytes: usize, maximum: usize }, Face { source_id: String, kind: FaceFailure }, Cancelled, Unfinished }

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

/// 📎️ The glTF extension whose buffer view carries the original Semio BRep file.
pub const SOURCE_GLB_EXTENSION: &str = "SEMIO_brep";

const MAX_SOURCE_CARRIER_BYTES: usize = MAX_SOURCE_PACK_BYTES + carrier::MAX_SOURCE_ID_BYTES + SOURCE_CARRIER_HEADER_BYTES;

/// 🧭️ Retains the container position while exact authenticated reads are outstanding.
pub struct SourceCarrierLocator {
    locator: semio_framework_mesh_engine::io::binary::glb_document::GlbAttachmentLocator,
    finished: bool,
}

impl SourceCarrierLocator {
    /// 📏️ Starts the existing bounded GLB attachment locator for one exact file extent.
    pub fn new(length: usize) -> Result<Self, Refusal> {
        let locator = semio_framework_mesh_engine::io::binary::glb_document::GlbAttachmentLocator::new(length).map_err(|_| Refusal::Encoding)?;
        Ok(Self { locator, finished: false })
    }

    /// 📥️ Returns the next exact header or metadata range, or none after resolution.
    pub fn next_range(&self) -> Result<Option<std::ops::Range<usize>>, Refusal> {
        if self.finished { return Ok(None); }
        Ok(Some(match self.locator.next_header() {
            Some(range) => range,
            None => self.locator.metadata_range().map_err(|_| Refusal::Encoding)?,
        }))
    }

    /// 📎️ Accepts precisely the last requested bytes and returns the resolved attachment once ready.
    pub fn accept(&mut self, bytes: &[u8]) -> Result<Option<Option<std::ops::Range<usize>>>, Refusal> {
        if self.finished { return Err(Refusal::Encoding); }
        if self.locator.next_header().is_some() {
            self.locator.accept_header(bytes).map_err(|_| Refusal::Encoding)?;
            return Ok(None);
        }
        let range = self.locator.locate(bytes, SOURCE_GLB_EXTENSION, MAX_SOURCE_CARRIER_BYTES).map_err(|_| Refusal::Encoding)?;
        self.finished = true;
        Ok(Some(range))
    }
}

/// 🗺️ Locates the exact source in a GLB using only bounded reads of headers and metadata.
pub fn source_carrier_range(
    length: usize, mut read: impl FnMut(std::ops::Range<usize>) -> Result<Vec<u8>, Refusal>,
) -> Result<Option<std::ops::Range<usize>>, Refusal> {
    let mut locator = SourceCarrierLocator::new(length)?;
    loop {
        let range = locator.next_range()?.ok_or(Refusal::Encoding)?;
        if let Some(result) = locator.accept(&read(range)?)? { return Ok(result); }
    }
}

/// 📥️ Borrows and validates a Semio BRep source carrier embedded in a binary preview.
pub fn source_carrier_from_glb(bytes: &[u8]) -> Result<Option<(&[u8], BrepSourceCarrier<'_>)>, Refusal> {
    use semio_framework_mesh_engine::io::binary::glb_document::embedded_attachment;

    let Some(source) = embedded_attachment(bytes, SOURCE_GLB_EXTENSION, MAX_SOURCE_CARRIER_BYTES).map_err(|_| Refusal::Encoding)? else {
        return Ok(None);
    };
    Ok(Some((source, parse_source_carrier(source)?)))
}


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

#[path = "📐️conic-trims/🦀️.rs"]
mod conic_trims;

#[path = "🪟️axial-sheet/🦀️.rs"]
mod axial_sheet;

#[path = "🐚️mixed-shell/🦀️.rs"]
mod mixed_shell;

/// 📥️ Admit bounded planar and analytic curved faces as sheets or closed solids, retaining the exact source.
pub fn admit(source_id: &str, unit: &str, frame: &str, snapshot: SemioBrepSnapshot) -> Result<AdmittedBrep, Refusal> {
    if source_id.trim().is_empty() { return Err(Refusal::SourceId); }
    let unit = match unit { "m" => Unit::Metre, "mm" => Unit::Millimetre, _ => return Err(Refusal::Unit) };
    let frame = match frame { "right-handed-y-up" => Frame::YUp, "right-handed-z-up" => Frame::ZUp, _ => return Err(Refusal::Frame) };
    admit_snapshot(source_id, unit, frame, snapshot)
}

fn admit_snapshot(source_id: &str, unit: Unit, frame: Frame, snapshot: SemioBrepSnapshot) -> Result<AdmittedBrep, Refusal> {
    if snapshot.faces.iter().all(|face| matches!(&face.surface, BrepSurface::Plane { .. })) {
        validate_planar_snapshot(&snapshot, |_, _, _| Ok(()))?;
    } else if snapshot.faces.len() == 1 {
        axial_sheet::bounded_axial_sheet(&snapshot, inline_planar::MAX_PREVIEW_VERTICES, inline_planar::MAX_INDICES / 3)?;
    } else {
        mixed_shell::indexed_shell(&snapshot, inline_planar::MAX_PREVIEW_VERTICES, inline_planar::MAX_INDICES / 3)?;
    }
    Ok(AdmittedBrep { source_id: source_id.into(), unit, frame, snapshot })
}

struct PlanarFaceMesh {
    points: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
}

fn validate_planar_snapshot(
    snapshot: &SemioBrepSnapshot,
    project: impl FnMut(&semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepFace, &[[f64; 3]], &[[u32; 3]]) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    validate_planar_boundaries(snapshot, &HashMap::new(), project)
}

fn validate_planar_boundaries(
    snapshot: &SemioBrepSnapshot,
    shared: &HashMap<&str, Vec<[f64; 3]>>,
    mut project: impl FnMut(&semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepFace, &[[f64; 3]], &[[u32; 3]]) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let total = snapshot.vertices.len();
    if !(1..=16).contains(&snapshot.faces.len()) || total > 1024 || snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA
        || snapshot.edges.len() > 1024 || snapshot.loops.len() > 1024 || snapshot.coedges.len() > 1024
        || snapshot.shells.len() > snapshot.faces.len() || snapshot.solids.len() > snapshot.shells.len()
        || snapshot.next_label > u64::MAX - 5000
    {
        return Err(Refusal::Topology);
    }
    validate_body_labels(snapshot)?;
    let vertices: HashMap<_, _> = snapshot.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex)).collect();
    if vertices.len() != total || snapshot.vertices.iter().any(|vertex| vertex.id.is_empty() || ![vertex.point.x, vertex.point.y, vertex.point.z, vertex.tol].iter().all(|value| value.is_finite()) || vertex.tol <= 0.0) { return Err(Refusal::Topology); }
    let edges: HashMap<_, _> = snapshot.edges.iter().map(|edge| (edge.id.as_str(), edge)).collect();
    let loops: HashMap<_, _> = snapshot.loops.iter().map(|ring| (ring.id.as_str(), ring)).collect();
    if edges.len() != snapshot.edges.len() || loops.len() != snapshot.loops.len() { return Err(Refusal::Topology); }
    let mut used: HashMap<&str, (bool, u8)> = HashMap::new();
    let mut used_vertices = HashSet::new();
    let mut used_loops = HashSet::new();
    let mut solid_meshes = HashMap::new();
    for face in &snapshot.faces {
        let BrepSurface::Plane { origin, normal } = &face.surface else { return Err(Refusal::Topology) };
        let normal = [normal.x, normal.y, normal.z];
        let origin = [origin.x, origin.y, origin.z];
        let normal_squared = normal.iter().map(|value| value * value).sum::<f64>();
        if face.id.is_empty() || face.inner_loops.len() >= loops.len() || !face.tol.is_finite() || face.tol <= 0.0 || !origin.iter().chain(&normal).all(|value| value.is_finite()) || !normal_squared.is_finite() || normal_squared <= f64::EPSILON { return Err(Refusal::Topology); }
        let unit_normal = normal.map(|axis| axis / normal_squared.sqrt());
        let in_plane = |point: [f64; 3]| {
            let distance = (0..3).map(|axis| (point[axis] - origin[axis]) * unit_normal[axis]).sum::<f64>();
            distance.is_finite() && distance.abs() <= face.tol
        };
        let mut face_edges = HashSet::new();
        let mut face_vertices = HashSet::new();
        let mut rings = Vec::with_capacity(1 + face.inner_loops.len());
        for ring_id in topology::face_loop_ids(face) {
            let ring = loops.get(ring_id).ok_or(Refusal::Topology)?;
            let count = ring.edges.len();
            if ring_id.is_empty() || !(1..=conic_trims::MAX_RING_POINTS).contains(&count) || !used_loops.insert(ring_id) {
                return Err(Refusal::Topology);
            }
            let mut chain = Vec::with_capacity(count);
            let mut points = Vec::with_capacity(count);
            for link in &ring.edges {
                let edge = edges.get(link.edge.as_str()).ok_or(Refusal::Topology)?;
                if edge.id.is_empty() || !face_edges.insert(edge.id.as_str()) || !vertices.contains_key(edge.start_vertex.as_str()) || !vertices.contains_key(edge.end_vertex.as_str()) || !edge.tol.is_finite() || edge.tol <= 0.0 { return Err(Refusal::Topology); }
                let orientation = link.orientation == face.orientation;
                match used.get_mut(edge.id.as_str()) {
                    None => { used.insert(edge.id.as_str(), (orientation, 1)); }
                    Some((first, count)) if *count == 1 && *first != orientation => *count = 2,
                    Some(_) => return Err(Refusal::Topology),
                }
                let endpoints = [&edge.start_vertex, &edge.end_vertex].map(|id| {
                    let vertex = &vertices[id.as_str()].point;
                    [vertex.x, vertex.y, vertex.z]
                });
                let closed = edge.start_vertex == edge.end_vertex;
                let start_index = points.len();
                match &edge.curve {
                    BrepCurve::Line { origin, direction } if !closed => {
                        validate_line_trim([origin.x, origin.y, origin.z], [direction.x, direction.y, direction.z], endpoints, edge.tol)?;
                        if points.len() == conic_trims::MAX_RING_POINTS { return Err(Refusal::Topology); }
                        points.push(endpoints[usize::from(!link.orientation)]);
                    }
                    BrepCurve::Circle { center, axis, radius } => {
                        conic_trims::append_circle(&mut points, [center.x, center.y, center.z], [axis.x, axis.y, axis.z],
                            *radius, edge.tol, endpoints[0], endpoints[1], closed, link.orientation)?;
                    }
                    ellipse @ BrepCurve::Ellipse { .. } => {
                        conic_trims::append_ellipse(&mut points, ellipse, edge.tol, endpoints, closed, link.orientation)?;
                    }
                    spline @ BrepCurve::Nurbs { control_points, .. } => {
                        if control_points.len() > 24 || !control_points.iter().all(|p| in_plane([p.x, p.y, p.z])) {
                            return Err(Refusal::Topology);
                        }
                        let remaining = conic_trims::MAX_RING_POINTS - points.len();
                        let mut polyline = bounded_spline_polyline(spline, endpoints, closed, edge.tol,
                            conic_trims::CHORDAL_DEFLECTION, remaining + 1).map_err(|_| Refusal::Topology)?;
                        if !link.orientation { polyline.reverse(); }
                        polyline.pop();
                        points.extend(polyline);
                    }
                    _ => return Err(Refusal::Topology),
                }
                if let Some(samples) = shared.get(link.edge.as_str()) {
                    points.truncate(start_index);
                    let count = samples.len() - 1;
                    if points.len() + count > conic_trims::MAX_RING_POINTS { return Err(Refusal::Topology); }
                    if link.orientation { points.extend_from_slice(&samples[..count]); }
                    else { points.extend(samples.iter().rev().take(count).copied()); }
                }
                let start = if link.orientation { edge.start_vertex.as_str() } else { edge.end_vertex.as_str() };
                if !face_vertices.insert(start) { return Err(Refusal::Topology); }
                used_vertices.insert(start);
                chain.push(if link.orientation { (&edge.start_vertex, &edge.end_vertex) } else { (&edge.end_vertex, &edge.start_vertex) });
            }
            if (0..count).any(|index| chain[index].1 != chain[(index + 1) % count].0) { return Err(Refusal::Topology); }
            if points.len() < 3 || !points.iter().copied().all(in_plane) {
                return Err(Refusal::Topology);
            }
            rings.push(points);
        }
        let mut rings = rings.into_iter();
        let mut points = rings.next().ok_or(Refusal::Topology)?;
        let holes: Vec<_> = rings.collect();
        let triangles = semio_framework_mesh_engine::face_triangulation::triangulate_face(&points, &holes)
            .map_err(|_| Refusal::Topology)?;
        if triangles.is_empty() { return Err(Refusal::Topology); }
        points.extend(holes.into_iter().flatten());
        project(face, &points, &triangles)?;
        if !snapshot.solids.is_empty() { solid_meshes.insert(face.id.as_str(), PlanarFaceMesh { points, triangles }); }
    }
    if used.len() != edges.len() || used_vertices.len() != total || used_loops.len() != loops.len() { return Err(Refusal::Topology); }
    topology::check_coedges(snapshot, &loops, false)?;
    topology::check_closed_solids(snapshot, &loops, &solid_meshes, 4)?;
    let (body, _) = body_from_snapshot_with_face_ids(snapshot).map_err(|_| Refusal::Topology)?;
    if body.shells.len() != snapshot.shells.len() || body.solids.len() != snapshot.solids.len() { return Err(Refusal::Topology); }
    topology::check_planar_trims(&body)?;
    Ok(())
}

fn validate_body_labels(snapshot: &SemioBrepSnapshot) -> Result<(), Refusal> {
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
    Ok(())
}

fn validate_line_trim(origin: [f64; 3], direction: [f64; 3], endpoints: [[f64; 3]; 2], tolerance: f64) -> Result<(), Refusal> {
    let squared = direction.iter().map(|value| value * value).sum::<f64>();
    if !squared.is_finite() || squared <= f64::EPSILON || origin.iter().any(|value| !value.is_finite()) { return Err(Refusal::Topology); }
    for point in endpoints {
        let offset: [f64; 3] = std::array::from_fn(|i| point[i] - origin[i]);
        let cross: [f64; 3] = std::array::from_fn(|i| {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            offset[j] * direction[k] - offset[k] * direction[j]
        });
        let distance = cross.iter().map(|value| value * value).sum::<f64>().sqrt() / squared.sqrt();
        let parameter = (0..3).map(|i| offset[i] * direction[i]).sum::<f64>() / squared;
        if !distance.is_finite() || distance > tolerance || !parameter.is_finite() || parameter.abs() >= 1e6 {
            return Err(Refusal::Topology);
        }
    }
    Ok(())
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

#[path = "♻️preview-retirement/🦀️.rs"]
mod preview_retirement;

#[path = "📋️preview-mesh/🦀️.rs"]
mod preview_mesh;

#[path = "📋️preview-values/🦀️.rs"]
mod preview_values;
pub use preview_values::PreviewValues;

/// 🔺️ A derived preview and its unchanged source. Coordinates are metres in glTF Y-up space.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    source: AdmittedBrep,
    positions: PreviewValues<[f64; 3]>,
    normals: PreviewValues<[f64; 3]>,
    indices: PreviewValues<u32>,
    approximation: Approximation,
}

impl Preview {
    /// 🧊️ The admitted source retained by this preview.
    pub fn source(&self) -> &AdmittedBrep { &self.source }
    /// 📍️ Positions in glTF coordinates.
    pub fn positions(&self) -> &PreviewValues<[f64; 3]> { &self.positions }
    /// 🧭️ Normals in glTF coordinates.
    pub fn normals(&self) -> &PreviewValues<[f64; 3]> { &self.normals }
    /// 🔺️ Triangle indices.
    pub fn indices(&self) -> &PreviewValues<u32> { &self.indices }
    /// 📣️ The unavoidable approximation.
    pub fn approximation(&self) -> Approximation { self.approximation }
}

struct PendingPreviewMesh {
    mesh: semio_framework_3d_brep_representation::contract::MeshTransfer,
    conversion: preview_mesh::PreviewMesh,
    retirement: preview_retirement::TessellationRetirement,
    retired: usize,
    base: usize,
    maximum_chordal: f64,
}

/// 🧵️ A bounded preview job over the admitted source.
pub struct PreviewJob {
    source: AdmittedBrep,
    body: semio_framework_3d_brep_representation::topology::Body,
    faces: Vec<(String, semio_framework_3d_brep_representation::arena::FaceId)>,
    current: usize,
    job: Option<semio_framework_3d_brep_tessellation::TessellationJob>,
    pending: Option<PendingPreviewMesh>,
    last_done: usize,
    last_total: usize,
    positions: PreviewValues<[f64; 3]>,
    normals: PreviewValues<[f64; 3]>,
    indices: PreviewValues<u32>,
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
        Ok(Self { source, body, faces, current: 0, job: Some(semio_framework_3d_brep_tessellation::TessellationJob::new(0.01)), pending: None, last_done: 0, last_total: 0, positions: PreviewValues::default(), normals: PreviewValues::default(), indices: PreviewValues::default(), maximum_chordal: 0.0, cancelled: false, failure: None })
    }

    /// 🪪️ Source identity of the face at a progress index.
    pub fn source_face_id(&self, index: usize) -> Option<&str> { self.faces.get(index).map(|face| face.0.as_str()) }

    /// ⏱️ Spend at most one face job budget and report its progress.
    pub fn step(&mut self, budget: usize) -> Result<Progress, Refusal> {
        use semio_framework_3d_brep_tessellation::{TessellationInput, TessellationPhase, TessellationStep};
        if let Some(error) = &self.failure { return Err(error.clone()); }
        let index = self.current.min(self.faces.len() - 1);
        if self.cancelled { return Ok(Progress { done: self.last_done, total: self.last_total, face_index: index, faces_total: self.faces.len(), phase: Phase::Cancelled }); }
        if let Some(pending) = self.pending.as_mut() {
            let before = pending.conversion.done();
            let converted = match pending.conversion.step(&pending.mesh.position, &pending.mesh.normal, &pending.mesh.index, budget) {
                Ok(complete) => complete,
                Err(()) => return Err(self.fail(index, FaceFailure::InvalidMesh)),
            };
            let spent = pending.conversion.done() - before;
            let mut retired = false;
            if converted {
                for _ in 0..budget - spent {
                    let (complete, progressed) = match pending.retirement.step() {
                        Ok(result) => result,
                        Err(()) => return Err(self.fail(index, FaceFailure::Kernel)),
                    };
                    retired = complete;
                    pending.retired += usize::from(progressed);
                    if retired { break; }
                }
            }
            self.last_done = pending.base + pending.conversion.done() + pending.retired;
            self.last_total = if converted { self.last_done + usize::from(!retired) } else { pending.base + pending.conversion.total() + 1 };
            if retired {
                let pending = self.pending.take().unwrap();
                let (positions, normals, indices) = pending.conversion.finish();
                self.positions.push_chunk(positions);
                self.normals.push_chunk(normals);
                self.indices.push_chunk(indices);
                self.maximum_chordal = self.maximum_chordal.max(pending.maximum_chordal);
                self.current += 1;
                let done = self.last_done;
                let total = self.last_total;
                let phase = if self.current < self.faces.len() {
                    self.job = Some(semio_framework_3d_brep_tessellation::TessellationJob::new(0.01));
                    self.last_done = 0;
                    self.last_total = 0;
                    Phase::FaceComplete
                } else { Phase::Complete };
                return Ok(Progress { done, total, face_index: index, faces_total: self.faces.len(), phase });
            }
            return Ok(Progress { done: self.last_done, total: self.last_total, face_index: index, faces_total: self.faces.len(), phase: Phase::Packing });
        }
        let Some(job) = self.job.as_mut() else { return Ok(Progress { done: self.last_done, total: self.last_total, face_index: index, faces_total: self.faces.len(), phase: Phase::Complete }); };
        let result = match job.step(&self.body, TessellationInput::Face(self.faces[index].1), budget) {
            Ok(result) => result,
            Err(_) => return Err(self.fail(index, FaceFailure::Kernel)),
        };
        let progress = match result { TessellationStep::Working(progress) | TessellationStep::Done(progress) | TessellationStep::Cancelled(progress) => progress };
        self.last_done = progress.units_done;
        self.last_total = progress.units_total;
        let phase = match progress.phase { TessellationPhase::CollectingTopology => Phase::Collecting, TessellationPhase::SamplingEdges => Phase::Sampling, TessellationPhase::MeshingFaces => Phase::Meshing, TessellationPhase::PackingEdges => Phase::Packing, TessellationPhase::Complete => Phase::Complete, TessellationPhase::Cancelled => Phase::Cancelled };
        if phase != Phase::Complete { return Ok(Progress { done: self.last_done, total: self.last_total, face_index: index, faces_total: self.faces.len(), phase }); }
        let Some((mesh, report)) = self.job.as_mut().unwrap().take_mesh() else { return Err(self.fail(index, FaceFailure::Kernel)); };
        if report.unconverged_faces != 0 || report.capped_edges != 0 || report.skipped_holes != 0 { return Err(self.fail(index, FaceFailure::Incomplete { unconverged_faces: report.unconverged_faces, capped_edges: report.capped_edges, skipped_holes: report.skipped_holes })); }
        if !report.deflection.is_finite() || report.deflection <= 0.0 || !report.max_chordal.is_finite() || mesh.position.len() % 3 != 0 || (!self.positions.is_empty() && self.normals.is_empty() != mesh.normal.is_empty()) || !within_mesh_limits(self.positions.len(), mesh.position.len() / 3, self.indices.len(), mesh.index.len()) { return Err(self.fail(index, FaceFailure::InvalidMesh)); }
        let Ok(offset) = u32::try_from(self.positions.len()) else { return Err(self.fail(index, FaceFailure::InvalidMesh)); };
        let scale = match self.source.unit { Unit::Metre => 1.0, Unit::Millimetre => 0.001 };
        let Ok(conversion) = preview_mesh::PreviewMesh::new(&mesh.position, &mesh.normal, &mesh.index, offset, scale, self.source.frame == Frame::ZUp) else { return Err(self.fail(index, FaceFailure::InvalidMesh)); };
        let base = progress.units_done.max(progress.units_total);
        let Some(total) = base.checked_add(conversion.total()).and_then(|total| total.checked_add(1)) else { return Err(self.fail(index, FaceFailure::InvalidMesh)); };
        self.last_done = base;
        self.last_total = total;
        let retirement = preview_retirement::TessellationRetirement::new(self.job.take().unwrap().detach_retirement());
        self.pending = Some(PendingPreviewMesh { mesh, conversion, retirement, retired: 0, base, maximum_chordal: report.max_chordal });
        Ok(Progress { done: self.last_done, total: self.last_total, face_index: index, faces_total: self.faces.len(), phase: Phase::Packing })
    }

    /// 🛑️ Stop an unfinished preview; the source itself remains unchanged.
    pub fn cancel(&mut self) { if self.failure.is_none() && (self.job.is_some() || self.pending.is_some()) { if let Some(job) = self.job.as_mut() { job.cancel(); } self.cancelled = true; } }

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
    let primitive = SemioPrimitive { id: "preview-face".into(), topology: SemioTopology::Triangles, positions: preview.positions.iter().copied().map(point).collect(), normals: preview.normals.iter().copied().map(point).collect(), indices: preview.indices.iter().copied().collect(), ..SemioPrimitive::default() };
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

#[cfg(test)]
#[path = "🧪️tests/preview-values.rs"]
mod preview_values_tests;

#[cfg(test)]
#[path = "🧪️tests/preview-mesh.rs"]
mod preview_mesh_tests;

#[cfg(test)]
#[path = "🧪️tests/preview-retirement.rs"]
mod preview_retirement_tests;

#[cfg(test)]
#[path = "🧪️tests/source-carrier-locator.rs"]
mod source_carrier_locator_tests;
