//! 🕸️ The typed conversion edges between `s.cad.cad` and the semio hubs `brep`, `mesh` and `drawing`.
//!
//! CAD is metres, Z up and right-handed; no edge changes units or axes, and a drawing is the world XY plane (y up).

use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef, Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry_composed, serializer_entry, ArchiveChildren, ComposedDeserializer, ComposedMember, ComposedSnapshot, IoEntry, IoRunControl, Serializer};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_cad_cad_model::geometry::{semio_model_snapshot_from_objects, CadObject, CadObjectName, CadPrimitiveSlot};
use semio_s_artifact_cad_cad_model::snapshot::{cad_brep_child, cad_drawing_child, cad_model_child, cad_named_pane_child, cad_pane_model, cad_pane_model_slot, empty_cad_snapshot, CadPaneId, CadSnapshot, CAD_DIALECT, CAD_DRAWINGS_SLOT};
use semio_s_artifact_cad_cad_play::{cad_bundled_pane_scene, cad_bundled_pane_topology, cad_genesis_child_pack, CadComposedPane};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioTransform};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawLayer, DrawNode, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::OnceLock;
use semio_s_artifact_cad_cad_model::snapshot::CAD_TESSELLATION_TOLERANCE;

const MEMBER_SCHEMA: &str = "stdio.semio";
const HUB_BREP: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };
const HUB_DRAWING: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const HUB_MESH: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const NATIVE: Dialect = Dialect { artifact_kind: CAD_DIALECT.artifact_kind, standard: StandardId("1"), subset: SubsetId("*") };

/// 🛤️ Every hub edge of the CAD artifact.
pub fn io_entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        vec![
            serializer_entry::<CadSnapshot, CadIntoBrep>(NATIVE),
            deserializer_entry_composed::<CadSnapshot, CadFromBrep>(),
            serializer_entry::<CadSnapshot, CadIntoMesh>(NATIVE),
            serializer_entry::<CadSnapshot, CadIntoDrawing>(NATIVE),
            deserializer_entry_composed::<CadSnapshot, CadFromDrawing>(),
        ]
    })
}

//#region 🔖️Support
fn refused(message: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.to_string()))
}

fn dropped(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(0, 0), message);
    diagnostic.severity = Severity::Warning;
    diagnostic
}

fn emit<S: pack::snapshot::ArtifactPack>(value: &S, diagnostics: Vec<Diagnostic>, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
    let bytes = value.encode_pack();
    control.encode().map_err(IoError::from_value_error)?.charge(bytes.len()).map_err(IoError::from_value_error)?;
    Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics })
}

fn receive<S: pack::snapshot::ArtifactPack>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> Result<S, IoError> {
    let IoPayload::Binary(bytes) = payload else { return Err(refused("a semio hub payload is a binary pack")) };
    control.checkpoint().map_err(IoError::from_value_error)?;
    S::decode_pack(bytes).map_err(refused)
}

/// 🫄️ A semio child of an imported document as a composed member.
fn packed<S: pack::snapshot::ArtifactPack>(slot: &str, child_id: &str, reference: ArtifactRef, content: &S, control: &mut IoRunControl<'_, '_>) -> Result<ComposedMember, IoError> {
    control.checkpoint().map_err(IoError::from_value_error)?;
    let pack = content.encode_pack();
    control.encode().map_err(IoError::from_value_error)?.charge(pack.len()).map_err(IoError::from_value_error)?;
    Ok(ComposedMember { slot: slot.into(), child_id: child_id.into(), reference, schema: MEMBER_SCHEMA.into(), pack })
}
//#endregion 🔖️Support

//#region 🔖️Document
/// 📄️ A CAD document with the content of its owned children, read from the archive and, for bundled documents, from their genesis.
struct Document {
    panes: Vec<(CadPaneId, CadComposedPane)>,
    drawings: Vec<SemioDrawingSnapshot>,
    diagnostics: Vec<Diagnostic>,
}

fn member<T: pack::snapshot::ArtifactPack>(snapshot: &CadSnapshot, children: &ArchiveChildren, slot: &str, child_id: &str, bundled: bool, diagnostics: &mut Vec<Diagnostic>) -> Result<Option<T>, IoError> {
    let pack = match children.envelope(slot, child_id) {
        Some(envelope) => semio_framework_async::poll::resolve_ready(semio_os_kernel::os_store::serialization::decode_document_pack_bytes(envelope)).map_err(refused)?.0,
        None => {
            if !bundled {
                diagnostics.push(dropped("s.cad.io.child-absent", format!("the {slot} child {child_id} was not supplied; its content is missing from the result")));
            }
            match cad_genesis_child_pack(snapshot, slot, child_id) {
                Some(pack) => pack,
                None => return Ok(None),
            }
        }
    };
    T::decode_pack(&pack).map(Some).map_err(refused)
}

fn read_document(snapshot: &CadSnapshot, children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> Result<Document, IoError> {
    let mut diagnostics = Vec::new();
    let mut breps = BTreeMap::new();
    for child in &snapshot.breps {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let bundled = cad_bundled_pane_topology(&child.child_id).is_some();
        if let Some(brep) = member::<SemioBrepSnapshot>(snapshot, children, "breps", &child.child_id, bundled, &mut diagnostics)? {
            breps.insert(child.child_id.clone(), brep);
        }
    }
    let mut panes = Vec::new();
    for pane in CadPaneId::all() {
        let Some(handle) = cad_pane_model(snapshot, pane) else { continue };
        control.checkpoint().map_err(IoError::from_value_error)?;
        let bundled = cad_bundled_pane_scene(&handle.child_id).is_some();
        let model = member::<SemioModelSnapshot>(snapshot, children, cad_pane_model_slot(pane), &handle.child_id, bundled, &mut diagnostics)?;
        panes.push((pane, CadComposedPane::compose_from(snapshot, pane, |_| model.as_ref(), |child_id| breps.get(child_id))));
    }
    let mut drawings = Vec::new();
    for child in &snapshot.drawings {
        control.checkpoint().map_err(IoError::from_value_error)?;
        if let Some(drawing) = member::<SemioDrawingSnapshot>(snapshot, children, CAD_DRAWINGS_SLOT, &child.child_id, false, &mut diagnostics)? {
            drawings.push(drawing);
        }
    }
    if !snapshot.references_by_model_definition_id.is_empty() {
        diagnostics.push(dropped("s.cad.io.references-dropped", "reference images have no place in the target"));
    }
    if !snapshot.nodes.is_empty() {
        diagnostics.push(dropped("s.cad.io.nodes-dropped", "outline nodes have no place in the target"));
    }
    if !snapshot.layers.is_empty() {
        diagnostics.push(dropped("s.cad.io.layers-dropped", "layers have no place in the target"));
    }
    if !snapshot.annotations.is_empty() {
        diagnostics.push(dropped("s.cad.io.annotations-dropped", "dimensions and notes have no place in the target"));
    }
    if !snapshot.construction_planes.is_empty() {
        diagnostics.push(dropped("s.cad.io.construction-planes-dropped", "construction planes have no place in the target"));
    }
    Ok(Document { panes, drawings, diagnostics })
}

/// 🧊️ Visits every visible object with its world-space solids, each in a kernel of its own, under a name unique in the document.
fn each_object(document: &Document, control: &mut IoRunControl<'_, '_>, diagnostics: &mut Vec<Diagnostic>, mut visit: impl FnMut(&str, &mut Brep, Vec<GeometryHandle>, &mut Vec<Diagnostic>) -> Result<(), IoError>) -> Result<(), IoError> {
    let mut names = BTreeSet::new();
    for (pane, composed) in &document.panes {
        for object in &composed.objects {
            control.checkpoint().map_err(IoError::from_value_error)?;
            if !object.visible {
                diagnostics.push(dropped("s.cad.io.hidden-dropped", format!("hidden object {} is not converted", object.id)));
                continue;
            }
            let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
            let solids = semio_s_artifact_cad_cad_inferences::pane_world_solids(&mut kernel, std::slice::from_ref(object), composed.geometry(*pane));
            if solids.is_empty() {
                diagnostics.push(dropped("s.cad.io.object-without-shape", format!("object {} has no shape", object.id)));
                continue;
            }
            let mut name = object.id.clone();
            if names.contains(&name) {
                name = format!("{}/{name}", pane.model_definition_id());
            }
            names.insert(name.clone());
            visit(&name, &mut kernel, solids, diagnostics)?;
        }
    }
    Ok(())
}
//#endregion 🔖️Document

//#region 🔖️Brep
fn append_brep(target: &mut SemioBrepSnapshot, mut part: SemioBrepSnapshot, name: &str) {
    let scoped = |id: &mut String| *id = format!("{name}/{id}");
    for vertex in &mut part.vertices {
        scoped(&mut vertex.id);
    }
    for edge in &mut part.edges {
        scoped(&mut edge.id);
        scoped(&mut edge.start_vertex);
        scoped(&mut edge.end_vertex);
    }
    for ring in &mut part.loops {
        scoped(&mut ring.id);
        ring.edges.iter_mut().for_each(|entry| scoped(&mut entry.edge));
    }
    for face in &mut part.faces {
        scoped(&mut face.id);
        scoped(&mut face.outer_loop);
        face.inner_loops.iter_mut().for_each(scoped);
    }
    for shell in &mut part.shells {
        scoped(&mut shell.id);
        shell.faces.iter_mut().for_each(|entry| scoped(&mut entry.face));
    }
    for coedge in &mut part.coedges {
        scoped(&mut coedge.id);
        scoped(&mut coedge.edge);
        scoped(&mut coedge.loop_id);
        scoped(&mut coedge.next);
        scoped(&mut coedge.prev);
    }
    let single = part.solids.len() == 1;
    for (index, solid) in part.solids.iter_mut().enumerate() {
        solid.id = if single { name.to_string() } else { format!("{name}#{index}") };
        solid.shells.iter_mut().for_each(|entry| scoped(&mut entry.shell));
    }
    target.vertices.append(&mut part.vertices);
    target.edges.append(&mut part.edges);
    target.loops.append(&mut part.loops);
    target.faces.append(&mut part.faces);
    target.shells.append(&mut part.shells);
    target.solids.append(&mut part.solids);
    target.coedges.append(&mut part.coedges);
}

/// 📤️ `s.cad.cad` to `brep`: every visible object's exact world-space topology, named by the object id (metres, Z up).
pub struct CadIntoBrep;
impl Serializer<CadSnapshot> for CadIntoBrep {
    const INTO: Dialect = HUB_BREP;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize(from: &CadSnapshot, children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut document = read_document(from, children, control)?;
        let mut diagnostics = std::mem::take(&mut document.diagnostics);
        diagnostics.push(dropped("s.cad.io.authoring-dropped", "typologies, labels, panes and drawings are not part of a boundary representation"));
        let mut brep = SemioBrepSnapshot::default();
        each_object(&document, control, &mut diagnostics, |name, kernel, solids, _| {
            kernel.retain(&solids.iter().map(|solid| solid.0.clone()).collect::<HashSet<_>>());
            append_brep(&mut brep, snapshot_from_body(kernel.representation()), name);
            Ok(())
        })?;
        emit(&brep, diagnostics, control)
    }
}

/// ✂️ The closure of one solid of `brep`: its shells, faces, loops, edges, vertices and coedges.
fn solid_of(brep: &SemioBrepSnapshot, index: usize) -> SemioBrepSnapshot {
    let solid = brep.solids[index].clone();
    let shell_ids: HashSet<&str> = solid.shells.iter().map(|entry| entry.shell.as_str()).collect();
    let shells: Vec<_> = brep.shells.iter().filter(|shell| shell_ids.contains(shell.id.as_str())).cloned().collect();
    let face_ids: HashSet<&str> = shells.iter().flat_map(|shell| shell.faces.iter().map(|entry| entry.face.as_str())).collect();
    let faces: Vec<_> = brep.faces.iter().filter(|face| face_ids.contains(face.id.as_str())).cloned().collect();
    let loop_ids: HashSet<&str> = faces.iter().flat_map(|face| std::iter::once(face.outer_loop.as_str()).chain(face.inner_loops.iter().map(String::as_str))).collect();
    let loops: Vec<_> = brep.loops.iter().filter(|ring| loop_ids.contains(ring.id.as_str())).cloned().collect();
    let edge_ids: HashSet<&str> = loops.iter().flat_map(|ring| ring.edges.iter().map(|entry| entry.edge.as_str())).collect();
    let edges: Vec<_> = brep.edges.iter().filter(|edge| edge_ids.contains(edge.id.as_str())).cloned().collect();
    let vertex_ids: HashSet<&str> = edges.iter().flat_map(|edge| [edge.start_vertex.as_str(), edge.end_vertex.as_str()]).collect();
    let vertices = brep.vertices.iter().filter(|vertex| vertex_ids.contains(vertex.id.as_str())).cloned().collect();
    let coedges = brep.coedges.iter().filter(|coedge| loop_ids.contains(coedge.loop_id.as_str())).cloned().collect();
    SemioBrepSnapshot { schema: brep.schema.clone(), vertices, edges, loops, faces, shells, solids: vec![solid], coedges, next_label: brep.next_label }
}

fn child_ref(artifact_id: &str, subset: &str) -> ArtifactRef {
    ArtifactRef { artifact_id: artifact_id.into(), dialect: ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: subset.into() } }
}

/// 📥️ `brep` to `s.cad.cad`: one shape-pane object per solid, its exact topology owned by a brep child.
pub struct CadFromBrep;
impl ComposedDeserializer<CadSnapshot> for CadFromBrep {
    const FROM: Dialect = HUB_BREP;
    const INTO: Dialect = NATIVE;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<CadSnapshot>> {
        let brep: SemioBrepSnapshot = receive(payload, control)?;
        let mut diagnostics = vec![dropped("s.cad.io.authoring-missing", "the source states no typology, label or layer: every solid is an imported shape object")];
        let mut parent = empty_cad_snapshot();
        let mut members = Vec::new();
        let mut objects = Vec::new();
        for (index, solid) in brep.solids.iter().enumerate() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let child_id = format!("{}-{}", parent.id, solid.id);
            let target = child_ref(&child_id, "brep");
            parent.breps.push(cad_brep_child(&child_id, &target).map_err(refused)?);
            members.push(packed("breps", &child_id, target, &solid_of(&brep, index), control)?);
            objects.push(CadObject {
                id: solid.id.clone(),
                label: CadObjectName::literal(solid.id.clone()),
                typology: "spatial.shape.imported".into(),
                visible: true,
                locked: false,
                origin: [0.0; 3],
                orientation: None,
                scale: None,
                mesh_url: None,
                extent: None,
                solid_handle: Some(child_id.clone()),
                primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: child_id, kind: "solid".into() }],
                styling: Default::default(),
            });
        }
        let solid_shells: HashSet<&str> = brep.solids.iter().flat_map(|solid| solid.shells.iter().map(|entry| entry.shell.as_str())).collect();
        if brep.shells.iter().any(|shell| !solid_shells.contains(shell.id.as_str())) || (brep.solids.is_empty() && !brep.vertices.is_empty()) {
            diagnostics.push(dropped("s.cad.io.sheets-dropped", "shells, faces and edges outside a solid are not imported"));
        }
        let child_id = cad_named_pane_child(&parent.id, CadPaneId::Shape).child_id;
        let target = child_ref(&child_id, "model");
        parent.shape_model = Some(cad_model_child(&child_id, &target).map_err(refused)?);
        members.push(packed(cad_pane_model_slot(CadPaneId::Shape), &child_id, target, &semio_model_snapshot_from_objects(&objects), control)?);
        Ok(IoOutcome { value: ComposedSnapshot { parent_id: parent.id.clone(), parent, members }, diagnostics })
    }
}
//#endregion 🔖️Brep

//#region 🔖️Mesh
/// 📤️ `s.cad.cad` to `mesh`: every visible object tessellated at [`CAD_TESSELLATION_TOLERANCE`] (metres, Z up).
pub struct CadIntoMesh;
impl Serializer<CadSnapshot> for CadIntoMesh {
    const INTO: Dialect = HUB_MESH;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize(from: &CadSnapshot, children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut document = read_document(from, children, control)?;
        let mut diagnostics = std::mem::take(&mut document.diagnostics);
        diagnostics.push(dropped("s.cad.io.tessellated", format!("exact surfaces are tessellated at {CAD_TESSELLATION_TOLERANCE} m; authoring data is dropped")));
        let mut mesh = SemioMeshSnapshot::default();
        each_object(&document, control, &mut diagnostics, |name, kernel, solids, diagnostics| {
            let count = solids.len();
            match crate::semio_mesh_snapshot_from_solids(kernel, &solids, CAD_TESSELLATION_TOLERANCE) {
                Some(part) => {
                    for (index, mut body) in part.meshes.into_iter().enumerate() {
                        body.id = if count == 1 { name.to_string() } else { format!("{name}#{index}") };
                        for (position, primitive) in body.primitives.iter_mut().enumerate() {
                            primitive.id = format!("{}/{position}", body.id);
                        }
                        mesh.meshes.push(body);
                    }
                }
                None => diagnostics.push(dropped("s.cad.io.object-without-surface", format!("object {name} has no surface to tessellate"))),
            }
            Ok(())
        })?;
        emit(&mesh, diagnostics, control)
    }
}
//#endregion 🔖️Mesh

//#region 🔖️Drawing
/// 🖊️ The outline of one flat object: the kernel's edge segments in the XY plane.
fn outline(name: &str, kernel: &mut Brep, solids: &[GeometryHandle]) -> Result<Option<DrawLayer>, IoError> {
    let mut segments = Vec::new();
    for solid in solids {
        let transfer = kernel.tessellate(solid, semio_s_artifact_cad_cad_model::geometry::shape_deflection(kernel, solid, CAD_TESSELLATION_TOLERANCE)).map_err(|error| refused(format!("{error:?}")))?;
        let heights: Vec<f32> = transfer.position.chunks_exact(3).chain(transfer.edges.chunks_exact(3)).map(|point| point[2]).collect();
        let low = heights.iter().copied().fold(f32::INFINITY, f32::min);
        let high = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if high - low > 1e-6 {
            return Ok(None);
        }
        for line in transfer.edges.chunks_exact(6) {
            segments.push(PathSegment::MoveTo { to: SemioPoint2 { x: f64::from(line[0]), y: f64::from(line[1]) } });
            segments.push(PathSegment::LineTo { to: SemioPoint2 { x: f64::from(line[3]), y: f64::from(line[4]) } });
        }
    }
    Ok((!segments.is_empty()).then(|| DrawLayer { id: name.into(), name: name.into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children: vec![DrawNode::Path { segments, style: None }] } }))
}

/// 📤️ `s.cad.cad` to `drawing`: the composed drawings, plus one layer of edge segments per object lying in a plane of constant Z.
pub struct CadIntoDrawing;
impl Serializer<CadSnapshot> for CadIntoDrawing {
    const INTO: Dialect = HUB_DRAWING;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize(from: &CadSnapshot, children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut document = read_document(from, children, control)?;
        let mut diagnostics = std::mem::take(&mut document.diagnostics);
        let mut drawings = std::mem::take(&mut document.drawings).into_iter();
        let mut drawing = drawings.next().unwrap_or_default();
        for further in drawings {
            drawing.styles.extend(further.styles);
            drawing.layers.extend(further.layers);
            diagnostics.push(dropped("s.cad.io.drawings-merged", "further drawings are merged into the first one's canvas"));
        }
        diagnostics.retain(|diagnostic| diagnostic.code.0 != "s.cad.io.annotations-dropped");
        let unresolved = annotations::append_annotations(&mut drawing, from, &document.panes);
        if unresolved > 0 {
            diagnostics.push(dropped("s.cad.io.annotations-dropped", format!("{unresolved} dimensions or notes measure nothing and are not drawn")));
        }
        each_object(&document, control, &mut diagnostics, |name, kernel, solids, diagnostics| {
            match outline(name, kernel, &solids)? {
                Some(layer) => drawing.layers.push(layer),
                None => diagnostics.push(dropped("s.cad.io.solid-dropped", format!("object {name} is not flat and is not drawn"))),
            }
            Ok(())
        })?;
        emit(&drawing, diagnostics, control)
    }
}

/// 📥️ `drawing` to `s.cad.cad`: the drawing itself becomes the document's composed drawing child, unchanged.
pub struct CadFromDrawing;
impl ComposedDeserializer<CadSnapshot> for CadFromDrawing {
    const FROM: Dialect = HUB_DRAWING;
    const INTO: Dialect = NATIVE;
    const FIDELITY: IoFidelity = IoFidelity::Exact;

    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<CadSnapshot>> {
        let drawing: SemioDrawingSnapshot = receive(payload, control)?;
        let mut parent = empty_cad_snapshot();
        let child_id = format!("{}-drawing", parent.id);
        let target = child_ref(&child_id, "drawing");
        parent.drawings.push(cad_drawing_child(&child_id, &target).map_err(refused)?);
        let member = packed(CAD_DRAWINGS_SLOT, &child_id, target, &drawing, control)?;
        Ok(IoOutcome::clean(ComposedSnapshot { parent_id: parent.id.clone(), parent, members: vec![member] }))
    }
}
//#endregion 🔖️Drawing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
#[path = "🗒️annotations/🦀️.rs"]
mod annotations;
//#endregion 🧪️Tests
