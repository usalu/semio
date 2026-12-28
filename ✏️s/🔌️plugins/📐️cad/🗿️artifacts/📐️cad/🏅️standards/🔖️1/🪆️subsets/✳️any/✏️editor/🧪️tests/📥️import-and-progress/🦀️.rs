//! 📥️ CAD import admission, the staged paged read, bilingual import faults and per-window operation progress, driven by one language-agnostic fixture.

use super::*;
use semio_plugin::{ArtifactEditor, ArtifactOperationProgress, ArtifactView, ConfigView, HistoryView, ViewModel};
use semio_s_artifact_cad_cad_io::import_admission::{admit_cad_import, admit_cad_import_bytes, cad_import_accept, cad_import_memory_admits, cad_import_slices, cad_import_target_pane, cad_import_target_words, decode_cad_import, decode_cad_import_objects, decode_cad_import_scene, CadImportDecoded, CadImportFormat, CadImportReader, CadImportRefusal, CadImportRun, CadImportStep, CAD_IMPORT_MAXIMUM_BYTES, CAD_IMPORT_SLICE_BYTES, CAD_IMPORT_SNIFF_BYTES, CAD_IMPORT_WORKING_SET_FACTOR};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📥️import-admission/🔣️.json")).unwrap()
}

fn fixture_dir_file(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📥️import-admission").join(name)).unwrap()
}

fn find<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node["key"] == key {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find(child, key))
}

/// 🪜️ The keys and component kinds from `node` down to the node keyed `key`.
fn path(node: &Value, key: &str) -> Option<Vec<(String, String)>> {
    let own = (node["key"].as_str()?.to_string(), node["component"]["type"].to_string());
    if node["key"] == key {
        return Some(vec![own]);
    }
    let mut below = node["children"].as_array()?.iter().find_map(|child| path(child, key))?;
    below.insert(0, own);
    Some(below)
}

fn has_text(value: &Value, text: &str) -> bool {
    match value {
        Value::String(value) => value == text,
        Value::Array(values) => values.iter().any(|value| has_text(value, text)),
        Value::Object(values) => values.values().any(|value| has_text(value, text)),
        _ => false,
    }
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap()).collect()
}

fn outcome_of(result: Result<CadImportFormat, CadImportRefusal>) -> String {
    match result {
        Ok(format) => format.id().to_string(),
        Err(refusal) => refusal.code().to_string(),
    }
}

//#region 🧪️LargeFileGenerators
/// 🧊️ The lattice points of a cube surface of `cells` cells per edge, in the fixture's one enumeration order, and its outward-oriented triangles (1-based corners).
fn cube_surface(cells: usize) -> (Vec<[usize; 3]>, Vec<[usize; 3]>) {
    let mut index = std::collections::HashMap::new();
    let mut vertices = Vec::new();
    for z in 0..=cells {
        for y in 0..=cells {
            for x in 0..=cells {
                if [x, y, z].iter().any(|coordinate| *coordinate == 0 || *coordinate == cells) {
                    vertices.push([x, y, z]);
                    index.insert([x, y, z], vertices.len());
                }
            }
        }
    }
    let mut triangles = Vec::new();
    for fixed in 0..3 {
        let axes: Vec<usize> = (0..3).filter(|axis| *axis != fixed).collect();
        let (first, second) = (axes[0], axes[1]);
        let sign: i32 = if (first, second) == (0, 1) || (first, second) == (1, 2) { 1 } else { -1 };
        for side in [0, cells] {
            let outward: i32 = if side == cells { 1 } else { -1 };
            let flip = sign != outward;
            for u in 0..cells {
                for v in 0..cells {
                    let point = |du: usize, dv: usize| {
                        let mut corner = [0; 3];
                        corner[fixed] = side;
                        corner[first] = u + du;
                        corner[second] = v + dv;
                        index[&corner]
                    };
                    let (a, b, c, d) = (point(0, 0), point(1, 0), point(1, 1), point(0, 1));
                    if flip {
                        triangles.push([a, c, b]);
                        triangles.push([a, d, c]);
                    } else {
                        triangles.push([a, b, c]);
                        triangles.push([a, c, d]);
                    }
                }
            }
        }
    }
    (vertices, triangles)
}

fn generate(spec: &Value) -> Vec<u8> {
    let cells = || spec["cells"].as_u64().unwrap() as usize;
    match spec["kind"].as_str().unwrap() {
        "cube-surface-obj" => {
            let (vertices, triangles) = cube_surface(cells());
            let mut text = String::new();
            for [x, y, z] in vertices {
                text.push_str(&format!("v {x} {y} {z}\n"));
            }
            for [a, b, c] in triangles {
                text.push_str(&format!("f {a} {b} {c}\n"));
            }
            text.into_bytes()
        }
        "cube-surface-stl-binary" => {
            let (vertices, triangles) = cube_surface(cells());
            let mut bytes = b"semio cad large import fixture".to_vec();
            bytes.resize(80, 0);
            bytes.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
            for triangle in triangles {
                bytes.extend_from_slice(&[0; 12]);
                for corner in triangle {
                    for coordinate in vertices[corner - 1] {
                        bytes.extend_from_slice(&(coordinate as f32).to_le_bytes());
                    }
                }
                bytes.extend_from_slice(&[0; 2]);
            }
            bytes
        }
        "cube-surface-glb" => {
            let cells = cells();
            let (vertices, triangles) = cube_surface(cells);
            let mut body = Vec::new();
            for vertex in &vertices {
                for coordinate in vertex {
                    body.extend_from_slice(&(*coordinate as f32).to_le_bytes());
                }
            }
            for triangle in &triangles {
                for corner in triangle {
                    body.extend_from_slice(&((corner - 1) as u32).to_le_bytes());
                }
            }
            let (v, t) = (vertices.len(), triangles.len());
            let mut text = format!(
                "{{\"asset\":{{\"version\":\"2.0\"}},\"scene\":0,\"scenes\":[{{\"nodes\":[0]}}],\"nodes\":[{{\"mesh\":0}}],\"meshes\":[{{\"primitives\":[{{\"attributes\":{{\"POSITION\":0}},\"indices\":1,\"mode\":4}}]}}],\"accessors\":[{{\"bufferView\":0,\"componentType\":5126,\"count\":{v},\"type\":\"VEC3\",\"min\":[0,0,0],\"max\":[{cells},{cells},{cells}]}},{{\"bufferView\":1,\"componentType\":5125,\"count\":{},\"type\":\"SCALAR\"}}],\"bufferViews\":[{{\"buffer\":0,\"byteOffset\":0,\"byteLength\":{},\"target\":34962}},{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34963}}],\"buffers\":[{{\"byteLength\":{}}}]}}",
                t * 3,
                v * 12,
                v * 12,
                t * 12,
                body.len()
            )
            .into_bytes();
            text.resize(text.len() + (4 - text.len() % 4) % 4, b' ');
            body.resize(body.len() + (4 - body.len() % 4) % 4, 0);
            let mut bytes = b"glTF".to_vec();
            bytes.extend_from_slice(&2u32.to_le_bytes());
            bytes.extend_from_slice(&((12 + 8 + text.len() + 8 + body.len()) as u32).to_le_bytes());
            bytes.extend_from_slice(&(text.len() as u32).to_le_bytes());
            bytes.extend_from_slice(b"JSON");
            bytes.extend_from_slice(&text);
            bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
            bytes.extend_from_slice(b"BIN\0");
            bytes.extend_from_slice(&body);
            bytes
        }
        "step-padded" => {
            let base = fixture_dir_file(spec["base"].as_str().unwrap());
            let tail = b"ENDSEC;\nEND-ISO-10303-21;\n";
            assert!(base.ends_with(tail));
            let mut bytes = base[..base.len() - tail.len()].to_vec();
            for entity in 0..spec["padEntities"].as_u64().unwrap() {
                bytes.extend_from_slice(format!("#{}=CARTESIAN_POINT('',(0.,0.,0.));\n", 1_000_000 + entity).as_bytes());
            }
            bytes.extend_from_slice(tail);
            bytes
        }
        "padded-text" => {
            let mut bytes = spec["base"].as_str().unwrap().as_bytes().to_vec();
            bytes.resize(spec["bytes"].as_u64().unwrap() as usize, spec["padByte"].as_str().unwrap().as_bytes()[0]);
            bytes
        }
        "padded-bytes" => {
            let mut bytes = spec["head"].as_str().unwrap().as_bytes().to_vec();
            bytes.resize(spec["bytes"].as_u64().unwrap() as usize, spec["fill"].as_u64().unwrap() as u8);
            bytes
        }
        other => panic!("unknown generator {other}"),
    }
}
//#endregion 🧪️LargeFileGenerators

#[test]
fn import_admission_follows_the_fixture() {
    let fixture = fixture();
    assert_eq!(fixture["maximumBytes"].as_u64().unwrap() as usize, CAD_IMPORT_MAXIMUM_BYTES);
    assert_eq!(CAD_IMPORT_MAXIMUM_BYTES, semio_plugin::original_media::RAW_MEDIA_BYTES, "the ceiling is the framework's raw original-media ceiling, declared once");
    assert_eq!(fixture["sliceBytes"].as_u64().unwrap() as usize, CAD_IMPORT_SLICE_BYTES);
    assert_eq!(CAD_IMPORT_SLICE_BYTES, semio_plugin::original_media::ORIGINAL_MEDIA_PAGE_BYTES as usize, "a slice is one page the shell sends");
    assert_eq!(fixture["sniffBytes"].as_u64().unwrap() as usize, CAD_IMPORT_SNIFF_BYTES);
    assert_eq!(fixture["workingSetFactor"].as_u64().unwrap() as usize, CAD_IMPORT_WORKING_SET_FACTOR);
    for case in fixture["admission"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        assert_eq!(outcome_of(admit_cad_import(name, case["bytes"].as_u64().unwrap() as usize)), case["outcome"].as_str().unwrap(), "{name}");
    }
    for case in fixture["slices"].as_array().unwrap() {
        assert_eq!(cad_import_slices(case["bytes"].as_u64().unwrap() as usize), case["slices"].as_u64().unwrap() as usize);
    }
    assert_eq!(CadImportFormat::ALL.map(CadImportFormat::id), ["step", "ifc", "obj", "stl", "glb", "gltf", "ply", "dxf", "scene", "dwg"]);
}

#[test]
fn a_picked_files_format_is_recognised_from_its_leading_bytes_as_the_fixture_says() {
    let fixture = fixture();
    for case in fixture["sniff"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let outcome = CadImportFormat::sniff(&unhex(case["hex"].as_str().unwrap()), case["total"].as_u64().unwrap() as usize).map(CadImportFormat::id);
        assert_eq!(outcome, case["outcome"].as_str(), "{id}");
    }
    for case in fixture["pickedAdmission"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        assert_eq!(outcome_of(admit_cad_import_bytes(&unhex(case["hex"].as_str().unwrap()), case["total"].as_u64().unwrap() as usize)), case["outcome"].as_str().unwrap(), "{id}");
    }
}

#[test]
fn a_file_is_read_in_funded_slices_with_the_fixtures_call_counts_at_every_chunk_boundary() {
    for case in fixture()["reads"].as_array().unwrap() {
        let (total, budget, calls) = (case["total"].as_u64().unwrap() as usize, case["budget"].as_u64().unwrap() as usize, case["calls"].as_u64().unwrap() as usize);
        let source: Vec<u8> = (0..total).map(|index| (index % 251) as u8).collect();
        let mut reader = CadImportReader::admit(total, 0, usize::MAX).unwrap();
        let mut used = 0;
        while !reader.is_complete() {
            let read = reader.read(&source, budget).unwrap();
            assert!(read > 0 && read <= budget);
            assert_eq!(reader.received(), (reader.slices_read() * CAD_IMPORT_SLICE_BYTES).min(total));
            used += 1;
        }
        assert_eq!(used, calls, "{total} bytes at {budget} slices per call");
        assert_eq!(reader.slices_read(), cad_import_slices(total));
        assert_eq!(reader.read(&source, budget).unwrap(), 0, "a complete reader reads nothing more");
        let sniffed = {
            let mut head = source.clone();
            head.truncate(CAD_IMPORT_SNIFF_BYTES);
            head
        };
        assert_eq!(reader.finish().is_ok(), CadImportFormat::sniff(&sniffed, total).is_some(), "{total}: the buffer is the file's bytes only when its content is a known format");
    }
}

#[test]
fn a_stream_that_ends_before_its_declared_length_is_a_typed_truncation() {
    struct Lying {
        declared: usize,
        real: Vec<u8>,
    }
    impl semio_framework_value::ByteReadSource for Lying {
        fn byte_len(&self) -> usize {
            self.declared
        }
        fn byte_at(&self, index: usize) -> Option<u8> {
            self.real.get(index).copied()
        }
    }
    for case in fixture()["truncated"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (declared, real, received) = (case["declared"].as_u64().unwrap() as usize, case["real"].as_u64().unwrap() as usize, case["received"].as_u64().unwrap() as usize);
        let source = Lying { declared, real: vec![b'v'; real] };
        let mut run = CadImportRun::default();
        let refusal = loop {
            match run.step(&source, 0, usize::MAX, 1, false) {
                Ok(CadImportStep::Complete { .. }) => panic!("{id}: a truncated stream must never complete"),
                Ok(_) => continue,
                Err(refusal) => break refusal,
            }
        };
        assert_eq!(refusal, CadImportRefusal::Truncated { bytes: declared, received }, "{id}");
        assert_eq!(refusal.fault().code.0, "cad.import.truncated");
        assert_eq!(refusal.fault().param("received"), Some(received.to_string().as_str()));
    }
    let mut partial = CadImportReader::admit(9000, 0, usize::MAX).unwrap();
    partial.read(&vec![b'v'; 9000], 1).unwrap();
    assert_eq!(partial.finish().unwrap_err(), CadImportRefusal::Truncated { bytes: 9000, received: 4096 }, "a file whose slices are not all in is never handed over");
}

#[test]
fn cancelling_mid_read_releases_the_buffer_and_no_later_turn_resurrects_a_partial_file() {
    let source: Vec<u8> = b"ISO-10303-21;\n".iter().copied().chain((0..20_000).map(|index| (index % 7) as u8 + b'a')).collect();
    let mut run = CadImportRun::default();
    assert!(matches!(run.step(&source, 0, usize::MAX, 2, false), Ok(CadImportStep::Reading { units: 1, received: 0, .. })), "the first turn admits");
    assert!(matches!(run.step(&source, 0, usize::MAX, 2, false), Ok(CadImportStep::Reading { units: 2, received: 8192, .. })), "the next turn reads its two funded slices");
    assert_eq!(run.step(&source, 0, usize::MAX, 2, true), Ok(CadImportStep::Cancelled), "the turn the person cancels in releases everything");
    for _ in 0..4 {
        assert_eq!(run.step(&source, 0, usize::MAX, 2, false), Ok(CadImportStep::Cancelled), "a cancelled run stays cancelled");
    }
    let mut finished = CadImportRun::default();
    let step = loop {
        match finished.step(&source, 0, usize::MAX, 8, false).unwrap() {
            CadImportStep::Reading { .. } => continue,
            other => break other,
        }
    };
    let CadImportStep::Complete { format, bytes } = step else { panic!("an uncancelled run completes") };
    assert_eq!((format, bytes), (CadImportFormat::Step, source.clone()));
    assert_eq!(finished.step(&source, 0, usize::MAX, 8, false), Ok(CadImportStep::Cancelled), "a finished run hands its bytes over once");
}

#[test]
fn memory_admission_follows_the_fixture_and_refuses_before_anything_is_reserved() {
    for case in fixture()["memory"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (bytes, resident, ceiling) = (case["bytes"].as_u64().unwrap() as usize, case["resident"].as_u64().unwrap() as usize, case["refusalCeiling"].as_u64().unwrap() as usize);
        assert_eq!(cad_import_memory_admits(bytes, resident, ceiling), case["admits"].as_bool().unwrap(), "{id}");
        assert_eq!(CadImportReader::admit(bytes, resident, ceiling).is_ok(), case["admits"].as_bool().unwrap(), "{id}");
    }
    assert_eq!(CadImportReader::admit(CAD_IMPORT_MAXIMUM_BYTES + 1, 0, usize::MAX).unwrap_err(), CadImportRefusal::Oversize { bytes: CAD_IMPORT_MAXIMUM_BYTES + 1 });
    assert_eq!(CadImportReader::admit(0, 0, usize::MAX).unwrap_err(), CadImportRefusal::UnknownFormat);
    assert_eq!(CadImportReader::admit(1, usize::MAX, usize::MAX - 1).unwrap_err(), CadImportRefusal::Memory { bytes: 1 });
}

#[test]
fn the_pane_a_picker_targets_survives_the_fixed_words_the_route_carries() {
    for case in fixture()["targets"].as_array().unwrap() {
        let pane = match case["pane"].as_str().unwrap() {
            "shape" => semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Shape,
            "building" => semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Building,
            "energy" => semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Energy,
            "structure-classic" => semio_s_artifact_cad_cad_model::snapshot::CadPaneId::StructureClassic,
            other => panic!("{other}"),
        };
        let words: Vec<u64> = case["words"].as_array().unwrap().iter().map(|word| word.as_u64().unwrap()).collect();
        assert_eq!(cad_import_target_words(pane).to_vec(), words);
        assert_eq!(cad_import_target_pane(words.clone().try_into().unwrap()), Some(pane));
    }
    for words in fixture()["hostileTargets"].as_array().unwrap() {
        let words: [u64; 8] = words.as_array().unwrap().iter().map(|word| word.as_u64().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(cad_import_target_pane(words), None, "{words:?}");
    }
}

#[test]
fn every_large_file_class_is_generated_byte_for_byte_like_the_python_oracle_and_read_and_recognised() {
    for case in fixture()["large"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let bytes = generate(&case["generator"]);
        assert!(bytes.len() > 1024 * 1024, "{id} is larger than 1 MiB: {}", bytes.len());
        assert_eq!(bytes.len() as u64, case["bytes"].as_u64().unwrap(), "{id}");
        assert_eq!(semio_framework_hash::sha256_hex(&bytes), case["sha256"].as_str().unwrap(), "{id}: the third-party oracle (Python hashlib) and this generator agree");
        let mut run = CadImportRun::default();
        let (format, read) = loop {
            match run.step(&bytes, 0, usize::MAX, 64, false).unwrap() {
                CadImportStep::Reading { .. } => continue,
                CadImportStep::Complete { format, bytes } => break (format, bytes),
                CadImportStep::Cancelled => panic!("{id}"),
            }
        };
        assert_eq!(format.id(), case["format"].as_str().unwrap(), "{id}");
        assert_eq!(read, bytes, "{id}: the paged read reproduces the file");
        assert!(admit_cad_import_bytes(&bytes[..CAD_IMPORT_SNIFF_BYTES], bytes.len()).is_ok(), "{id}");
    }
}

#[test]
fn every_large_file_class_decodes_the_way_the_fixture_says() {
    for case in fixture()["large"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let format = CadImportFormat::ALL.into_iter().find(|format| format.id() == case["format"].as_str().unwrap()).unwrap();
        let payload = semio_framework_value::DslValue::Bytes(generate(&case["generator"]));
        match (case["decode"].as_str().unwrap(), decode_cad_import(format, &payload)) {
            ("object", Ok(CadImportDecoded::Objects(_))) | ("document", Ok(CadImportDecoded::Document(_))) => {}
            ("unreadable", Err(refusal)) => assert_eq!(refusal, CadImportRefusal::Unreadable(format), "{id}"),
            (expected, other) => panic!("{id}: expected {expected}, got {}", match other { Ok(CadImportDecoded::Objects(_)) => "an object".to_string(), Ok(CadImportDecoded::Document(_)) => "a document".to_string(), Err(refusal) => format!("{refusal:?}") }),
        }
    }
}

#[test]
fn the_large_scene_text_agrees_with_serde_json() {
    let scene = fixture()["large"].as_array().unwrap().iter().find(|case| case["id"] == "scene").unwrap().clone();
    let bytes = generate(&scene["generator"]);
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(serde_json::from_str::<Value>(text).is_ok());
    assert!(decode_cad_import_scene(text).is_ok());
}

#[test]
fn open_file_accepts_exactly_the_declared_stdio_kinds_one_fixture_case_per_kind() {
    let fixture = fixture();
    let mut offered: Vec<&str> = CadImportFormat::ALL.iter().map(|format| format.stdio_kind()).collect();
    offered.sort_unstable();
    offered.dedup();
    let declared: Vec<&str> = semio_s_artifact_cad_cad_model::snapshot::CAD_IMPORT_STDIO_KINDS.iter().map(|kind| kind.trim_start_matches("stdio.")).collect();
    assert_eq!(offered, declared, "Open File offers what the artifact declares");
    let kinds = fixture["kinds"].as_object().unwrap();
    assert_eq!(kinds.keys().map(String::as_str).collect::<Vec<_>>(), declared, "the fixture has a case set per declared kind");
    for (kind, names) in kinds {
        assert!(!names.as_array().unwrap().is_empty(), "{kind} has at least one name");
        for name in names.as_array().unwrap() {
            let format = admit_cad_import(name.as_str().unwrap(), 1).unwrap_or_else(|refusal| panic!("{name} is admitted: {refusal:?}"));
            assert_eq!(format.stdio_kind(), kind, "{name}");
        }
    }
}

#[test]
fn the_chooser_offers_exactly_the_extensions_admission_reads() {
    let fixture = fixture();
    let accept = cad_import_accept();
    let offered: Vec<&str> = accept.split(',').collect();
    let pinned: Vec<&str> = fixture["accept"].as_array().unwrap().iter().map(|entry| entry.as_str().unwrap()).collect();
    assert_eq!(offered, pinned, "the language-agnostic fixture pins the chooser filter");
    for extension in &offered {
        assert!(extension.starts_with('.') && extension[1..].chars().all(|character| character.is_ascii_lowercase()), "{extension}");
        let name = format!("file{extension}");
        assert!(admit_cad_import(&name, 1).is_ok(), "{name} is offered and must be importable");
        assert!(admit_cad_import(&name.to_ascii_uppercase(), 1).is_ok(), "{name} is case-insensitive");
    }
    for format in CadImportFormat::ALL {
        for extension in format.extensions() {
            assert!(offered.contains(&format!(".{extension}").as_str()), "{extension} is importable and must be offered");
            assert_eq!(CadImportFormat::of_name(&format!("x.{extension}")), Some(format));
        }
    }
    for natural in [".dsl", ".spatial.dsl", ".spk", ".ops"] {
        assert!(!offered.contains(&natural), "{natural} is a natural document format of the shell's Import Document, not of importCadFile");
        assert!(admit_cad_import(&format!("x{natural}"), 1).is_err(), "{natural} is refused by importCadFile");
    }
}

#[test]
fn a_model_space_never_replaces_the_document() {
    let snapshot = forest_play_scene();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let payload = semio_framework_value::DslValue::String(include_str!("../../../🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json").into());
    let fault = import_cad_file::import_value_emit(CadImportFormat::Scene, &payload, semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Shape, &doc, "[]", None).err().expect("a view without composed children takes no object");
    assert_eq!(fault.code.0, "cad.import.object-refused");
}

#[test]
fn dwg_import_is_typed_for_unreadable_drawings_and_reads_a_real_exported_drawing() {
    use semio_s_artifact_cad_cad_io::{export_solids_as};
    for case in fixture()["dwgPayloads"].as_array().unwrap() {
        let result = decode_cad_import_objects(CadImportFormat::Dwg, &semio_framework_value::DslValue::String(case["text"].as_str().unwrap().into()));
        assert_eq!(result.is_ok(), case["readable"].as_bool().unwrap());
        if let Err(refusal) = result {
            assert_eq!(refusal, CadImportRefusal::Unreadable(CadImportFormat::Dwg));
        }
    }
    use semio_framework_3d_brep_engine::BrepKernel as _;
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), "dwg", "box").expect("dwg export");
    let semio_framework_value::DslValue::String(encoded) = export.data else { panic!("base64 text") };
    let drawing = base64_codec::base64_standard_decode(&encoded).expect("base64 drawing");
    assert_eq!(CadImportFormat::sniff(&drawing[..drawing.len().min(CAD_IMPORT_SNIFF_BYTES)], drawing.len()), Some(CadImportFormat::Dwg), "a real exported drawing is recognised from its leading bytes");
    let objects = decode_cad_import_objects(CadImportFormat::Dwg, &semio_framework_value::DslValue::Bytes(drawing.clone())).ok().expect("a real drawing is read from its raw bytes");
    assert!(!objects.is_empty());
    let snapshot = forest_play_scene();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, Default::default());
    let broken = import_cad_file::ImportCadFile { name: "broken.dwg".into(), payload: "AAAA".into() };
    let fault = import_cad_file::handle(&broken, &doc, &cfg, &mut ctx).err().expect("an unreadable drawing is refused");
    assert_eq!(fault.code.0, "cad.import.unreadable");
    assert_eq!(fault.param("format"), Some("dwg"));
}

#[test]
fn scene_decoding_never_falls_back_to_a_raw_string_and_agrees_with_serde_json() {
    for case in fixture()["scenePayloads"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let ours = decode_cad_import_scene(text);
        assert_eq!(ours.is_ok(), serde_json::from_str::<Value>(text).is_ok(), "{text:?}");
        assert_eq!(ours.is_ok(), case["json"].as_bool().unwrap(), "{text:?}");
        if let Err(refusal) = ours {
            assert_eq!(refusal, CadImportRefusal::Unreadable(CadImportFormat::Scene));
        }
    }
}

#[test]
fn import_notices_match_the_fixture_and_fill_in_both_languages_from_the_fault() {
    let notices = <CadPlayApp as ArtifactEditor>::fault_notices();
    let table = semio_framework::fault_notice_definitions(notices);
    assert!(semio_framework::validate_fault_notices(&table).is_empty());
    let expected = fixture()["notices"].as_array().unwrap().clone();
    for case in &expected {
        let code = case["code"].as_str().unwrap();
        let (_, label) = notices.iter().find(|(held, _)| *held == code).unwrap_or_else(|| panic!("{code} has a notice"));
        assert_eq!(label.resolve(Terminology::Native, Locale::En), case["en"].as_str().unwrap());
        assert_eq!(label.resolve(Terminology::Native, Locale::De), case["de"].as_str().unwrap());
    }
    let faults = [
        CadImportRefusal::Oversize { bytes: CAD_IMPORT_MAXIMUM_BYTES + 1 }.fault(),
        CadImportRefusal::UnknownFormat.fault(),
        CadImportRefusal::Unreadable(CadImportFormat::Obj).fault(),
        CadImportRefusal::Memory { bytes: 4_194_304 }.fault(),
        CadImportRefusal::Truncated { bytes: 10_000, received: 4_096 }.fault(),
        CadImportRefusal::Stalled.fault(),
    ];
    for fault in faults {
        for locale in [Locale::En, Locale::De] {
            let shown = semio_framework::fault_notice_text(&table, &fault.code.0, fault.params.as_deref(), Terminology::Native, locale).unwrap_or_else(|| panic!("{} fills in {locale:?}", fault.code.0));
            assert!(!shown.contains('{') && !shown.contains('}'), "{} leaves no unfilled placeholder in {locale:?}: {shown}", fault.code.0);
        }
    }
    let german = semio_framework::fault_notice_text(&table, "cad.import.unknown-format", CadImportRefusal::UnknownFormat.fault().params.as_deref(), Terminology::Native, Locale::De).unwrap();
    assert!(german.contains("keine unterstützte CAD-Datei"), "{german}");
    let truncated = semio_framework::fault_notice_text(&table, "cad.import.truncated", CadImportRefusal::Truncated { bytes: 10_000, received: 4_096 }.fault().params.as_deref(), Terminology::Native, Locale::En).unwrap();
    assert_eq!(truncated, "The file ended after 4096 of 10000 bytes. Pick it again.");
}

#[test]
fn an_import_without_progress_is_ended_after_the_fixtures_turns_and_a_moving_one_never() {
    use semio_s_artifact_cad_cad_io::import_admission::{CadImportStallWatch, CAD_IMPORT_IDLE_TURNS};
    let law = &fixture()["stall"];
    assert_eq!(law["idleTurns"].as_u64(), Some(u64::from(CAD_IMPORT_IDLE_TURNS)));
    let mut moving = CadImportStallWatch::<usize>::default();
    for turn in 1..=3 * CAD_IMPORT_IDLE_TURNS as usize {
        assert!(!moving.idle(turn / (CAD_IMPORT_IDLE_TURNS as usize - 1)), "progress within the budget keeps the import alive (turn {turn})");
    }
    let mut frozen = CadImportStallWatch::<usize>::default();
    let stalled = (1..=2 * CAD_IMPORT_IDLE_TURNS).find(|_| frozen.idle(7)).unwrap();
    assert_eq!(u64::from(stalled - 1), law["cases"][1]["stalledAt"].as_u64().unwrap(), "the first turn moves to the value, then the budget runs");
}

#[test]
fn import_cad_file_refuses_instead_of_guessing() {
    let cases = [
        ("notes.txt", "hello".to_string(), "cad.import.unknown-format"),
        ("scene.json", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_string(), "cad.import.unreadable"),
        ("part.step", "this is not STEP".to_string(), "cad.import.unreadable"),
        ("mesh.obj", "x".repeat(CAD_IMPORT_MAXIMUM_BYTES + 1), "cad.import.oversize"),
    ];
    for (name, payload, code) in cases {
        let command = import_cad_file::ImportCadFile { name: name.into(), payload };
        let snapshot = forest_play_scene();
        let history = HistoryView::empty();
        let doc = ArtifactView::new(&snapshot, &history);
        let config = CadConfig::default();
        let cfg = ConfigView { snapshot: &config, window: None };
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, Default::default());
        let fault = import_cad_file::handle(&command, &doc, &cfg, &mut ctx).err().unwrap_or_else(|| panic!("{name} is refused"));
        assert_eq!(fault.code.0, code, "{name}");
    }
}

fn scene(body: &str, locale: Locale, window: Option<&str>, operations: &[ArtifactOperationProgress]) -> Value {
    let snapshot = forest_play_scene();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history).with_operations(operations);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut view = ViewModel::new(locale, Terminology::Native);
    view.window_id = window.map(str::to_string);
    let tree = CadPlayApp::render(body, &doc, &cfg, &view).unwrap();
    serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap()).unwrap()
}

#[test]
fn world_windows_show_localized_progress_and_cancel_only_for_their_own_operations() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = fixture();
    let progress = &fixture["progress"];
    assert_eq!(progress["controller"], semio_s_artifact_cad_cad_kit::CAD_PLAY_CONTROLLER_ID);
    assert_eq!(progress["cancelAction"], "cancelTypedOperation");
    let operation = |window: Option<&str>, cancelling: bool| ArtifactOperationProgress {
        tool_id: "importCadFile".into(),
        actor: "local".into(),
        app_instance_id: 1,
        window_id: window.map(str::to_string),
        operation_id: 0x12,
        generation: 0x34,
        label: LocalizedLabel::native("Importing", "Importieren"),
        completed_units: 7, total_units: None,
        cancelling,
    };
    let key = "framework.operation.0000000000000012";
    for (locale, cancelling, caption, label) in [(Locale::En, false, "Working · Completed units: 7", "Importing"), (Locale::De, true, "Wird abgebrochen · Abgeschlossene Schritte: 7", "Importieren")] {
        for body in progress["bodies"].as_array().unwrap() {
            let body = body.as_str().unwrap();
            let own = scene(body, locale, Some("window-a"), &[operation(Some("window-a"), cancelling)]);
            assert_eq!(own["key"], format!("{body}.with-progress"));
            let surface = format!("cad.play.scene3d/{}", body.strip_prefix("cad.play.").unwrap());
            assert!(find(&own, &surface).is_some(), "{body} keeps its own surface {surface}");
            assert!(has_text(&find(&own, &key).unwrap()["accessibility"], label));
            assert_eq!(find(&own, &format!("{key}.status")).unwrap()["accessibility"]["live"], "polite");
            assert!(has_text(&find(&own, &format!("{key}.status")).unwrap()["component"], caption));
            let idle = scene(body, locale, Some("window-a"), &[]);
            assert_eq!(path(&idle, &surface), path(&own, &surface), "{body}: an operation never moves the surface in the tree");
            let foreign = scene(body, locale, Some("window-b"), &[operation(Some("window-a"), cancelling)]);
            assert!(find(&foreign, &key).is_none(), "{body} of another window shows nothing");
        }
    }
    let unowned = scene("cad.play.shape", Locale::En, Some("window-b"), &[operation(None, false)]);
    assert!(find(&unowned, key).is_some(), "an operation no window started appears in the Shape window");
    let building = scene("cad.play.building", Locale::En, Some("window-b"), &[operation(None, false)]);
    assert!(find(&building, key).is_none());
    for body in progress["excludedBodies"].as_array().unwrap() {
        let panel = scene(body.as_str().unwrap(), Locale::En, Some("window-a"), &[operation(Some("window-a"), false)]);
        assert!(find(&panel, key).is_none(), "{body} is a panel, not a window");
    }
}

#[test]
fn the_operation_progress_scope_names_exactly_the_world_windows() {
    use semio_framework::kernel::UiDirtyScope;
    let UiDirtyScope::Partial { window_bodies, panel_bodies, .. } = <CadPlayApp as ArtifactEditor>::operation_progress_scope() else { panic!("a partial scope") };
    assert_eq!(window_bodies, fixture()["progress"]["bodies"].as_array().unwrap().iter().map(|body| body.as_str().unwrap().to_string()).collect::<Vec<_>>());
    assert!(panel_bodies.is_empty());
}

/// 📥️ LAW: a valid OBJ and a valid STEP file each land as exactly one more object of the Shape pane through the mounted retained import command (the browser refused both with `plugin.internal`); the OBJ's extents agree with an independent parse of its own text (min and max of its `v` lines), the STEP's mesh is the six planar faces its own `ADVANCED_FACE` entities declare.
#[semio_framework_async_macros::async_test]
async fn valid_obj_and_step_files_import_into_the_shape_pane_through_the_mounted_command() {
    let obj = "v 0 0 0\nv 2 0 0\nv 0 3 0\nv 0 0 5\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n";
    let corners: Vec<[f32; 3]> = obj.lines().filter_map(|line| line.strip_prefix("v ")).map(|line| { let mut axes = line.split(' ').map(|axis| axis.parse::<f32>().unwrap()); [axes.next().unwrap(), axes.next().unwrap(), axes.next().unwrap()] }).collect();
    let expected: Vec<f32> = (0..3).map(|axis| corners.iter().map(|corner| corner[axis]).fold(f32::MIN, f32::max) - corners.iter().map(|corner| corner[axis]).fold(f32::MAX, f32::min)).collect();
    let step = String::from_utf8(fixture_dir_file("📦️base.step")).unwrap();
    let declared_faces = step.matches("ADVANCED_FACE(").count();
    assert_eq!(declared_faces, 6, "the STEP fixture declares its own face count");
    for (name, text) in [("tetra.obj", obj.to_string()), ("base.step", step)] {
        let mut app = new_app().await;
        let before: std::collections::BTreeSet<String> = pane_objects(&app, CadPaneId::Shape).await.into_iter().map(|object| object.id).collect();
        let payload = format!("data:application/octet-stream;base64,{}", base64_codec::base64_standard_encode(&text));
        dispatch_original_fixture_command(&mut app.0, &CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: name.into(), payload }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|error| panic!("{name} is refused: {error:?}"));
        semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), 1024).await.unwrap_or_else(|fault| panic!("{name} did not settle within 1024 turns: {fault:?}"));
        let after = pane_objects(&app, CadPaneId::Shape).await;
        let added: Vec<_> = after.iter().filter(|object| !before.contains(&object.id)).collect();
        assert_eq!(added.len(), 1, "{name} adds exactly one object");
        let snapshot = app.snapshot().expect("snapshot");
        let children = app.test_child_content_view();
        let panes = semio_s_artifact_cad_cad_play::CadComposedPanes::compose(&snapshot, &children);
        let pane = panes.pane(CadPaneId::Shape);
        let object = pane.objects.iter().find(|object| object.id == added[0].id).expect("the imported object composes");
        let mesh = object_mesh_data(object, pane.geometry(CadPaneId::Shape));
        let positions: Vec<&[f32]> = mesh.positions.chunks_exact(3).collect();
        assert!(!positions.is_empty() && mesh.indices.len() % 3 == 0, "{name} renders a triangle mesh");
        let extents: Vec<f32> = (0..3).map(|axis| positions.iter().map(|point| point[axis]).fold(f32::MIN, f32::max) - positions.iter().map(|point| point[axis]).fold(f32::MAX, f32::min)).collect();
        if name.ends_with(".obj") {
            for axis in 0..3 {
                assert!((extents[axis] - expected[axis]).abs() < 1e-3, "{name} extent {axis}: {} vs {}", extents[axis], expected[axis]);
            }
            assert_eq!(mesh.indices.len() / 3, 4, "{name} keeps its four triangles");
        } else {
            assert!(mesh.indices.len() / 3 >= 2 * declared_faces, "{name} tessellates each of its {declared_faces} planar faces into at least two triangles");
        }
        drop(panes);
        drop(children);
        close(&mut app);
    }
}

const HOUSE_MODELSPACE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🏠️house-modelspace/🔣️.json");

/// 🫥️ Every pane's objects without their identities, primitive addresses and session handles: what an export and import carry over. A label an object without a name takes from its identity reads as `#`.
async fn looks(app: &CadFixtureApp) -> Vec<(CadPaneId, String)> {
    let mut all = Vec::new();
    for pane in CadPaneId::all() {
        all.extend(pane_objects(app, pane).await.into_iter().map(|mut object| {
            let tail = object.id.rsplit('-').next().unwrap_or_default().to_string();
            object.id.clear();
            object.primitives.clear();
            object.solid_handle = None;
            (pane, format!("{object:?}").replace(&tail, "#"))
        }));
    }
    all
}

async fn import_model_space(app: &mut CadFixtureApp, step: &str, payload: String) {
    println!("{step}: {} bytes", payload.len());
    dispatch_original_fixture_command(&mut app.0, &CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "model.json".into(), payload }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the import is admitted");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), 1 << 20).await.expect("the import settles");
}

/// 📤️ The document's model space as the editor's JSON export writes it.
fn exported(app: &CadFixtureApp) -> String {
    let snapshot = app.snapshot().expect("snapshot");
    let children = app.test_child_content_view();
    let view = semio_s_artifact_cad_cad_kit::CadPlayView::of(&snapshot, &children, Default::default(), Default::default());
    semio_framework_pack_json::to_json_string(&semio_s_artifact_cad_cad_kit::export_spatial_json(&view, &children, "modelspace", None).expect("the model space exports"))
}

/// 🔢️ The objects a model space file lists, read by serde_json.
fn listed(file: &str) -> usize {
    serde_json::from_str::<Value>(file).unwrap()["models"].as_array().unwrap().iter().map(|model| model["semioModel"]["elements"].as_array().unwrap().len()).sum()
}

#[semio_framework_async_macros::async_test]
async fn a_model_space_export_imports_the_same_objects_and_undoes_and_redoes_as_one_step() {
    let topology = include_str!("../../../🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json").to_string();
    for (name, input) in [("house", HOUSE_MODELSPACE.to_string()), ("topology", topology)] {
        let mut app = new_app().await;
        for object in pane_objects(&app, CadPaneId::Building).await {
            dispatch_original_fixture_command(&mut app.0, &command_from_action("deleteObject", Some(&json!({ "objectId": object.id }))), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the object is deleted");
            settle(&mut app).await;
        }
        let before = looks(&app).await;
        import_model_space(&mut app, name, input.clone()).await;
        let after = looks(&app).await;
        assert_eq!(after.len(), before.len() + listed(&input), "{name}: every listed object arrives beside what was there");
        let file = exported(&app);
        assert_eq!(listed(&file), after.len(), "{name}: the export lists the whole document");
        let mut other = new_app().await;
        let held = looks(&other).await.len();
        import_model_space(&mut other, "its export", file).await;
        let carried = looks(&other).await;
        assert_eq!(carried.len(), held + after.len(), "{name}: the export imports whole");
        for object in &after {
            assert!(carried.contains(object), "{name}: {object:?} is carried over as it was");
        }
        close(&mut other);
        for (verb, expected) in [("undo", &before), ("redo", &after)] {
            settle_history_verb(&mut app.0, verb, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
            assert_eq!(&looks(&app).await, expected, "{name}: {verb}");
        }
        close(&mut app);
    }
}

/// ⛽️ LAW: the retained cad contract funds every step with exactly the work the picker needs to issue (the framework's own issue cost plus the route, arguments and completion), so `loadRawRequest` can never wait in `picker-admission` for fuel the contract does not grant.
#[test]
fn the_retained_contract_funds_the_picker_issue_cost_per_step() {
    let retained: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json")).unwrap();
    let granted = retained["contract"]["workUnitsPerStep"].as_u64().unwrap();
    assert_eq!(granted, semio_s_artifact_cad_cad_editor::testing::CAD_PICKER_STEP_WORK);
    assert!(granted > semio_plugin::original_media::RawMediaIntent::ISSUE_WORK);
}

/// 🧮️ LAW: every large file class of the fixture is read in exactly one admission turn, one turn per funded run of slices and one completion turn — counted work, so a read that spins or re-reads fails on any machine.
#[test]
fn every_large_file_class_is_read_in_the_counted_turns() {
    const SLICES_PER_TURN: usize = 64;
    for case in fixture()["large"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let bytes = generate(&case["generator"]);
        let expected = 2 + cad_import_slices(bytes.len()).div_ceil(SLICES_PER_TURN);
        let mut run = CadImportRun::default();
        let turns = (1..=expected + 1).find(|_| matches!(run.step(&bytes, 0, usize::MAX, SLICES_PER_TURN, false).unwrap(), CadImportStep::Complete { .. }));
        assert_eq!(turns, Some(expected), "{id}");
    }
}

/// 🧮️ LAW: import admission sizes are overflow-safe on every target (the browser's wasm32 `usize` once panicked on the binary STL size): an absurd declared triangle count is an unknown format, never a wrap or a panic, and the checked size helper agrees with the exact length of a real file.
#[test]
fn binary_stl_size_arithmetic_is_checked_and_never_panics_on_absurd_triangle_counts() {
    use semio_s_artifact_cad_cad_io::import_admission::cad_import_stl_binary_bytes;
    assert_eq!(cad_import_stl_binary_bytes(0), Some(84));
    assert_eq!(cad_import_stl_binary_bytes(12), Some(84 + 600));
    assert_eq!(cad_import_stl_binary_bytes(u64::MAX), None);
    assert_eq!(cad_import_stl_binary_bytes(u64::from(u32::MAX)), Some(84 + 50 * u64::from(u32::MAX)));
    for count in [u32::MAX, u32::MAX / 2, 0x0800_0000, 1 << 31] {
        let mut head = vec![0u8; 84];
        head[80..84].copy_from_slice(&count.to_le_bytes());
        for total in [84usize, 85, 1 << 20, CAD_IMPORT_MAXIMUM_BYTES, usize::MAX] {
            assert_eq!(CadImportFormat::sniff(&head, total), None, "{count} triangles declared in {total} bytes is no STL");
        }
    }
    let mut head = vec![0u8; 84];
    head[80..84].copy_from_slice(&3u32.to_le_bytes());
    assert_eq!(CadImportFormat::sniff(&head, 84 + 150), Some(CadImportFormat::Stl));
}

/// 🧱️ LAW: a file of many separate solids lands as that many objects in one commit, and the document that holds that commit opens again
/// with all of them: its one edit has more operations than any declared-field bound, and its publication many prepared members.
#[semio_framework_async_macros::async_test]
async fn a_file_of_many_objects_imports_in_one_commit_and_reopens() {
    const OBJECTS: usize = 150;
    let obj: String = (0..OBJECTS)
        .map(|at| {
            let (x, first) = (2 * at, 4 * at + 1);
            format!("o part{at}\nv {x} 0 0\nv {} 0 0\nv {x} 1 0\nv {x} 0 1\nf {first} {} {}\nf {first} {} {}\nf {first} {} {}\nf {} {} {}\n", x + 1, first + 2, first + 1, first + 1, first + 3, first + 3, first + 2, first + 1, first + 2, first + 3)
        })
        .collect();
    let mut app = new_app().await;
    let before = pane_objects(&app, CadPaneId::Shape).await.len();
    let payload = format!("data:application/octet-stream;base64,{}", base64_codec::base64_standard_encode(&obj));
    dispatch_original_fixture_command(&mut app.0, &CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "parts.obj".into(), payload }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("import");
    let mut published = false;
    for _ in 0..OBJECTS {
        let (_, _, complete) = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), 1 << 16).await.expect("the import publishes");
        published = complete;
        if published {
            break;
        }
        semio_plugin::artifact_app_laws::fixture_succeed_event_stock(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::event_stock()).expect("the next host event");
    }
    assert!(published, "the import publishes within one host event per object");
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), before + OBJECTS);
    let archive = app.0.document_archive().await.expect("export the archive");
    let mut reopened = new_app().await;
    admit_document_archive_load(&mut reopened.0, 1, archive, reopened.1.cx()).expect("admit the archive");
    settle_document_archive_load(&mut reopened.0, 1, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await;
    assert_eq!(pane_objects(&reopened, CadPaneId::Shape).await.len(), before + OBJECTS, "the reopened document keeps every imported object");
    close(&mut app);
    close(&mut reopened);
}


#[semio_framework_async_macros::async_test]
async fn imported_step_solids_reach_direct_and_sliced_union() {
    use semio_s_artifact_cad_cad_interaction::{self as interaction, CommitOutcome, CommitScene, SceneIndex};
    use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject, CadObjectName};
    use semio_framework_value::retirement::arc_custody::ArcLease;
    use std::sync::Arc;
    let payloads = [
        include_str!("../../../🚪️io/🧪️tests/🧫️fixtures/step-union/union-cube-a.step"),
        include_str!("../../../🚪️io/🧪️tests/🧫️fixtures/step-union/union-cube-b.step"),
    ];
    let mut geometry = CadGeometry::default();
    let mut objects = Vec::new();
    for (id, payload) in ["a", "b"].into_iter().zip(payloads) {
        let imported = decode_cad_import_objects(CadImportFormat::Step, &semio_framework_value::DslValue::String(payload.to_owned())).expect("the authored STEP solid imports");
        assert_eq!(imported.len(), 1, "one closed STEP solid per operand");
        assert!(!imported[0].open_mesh, "STEP solid is closed");
        geometry.owned_breps.insert(id.into(), ArcLease::new(Arc::new(imported[0].geometry.clone())));
        objects.push(CadObject { id: id.into(), label: CadObjectName::literal(id), typology: "spatial.shape.imported".into(), visible: true, locked: false, origin: [0.0; 3], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent: None, solid_handle: Some(id.into()), primitives: Vec::new(), styling: Default::default() });
    }
    let scene = CommitScene::new(objects, Some(geometry));
    let ids = ["a".to_string(), "b".to_string()];
    let mut direct_kernel = Brep::new();
    let operands = scene.solid_operands(&mut direct_kernel, &ids).expect("CAD scene consolidates each imported STEP object to one solid");
    assert_eq!(operands.len(), 2);
    for operand in &operands { assert!((direct_kernel.volume(operand).expect("volume") - 8.0).abs() < 1e-7); }
    let direct = direct_kernel.fuse(&operands[0], &operands[1]).expect("direct STEP union");
    assert!((direct_kernel.volume(&direct).expect("direct volume") - 15.0).abs() < 1e-6);
    let window = "imported-step-union-result";
    let index = Arc::new(SceneIndex::build(&scene));
    let retained_scene = Arc::new(scene.clone());
    let mut session = interaction::start_session("solid.booleanUnion", CadPaneId::Shape).expect("union session");
    interaction::attach_scene(&mut session, index);
    assert!(interaction::apply_event(&mut session, "start", None));
    interaction::pick_for_tool(&mut session, &scene, "a", None);
    interaction::pick_for_tool(&mut session, &scene, "b", None);
    interaction::result::attach(&mut session, window);
    interaction::result::want(window, Some(&session));
    let mut settled = false;
    for _ in 0..200_000 {
        if !interaction::result::take_hop(window) { break; }
        interaction::result::landed(window);
        let slice = interaction::result::run_slice(window, &|| retained_scene.clone(), &|prefix| format!("{prefix}-preview"));
        if slice != interaction::result::Slice::Working { settled = slice == interaction::result::Slice::Settled { armed: false }; break; }
    }
    assert!(settled, "the imported STEP union preview settles");
    interaction::result::attach(&mut session, window);
    let result_volume = session.result.record().and_then(|record| record.get("volume")).and_then(semio_framework_value::DslValue::as_f64).expect("ready result has volume");
    assert!((result_volume - 15.0).abs() < 1e-6);
    let viewport = interaction::preview_viewport(&session, Terminology::Native);
    assert!(viewport.items.iter().any(|item| item.get("kind").and_then(semio_framework_value::DslValue::as_str) == Some("segment") && item.get("role").and_then(semio_framework_value::DslValue::as_str) == Some("result")), "ready imported result emits result-role world segments");
    assert!(interaction::apply_event(&mut session, "confirm", None));
    interaction::result::attach(&mut session, window);
    let mut commit_kernel = Brep::new();
    let Some(CommitOutcome::Replace(committed)) = interaction::commit_session(&mut commit_kernel, &session, &scene, 2, |prefix| format!("{prefix}-commit")) else { panic!("confirmed imported union replaces its operands") };
    assert_eq!(committed.consumed, ids);
    assert_eq!(committed.created.len(), 1);
    assert!(committed.created[0].geometry.is_some(), "previewed B-rep is committed");
    interaction::result::forget(window);
}
