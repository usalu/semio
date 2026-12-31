//! 🔀️ Model files in and out of a remodeling document, against the neutral `🧫️fixtures/🔀️exchange.json`: every written
//! file is read by a third-party library, and every read file lands in the document through mutations.

use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_model_file::import_mutations;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::{export_file, import_file, ExchangeError, ImportedKind, Omission};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{scene_mesh_data, seed_remodeling_mesh};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, Float32Buffer, RemodelingMesh, RemodelingSnapshot, SparseCloud};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_plugin::MeshData;
use std::io::Cursor;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔀️exchange.json");

type Triangle = [[i64; 3]; 3];

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("exchange fixture")
}

fn floats(value: &serde_json::Value) -> Vec<f32> {
    value.as_array().expect("numbers").iter().map(|number| number.as_f64().expect("number") as f32).collect()
}

fn surface_mesh() -> MeshData {
    let fixture = fixture();
    MeshData { positions: floats(&fixture["surface"]["positions"]), indices: fixture["surface"]["indices"].as_array().expect("indices").iter().map(|index| index.as_u64().expect("index") as u32).collect(), ..MeshData::default() }
}

fn scene_with_surface() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &surface_mesh()).expect("fixture surface is admissible");
    scene
}

fn scene_with_points() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.results.mesh = RemodelingMesh::default();
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&floats(&fixture()["points"])), colors: None });
    scene
}

fn key(point: [f64; 3]) -> [i64; 3] {
    point.map(|value| (value * 1000.0).round() as i64)
}

fn canonical(mut triangles: Vec<Triangle>) -> Vec<Triangle> {
    triangles.iter_mut().for_each(|triangle| triangle.sort_unstable());
    triangles.sort_unstable();
    triangles
}

fn triangles_of(positions: &[f32], indices: &[u32]) -> Vec<Triangle> {
    let point = |index: u32| key([0, 1, 2].map(|axis| f64::from(positions[index as usize * 3 + axis])));
    canonical(indices.chunks_exact(3).map(|corners| [point(corners[0]), point(corners[1]), point(corners[2])]).collect())
}

fn scene_triangles(scene: &RemodelingSnapshot) -> Vec<Triangle> {
    let mesh = scene_mesh_data(scene).expect("surface");
    let indices = if mesh.indices.is_empty() { (0..mesh.positions.len() as u32 / 3).collect() } else { mesh.indices.clone() };
    triangles_of(&mesh.positions, &indices)
}

fn ply_number(property: &ply_rs::ply::Property) -> f64 {
    match property {
        ply_rs::ply::Property::Float(value) => f64::from(*value),
        ply_rs::ply::Property::Double(value) => *value,
        other => panic!("not a coordinate: {other:?}"),
    }
}

fn ply_indices(property: &ply_rs::ply::Property) -> Vec<u32> {
    match property {
        ply_rs::ply::Property::ListInt(values) => values.iter().map(|value| *value as u32).collect(),
        ply_rs::ply::Property::ListUInt(values) => values.clone(),
        other => panic!("not a face list: {other:?}"),
    }
}

/// 🔮️ The triangles a third-party library reads from the written file; DWG has no third-party Rust reader.
fn oracle_triangles(id: &str, bytes: &[u8]) -> Option<Vec<Triangle>> {
    match id {
        "glb" => {
            let gltf = gltf::Gltf::from_slice(bytes).expect("gltf reads the export");
            let blob = gltf.blob.clone().expect("glb carries its buffer");
            let mut triangles = Vec::new();
            for primitive in gltf.meshes().flat_map(|mesh| mesh.primitives()) {
                let reader = primitive.reader(|_| Some(&blob[..]));
                let positions: Vec<f32> = reader.read_positions().expect("positions").flat_map(|[x, y, z]| [x, -z, y]).collect();
                let indices: Vec<u32> = reader.read_indices().map_or_else(|| (0..positions.len() as u32 / 3).collect(), |indices| indices.into_u32().collect());
                triangles.extend(triangles_of(&positions, &indices));
            }
            Some(canonical(triangles))
        }
        "obj" => {
            let (models, _) = tobj::load_obj_buf(&mut Cursor::new(bytes), &tobj::LoadOptions { triangulate: true, ..Default::default() }, |_| Ok((Vec::new(), Default::default()))).expect("tobj reads the export");
            Some(canonical(models.iter().flat_map(|model| triangles_of(&model.mesh.positions, &model.mesh.indices)).collect()))
        }
        "stl" => {
            let mesh = stl_io::read_stl(&mut Cursor::new(bytes)).expect("stl_io reads the export");
            let positions: Vec<f32> = mesh.vertices.iter().flat_map(|vertex| [vertex[0], vertex[1], vertex[2]]).collect();
            let indices: Vec<u32> = mesh.faces.iter().flat_map(|face| face.vertices.map(|index| index as u32)).collect();
            Some(triangles_of(&positions, &indices))
        }
        "ply" => {
            let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut Cursor::new(bytes)).expect("ply-rs reads the export");
            let positions: Vec<f32> = ply.payload["vertex"].iter().flat_map(|vertex| ["x", "y", "z"].map(|axis| ply_number(&vertex[axis]) as f32)).collect();
            let indices: Vec<u32> = ply.payload["face"].iter().flat_map(|face| ply_indices(face.values().next().expect("face list"))).collect();
            Some(triangles_of(&positions, &indices))
        }
        "dxf" => {
            let drawing = dxf::Drawing::load(&mut Cursor::new(bytes)).expect("dxf reads the export");
            let mut vertices = Vec::new();
            let mut triangles = Vec::new();
            for entity in drawing.entities() {
                let point = |p: &dxf::Point| key([p.x, p.y, p.z]);
                match &entity.specific {
                    dxf::entities::EntityType::Face3D(face) => triangles.push([point(&face.first_corner), point(&face.second_corner), point(&face.third_corner)]),
                    dxf::entities::EntityType::Polyline(polyline) => {
                        let mut faces = Vec::new();
                        vertices.clear();
                        for vertex in polyline.vertices() {
                            match vertex.polyface_mesh_vertex_index1 {
                                0 => vertices.push(key([vertex.location.x, vertex.location.y, vertex.location.z])),
                                first => faces.push([first, vertex.polyface_mesh_vertex_index2, vertex.polyface_mesh_vertex_index3]),
                            }
                        }
                        triangles.extend(faces.into_iter().map(|face| face.map(|index| vertices[index.unsigned_abs() as usize - 1])));
                    }
                    other => panic!("unexpected dxf entity {other:?}"),
                }
            }
            Some(canonical(triangles))
        }
        _ => None,
    }
}

/// 🧱️ `mutations` applied to `base` through their own diffs, as the store applies them.
fn applied(mut base: RemodelingSnapshot, mutations: &[RemodelingMutation]) -> RemodelingSnapshot {
    for mutation in mutations {
        let outcome = <RemodelingMutation as protocol::ColdMutation<RemodelingSnapshot>>::diff(mutation, &base);
        assert!(!outcome.messages().iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)), "{:?}", outcome.messages());
        base = protocol::apply_diff_cold(outcome.diff(), &base).expect("diff applies");
    }
    base
}

#[test]
fn every_surface_format_is_read_by_its_oracle_and_imports_through_mutations() {
    let scene = scene_with_surface();
    let expected = scene_triangles(&scene);
    assert_eq!(expected.len(), 4);
    for row in fixture()["formats"].as_array().expect("formats").iter().filter(|row| row["surface"].as_bool() == Some(true)) {
        let id = row["id"].as_str().expect("id");
        let file = export_file(&scene, id).unwrap_or_else(|error| panic!("{id}: {error}"));
        if let Some(read) = oracle_triangles(id, &file.bytes) {
            assert_eq!(read, expected, "{id}: third-party reader");
        }
        let imported = import_file(&file.name, &file.bytes).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_eq!(imported.kind, ImportedKind::Surface, "{id}");
        let document = applied(default_remodeling_scene(), &import_mutations(&default_remodeling_scene(), &imported));
        assert_eq!(scene_triangles(&document), expected, "{id}: document after import");
    }
}

#[test]
fn glb_is_y_up_in_the_file_and_z_up_in_the_world() {
    let axes = &fixture()["axes"];
    let (world, file_positions) = (floats(&axes["world"]), floats(&axes["gltf"]));
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &MeshData { positions: world.clone(), indices: vec![0, 1, 2], ..MeshData::default() }).expect("triangle");
    let file = export_file(&scene, "glb").expect("glb export");
    let gltf = gltf::Gltf::from_slice(&file.bytes).expect("gltf reads the export");
    let blob = gltf.blob.clone().expect("glb carries its buffer");
    let primitive = gltf.meshes().flat_map(|mesh| mesh.primitives()).next().expect("primitive");
    let read: Vec<f32> = primitive.reader(|_| Some(&blob[..])).read_positions().expect("positions").flatten().collect();
    assert_eq!(read, file_positions);
    let imported = import_file(&file.name, &file.bytes).expect("glb import");
    assert_eq!(scene_mesh_data(&imported.scene).expect("surface").positions, world);
    for id in ["obj", "ply"] {
        let file = export_file(&scene, id).expect("export");
        let imported = import_file(&file.name, &file.bytes).expect("import");
        assert_eq!(scene_triangles(&imported.scene), scene_triangles(&scene), "{id}");
    }
}

#[test]
fn las_points_are_read_by_the_las_crate_and_import_into_the_sparse_cloud() {
    let scene = scene_with_points();
    let file = export_file(&scene, "las").expect("las export");
    let mut reader = las::Reader::new(Cursor::new(file.bytes.clone())).expect("las reads the export");
    let read: Vec<[i64; 3]> = reader.points().map(|point| point.expect("point")).map(|point| key([point.x, point.y, point.z])).collect();
    let expected: Vec<[i64; 3]> = floats(&fixture()["points"]).chunks_exact(3).map(|p| key([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])).collect();
    assert_eq!(read, expected);
    let imported = import_file(&file.name, &file.bytes).expect("las import");
    assert_eq!(imported.kind, ImportedKind::Points);
    let document = applied(default_remodeling_scene(), &import_mutations(&default_remodeling_scene(), &imported));
    let points = document.results.sparse.expect("sparse").points.to_f32_vec();
    assert_eq!(points, floats(&fixture()["points"]));
}

#[test]
fn json_and_txt_reload_the_whole_document() {
    let scene = scene_with_surface();
    for id in ["json", "txt"] {
        let file = export_file(&scene, id).unwrap_or_else(|error| panic!("{id}: {error}"));
        if id == "json" {
            serde_json::from_slice::<serde_json::Value>(&file.bytes).expect("serde_json reads the export");
        }
        let imported = import_file(&file.name, &file.bytes).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_eq!(imported.kind, ImportedKind::Document, "{id}");
        assert_eq!(*imported.scene, scene, "{id}");
    }
}

#[test]
fn a_mesh_without_a_raster_exports_as_a_rendered_png() {
    let file = export_file(&scene_with_surface(), "png").expect("png export");
    let reader = png::Decoder::new(Cursor::new(file.bytes)).read_info().expect("png reads the export");
    assert_eq!((reader.info().width, reader.info().height), (512, 512));
    assert_eq!(file.omitted, vec![Omission::Geometry]);
}

#[test]
fn what_a_format_cannot_hold_is_named() {
    let mut scene = scene_with_points();
    seed_remodeling_mesh(&mut scene, &surface_mesh()).expect("surface");
    assert_eq!(export_file(&scene, "stl").expect("stl").omitted, vec![Omission::PointClouds]);
    assert_eq!(export_file(&scene, "las").expect("las").omitted, vec![Omission::Faces]);
    assert!(export_file(&scene, "json").expect("json").omitted.is_empty());
}

#[test]
fn unreadable_and_unsupported_files_are_refused() {
    assert!(matches!(import_file("model.step", b"x"), Err(ExchangeError::Format(_))));
    assert!(matches!(import_file("model.stl", b""), Err(ExchangeError::Empty(_))));
    assert!(matches!(import_file("model.glb", b"not a model"), Err(ExchangeError::Codec(_))));
    assert!(matches!(export_file(&scene_with_points(), "stl"), Err(ExchangeError::Empty(_))));
}

/// 🧨️ Odd model files import their surface or points, or are refused with a reason.
#[test]
fn odd_model_files_import_or_are_refused() {
    let corners = |name: &str, bytes: &[u8]| scene_mesh_data(&import_file(name, bytes).expect(name).scene).expect("a mesh result").indices.len();
    assert_eq!(corners("Würfel 模型.obj", b"\xEF\xBB\xBFv 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\no T\xFCr\nf 1 2 3\n"), 6);
    let cloud = b"ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nelement face 0\nproperty list uchar int vertex_indices\nend_header\n0 0 0\n1 0 0\n0 1 0\n";
    assert_eq!(import_file("cloud.ply", cloud).map(|imported| imported.kind), Ok(ImportedKind::Points));
    let mut stl = vec![0u8; 134];
    stl[..5].copy_from_slice(b"solid");
    stl[80] = 1;
    stl[108..112].copy_from_slice(&1f32.to_le_bytes());
    stl[124..128].copy_from_slice(&1f32.to_le_bytes());
    stl.push(0);
    assert_eq!(corners("padded.stl", &stl), 3);
    assert!(matches!(import_file("cut.stl", b"solid a\nfacet normal 0 0 1\n"), Err(ExchangeError::Codec(_))));
    assert!(matches!(import_file("cut.glb", b"glTF\x02\0\0\0\x40\0\0\0\x20\0\0\0JSON{"), Err(ExchangeError::Codec(_))));
}
