//! 🔀️ Exchange laws of `s.wfc.grid3d` over the language-neutral fixture, with `gltf`, `tobj`, `stl_io`, `ply-rs` and `image` as independent readers and `serde_json` as independent writer.

use super::*;
use std::io::Cursor;

struct Expected {
    name: String,
    triangles: usize,
    min: [f64; 3],
    max: [f64; 3],
    volume: f64,
    color: [u8; 3],
}

struct Case {
    document: Grid3dSnapshot,
    text: String,
    solved: BTreeMap<String, String>,
    meshes: Vec<Expected>,
    unsolved: usize,
}

fn case() -> Case {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let text = fixture["document"].to_string();
    let triple = |value: &serde_json::Value| std::array::from_fn(|axis| value[axis].as_f64().unwrap());
    Case {
        document: import_file("fixture.json", text.as_bytes()).unwrap(),
        text,
        solved: serde_json::from_value(fixture["solved"].clone()).unwrap(),
        meshes: fixture["expected"]["meshes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|mesh| Expected {
                name: mesh["name"].as_str().unwrap().into(),
                triangles: mesh["triangles"].as_u64().unwrap() as usize,
                min: triple(&mesh["min"]),
                max: triple(&mesh["max"]),
                volume: mesh["volume"].as_f64().unwrap(),
                color: std::array::from_fn(|channel| mesh["color"][channel].as_u64().unwrap() as u8),
            })
            .collect(),
        unsolved: fixture["expected"]["unsolved"].as_u64().unwrap() as usize,
    }
}

/// 📏️ The signed volume and bounds of triangles given as corner triples.
fn measured(triangles: &[[[f64; 3]; 3]]) -> (f64, [f64; 3], [f64; 3]) {
    let mut volume = 0.0;
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for [a, b, c] in triangles {
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        for corner in [a, b, c] {
            for axis in 0..3 {
                min[axis] = min[axis].min(corner[axis]);
                max[axis] = max[axis].max(corner[axis]);
            }
        }
    }
    (volume, min, max)
}

fn agrees(expected: &Expected, triangles: &[[[f64; 3]; 3]]) {
    let (volume, min, max) = measured(triangles);
    assert_eq!(triangles.len(), expected.triangles, "{}", expected.name);
    assert!((volume - expected.volume).abs() < 1e-5, "{}: volume {volume}", expected.name);
    assert_eq!((min, max), (expected.min, expected.max), "{}", expected.name);
}

fn exported(case: &Case, format: &str) -> Grid3dExport {
    export_file(&case.document, &case.solved, format).unwrap_or_else(|error| panic!("{format}: {error:?}"))
}

#[test]
fn gltf_and_glb_hold_one_mesh_per_placed_tile_with_its_colour() {
    let case = case();
    for format in ["gltf", "glb"] {
        let file = exported(&case, format);
        assert_eq!(file.losses, [Grid3dLoss::Unsolved(case.unsolved)]);
        let (document, buffers, _) = gltf::import_slice(&file.bytes).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        assert_eq!(document.meshes().count(), case.meshes.len());
        for (mesh, expected) in document.meshes().zip(&case.meshes) {
            assert_eq!(mesh.name(), Some(expected.name.as_str()));
            let primitive = mesh.primitives().next().unwrap();
            let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
            let positions: Vec<[f32; 3]> = reader.read_positions().unwrap().collect();
            let corners: Vec<[f64; 3]> = reader.read_indices().unwrap().into_u32().map(|index| positions[index as usize].map(f64::from)).collect();
            agrees(expected, &corners.chunks(3).map(|t| [t[0], t[1], t[2]]).collect::<Vec<_>>());
            let color = reader.read_colors(0).unwrap().into_rgb_u8().next().unwrap();
            assert_eq!(color, expected.color, "{}", expected.name);
        }
    }
}

#[test]
fn obj_holds_one_named_object_per_placed_tile_and_says_colours_are_lost() {
    let case = case();
    let file = exported(&case, "obj");
    assert_eq!(file.losses, [Grid3dLoss::Unsolved(1), Grid3dLoss::Colours]);
    let (models, _) = tobj::load_obj_buf(&mut Cursor::new(&file.bytes), &tobj::LoadOptions { triangulate: true, ..Default::default() }, |_| Ok((Vec::new(), Default::default()))).unwrap();
    assert_eq!(models.len(), case.meshes.len());
    for (model, expected) in models.iter().zip(&case.meshes) {
        assert_eq!(model.name, expected.name);
        let corners: Vec<[f64; 3]> = model.mesh.indices.iter().map(|&index| std::array::from_fn(|axis| f64::from(model.mesh.positions[index as usize * 3 + axis]))).collect();
        agrees(expected, &corners.chunks(3).map(|t| [t[0], t[1], t[2]]).collect::<Vec<_>>());
    }
}

#[test]
fn stl_holds_every_triangle_and_says_colours_and_names_are_lost() {
    let case = case();
    let file = exported(&case, "stl");
    assert_eq!(file.losses, [Grid3dLoss::Unsolved(1), Grid3dLoss::Colours, Grid3dLoss::Names]);
    let mesh = stl_io::read_stl(&mut Cursor::new(&file.bytes)).unwrap();
    assert_eq!(mesh.faces.len(), case.meshes.iter().map(|expected| expected.triangles).sum::<usize>());
    let triangles: Vec<[[f64; 3]; 3]> = mesh.faces.iter().map(|face| face.vertices.map(|index| { let vertex = mesh.vertices[index]; [f64::from(vertex[0]), f64::from(vertex[1]), f64::from(vertex[2])] })).collect();
    let mut first = 0;
    for expected in &case.meshes {
        agrees(expected, &triangles[first..first + expected.triangles]);
        first += expected.triangles;
    }
}

#[test]
fn ply_holds_every_triangle_with_vertex_colours() {
    let case = case();
    let file = exported(&case, "ply");
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut Cursor::new(&file.bytes)).unwrap();
    let vertices = &ply.payload["vertex"];
    let position = |index: usize| ["x", "y", "z"].map(|key| match vertices[index][key] { ply_rs::ply::Property::Float(value) => f64::from(value), ref other => panic!("{other:?}") });
    let triangles: Vec<[[f64; 3]; 3]> = ply.payload["face"].iter().map(|face| match &face["vertex_indices"] { ply_rs::ply::Property::ListInt(list) => [position(list[0] as usize), position(list[1] as usize), position(list[2] as usize)], other => panic!("{other:?}") }).collect();
    let mut first = 0;
    for expected in &case.meshes {
        agrees(expected, &triangles[first..first + expected.triangles]);
        first += expected.triangles;
    }
    assert!(matches!(vertices[0]["red"], ply_rs::ply::Property::UChar(255)));
}

#[test]
fn png_is_a_picture_with_both_tile_colours() {
    let case = case();
    let file = exported(&case, "png");
    assert_eq!(file.losses, [Grid3dLoss::Unsolved(1), Grid3dLoss::Picture]);
    let picture = image::load_from_memory_with_format(&file.bytes, image::ImageFormat::Png).unwrap().to_rgb8();
    assert_eq!(picture.dimensions(), (512, 512));
    assert!(picture.pixels().any(|p| p[0] > 60 && p[1] < 20 && p[2] < 20), "red tile");
    assert!(picture.pixels().any(|p| p[2] > 60 && p[0] < 20 && p[1] < 20), "blue tile");
}

#[test]
fn json_and_txt_round_trip_the_problem() {
    let case = case();
    for format in ["json", "txt"] {
        let file = exported(&case, format);
        assert!(file.losses.is_empty());
        assert_eq!(import_file(&file.name, &file.bytes).unwrap(), case.document, "{format}");
    }
    let written: serde_json::Value = serde_json::from_slice(&exported(&case, "json").bytes).unwrap();
    assert_eq!(written["pinned"][0]["tileId"], "cube");
    assert_eq!(written["tiles"][1]["media"]["mesh"]["indices"].as_array().unwrap().len(), 12);
}

#[test]
fn a_refused_export_says_why() {
    let case = case();
    let refused = |document: &Grid3dSnapshot, solved: &BTreeMap<String, String>, format: &str| export_file(document, solved, format).err().map(|reason| reason.code.as_str().to_string());
    assert_eq!(refused(&case.document, &case.solved, "step").as_deref(), Some("wfc.grid3d.export.format"));
    let mut open = case.document.clone();
    open.pinned.clear();
    assert_eq!(refused(&open, &BTreeMap::new(), "glb").as_deref(), Some("wfc.grid3d.export.nothing-placed"));
}

/// 🚫️ Every refused file of the fixture says why, by code, with its places, in each language alone and as data with both.
#[test]
fn a_refused_file_says_why_in_each_language() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["refused"].as_array().expect("refused cases") {
        let code = case["code"].as_str().unwrap();
        let bytes = match (&case["bytes"], case["text"].as_str()) {
            (serde_json::Value::Array(bytes), _) => bytes.iter().map(|byte| byte.as_u64().unwrap() as u8).collect(),
            (_, Some(text)) => text.as_bytes().to_vec(),
            _ => {
                let mut document = fixture["document"].clone();
                for (key, value) in case["set"].as_object().unwrap() {
                    document[key] = value.clone();
                }
                document.to_string().into_bytes()
            }
        };
        let reason = import_file(case["name"].as_str().unwrap(), &bytes).err().expect(code);
        assert_eq!(reason.code.as_str(), code, "{}", reason.text.en);
        for (name, expected) in case["params"].as_object().unwrap() {
            let expected = expected.as_str().unwrap();
            assert!(reason.text.en.contains(expected) && reason.text.de.contains(expected), "{code}: {name}");
        }
        let data: serde_json::Value = serde_json::from_str(&refusal_data(&reason)).expect("data");
        assert_eq!((data["0"]["code"].as_str(), data["0"]["text"]["en"].as_str(), data["0"]["text"]["de"].as_str()), (Some(code), Some(reason.text.en.as_str()), Some(reason.text.de.as_str())));
    }
}

#[test]
fn every_reason_fills_its_places_in_both_languages() {
    let params = ["format", "detail", "file", "line", "schema", "member"].map(|name| (name, format!("<{name}>")));
    for (code, en, de) in REFUSALS {
        let reason = refusal(code, &params);
        assert!(!reason.text.en.contains('{') && !reason.text.de.contains('{'), "{code}: an unfilled place");
        assert_ne!(reason.text.en, reason.text.de, "{code}");
        assert!(!en.contains(" / ") && !de.contains(" / "), "{code}");
    }
}

#[test]
fn the_formats_offered_are_the_declared_kinds() {
    use crate::standards::v1::subsets::any::schema::snapshot::{WFC_GRID3D_EXPORT_STDIO_KINDS, WFC_GRID3D_IMPORT_STDIO_KINDS};
    let kind = |format: &str| format!("stdio.{}", if format == "glb" { "gltf" } else { format.trim_start_matches('.') });
    let offered = |formats: &[&str]| formats.iter().map(|format| kind(format)).collect::<std::collections::BTreeSet<_>>();
    let declared = |kinds: &[&str]| kinds.iter().map(|kind| kind.to_string()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(offered(&EXPORT_FORMATS), declared(WFC_GRID3D_EXPORT_STDIO_KINDS));
    assert_eq!(offered(&IMPORT_EXTENSIONS), declared(WFC_GRID3D_IMPORT_STDIO_KINDS));
}

#[test]
fn every_loss_is_named_in_english_and_german() {
    for loss in [Grid3dLoss::Unsolved(7), Grid3dLoss::Placeholder(7), Grid3dLoss::Colours, Grid3dLoss::Names, Grid3dLoss::Picture] {
        let (english, german) = (loss.message("en"), loss.message("de"));
        assert!(!english.is_empty() && !german.is_empty() && english != german, "{loss:?}");
        assert_eq!(english.contains('7'), german.contains('7'), "{loss:?}");
    }
}
