//! 🛰️ Typed conversion edges of `s.process.process3d@1/*` to and from the `s.stdio.semio@v1` hubs `brep`, `mesh` and `flow`.
//! Process coordinates and both geometry hubs share one convention: metres, right-handed, Z up; no axis or unit is converted.

use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_3d_brep_engine::Brep;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_s_artifact_process_process3d_inferences::{replay_tree, ProcessKernelReplay, ProcessTreeReplay};
use semio_s_artifact_process_process3d_model::snapshot::{self, Process3dSnapshot, ProcessMeasure, ProcessWorkingScene, Stock, Workshop, WorkingSolid, PROCESS3D_DIALECT};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// 🧊️ The boundary-representation hub.
pub const BREP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };
/// 🔺️ The triangle-mesh hub.
pub const MESH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
/// 🌊️ The node-and-link hub.
pub const FLOW_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("flow") };

/// 📏️ Chord deflection of an exported mesh, in metres.
pub const MESH_DEFLECTION: f64 = 0.001;
/// 🧵️ Distance under which imported mesh vertices are one vertex, in metres.
pub const WELD_DISTANCE: f64 = 1.0e-6;

fn refuse(reason: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("process3d hubs: {reason}")))
}

fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: message.into(), expected: None, scope: FaultScope::default() }
}

fn binary(payload: &IoPayload) -> Result<&[u8], IoError> {
    match payload {
        IoPayload::Binary(bytes) => Ok(bytes),
        IoPayload::Text(_) => Err(refuse("expected a binary snapshot pack")),
    }
}

//#region 📤️Export
fn document_losses(from: &Process3dSnapshot) -> Vec<Diagnostic> {
    let mut losses = vec![loss("process3d.hub.stock-identity", "the stock id, label and material are not carried")];
    if from.workshop != Workshop::default() {
        losses.push(loss("process3d.hub.workshop", "the workshop machines and capabilities are not carried"));
    }
    losses
}

fn workpiece(from: &Process3dSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(ProcessKernelReplay, ProcessTreeReplay, Vec<Diagnostic>), IoError> {
    control.checkpoint().map_err(IoError::from_value_error)?;
    let scene = snapshot::process_working_scene_from_snapshot(from);
    let mut session = ProcessKernelReplay::new();
    let replayed = replay_tree(&mut session, &scene, None).map_err(refuse)?;
    replayed.require_no_failure().map_err(refuse)?;
    control.checkpoint().map_err(IoError::from_value_error)?;
    let mut losses = document_losses(from);
    if !scene.steps.is_empty() {
        losses.push(loss("process3d.hub.timeline", "the process steps are applied to the geometry and their history is not carried"));
    }
    if replayed.pieces.iter().any(|piece| piece.attachment) {
        losses.push(loss("process3d.hub.attachments", "attached components that are not part of a workpiece leaf are not carried"));
    }
    if replayed.leaves().next().is_none() {
        return Err(refuse("no material is left to export"));
    }
    Ok((session, replayed, losses))
}

fn append_solid(into: &mut SemioBrepSnapshot, mut piece: SemioBrepSnapshot, prefix: &str) {
    let name = |id: &mut String| {
        if !id.is_empty() {
            id.insert_str(0, prefix);
        }
    };
    piece.vertices.iter_mut().for_each(|vertex| name(&mut vertex.id));
    piece.edges.iter_mut().for_each(|edge| {
        name(&mut edge.id);
        name(&mut edge.start_vertex);
        name(&mut edge.end_vertex);
    });
    piece.loops.iter_mut().for_each(|ring| {
        name(&mut ring.id);
        ring.edges.iter_mut().for_each(|member| name(&mut member.edge));
    });
    piece.faces.iter_mut().for_each(|face| {
        name(&mut face.id);
        name(&mut face.outer_loop);
        face.inner_loops.iter_mut().for_each(name);
    });
    piece.shells.iter_mut().for_each(|shell| {
        name(&mut shell.id);
        shell.faces.iter_mut().for_each(|member| name(&mut member.face));
    });
    piece.solids.iter_mut().for_each(|solid| {
        name(&mut solid.id);
        solid.shells.iter_mut().for_each(|member| name(&mut member.shell));
    });
    piece.coedges.iter_mut().for_each(|coedge| {
        name(&mut coedge.id);
        name(&mut coedge.edge);
        name(&mut coedge.loop_id);
        name(&mut coedge.next);
        name(&mut coedge.prev);
    });
    into.vertices.append(&mut piece.vertices);
    into.edges.append(&mut piece.edges);
    into.loops.append(&mut piece.loops);
    into.faces.append(&mut piece.faces);
    into.shells.append(&mut piece.shells);
    into.solids.append(&mut piece.solids);
    into.coedges.append(&mut piece.coedges);
}

/// 🧊️ `s.process.process3d@1/*` → `s.stdio.semio@v1/brep`: every workpiece left after the last step, as exact solids.
pub struct Process3dIntoSemioBrep;

impl Serializer<Process3dSnapshot> for Process3dIntoSemioBrep {
    const INTO: Dialect = BREP_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Process3dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (session, replayed, diagnostics) = workpiece(from, control)?;
        let mut pieces = Vec::new();
        for piece in replayed.leaves() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            pieces.push(snapshot_from_body(&session.kernel().export_shape(&piece.handle).map_err(refuse)?.body));
        }
        let brep = if pieces.len() == 1 {
            pieces.remove(0)
        } else {
            let mut merged = SemioBrepSnapshot { schema: STDIO_SEMIOBREP_DOCUMENT_SCHEMA.into(), vertices: Vec::new(), edges: Vec::new(), loops: Vec::new(), faces: Vec::new(), shells: Vec::new(), solids: Vec::new(), coedges: Vec::new(), next_label: 0 };
            pieces.into_iter().enumerate().for_each(|(index, piece)| append_solid(&mut merged, piece, &format!("p{index}-")));
            merged
        };
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&brep)), diagnostics })
    }
}

/// 🔺️ `s.process.process3d@1/*` → `s.stdio.semio@v1/mesh`: one mesh per workpiece, tessellated within [`MESH_DEFLECTION`].
pub struct Process3dIntoSemioMesh;

impl Serializer<Process3dSnapshot> for Process3dIntoSemioMesh {
    const INTO: Dialect = MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Process3dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (session, replayed, mut diagnostics) = workpiece(from, control)?;
        diagnostics.push(loss("process3d.hub.tessellation", format!("curved faces are approximated by triangles within {MESH_DEFLECTION} m")));
        let mut mesh = SemioMeshSnapshot::default();
        for (index, piece) in replayed.leaves().enumerate() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let transfer = session.kernel().tessellate(&piece.handle, MESH_DEFLECTION).map_err(refuse)?;
            if transfer.index.is_empty() {
                return Err(refuse("a workpiece tessellated without faces"));
            }
            let points = |values: &[f32]| values.chunks_exact(3).map(|point| SemioPoint3 { x: point[0].into(), y: point[1].into(), z: point[2].into() }).collect();
            let primitive = SemioPrimitive { id: format!("piece-{index}-surface"), topology: SemioTopology::Triangles, positions: points(&transfer.position), normals: points(&transfer.normal), indices: transfer.index, ..SemioPrimitive::default() };
            mesh.meshes.push(SemioMesh { id: format!("piece-{index}"), primitives: vec![primitive] });
        }
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&mesh)), diagnostics })
    }
}

/// 🌊️ `s.process.process3d@1/*` → `s.stdio.semio@v1/flow`: one node per step with its parameters, one link per consumed piece.
pub struct Process3dIntoSemioFlow;

impl Serializer<Process3dSnapshot> for Process3dIntoSemioFlow {
    const INTO: Dialect = FLOW_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Process3dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let flow = snapshot::genesis_process3d_child_pack(from, "steps", &from.steps.child_id).ok_or_else(|| refuse("the steps child does not belong to this document"))?;
        let mut diagnostics = document_losses(from);
        diagnostics.push(loss("process3d.hub.stock-geometry", "the stock solid and its placement are not carried"));
        if from.step_payloads.iter().any(|step| matches!(step.measure, ProcessMeasure::Cut { .. } | ProcessMeasure::Attach { .. })) {
            diagnostics.push(loss("process3d.hub.tool-geometry", "cut tools and attached components are named by child id, their solids are not carried"));
        }
        Ok(IoOutcome { value: IoPayload::Binary(flow), diagnostics })
    }
}
//#endregion 📤️Export

//#region 📥️Import
fn document_with_stock(label: &str, solid: WorkingSolid) -> Process3dSnapshot {
    let stock = Stock { label: label.into(), solid, ..Stock::default() };
    snapshot::process_working_scene_to_snapshot(&ProcessWorkingScene { stock, steps: Vec::new() }, Workshop::default())
}

fn stock_from_brep(brep: &SemioBrepSnapshot) -> Result<WorkingSolid, IoError> {
    match brep.solids.len() {
        0 => return Err(refuse("the geometry has no closed solid for a workpiece")),
        1 => {}
        count => return Err(refuse(format!("a process has one stock, the geometry has {count} solids"))),
    }
    let solid = snapshot::pack_imported_brep(brep).ok_or_else(|| refuse(format!("the solid exceeds the document budget of {} bytes", snapshot::PROCESS3D_IMPORTED_BREP_PACK_BYTES)))?;
    let WorkingSolid::ImportedSolid { brep_pack } = &solid else { return Err(refuse("the solid was not captured")) };
    snapshot::restore_imported_brep(&mut Brep::new(), brep_pack).ok_or_else(|| refuse("the solid does not rebuild in the kernel"))?;
    Ok(solid)
}

fn missing_process() -> Diagnostic {
    loss("process3d.hub.no-process", "the source carries no process: the document has a default workshop, no steps and no stock material")
}

/// 🧊️ `s.stdio.semio@v1/brep` → `s.process.process3d@1/*`: the one solid becomes the stock of a new process.
pub struct SemioBrepIntoProcess3d;

impl Deserializer<Process3dSnapshot> for SemioBrepIntoProcess3d {
    const FROM: Dialect = BREP_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Process3dSnapshot> {
        let brep = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(binary(payload)?).map_err(refuse)?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        Ok(IoOutcome { value: document_with_stock("Imported B-Rep", stock_from_brep(&brep)?), diagnostics: vec![missing_process()] })
    }
}

struct Soup {
    points: Vec<[f64; 3]>,
    triangles: Vec<[usize; 3]>,
    diagnostics: Vec<Diagnostic>,
}

fn welded_triangles(mesh: &SemioMeshSnapshot) -> Result<Soup, IoError> {
    let mut soup = Soup { points: Vec::new(), triangles: Vec::new(), diagnostics: Vec::new() };
    let mut welded = BTreeMap::<[i64; 3], usize>::new();
    let mut skipped = false;
    let mut shading = !mesh.materials.is_empty() || !mesh.textures.is_empty();
    for primitive in mesh.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        shading |= !primitive.normals.is_empty() || !primitive.uvs.is_empty() || !primitive.colors.is_empty();
        let order: Vec<usize> = if primitive.indices.is_empty() { (0..primitive.positions.len()).collect() } else { primitive.indices.iter().map(|&index| index as usize).collect() };
        let corners: Vec<[usize; 3]> = match primitive.topology {
            SemioTopology::Triangles => order.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
            SemioTopology::TriangleStrip => order.windows(3).enumerate().map(|(i, c)| if i % 2 == 0 { [c[0], c[1], c[2]] } else { [c[1], c[0], c[2]] }).collect(),
            SemioTopology::TriangleFan => order.get(1..).unwrap_or_default().windows(2).map(|c| [order[0], c[0], c[1]]).collect(),
            SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => {
                skipped = true;
                continue;
            }
        };
        for triangle in corners {
            let mut ids = [0usize; 3];
            for (id, corner) in ids.iter_mut().zip(triangle) {
                let p = primitive.positions.get(corner).ok_or_else(|| refuse("a triangle index is out of range"))?;
                let point = [p.x, p.y, p.z];
                if !point.iter().all(|value| value.is_finite()) {
                    return Err(refuse("a vertex is not finite"));
                }
                *id = *welded.entry(point.map(|value| (value / WELD_DISTANCE).round() as i64)).or_insert_with(|| {
                    soup.points.push(point);
                    soup.points.len() - 1
                });
            }
            if ids[0] != ids[1] && ids[1] != ids[2] && ids[2] != ids[0] {
                soup.triangles.push(ids);
            }
        }
    }
    if skipped {
        soup.diagnostics.push(loss("process3d.hub.non-surface", "point and line primitives are not carried"));
    }
    if shading {
        soup.diagnostics.push(loss("process3d.hub.shading", "normals, texture coordinates, colours, materials and textures are not carried"));
    }
    Ok(soup)
}

fn require_one_closed_body(triangles: &[[usize; 3]]) -> Result<(), IoError> {
    let mut edges = BTreeMap::<(usize, usize), usize>::new();
    for t in triangles {
        for (from, to) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *edges.entry((from, to)).or_default() += 1;
        }
    }
    if triangles.is_empty() || edges.iter().any(|(&(from, to), &count)| count != 1 || edges.get(&(to, from)) != Some(&1)) {
        return Err(refuse("the mesh is not a closed, consistently oriented surface, so it bounds no workpiece"));
    }
    let mut next = BTreeMap::<usize, Vec<usize>>::new();
    edges.keys().for_each(|&(from, to)| next.entry(from).or_default().push(to));
    let mut seen = BTreeSet::new();
    let mut open = vec![triangles[0][0]];
    while let Some(vertex) = open.pop() {
        if seen.insert(vertex) {
            open.extend(next[&vertex].iter().copied());
        }
    }
    if seen.len() != next.len() {
        return Err(refuse("a process has one stock, the mesh has several separate bodies"));
    }
    Ok(())
}

fn signed_volume(soup: &Soup) -> f64 {
    soup.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|index| soup.points[index]);
        a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
    }).sum::<f64>() / 6.0
}

/// 🔺️ `s.stdio.semio@v1/mesh` → `s.process.process3d@1/*`: one closed triangle surface becomes a faceted solid stock.
pub struct SemioMeshIntoProcess3d;

impl Deserializer<Process3dSnapshot> for SemioMeshIntoProcess3d {
    const FROM: Dialect = MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Process3dSnapshot> {
        let mesh = <SemioMeshSnapshot as pack::snapshot::ArtifactPack>::decode_pack(binary(payload)?).map_err(refuse)?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        let mut soup = welded_triangles(&mesh)?;
        require_one_closed_body(&soup.triangles)?;
        if signed_volume(&soup) < 0.0 {
            soup.triangles.iter_mut().for_each(|triangle| triangle.swap(1, 2));
            soup.diagnostics.push(loss("process3d.hub.orientation", "the surface faced inwards and was turned outwards"));
        }
        let text: String = soup.points.iter().map(|p| format!("v {} {} {}\n", p[0], p[1], p[2])).chain(soup.triangles.iter().map(|t| format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1))).collect();
        let mut kernel = Brep::new();
        let handle = kernel.import_obj_sync(&text, WELD_DISTANCE).map_err(refuse)?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        let solid = stock_from_brep(&snapshot_from_body(&kernel.export_shape(&handle).map_err(refuse)?.body))?;
        let mut diagnostics = soup.diagnostics;
        diagnostics.push(loss("process3d.hub.faceted", "curved surfaces stay the planar facets of the source mesh"));
        diagnostics.push(missing_process());
        Ok(IoOutcome { value: document_with_stock("Imported mesh", solid), diagnostics })
    }
}
//#endregion 📥️Import

/// 🚪️ Every hub edge of the process3d artifact, built once.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        vec![
            serializer_entry::<Process3dSnapshot, Process3dIntoSemioBrep>(PROCESS3D_DIALECT),
            deserializer_entry::<Process3dSnapshot, SemioBrepIntoProcess3d>(PROCESS3D_DIALECT),
            serializer_entry::<Process3dSnapshot, Process3dIntoSemioMesh>(PROCESS3D_DIALECT),
            deserializer_entry::<Process3dSnapshot, SemioMeshIntoProcess3d>(PROCESS3D_DIALECT),
            serializer_entry::<Process3dSnapshot, Process3dIntoSemioFlow>(PROCESS3D_DIALECT),
        ]
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
