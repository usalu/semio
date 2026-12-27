use semio_framework_value::{native_encoding::NativeEncodeControl, retained_clone::RetainedCloneGrant};
use semio_os_kernel::io::io_mechanism::{IoEntry, IoRunControl};
use semio_plugin::io::IoPayload;
use semio_plugin::io::{ComposerEntry, ErasedComposeSource};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use pack::snapshot::ArtifactPack;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};

const CORNERS: [[f64; 3]; 4] = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 1.0]];
const FACES: [u32; 12] = [0, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3];

fn tetrahedron() -> SemioMeshSnapshot {
    let positions = CORNERS.iter().map(|[x, y, z]| SemioPoint3 { x: *x, y: *y, z: *z }).collect();
    SemioMeshSnapshot {
        meshes: vec![SemioMesh { id: "solid".into(), primitives: vec![SemioPrimitive { id: "faces".into(), topology: SemioTopology::Triangles, positions, colors: vec![SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }; 4], indices: FACES.to_vec(), material_id: Some("paint".into()), ..SemioPrimitive::default() }] }],
        materials: vec![SemioMaterial { id: "paint".into(), ..SemioMaterial::default() }],
        ..SemioMeshSnapshot::default()
    }
}

fn run(entry: &IoEntry, bytes: Vec<u8>) -> (Vec<u8>, Vec<String>) {
    let mut callback = |_| true;
    let mut encode = NativeEncodeControl::new(usize::MAX / 2, &mut callback);
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: 64 };
    let mut control = IoRunControl::encoding(&mut encode, grant);
    let outcome = (entry.run)(&IoPayload::Binary(bytes), &mut control).expect("edge runs");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("a hop yields a binary pack") };
    (bytes, outcome.diagnostics.into_iter().map(|diagnostic| diagnostic.code.as_str().to_string()).collect())
}

async fn run_composer(entry: &ComposerEntry, bytes: Vec<u8>) -> (Vec<u8>, Vec<String>) {
    let source = ErasedComposeSource { dialect: entry.reads[0], payload: IoPayload::Binary(bytes) };
    let result = (entry.compose)(&[source]).await.expect("composer edge runs");
    let IoPayload::Binary(bytes) = result.payload else { panic!("a hop yields a binary pack") };
    (bytes, result.diagnostics.into_iter().map(|diagnostic| diagnostic.code.as_str().to_string()).collect())
}

fn through(format: &str) -> (SemioMeshSnapshot, Vec<String>) {
    let export = crate::entries().iter().find(|entry| entry.into.artifact_kind == format).expect("export edge");
    let import = semio_s_artifact_stdio_semio_mesh_import::entries().iter().find(|entry| entry.from.artifact_kind == format).expect("import edge");
    let (file, mut codes) = run(export, tetrahedron().encode_pack());
    let (mesh, more) = run(import, file);
    codes.extend(more);
    (SemioMeshSnapshot::decode_pack(&mesh).expect("mesh pack"), codes)
}

fn signed_volume(mesh: &SemioMeshSnapshot) -> f64 {
    mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).map(|primitive| {
        let order: Vec<usize> = if primitive.indices.is_empty() { (0..primitive.positions.len()).collect() } else { primitive.indices.iter().map(|index| *index as usize).collect() };
        order.chunks_exact(3).map(|corner| {
            let [a, b, c] = [corner[0], corner[1], corner[2]].map(|index| primitive.positions[index]);
            (a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x) + a.z * (b.x * c.y - b.y * c.x)) / 6.0
        }).sum::<f64>()
    }).sum()
}

fn points(mesh: &SemioMeshSnapshot) -> Vec<[i64; 3]> {
    let mut points: Vec<[i64; 3]> = mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).flat_map(|primitive| &primitive.positions).map(|p| [p.x, p.y, p.z].map(|v| (v * 1000.0).round() as i64)).collect();
    points.sort();
    points.dedup();
    points
}

fn surface_round_trip(format: &str) -> Vec<String> {
    let (mesh, codes) = through(format);
    assert_eq!(points(&mesh), points(&tetrahedron()), "{format}");
    assert!((signed_volume(&mesh) - 1.0).abs() < 1e-6, "{format}: volume {}", signed_volume(&mesh));
    codes
}

#[test]
fn stl_round_trip_keeps_the_solid_and_reports_what_it_drops() {
    let codes = surface_round_trip("s.stdio.stl");
    assert!(codes.iter().any(|code| code == "semio.mesh-stl.colors") && codes.iter().any(|code| code == "semio.mesh-stl.materials"), "{codes:?}");
}

#[test]
fn obj_round_trip_keeps_the_solid_and_reports_what_it_drops() {
    assert!(surface_round_trip("s.stdio.obj").iter().any(|code| code == "semio.mesh-obj.materials"));
}

#[test]
fn ply_round_trip_keeps_the_solid_and_reports_what_it_drops() {
    assert!(surface_round_trip("s.stdio.ply").iter().any(|code| code == "semio.mesh-ply.materials"));
}

#[test]
fn gltf_round_trip_keeps_the_solid() {
    surface_round_trip("s.stdio.gltf");
}

#[cfg(feature = "dwg")]
#[test]
fn dwg_round_trip_keeps_the_solid_and_reports_what_it_drops() {
    assert!(surface_round_trip("s.stdio.dwg").iter().any(|code| code == "semio.mesh-dwg.colors"));
}

#[test]
fn las_round_trip_keeps_the_points_and_reports_the_lost_faces() {
    let (mesh, codes) = through("s.stdio.las");
    assert_eq!(points(&mesh), points(&tetrahedron()));
    assert!(codes.iter().any(|code| code == "semio.mesh-las.connectivity"), "{codes:?}");
}

#[cfg(feature = "png")]
#[test]
fn png_export_runs_and_says_it_is_a_picture() {
    let export = crate::entries().iter().find(|entry| entry.into.artifact_kind == "s.stdio.png").expect("export edge");
    let (file, codes) = run(export, tetrahedron().encode_pack());
    assert!(!file.is_empty());
    assert_eq!(codes, vec!["semio.mesh-png.picture".to_string()]);
}

fn edge<'a>(edges: &'a [IoEntry], kind: &str, subset: &str) -> &'a IoEntry {
    edges.iter().find(|entry| entry.into.artifact_kind == kind && entry.into.subset.0 == subset).expect("hub edge")
}

fn composer_edge<'a>(edges: &'a [ComposerEntry], kind: &str, subset: &str) -> &'a ComposerEntry {
    edges.iter().find(|entry| entry.writes.artifact_kind == kind && entry.writes.subset.0 == subset).expect("composer edge")
}

fn composer_reads<'a>(edges: &'a [ComposerEntry], kind: &str) -> &'a ComposerEntry {
    edges.iter().find(|entry| entry.reads.iter().any(|dialect| dialect.artifact_kind == kind)).expect("composer edge")
}

#[semio_framework_async_macros::async_test]
async fn a_closed_mesh_becomes_a_solid_that_tessellates_back_to_the_same_volume() {
    let (brep, codes) = run(edge(crate::entries(), "s.stdio.semio", "brep"), tetrahedron().encode_pack());
    let solid = SemioBrepSnapshot::decode_pack(&brep).expect("brep pack");
    assert_eq!((solid.vertices.len(), solid.edges.len(), solid.faces.len(), solid.solids.len()), (4, 6, 4, 1));
    assert!(codes.iter().any(|code| code == "semio.mesh-brep.faceted") && !codes.iter().any(|code| code == "semio.mesh-brep.open"), "{codes:?}");
    let (mesh, codes) = run_composer(composer_edge(semio_s_artifact_stdio_semio_brep_export::entries(), "s.stdio.semio", "mesh"), brep).await;
    let mesh = SemioMeshSnapshot::decode_pack(&mesh).expect("mesh pack");
    assert_eq!(points(&mesh), points(&tetrahedron()));
    assert!((signed_volume(&mesh) - 1.0).abs() < 1e-6, "volume {}", signed_volume(&mesh));
    assert!(codes.iter().any(|code| code == "semio.brep-mesh.surfaces") && !codes.iter().any(|code| code == "semio.brep-mesh.refused"), "{codes:?}");
}

#[test]
fn an_open_mesh_becomes_a_shell_and_says_so() {
    let mut open = tetrahedron();
    open.meshes[0].primitives[0].indices.truncate(9);
    let (brep, codes) = run(edge(crate::entries(), "s.stdio.semio", "brep"), open.encode_pack());
    let brep = SemioBrepSnapshot::decode_pack(&brep).expect("brep pack");
    assert_eq!((brep.faces.len(), brep.shells.len(), brep.solids.len()), (3, 1, 0));
    assert!(codes.iter().any(|code| code == "semio.mesh-brep.open"), "{codes:?}");
}

#[semio_framework_async_macros::async_test]
async fn a_faceted_solid_survives_the_step_round_trip() {
    let (brep, _) = run(edge(crate::entries(), "s.stdio.semio", "brep"), tetrahedron().encode_pack());
    let (step, _) = run_composer(composer_reads(semio_s_artifact_stdio_semio_brep_export::entries(), "s.stdio.semio"), brep).await;
    let (back, _) = run_composer(composer_reads(semio_s_artifact_stdio_semio_brep_import::entries(), "s.stdio.step"), step).await;
    let (mesh, _) = run_composer(composer_edge(semio_s_artifact_stdio_semio_brep_export::entries(), "s.stdio.semio", "mesh"), back).await;
    let mesh = SemioMeshSnapshot::decode_pack(&mesh).expect("mesh pack");
    assert_eq!(points(&mesh), points(&tetrahedron()));
    assert!((signed_volume(&mesh) - 1.0).abs() < 1e-6, "volume {}", signed_volume(&mesh));
}

#[test]
fn a_mesh_projects_to_one_path_per_face() {
    let (drawing, codes) = run(edge(crate::entries(), "s.stdio.semio", "drawing"), tetrahedron().encode_pack());
    let drawing = SemioDrawingSnapshot::decode_pack(&drawing).expect("drawing pack");
    let DrawNode::Group { children, .. } = &drawing.layers[0].root else { panic!("one group") };
    assert_eq!(children.len(), 4);
    assert!(codes.iter().any(|code| code == "semio.mesh-drawing.projected"), "{codes:?}");
}
