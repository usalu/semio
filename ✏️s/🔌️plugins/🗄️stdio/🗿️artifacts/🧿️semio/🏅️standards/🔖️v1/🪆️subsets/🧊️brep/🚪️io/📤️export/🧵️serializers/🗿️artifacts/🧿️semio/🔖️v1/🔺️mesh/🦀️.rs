//! 📤️ `s.stdio.semio/v1/brep` -> `s.stdio.semio/v1/mesh` by tessellation at a chordal deflection of
//! [`BREP_MESH_DEFLECTION`] model units. One mesh per solid and one for the faces no solid owns. Coordinates keep the
//! brep's frame and units; the kernel computes them in single precision.

use semio_framework_3d_brep_representation::{contract::MeshTransfer, topology::Body};
use semio_framework_3d_brep_tessellation::{tessellate_face, tessellate_solid};
use semio_s_artifact_stdio_semio_base::{dropped, schema::geometry::SemioPoint3, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{body::body_from_snapshot, SemioBrepSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId, semio_plugin::ArtifactSerializer};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

/// 📏️ Largest distance between a tessellated chord and the true surface, in model units.
pub const BREP_MESH_DEFLECTION: f64 = 0.01;

fn refused(detail: String) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail))
}

fn append(primitive: &mut SemioPrimitive, transfer: &MeshTransfer) {
    let offset = primitive.positions.len() as u32;
    let points = |values: &[f32]| values.chunks_exact(3).map(|v| SemioPoint3 { x: f64::from(v[0]), y: f64::from(v[1]), z: f64::from(v[2]) }).collect::<Vec<_>>();
    primitive.positions.extend(points(&transfer.position));
    primitive.normals.extend(points(&transfer.normal));
    primitive.indices.extend(transfer.index.iter().map(|index| index + offset));
}

fn mesh_of(id: String, primitive: SemioPrimitive) -> Option<SemioMesh> {
    (!primitive.indices.is_empty()).then(|| SemioMesh { id: id.clone(), primitives: vec![SemioPrimitive { id: format!("{id}-faces"), topology: SemioTopology::Triangles, ..primitive }] })
}

/// 🔺️ The triangles of every face of `body`, and how many solids or faces the kernel refused to tessellate.
pub fn body_meshes(body: &Body, deflection: f64) -> (Vec<SemioMesh>, usize) {
    let mut meshes = Vec::new();
    let mut owned = std::collections::HashSet::new();
    let mut refusals = 0;
    for (ordinal, id) in body.solids.ids().into_iter().enumerate() {
        let Some(solid) = body.solids.get(id) else { continue };
        for shell in std::iter::once(&solid.outer).chain(&solid.inners) {
            owned.extend(body.shells.get(*shell).into_iter().flat_map(|shell| shell.faces.iter().copied()));
        }
        let mut primitive = SemioPrimitive::default();
        match tessellate_solid(body, id, deflection) {
            Ok(transfer) => append(&mut primitive, &transfer),
            Err(_) => refusals += 1,
        }
        meshes.extend(mesh_of(format!("solid-{ordinal}"), primitive));
    }
    let mut loose = SemioPrimitive::default();
    for id in body.faces.ids().into_iter().filter(|id| !owned.contains(id)) {
        match tessellate_face(body, id, deflection) {
            Ok(transfer) => append(&mut loose, &transfer),
            Err(_) => refusals += 1,
        }
    }
    meshes.extend(mesh_of("faces".to_string(), loose));
    (meshes, refusals)
}

/// 🧵️ Tessellates a boundary representation into triangle meshes.
pub struct SemioBrepToMesh;

impl ArtifactSerializer for SemioBrepToMesh {
    type From = SemioBrepSnapshot;
    type Into = SemioMeshSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Self::serialize_noticed(from).await.map(|noticed| noticed.value)
    }

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let body = body_from_snapshot(from).map_err(|error| refused(format!("semio/brep->mesh: {error:?}")))?;
        let (meshes, refusals) = body_meshes(&body, BREP_MESH_DEFLECTION);
        if meshes.is_empty() && !from.faces.is_empty() {
            return Err(refused("semio/brep->mesh: no face could be tessellated".to_string()));
        }
        let mut out = Noticed::plain(SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes, ..SemioMeshSnapshot::default() });
        out = dropped(out, "semio.brep-mesh.surfaces", from.faces.len(), "exact faces were approximated by triangles within 0.01 units.", "exakte Fl\u{e4}chen wurden durch Dreiecke mit h\u{f6}chstens 0,01 Einheiten Abweichung angen\u{e4}hert.");
        out = dropped(out, "semio.brep-mesh.refused", refusals, "solids or faces could not be tessellated and are missing.", "K\u{f6}rper oder Fl\u{e4}chen konnten nicht vernetzt werden und fehlen.");
        let faceless_edges = from.edges.len() * usize::from(from.faces.is_empty());
        out = dropped(out, "semio.brep-mesh.wireframe", faceless_edges, "edges without faces were dropped.", "Kanten ohne Fl\u{e4}chen wurden verworfen.");
        Ok(out)
    }
}
