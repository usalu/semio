//! 🔮️ Every process3d export is read by an independent library, and every import reads a file that library or the matching export wrote.

use crate::{export_process3d_model, import_process3d_model, Process3dImport, Process3dImportError, Process3dModelExport, PROCESS3D_EXPORT_CHOICES, PROCESS3D_MODEL_IMPORT_FORMATS};
use semio_s_artifact_process_process3d_inferences::processed_volume;
use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, process_working_scene_to_snapshot, Pose, Process3dSnapshot, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, WorkingSolid};

type Triangles = Vec<[[f64; 3]; 3]>;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("exchange fixture")
}

fn triple(value: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("number"))
}

fn notched() -> Process3dSnapshot {
    let fixture = fixture();
    let [width, depth, height] = triple(&fixture["stock"]);
    let [tool_width, tool_depth, tool_height] = triple(&fixture["notch"]["tool"]);
    let step = ProcessStep {
        id: "notch".into(),
        label: "Notch".into(),
        input: "stock".into(),
        enabled: true,
        origin: None,
        measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: tool_width, depth: tool_depth, height: tool_height }, pose: Pose { position: triple(&fixture["notch"]["position"]), ..Default::default() } },
    };
    let scene = ProcessWorkingScene { stock: Stock { solid: WorkingSolid::Box { width, depth, height }, ..Default::default() }, steps: vec![step] };
    process_working_scene_to_snapshot(&scene, Default::default())
}

fn export(format: &str) -> Process3dModelExport {
    export_process3d_model(&notched(), None, format).unwrap_or_else(|error| panic!("{format}: {error}")).expect("a workpiece remains")
}

fn bytes_of(export: &Process3dModelExport) -> Vec<u8> {
    let data = export.data.as_str().expect("file payload");
    match export.encoding {
        Some(_) => base64_codec::base64_standard_decode(data).expect("base64 payload"),
        None => data.as_bytes().to_vec(),
    }
}

fn import(name: &str, bytes: &[u8]) -> Result<Process3dImport, Process3dImportError> {
    import_process3d_model(name, &format!("data:application/octet-stream;base64,{}", base64_codec::base64_standard_encode(bytes)))
}

fn volume_of_document(snapshot: &Process3dSnapshot) -> f64 {
    processed_volume(&process_working_scene_from_snapshot(snapshot), None).expect("the document replays")
}

fn volume_of_triangles(triangles: &Triangles) -> f64 {
    triangles.iter().map(|[a, b, c]| a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])).sum::<f64>().abs() / 6.0
}

fn read_gltf(bytes: &[u8]) -> Triangles {
    let (document, buffers, _) = gltf::import_slice(bytes).expect("gltf reads the export");
    let mut triangles = Vec::new();
    for primitive in document.meshes().flat_map(|mesh| mesh.primitives()) {
        let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
        let points: Vec<[f64; 3]> = reader.read_positions().expect("positions").map(|point| point.map(f64::from)).collect();
        let indices: Vec<usize> = reader.read_indices().expect("indices").into_u32().map(|index| index as usize).collect();
        triangles.extend(indices.chunks_exact(3).map(|face| [points[face[0]], points[face[1]], points[face[2]]]));
    }
    triangles
}

fn read_obj(bytes: &[u8]) -> Triangles {
    let (models, _) = tobj::load_obj_buf(&mut std::io::Cursor::new(bytes), &tobj::LoadOptions { triangulate: true, single_index: true, ..Default::default() }, |_| Ok(Default::default())).expect("tobj reads the export");
    models.iter().flat_map(|model| {
        let points: Vec<[f64; 3]> = model.mesh.positions.chunks_exact(3).map(|point| [point[0], point[1], point[2]].map(f64::from)).collect();
        model.mesh.indices.chunks_exact(3).map(move |face| [points[face[0] as usize], points[face[1] as usize], points[face[2] as usize]]).collect::<Vec<_>>()
    }).collect()
}

fn read_stl(bytes: &[u8]) -> Triangles {
    let mesh = stl_io::read_stl(&mut std::io::Cursor::new(bytes)).expect("stl_io reads the export");
    mesh.faces.iter().map(|face| face.vertices.map(|index| std::array::from_fn(|axis| f64::from(mesh.vertices[index][axis])))).collect()
}

fn read_ply(bytes: &[u8]) -> Triangles {
    use ply_rs::ply::{DefaultElement, Property};
    let ply = ply_rs::parser::Parser::<DefaultElement>::new().read_ply(&mut std::io::Cursor::new(bytes)).expect("ply-rs reads the export");
    let number = |property: &Property| match property {
        Property::Float(value) => f64::from(*value),
        Property::Double(value) => *value,
        other => panic!("coordinate {other:?}"),
    };
    let points: Vec<[f64; 3]> = ply.payload["vertex"].iter().map(|vertex| ["x", "y", "z"].map(|axis| number(&vertex[axis]))).collect();
    ply.payload["face"].iter().map(|face| {
        let property = face.values().next().expect("vertex list");
        let indices: Vec<usize> = match property {
            Property::ListInt(values) => values.iter().map(|value| *value as usize).collect(),
            Property::ListUInt(values) => values.iter().map(|value| *value as usize).collect(),
            other => panic!("face {other:?}"),
        };
        [points[indices[0]], points[indices[1]], points[indices[2]]]
    }).collect()
}

fn read_dxf(bytes: &[u8]) -> Triangles {
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(bytes)).expect("dxf reads the export");
    let point = |point: &dxf::Point| [point.x, point.y, point.z];
    drawing.entities().filter_map(|entity| match &entity.specific {
        dxf::entities::EntityType::Face3D(face) => Some([point(&face.first_corner), point(&face.second_corner), point(&face.third_corner)]),
        _ => None,
    }).collect()
}

#[test]
fn independent_readers_see_the_notched_workpiece_in_every_mesh_format() {
    let expected = fixture()["volume"].as_f64().unwrap();
    for (format, read) in [("glb", read_gltf as fn(&[u8]) -> Triangles), ("gltf", read_gltf), ("obj", read_obj), ("stl", read_stl), ("ply", read_ply), ("dxf", read_dxf)] {
        let export = export(format);
        assert!(export.filename.ends_with(&format!(".{format}")), "{}", export.filename);
        let volume = volume_of_triangles(&read(&bytes_of(&export)));
        assert!((volume - expected).abs() < 1e-5, "{format}: {volume} != {expected}");
    }
}

#[test]
fn ruststep_reads_the_exact_faces_of_the_step_export() {
    let text = String::from_utf8(bytes_of(&export("step"))).expect("part 21 text");
    let exchange = ruststep::parser::parse(&text).expect("ruststep reads the export");
    let faces = exchange.data.iter().flat_map(|section| &section.entities).filter(|entity| matches!(entity, ruststep::ast::EntityInstance::Simple { record, .. } if record.name == "ADVANCED_FACE")).count();
    assert_eq!(faces as u64, fixture()["stepFaces"].as_u64().unwrap());
}

#[test]
fn png_crate_reads_a_picture_that_shows_the_workpiece() {
    let bytes = bytes_of(&export("png"));
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("png reads the export");
    let mut pixels = vec![0; reader.output_buffer_size().expect("bounded picture")];
    let frame = reader.next_frame(&mut pixels).expect("one frame");
    assert!(u64::from(frame.width) >= fixture()["pictureEdge"].as_u64().unwrap() && frame.width == frame.height);
    assert!(pixels[..frame.buffer_size()].windows(2).any(|pair| pair[0] != pair[1]), "a blank picture");
}

#[test]
fn an_independent_json_reader_reads_the_document_export() {
    let text = String::from_utf8(bytes_of(&export("json"))).expect("utf-8");
    let document = json::parse(&text).expect("json reads the export");
    assert!(document.is_object() && document.dump().contains("notch"));
}

#[test]
fn every_export_choice_reimports_as_the_same_workpiece() {
    let expected = fixture()["volume"].as_f64().unwrap();
    for choice in PROCESS3D_EXPORT_CHOICES.iter().filter(|choice| choice.format != "png") {
        let export = export(choice.format);
        let imported = import(&export.filename, &bytes_of(&export)).unwrap_or_else(|error| panic!("{}: {error:?}", choice.format));
        let volume = volume_of_document(&imported.snapshot);
        assert!((volume - expected).abs() < 1e-5, "{}: {volume} != {expected}", choice.format);
    }
}

#[test]
fn files_written_by_independent_writers_import_as_solids() {
    let fixture = fixture();
    let extent = fixture["solidImport"]["extent"].as_f64().unwrap() as f32;
    let corners: Vec<[f32; 3]> = (0..8).map(|index: u32| [(index & 1) as f32 * extent, (index >> 1 & 1) as f32 * extent, (index >> 2 & 1) as f32 * extent]).collect();
    let quads = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    let triangles: Vec<[[f32; 3]; 3]> = quads.iter().flat_map(|[a, b, c, d]| [[corners[*a], corners[*b], corners[*c]], [corners[*a], corners[*c], corners[*d]]]).collect();

    let faces: Vec<stl_io::Triangle> = triangles.iter().map(|face| stl_io::Triangle { normal: stl_io::Normal::new([0.0; 3]), vertices: face.map(stl_io::Vertex::new) }).collect();
    let mut stl = Vec::new();
    stl_io::write_stl(&mut stl, faces.iter()).expect("stl_io writes");

    let mut drawing = dxf::Drawing::new();
    for face in &triangles {
        let [a, b, c] = face.map(|point| dxf::Point::new(f64::from(point[0]), f64::from(point[1]), f64::from(point[2])));
        let face = dxf::entities::Face3D { first_corner: a, second_corner: b, third_corner: c.clone(), fourth_corner: c, ..Default::default() };
        drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Face3D(face)));
    }
    drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Line(Default::default())));
    let mut dxf_bytes = Vec::new();
    drawing.save(&mut dxf_bytes).expect("dxf writes");

    let volume = fixture["solidImport"]["volume"].as_f64().unwrap();
    for (name, bytes) in [("cube.stl", stl), ("cube.dxf", dxf_bytes)] {
        let imported = import(name, &bytes).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let read = volume_of_document(&imported.snapshot);
        assert!((read - volume).abs() < 1e-6, "{name}: {read}");
        assert_eq!(imported.losses.iter().any(|loss| loss.code == "process3d.media.loss.entities"), name == "cube.dxf", "{name}: {:?}", imported.losses);
    }
}

#[test]
fn an_open_mesh_of_any_format_is_shown_only_and_says_so() {
    let fixture = fixture();
    let points: Vec<[f64; 3]> = (0..3).map(|index| triple(&fixture["openTriangle"][index])).collect();
    let obj = points.iter().map(|[x, y, z]| format!("v {x} {y} {z}\n")).collect::<String>() + "f 1 2 3\n";
    let ply = format!("ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n{}3 0 1 2\n", points.iter().map(|[x, y, z]| format!("{x} {y} {z}\n")).collect::<String>());
    for (name, bytes) in [("open.obj", obj.into_bytes()), ("open.ply", ply.into_bytes())] {
        let imported = import(name, &bytes).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let scene = process_working_scene_from_snapshot(&imported.snapshot);
        assert!(matches!(scene.stock.solid, WorkingSolid::ImportedMesh { .. }), "{name}");
        assert!(imported.losses.iter().any(|loss| loss.code == "process3d.media.loss.display-only"), "{name}: {:?}", imported.losses);
        let export = export_process3d_model(&imported.snapshot, None, "stl").expect("a display mesh exports").expect("a mesh");
        assert_eq!(read_stl(&bytes_of(&export)).len(), 1, "{name}");
    }
}

#[test]
fn every_export_states_what_the_file_cannot_hold() {
    for choice in PROCESS3D_EXPORT_CHOICES {
        let codes: Vec<&str> = export(choice.format).losses.iter().map(|loss| loss.code).collect();
        match choice.format {
            "json" | "txt" => assert!(codes.is_empty(), "{}: {codes:?}", choice.format),
            "png" => assert!(codes.contains(&"process3d.media.loss.picture"), "{codes:?}"),
            "step" => assert_eq!(codes, ["process3d.media.loss.history"]),
            _ => assert!(codes.contains(&"process3d.media.loss.history") && codes.contains(&"process3d.media.loss.tessellated"), "{}: {codes:?}", choice.format),
        }
    }
}

#[test]
fn broken_files_report_their_cause() {
    for (format, extensions) in PROCESS3D_MODEL_IMPORT_FORMATS {
        for extension in *extensions {
            let error = import(&format!("broken.{extension}"), b"\x00broken").expect_err(format);
            assert!(!error.to_string().is_empty(), "{format}");
        }
    }
}

#[test]
fn the_tables_and_the_declared_kinds_agree() {
    let sorted = |mut kinds: Vec<&'static str>| {
        kinds.sort_unstable();
        kinds.dedup();
        kinds
    };
    assert_eq!(sorted(PROCESS3D_MODEL_IMPORT_FORMATS.iter().map(|(kind, _)| *kind).collect()), sorted(crate::import_stdio_kinds().to_vec()));
    assert_eq!(sorted(PROCESS3D_EXPORT_CHOICES.iter().map(|choice| choice.kind).collect()), sorted(crate::export_stdio_kinds().to_vec()));
}

#[test]
fn the_glb_choice_carries_the_schema_owned_extension_and_mime() {
    let source: serde_json::Value = serde_json::from_str(semio_s_artifact_stdio_gltf_formats::ARTIFACT_DEFINITION_SCHEMA).unwrap();
    let binary = source["representations"].as_array().unwrap().iter().find(|row| row["extensions"].as_array().is_some_and(|values| values.iter().any(|value| value == ".glb"))).unwrap();
    let choice = PROCESS3D_EXPORT_CHOICES.iter().find(|choice| choice.format == "glb").unwrap();
    assert_eq!(binary["extensions"][0], choice.extension);
    assert_eq!(binary["mimes"][0], choice.mime);
}
