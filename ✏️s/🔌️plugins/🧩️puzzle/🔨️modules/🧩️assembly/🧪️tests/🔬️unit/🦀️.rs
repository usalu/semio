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

#[test]
fn glb_ranges_match_the_neutral_container_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/glb-ranges.json")).unwrap();
    let hex = fixture["hex"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2], 16).unwrap()).collect();
    assert!(gltf::Gltf::from_slice(&bytes).is_ok());
    let mut scan = crate::glb_ranges::GlbRanges::new(bytes.len()).unwrap();
    let mut chunks = Vec::new();
    while let Some(range) = scan.next_range() {
        if let Some(chunk) = scan.accept(range.start, &bytes[range.clone()]).unwrap() { chunks.push(chunk); }
    }
    assert_eq!(chunks.len(), 2);
    for (chunk, expected) in chunks.iter().zip(fixture["chunks"].as_array().unwrap()) {
        assert_eq!(std::str::from_utf8(&chunk.kind).unwrap(), expected["type"].as_str().unwrap());
        assert_eq!(chunk.offset, expected["offset"].as_u64().unwrap() as usize);
        assert_eq!(chunk.length, expected["length"].as_u64().unwrap() as usize);
    }
    for field in ["wrongVersionOffset", "badLengthOffset", "wrongFirstTypeOffset"] {
        let mut bad = bytes.clone();
        bad[fixture[field].as_u64().unwrap() as usize] ^= 0x7f;
        let mut scan = crate::glb_ranges::GlbRanges::new(bad.len()).unwrap();
        let mut refused = false;
        while let Some(range) = scan.next_range() {
            if scan.accept(range.start, &bad[range.clone()]).is_err() { refused = true; break; }
        }
        assert!(refused, "{field}");
    }
}

#[test]
fn glb_mesh_ranges_match_independent_accessor_reader() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/glb-accessors.json")).unwrap();
    let hex = fixture["glbHex"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut scan = crate::glb_ranges::GlbRanges::new(bytes.len()).unwrap();
    let mut chunks = Vec::new();
    while let Some(range) = scan.next_range() { if let Some(chunk) = scan.accept(range.start, &bytes[range.clone()]).unwrap() { chunks.push(chunk); } }
    let ranges = crate::glb_ranges::mesh_accessor_ranges(&bytes[chunks[0].offset..chunks[0].offset + chunks[0].length], chunks[1]).unwrap();
    let footprints = crate::glb_ranges::mesh_geometry_footprints(&ranges).unwrap();
    let expected = &fixture["footprints"][0];
    assert_eq!(footprints.len(), 1);
    let footprint = &footprints[0];
    assert_eq!(footprint.mesh, expected["mesh"].as_u64().unwrap() as usize);
    assert_eq!(footprint.primitives, expected["primitives"].as_u64().unwrap() as usize);
    assert_eq!(footprint.vertices, expected["vertices"].as_u64().unwrap() as usize);
    assert_eq!(footprint.explicit_indices, expected["explicitIndices"].as_u64().unwrap() as usize);
    assert_eq!(footprint.implicit_indices, expected["implicitIndices"].as_u64().unwrap() as usize);
    assert_eq!(footprint.decoded_scalars, expected["decodedScalars"].as_u64().unwrap() as usize);
    assert_eq!(footprint.source_span_bytes, expected["sourceSpanBytes"].as_u64().unwrap() as usize);
    let (document, buffers, _) = gltf::import_slice(&bytes).unwrap();
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    assert_eq!(primitive.reader(|b| Some(&buffers[b.index()])).read_positions().unwrap().count(), footprint.vertices);
    assert_eq!(primitive.reader(|b| Some(&buffers[b.index()])).read_indices().unwrap().into_u32().count(), footprint.explicit_indices);
    assert_eq!(primitive.reader(|b| Some(&buffers[b.index()])).read_positions().unwrap().count(), 3);
    for (range, expected) in ranges.iter().zip(fixture["expected"].as_array().unwrap()) {
        assert_eq!(range.accessor, expected["accessor"].as_u64().unwrap() as usize);
        assert_eq!(range.offset, fixture["binOffset"].as_u64().unwrap() as usize + expected["offset"].as_u64().unwrap() as usize);
        assert_eq!(range.length, expected["length"].as_u64().unwrap() as usize);
        assert_eq!(range.stride, expected["stride"].as_u64().unwrap() as usize);
        assert_eq!(range.count, expected["count"].as_u64().unwrap() as usize);
    }
    assert_eq!(ranges.len(), 2);
    let mut decoded = Vec::new();
    for range in &ranges {
        let mut cursor = crate::glb_ranges::AccessorCursor::new(range).unwrap();
        let mut values = Vec::new();
        while let Some(offset) = cursor.next_offset() {
            let end = (offset + 2).min(bytes.len());
            if let Some(value) = cursor.advance(offset, &bytes[offset..end]).unwrap().1 { values.push(value.value); }
        }
        decoded.push(values);
    }
    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
    let independent_positions: Vec<f64> = reader.read_positions().unwrap().flat_map(|point| point.map(f64::from)).collect();
    let independent_indices: Vec<f64> = reader.read_indices().unwrap().into_u32().map(f64::from).collect();
    assert_eq!(decoded, vec![independent_positions, independent_indices]);
    assert_eq!((ranges[0].component_type, ranges[0].components, ranges[0].normalized), (5126, 3, false));
    assert_eq!((ranges[1].component_type, ranges[1].components, ranges[1].normalized), (5123, 1, false));
    let mut repeated = ranges.clone();
    repeated.extend(ranges.iter().cloned().map(|mut range| { range.primitive = 1; range }));
    let repeated_footprint = crate::glb_ranges::mesh_geometry_footprints(&repeated).unwrap();
    assert_eq!((repeated_footprint[0].primitives, repeated_footprint[0].vertices, repeated_footprint[0].explicit_indices, repeated_footprint[0].decoded_scalars, repeated_footprint[0].source_span_bytes), (2, 6, 6, 24, 84));
    repeated.push(ranges[0].clone());
    assert!(crate::glb_ranges::mesh_geometry_footprints(&repeated).is_err());
    let without_indices = crate::glb_ranges::mesh_geometry_footprints(&ranges[..1]).unwrap();
    assert_eq!((without_indices[0].explicit_indices, without_indices[0].implicit_indices), (0, 3));
    let mut excessive = ranges.clone();
    excessive[0].count = usize::MAX;
    assert!(crate::glb_ranges::mesh_geometry_footprints(&excessive).is_err());
    let source: serde_json::Value = serde_json::from_slice(&bytes[chunks[0].offset..chunks[0].offset + chunks[0].length]).unwrap();
    let mut interleaved = source.clone();
    interleaved["bufferViews"][0]["byteLength"] = 44.into();
    interleaved["bufferViews"][0]["byteStride"] = 16.into();
    let interleaved_ranges = crate::glb_ranges::mesh_accessor_ranges(interleaved.to_string().as_bytes(), chunks[1]).unwrap();
    assert_eq!((interleaved_ranges[0].length, interleaved_ranges[0].stride), (44, 16));
    let mut invalid = source.clone();
    invalid["bufferViews"][0]["byteLength"] = 4.into();
    assert!(crate::glb_ranges::mesh_accessor_ranges(invalid.to_string().as_bytes(), chunks[1]).is_err());
    let mut external = source.clone();
    external["buffers"][0]["uri"] = "other.bin".into();
    assert!(crate::glb_ranges::mesh_accessor_ranges(external.to_string().as_bytes(), chunks[1]).is_err());
    let mut sparse = source.clone();
    sparse["accessors"][0]["sparse"] = serde_json::json!({"count": 1, "indices": {"bufferView": 1, "componentType": 5123}, "values": {"bufferView": 0}});
    assert!(crate::glb_ranges::mesh_accessor_ranges(sparse.to_string().as_bytes(), chunks[1]).is_err());
    assert!(crate::glb_ranges::mesh_accessor_ranges(&vec![b' '; crate::glb_ranges::MAXIMUM_GLB_METADATA_BYTES + 1], chunks[1]).is_err());
}

#[test]
fn streamed_accessors_match_neutral_fixture_across_page_splits() {
    use crate::glb_ranges::{AccessorCursor, MeshAccessorRange};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/accessor-stream.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let hex = case["hex"].as_str().unwrap();
        let source: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let base = case["base"].as_u64().unwrap() as usize;
        let component_type = case["componentType"].as_u64().unwrap() as u32;
        let components = case["components"].as_u64().unwrap() as usize;
        let width = match component_type { 5120 | 5121 => 1, 5122 | 5123 => 2, _ => 4 };
        let range = MeshAccessorRange { mesh: 0, primitive: 0, semantic: "POSITION".into(), accessor: 0, offset: base, length: source.len(), stride: case["stride"].as_u64().unwrap() as usize, count: case["count"].as_u64().unwrap() as usize, element_size: width * components, component_type, components, normalized: case["normalized"].as_bool().unwrap() };
        for page in [1, 2, 7] {
            let mut cursor = AccessorCursor::new(&range).unwrap();
            let mut result = Vec::new();
            while let Some(offset) = cursor.next_offset() {
                let local = offset - base;
                let end = (local + page).min(source.len());
                let (consumed, value) = cursor.advance(offset, &source[local..end]).unwrap();
                assert!(consumed > 0);
                if let Some(value) = value {
                    assert_eq!((value.element, value.component), (result.len() / components, result.len() % components));
                    result.push(value.value);
                }
            }
            let expected: Vec<f64> = case["expected"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
            assert_eq!(result, expected, "{}", case["name"]);
        }
        let mut cursor = AccessorCursor::new(&range).unwrap();
        assert!(cursor.advance(base + 1, &source[..1]).is_err());
        assert_eq!(cursor.next_offset(), Some(base));
        let mut overflow = range.clone();
        overflow.offset = usize::MAX;
        assert!(AccessorCursor::new(&overflow).is_err());
    }
}

#[test]
fn streamed_binary_stl_matches_neutral_fixture_and_independent_reader() {
    use crate::stream_stl::BinaryStlWriter;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/binary-stl-stream.json")).unwrap();
    let triangles: Vec<[[f64; 3]; 3]> = serde_json::from_value(fixture["triangles"].clone()).unwrap();
    let hex = fixture["expectedHex"].as_str().unwrap();
    let expected: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    for size in fixture["chunkSizes"].as_array().unwrap() {
        let mut writer = BinaryStlWriter::new(triangles.len() as u32, fixture["scale"].as_f64().unwrap()).unwrap();
        assert_eq!(writer.total_bytes(), expected.len() as u64);
        let mut buffer = vec![0; size.as_u64().unwrap() as usize];
        let mut bytes = Vec::new();
        while writer.has_pending() { let n = writer.drain(&mut buffer); bytes.extend_from_slice(&buffer[..n]); }
        for triangle in &triangles {
            writer.push_triangle(*triangle).unwrap();
            while writer.has_pending() { let n = writer.drain(&mut buffer); bytes.extend_from_slice(&buffer[..n]); }
        }
        writer.finish().unwrap();
        assert_eq!(bytes, expected);
        let mesh = stl_io::read_stl(&mut std::io::Cursor::new(&bytes)).unwrap();
        assert_eq!(mesh.faces.len(), triangles.len());
    }
}

#[test]
fn streamed_binary_stl_refuses_invalid_or_incomplete_sources() {
    use crate::stream_stl::BinaryStlWriter;
    assert!(BinaryStlWriter::new(1, f64::NAN).is_err());
    let mut empty = BinaryStlWriter::new(0, 1.0).unwrap();
    assert_eq!(empty.total_bytes(), 84);
    assert_eq!(empty.drain(&mut [0; 84]), 84);
    empty.finish().unwrap();
    assert_eq!(BinaryStlWriter::new(u32::MAX, 1.0).unwrap().total_bytes(), 84 + u64::from(u32::MAX) * 50);
    let mut writer = BinaryStlWriter::new(1, 2.0).unwrap();
    assert!(writer.push_triangle([[0.0; 3]; 3]).is_err());
    let mut page = [0; 84];
    assert_eq!(writer.drain(&mut page), 84);
    assert!(writer.finish().is_err());
    assert!(writer.push_triangle([[f64::INFINITY; 3]; 3]).is_err());
    assert!(writer.push_triangle([[f64::MAX; 3]; 3]).is_err());
    writer.push_triangle([[0.0; 3]; 3]).unwrap();
    assert!(writer.finish().is_err());
    let mut record = [0; 50];
    assert_eq!(writer.drain(&mut record), 50);
    assert!(writer.push_triangle([[0.0; 3]; 3]).is_err());
    writer.finish().unwrap();
}
