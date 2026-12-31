use super::*;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn golden(name: &str) -> Vec<u8> {
    let text = match name {
        "obj-zip" => include_str!("../🧫️fixtures/📦️obj-zip.b64"),
        "stl" => include_str!("../🧫️fixtures/📦️stl.b64"),
        "ply-mesh" => include_str!("../🧫️fixtures/📦️ply-mesh.b64"),
        "ply-cloud" => include_str!("../🧫️fixtures/📦️ply-cloud.b64"),
        "3mf" => include_str!("../🧫️fixtures/📦️3mf.b64"),
        "glb" => include_str!("../🧫️fixtures/📦️glb.b64"),
        "glb-colours" => include_str!("../🧫️fixtures/📦️glb-colours.b64"),
        "las" => include_str!("../🧫️fixtures/📦️las.b64"),
        "usdz" => include_str!("../🧫️fixtures/📦️usdz.b64"),
        "colmap" => include_str!("../🧫️fixtures/📦️colmap.b64"),
        other => panic!("no golden for {other}"),
    };
    base64_codec::base64_standard_decode(text.trim().as_bytes()).expect("golden decodes")
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn floats<const N: usize>(value: &serde_json::Value) -> [f32; N] {
    std::array::from_fn(|index| value[index].as_f64().expect("number") as f32)
}

fn list<T>(value: &serde_json::Value, map: impl Fn(&serde_json::Value) -> T) -> Vec<T> {
    value.as_array().expect("array").iter().map(map).collect()
}

fn mesh() -> MeshFileMesh {
    let mesh = &fixture()["mesh"];
    MeshFileMesh {
        positions: list(&mesh["positions"], floats::<3>),
        normals: list(&mesh["normals"], floats::<3>),
        uvs: list(&mesh["uvs"], floats::<2>),
        colors: list(&mesh["colors"], |value| floats::<3>(value).map(|channel| channel as u8)),
        indices: list(&mesh["indices"], |value| floats::<3>(value).map(|index| index as u32)),
        texture: Some(MeshTexture { bytes: base64_codec::base64_standard_decode(mesh["texture"]["base64"].as_str().expect("texture").as_bytes()).expect("texture decodes"), mime: MeshTextureMime::Png }),
    }
}

fn case_mesh(case: &serde_json::Value) -> MeshFileMesh {
    let mut mesh = mesh();
    if case["untextured"] == true {
        mesh.texture = None;
    }
    mesh
}

fn options(case: &serde_json::Value) -> MeshFileOptions {
    let format = match case["format"].as_str().expect("format") {
        "objZip" => MeshFileFormat::ObjZip,
        "stlBinary" => MeshFileFormat::StlBinary,
        "plyBinary" => MeshFileFormat::PlyBinary,
        "plyCloud" => MeshFileFormat::PlyCloud,
        "threeMf" => MeshFileFormat::ThreeMf,
        "glb" => MeshFileFormat::Glb,
        "las" => MeshFileFormat::Las,
        "usdz" => MeshFileFormat::Usdz,
        other => panic!("format {other}"),
    };
    let unit = match case["unit"].as_str().expect("unit") {
        "metre" => MeshFileUnit::Metre,
        "centimetre" => MeshFileUnit::Centimetre,
        "millimetre" => MeshFileUnit::Millimetre,
        other => panic!("unit {other}"),
    };
    let up = if case["up"] == "y" { MeshFileUp::Y } else { MeshFileUp::Z };
    let transform = &case["transform"];
    MeshFileOptions {
        format,
        unit,
        up,
        transform: MeshFileTransform { scale: transform["scale"].as_f64().expect("scale") as f32, rotation: floats(&transform["rotation"]), translation: floats(&transform["translation"]) },
    }
}

fn plain(format: MeshFileFormat) -> MeshFileOptions {
    MeshFileOptions { format, unit: MeshFileUnit::Metre, up: MeshFileUp::Z, transform: MeshFileTransform::default() }
}

#[test]
fn every_case_writes_its_golden_bytes_for_any_step_size() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        for budget in [1, 3, usize::MAX] {
            let mut writer = MeshFileWriter::new(case_mesh(case), options(case)).expect("writer");
            assert_eq!(writer.file_name(), case["expected"]["fileName"].as_str().unwrap());
            assert_eq!(writer.extension(), case["expected"]["extension"].as_str().unwrap());
            assert_eq!(writer.mime(), case["expected"]["mime"].as_str().unwrap());
            let mut before = 0;
            while !writer.step(budget) {
                let (done, total) = writer.progress();
                assert!(done > before && done - before <= budget && done <= total);
                before = done;
            }
            let (done, total) = writer.progress();
            assert_eq!(done, total);
            assert_eq!(writer.finish(), golden(name), "{name} with budget {budget}");
        }
    }
}

#[test]
fn a_large_texture_is_copied_in_chunks() {
    let mut mesh = mesh();
    mesh.texture = Some(MeshTexture { bytes: vec![7; TEXTURE_CHUNK * 3 + 1], mime: MeshTextureMime::Jpeg });
    let mut small = MeshFileWriter::new(mesh.clone(), plain(MeshFileFormat::ObjZip)).expect("writer");
    let mut large = MeshFileWriter::new(mesh, plain(MeshFileFormat::ObjZip)).expect("writer");
    while !small.step(1) {}
    assert!(large.step(usize::MAX));
    assert_eq!(small.progress(), large.progress());
    assert_eq!(small.finish(), large.finish());
}

#[test]
fn an_unfinished_writer_yields_nothing() {
    let mut writer = MeshFileWriter::new(mesh(), plain(MeshFileFormat::StlBinary)).expect("writer");
    assert!(!writer.step(1));
    assert!(writer.finish().is_empty());
}

#[test]
fn a_cloud_needs_no_triangles() {
    let mut points = mesh();
    points.indices.clear();
    assert!(MeshFileWriter::new(points.clone(), plain(MeshFileFormat::PlyCloud)).is_ok());
    assert_eq!(MeshFileWriter::new(points, plain(MeshFileFormat::PlyBinary)).err(), Some(MeshFileError::EmptyMesh));
}

#[test]
fn broken_input_is_refused_with_a_typed_error() {
    let refused = |change: &dyn Fn(&mut MeshFileMesh)| {
        let mut broken = mesh();
        change(&mut broken);
        MeshFileWriter::new(broken, plain(MeshFileFormat::ThreeMf)).err()
    };
    assert_eq!(refused(&|mesh| mesh.positions.clear()), Some(MeshFileError::EmptyMesh));
    assert_eq!(refused(&|mesh| mesh.indices = vec![[0, 0, 1]]), Some(MeshFileError::EmptyMesh));
    assert_eq!(refused(&|mesh| mesh.indices[1] = [0, 9, 1]), Some(MeshFileError::IndexOutOfRange { triangle: 1, index: 9 }));
    assert_eq!(refused(&|mesh| mesh.uvs.truncate(2)), Some(MeshFileError::AttributeCount { attribute: MeshAttribute::Uvs, expected: 4, found: 2 }));
    assert_eq!(refused(&|mesh| mesh.positions[2][1] = f32::NAN), Some(MeshFileError::NonFinite { attribute: MeshAttribute::Positions, index: 2 }));
    assert_eq!(refused(&|mesh| mesh.normals[3][0] = f32::INFINITY), Some(MeshFileError::NonFinite { attribute: MeshAttribute::Normals, index: 3 }));
    let mut flat = plain(MeshFileFormat::StlBinary);
    flat.transform.rotation = [0.0; 4];
    assert_eq!(MeshFileWriter::new(mesh(), flat).err(), Some(MeshFileError::InvalidTransform));
}

#[test]
fn a_colmap_file_zips_the_cameras_images_and_points() {
    let colmap = &fixture()["colmap"];
    for budget in [1, usize::MAX] {
        let mut writer = MeshFileWriter::new(mesh(), plain(MeshFileFormat::ColmapZip)).expect("writer").with_poses(colmap["cameras"].as_str().expect("cameras"), colmap["images"].as_str().expect("images"));
        while !writer.step(budget) {}
        assert_eq!((writer.file_name(), writer.mime()), ("remodeling-colmap.zip", "application/zip"));
        assert_eq!(writer.finish(), golden("colmap"), "budget {budget}");
    }
}

/// 🎥️ A point keeps its place in front of the camera under every transform, unit and up axis, only scaled.
#[test]
fn a_camera_pose_follows_the_written_coordinates() {
    let poses = &fixture()["poses"];
    let numbers = |value: &serde_json::Value| list(value, |number| number.as_f64().expect("number"));
    let seen = |point: [f32; 3], position: [f64; 3], [w, x, y, z]: [f64; 4]| {
        let length = w * w + x * x + y * y + z * z;
        let delta: [f64; 3] = std::array::from_fn(|axis| f64::from(point[axis]) - position[axis]);
        let columns = [[w * w + x * x - y * y - z * z, 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)], [2.0 * (x * y - z * w), w * w - x * x + y * y - z * z, 2.0 * (y * z + x * w)], [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), w * w - x * x - y * y + z * z]];
        columns.map(|column| (0..3).map(|axis| column[axis] * delta[axis]).sum::<f64>() / length)
    };
    let point: [f32; 3] = floats(&poses["point"]);
    let position: [f64; 3] = numbers(&poses["position"]).try_into().expect("position");
    let rotation: [f64; 4] = numbers(&poses["rotation"]).try_into().expect("rotation");
    let before = seen(point, position, rotation);
    for case in poses["cases"].as_array().expect("cases") {
        let options = options(case);
        let (moved, turned) = mesh_file_pose(&options, position, rotation).expect("pose");
        let frame = Frame::new(&options).expect("frame");
        let factor = f64::from(options.transform.scale) * frame.factor;
        let after = seen(frame.position(point), moved, turned);
        for axis in 0..3 {
            assert!((after[axis] - factor * before[axis]).abs() < 1e-3 * factor.max(1.0), "{case}: {after:?} is not {factor} times {before:?}");
        }
    }
}

#[test]
fn las_is_offered_z_up_only_and_a_cloud_needs_no_triangles() {
    assert!(mesh_file_options("las", MESH_FILE_AUTO, "y").is_none());
    assert_eq!(mesh_file_options("las", "mm", MESH_FILE_AUTO).map(|options| (options.unit, options.up)), Some((MeshFileUnit::Millimetre, MeshFileUp::Z)));
    let mut points = mesh();
    points.indices.clear();
    assert!(MeshFileWriter::new(points, plain(MeshFileFormat::Las)).is_ok());
}

#[test]
fn the_size_estimate_bounds_binary_files() {
    for format in [MeshFileFormat::StlBinary, MeshFileFormat::Las] {
        let mut writer = MeshFileWriter::new(mesh(), plain(format)).expect("writer");
        while !writer.step(usize::MAX) {}
        let bytes = writer.finish().len();
        let estimate = mesh_file_size_estimate(format, 4, 4, 0);
        assert!(bytes >= estimate && bytes - estimate <= 227);
    }
}

#[test]
fn obj_texture_turn_caps_bytes_without_changing_the_package() {
    let rule = fixture();
    let rule = &rule["objTextureTurn"];
    let chunk = rule["chunkBytes"].as_u64().unwrap() as usize;
    let maximum = rule["maximumChunks"].as_u64().unwrap() as usize;
    let mut input = mesh();
    input.texture = Some(MeshTexture { bytes: (0..chunk * (maximum + 3)).map(|n| n as u8).collect(), mime: MeshTextureMime::Png });
    let mut one = MeshFileWriter::new(input.clone(), plain(MeshFileFormat::ObjZip)).unwrap();
    while !one.step(1) {}
    let expected = one.finish();
    let mut batch = MeshFileWriter::new(input, plain(MeshFileFormat::ObjZip)).unwrap();
    while !matches!(batch.parts[batch.part], Part::Texture) { assert!(!batch.step(1)); }
    let before = batch.out.len();
    assert!(!batch.step(4096));
    assert!(batch.out.len() - before <= chunk * maximum);
    while !batch.step(4096) {}
    assert_eq!(batch.finish(), expected);
}

#[test]
fn glb_texture_turn_caps_bytes_without_changing_the_file() {
    let rule = fixture();
    let rule = &rule["glbTextureTurn"];
    let chunk = rule["chunkBytes"].as_u64().unwrap() as usize;
    let maximum = rule["maximumChunks"].as_u64().unwrap() as usize;
    let mut input = mesh();
    input.texture = Some(MeshTexture { bytes: (0..chunk * (maximum + 3)).map(|n| n as u8).collect(), mime: MeshTextureMime::Png });
    let mut one = MeshFileWriter::new(input.clone(), plain(MeshFileFormat::Glb)).unwrap();
    while !one.step(1) {}
    let expected = one.finish();
    let mut batch = MeshFileWriter::new(input, plain(MeshFileFormat::Glb)).unwrap();
    while !matches!(batch.parts[batch.part], Part::Texture) { assert!(!batch.step(1)); }
    let before = batch.out.len();
    assert!(!batch.step(4096));
    assert!(batch.out.len() - before <= chunk * maximum);
    while !batch.step(4096) {}
    assert_eq!(batch.finish(), expected);
}

#[test]
fn untextured_obj_still_finishes_and_matches_single_item_steps() {
    let mut input = mesh();
    input.texture = None;
    let mut one = MeshFileWriter::new(input.clone(), plain(MeshFileFormat::ObjZip)).unwrap();
    while !one.step(1) {}
    let mut batch = MeshFileWriter::new(input, plain(MeshFileFormat::ObjZip)).unwrap();
    assert!(batch.step(4096));
    assert_eq!(batch.finish(), one.finish());
}

#[test]
fn writer_refusal_returns_the_original_mesh_backing() {
    for case in ["transform", "index", "las"] {
        let mut input = mesh();
        let mut options = plain(if case == "las" { MeshFileFormat::Las } else { MeshFileFormat::ObjZip });
        match case {
            "transform" => options.transform.rotation = [0.0; 4],
            "index" => input.indices[0][0] = 99,
            "las" => input.positions[1][0] = 3_000_000.0,
            _ => unreachable!(),
        }
        let expected = input.clone();
        let pointer = input.texture.as_ref().unwrap().bytes.as_ptr();
        let (error, returned) = match MeshFileWriter::new_retaining_mesh(input, options) {
            Ok(_) => panic!("{case} unexpectedly succeeded"),
            Err(refusal) => refusal,
        };
        assert_eq!(error, match case { "transform" => MeshFileError::InvalidTransform, "index" => MeshFileError::IndexOutOfRange { triangle: 0, index: 99 }, _ => MeshFileError::TooLarge });
        assert_eq!(returned.texture.as_ref().unwrap().bytes.as_ptr(), pointer);
        assert_eq!(returned, expected);
    }
}

#[test]
fn las_retains_mesh_and_reports_invalid_normal_before_oversized_grid() {
    let rule = fixture();
    let rule = &rule["lasValidationOrder"];
    let span = rule["spanMetres"].as_f64().unwrap() as f32;
    let input = MeshFileMesh { positions: vec![[0.0, 0.0, 0.0], [span, 0.0, 0.0]], normals: vec![[f32::NAN, 0.0, 0.0], [0.0, 0.0, 1.0]], ..Default::default() };
    let positions = input.positions.as_ptr();
    let Err((error, returned)) = MeshFileWriter::new_retaining_mesh(input, plain(MeshFileFormat::Las)) else { panic!("invalid LAS mesh was accepted") };
    assert_eq!(rule["expectedAttribute"], "Normals");
    assert_eq!(error, MeshFileError::NonFinite { attribute: MeshAttribute::Normals, index: rule["expectedIndex"].as_u64().unwrap() as usize });
    assert_eq!(returned.positions.as_ptr(), positions);
}
