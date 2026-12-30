use super::*;
use std::io::Cursor;

const TRIANGLE: &[u8] = include_bytes!("../🧫️fixtures/🔺️triangle.gltf");
const CASES: &str = include_str!("../🧫️fixtures/🔣️assembly.json");
const FILE_SET: &str = include_str!("../../../../../🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set.json");

#[test]
fn gltf_companions_normalize_to_an_independently_readable_glb() {
    let fixture: serde_json::Value = serde_json::from_str(FILE_SET).unwrap();
    let document = fixture["document"].to_string();
    let data: Vec<u8> = fixture["resources"][0]["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let files = [("model.gltf", document.as_bytes()), ("mesh data.bin", data.as_slice())];
    let bytes = normalize_gltf_file_set(&files).unwrap();
    let (document, buffers, _) = gltf::import_slice(&bytes).unwrap();
    let positions: Vec<f32> = document.meshes().next().unwrap().primitives().next().unwrap().reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().flatten().collect();
    let expected: Vec<f32> = fixture["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    assert_eq!(positions, expected);
    assert!(normalize_gltf_file_set(&files[..1]).is_err());
    assert!(normalize_gltf_file_set(&[files[0], files[0], files[1]]).is_err());
}

fn array<const N: usize>(value: &serde_json::Value) -> [f64; N] {
    std::array::from_fn(|i| value[i].as_f64().unwrap())
}

fn fixture() -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(CASES).unwrap()["pieces"].as_array().unwrap().clone()
}

fn pieces<'a>(rows: &[serde_json::Value], glb: Option<&'a [u8]>) -> Vec<Piece<'a>> {
    rows.iter().map(|row| Piece { name: row["name"].as_str().unwrap().into(), geometry: glb, translation: array(&row["translation"]), rotation: array(&row["rotation"]), scale: array(&row["scale"]) }).collect()
}

fn written_name(row: &serde_json::Value) -> &str {
    row["writtenAs"].as_str().unwrap_or_else(|| row["name"].as_str().unwrap())
}

fn expected(key: &str) -> Vec<[f64; 3]> {
    fixture().iter().flat_map(|row| row[key].as_array().unwrap().iter().map(array::<3>).collect::<Vec<_>>()).collect()
}

fn assert_cloud(actual: &[[f64; 3]], wanted: &[[f64; 3]]) {
    for point in wanted {
        assert!(actual.iter().any(|a| a.iter().zip(point).all(|(x, y)| (x - y).abs() < 1e-4)), "{point:?} missing from {actual:?}");
    }
}

fn write(format: AssemblyFormat) -> Exported {
    let rows = fixture();
    export_assembly(&pieces(&rows, Some(TRIANGLE)), format).unwrap()
}

#[test]
fn glb_and_gltf_keep_one_named_posed_node_per_piece_for_an_independent_reader() {
    for format in [AssemblyFormat::Glb, AssemblyFormat::Gltf] {
        let file = write(format);
        assert!(file.losses.is_empty(), "{:?}", file.losses);
        let (document, buffers, _) = gltf::import_slice(&file.bytes).unwrap();
        assert_eq!(document.meshes().count(), 1, "identical geometry is stored once");
        let nodes: Vec<_> = document.default_scene().unwrap().nodes().collect();
        for (node, row) in nodes.iter().zip(fixture()) {
            assert_eq!(node.name(), Some(written_name(&row)));
            let m = node.transform().matrix();
            let primitive = node.mesh().unwrap().primitives().next().unwrap();
            let points: Vec<[f64; 3]> = primitive.reader(|b| Some(&buffers[b.index()])).read_positions().unwrap().map(|p| std::array::from_fn(|i| f64::from(m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i]))).collect();
            assert_cloud(&points, &row["yUp"].as_array().unwrap().iter().map(array::<3>).collect::<Vec<_>>());
        }
    }
}

#[test]
fn obj_holds_the_posed_surfaces_for_an_independent_reader() {
    let file = write(AssemblyFormat::Obj);
    assert_eq!(file.losses.iter().map(|l| l.kind).collect::<Vec<_>>(), [LossKind::DroppedMaterials]);
    let (models, _) = tobj::load_obj_buf(&mut Cursor::new(&file.bytes), &tobj::LoadOptions::default(), |_| Ok(Default::default())).unwrap();
    let points: Vec<[f64; 3]> = models.iter().flat_map(|model| model.mesh.positions.chunks(3).map(|p| [p[0].into(), p[1].into(), p[2].into()])).collect();
    assert_cloud(&points, &expected("yUp"));
}

#[test]
fn stl_holds_the_posed_surfaces_for_an_independent_reader() {
    let mesh = stl_io::read_stl(&mut Cursor::new(write(AssemblyFormat::Stl).bytes)).unwrap();
    assert_eq!(mesh.faces.len(), 2);
    let points: Vec<[f64; 3]> = mesh.vertices.iter().map(|v| [v[0].into(), v[1].into(), v[2].into()]).collect();
    assert_cloud(&points, &expected("zUp"));
}

#[test]
fn ply_holds_the_posed_surfaces_for_an_independent_reader() {
    let bytes = write(AssemblyFormat::Ply).bytes;
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut Cursor::new(bytes)).unwrap();
    let number = |property: &ply_rs::ply::Property| match property {
        ply_rs::ply::Property::Float(v) => f64::from(*v),
        ply_rs::ply::Property::Double(v) => *v,
        other => panic!("{other:?}"),
    };
    let points: Vec<[f64; 3]> = ply.payload["vertex"].iter().map(|v| [number(&v["x"]), number(&v["y"]), number(&v["z"])]).collect();
    assert_cloud(&points, &expected("zUp"));
}

#[test]
fn png_is_an_image_an_independent_decoder_reads() {
    let bytes = write(AssemblyFormat::Png).bytes;
    let reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    assert!(reader.info().width > 0 && reader.info().height > 0);
}

#[test]
fn unresolved_and_broken_geometry_is_reported_and_keeps_the_piece() {
    let rows = fixture();
    let missing = export_assembly(&pieces(&rows, None), AssemblyFormat::Glb).unwrap();
    assert_eq!(missing.losses, [Loss { kind: LossKind::MissingGeometry, pieces: vec!["A".into(), "A (2)".into()] }]);
    assert_eq!(gltf::import_slice(&missing.bytes).unwrap().0.nodes().count(), 2);
    let broken = export_assembly(&pieces(&rows, Some(b"not a gltf".as_slice())), AssemblyFormat::Glb).unwrap();
    assert_eq!(broken.losses[0].kind, LossKind::UnreadableGeometry);
    assert!(broken.losses[0].message(Language::De).contains("Einheitsquader"));
    assert!(export_assembly(&[], AssemblyFormat::Glb).is_err());
}

#[test]
fn a_part_imports_from_gltf_and_round_trips_through_its_data_url() {
    let url = import_part(TRIANGLE).unwrap();
    let glb = part_bytes(&url).unwrap();
    assert!(glb.starts_with(b"glTF"));
    assert_eq!(import_part(&glb).unwrap(), url);
    let piece = Piece { name: "part".into(), geometry: Some(&glb), translation: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] };
    let again = export_assembly(&[piece], AssemblyFormat::Stl).unwrap();
    assert_eq!(stl_io::read_stl(&mut Cursor::new(again.bytes)).unwrap().faces.len(), 1);
    assert!(part_bytes("/mesh/x.glb").is_none());
    assert!(import_part(b"solid nothing").is_err());
}

#[test]
fn surface_files_import_as_gltf_with_the_same_geometry() {
    for format in [AssemblyFormat::Obj, AssemblyFormat::Stl, AssemblyFormat::Ply] {
        let source = write(format);
        let glb = part_bytes(&import_mesh_part(&source.bytes, format).expect("import surface")).unwrap();
        let (document, buffers, _) = gltf::import_slice(&glb).expect("independent glTF reader");
        let points: Vec<[f64; 3]> = document.meshes().flat_map(|mesh| mesh.primitives().flat_map(|primitive| primitive.reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().map(|p| p.map(f64::from)).collect::<Vec<_>>())).collect();
        assert_cloud(&points, &expected("yUp"));
    }
}

#[test]
fn gltf_bin_png_set_keeps_the_generic_glb_and_geometry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-bin-png.json")).unwrap();
    let document = fixture["document"].to_string();
    let resources = fixture["files"].as_array().unwrap().iter().map(|file| {
        let name = file["name"].as_str().unwrap().to_owned();
        let bytes = file["bytes"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
        (name, bytes)
    }).collect::<Vec<_>>();
    let companions = resources.iter().map(|(name, bytes)| GltfCompanionFile { path: name, bytes }).collect::<Vec<_>>();
    let files = [("model.gltf", document.as_bytes()), (resources[0].0.as_str(), resources[0].1.as_slice()), (resources[1].0.as_str(), resources[1].1.as_slice())];
    let limits = GltfFileSetLimits { maximum_files: 64, maximum_total_bytes: MAXIMUM_PART_BYTES, maximum_resolved_bytes: MAXIMUM_PART_BYTES };
    let expected = encode_gltf_file_set(document.as_bytes(), &companions, limits, MAXIMUM_PART_BYTES).unwrap();
    let actual = normalize_gltf_file_set(&files).unwrap();
    assert_eq!(actual, expected);
    let (reader, buffers, images) = gltf::import_slice(&actual).unwrap();
    let positions = reader.meshes().next().unwrap().primitives().next().unwrap().reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().flatten().collect::<Vec<_>>();
    assert_eq!(positions, vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0]);
    assert_eq!((images[0].width, images[0].height), (1,1));
    assert!(normalize_gltf_file_set(&files[..2]).is_err());
}
