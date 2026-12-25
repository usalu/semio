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
