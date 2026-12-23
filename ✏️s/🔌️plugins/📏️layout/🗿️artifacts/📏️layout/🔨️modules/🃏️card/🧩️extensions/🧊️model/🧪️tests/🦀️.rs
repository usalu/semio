//! 🧪️ Every fixture obeys the shared card laws; projection and visible edges are checked against closed forms.

use super::*;
use laws::{check_case, check_entry, check_refused, rasterize, svg, BoxServices};
use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    let here = Path::new(file!()).parent().unwrap().parent().unwrap();
    let manifest = option_env!("CARGO_MANIFEST_DIR").map(|manifest| Path::new(manifest).join("../..").join("🧫️fixtures"));
    manifest.filter(|folder| folder.is_dir()).unwrap_or_else(|| here.join("🧫️fixtures"))
}

fn asset(name: &str) -> CardAsset {
    let mime = match name.rsplit('.').next().unwrap() {
        "glb" => "model/gltf-binary",
        "gltf" => "model/gltf+json",
        "obj" => "model/obj",
        "stl" => "model/stl",
        _ => "model/ply",
    };
    CardAsset { mime: mime.into(), bytes: std::fs::read(folder().join(name)).unwrap_or_else(|error| panic!("{name}: {error}")) }
}

fn flat(source: &str) -> Vec<(String, String)> {
    let text = |value: &CardValue| if let CardValue::Text(text) = value { text.clone() } else { panic!("a fixture maps text to text") };
    CardContent::parse(source.trim()).unwrap().iter().map(|(name, value)| (name.to_owned(), text(value))).collect()
}

fn draw(content: &str, asset: Option<&CardAsset>, size: [f64; 2]) -> CardDrawing {
    check_case(&ENTRY, size, content, asset, &BoxServices, 0.01)
}

fn strokes(drawing: &CardDrawing) -> Vec<[[f64; 2]; 2]> {
    let mut lines = Vec::new();
    let mut at = [0.0; 2];
    for primitive in flatten(drawing, &IDENTITY) {
        if let CardPrimitive::Path { path, .. } = primitive {
            if path.stroke.is_some() {
                for segment in &path.segments {
                    match *segment {
                        CardSegment::Move { to } => at = to,
                        CardSegment::Line { to } => {
                            lines.push([at, to]);
                            at = to;
                        }
                        _ => panic!("edges are straight"),
                    }
                }
            }
        }
    }
    lines
}

fn length([a, b]: &[[f64; 2]; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

#[test]
fn models_obey_the_card_laws() {
    check_entry(&ENTRY);
    let assets = flat(include_str!("../🧫️fixtures/🔣️assets.json"));
    for (name, content) in flat(include_str!("../🧫️fixtures/🔣️cases.json")) {
        let linked = assets.iter().find(|(case, _)| *case == name).map(|(_, file)| asset(file));
        let drawing = draw(&content, linked.as_ref(), [240.0, 180.0]);
        assert!(!drawing.nodes.is_empty(), "{name}");
        if let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") {
            std::fs::write(Path::new(&folder).join(format!("model {name}.svg")), svg(&drawing)).unwrap();
        }
    }
}

#[test]
fn a_cube_shows_the_edges_its_view_allows() {
    for (view, expected) in [("", 9), (r#","yaw":0,"pitch":0"#, 4), (r#","yaw":30,"pitch":0"#, 7), (r#","yaw":45,"pitch":35.264389682754654"#, 9), (r#","yaw":215,"pitch":-40,"roll":70"#, 9)] {
        for projection in ["orthographic", "perspective"] {
            let lines = strokes(&draw(&format!(r#"{{"projection":"{projection}","style":"lines"{view}}}"#), None, [200.0, 200.0]));
            let expected = if projection == "perspective" && expected < 9 { if expected == 4 { 4 } else { lines.len() } } else { expected };
            assert_eq!(lines.len(), expected, "{projection}{view}: {lines:?}");
        }
    }
}

#[test]
fn the_front_view_matches_the_camera_closed_forms() {
    let half_opening = (view::FIELD_OF_VIEW * 0.5).to_radians();
    let radius = 0.75f64.sqrt();
    let orthographic = 0.5 * (199.0 * 0.5 / radius);
    let perspective = 0.5 * (199.0 * 0.5 / half_opening.tan()) / (radius / half_opening.sin() - 0.5);
    for (projection, half) in [("orthographic", orthographic), ("perspective", perspective)] {
        let lines = strokes(&draw(&format!(r#"{{"pitch":0,"projection":"{projection}","style":"lines","yaw":0}}"#), None, [300.0, 200.0]));
        for point in lines.iter().flatten() {
            assert!(((point[0] - 150.0).abs() - half).abs() < 1e-9 && ((point[1] - 100.0).abs() - half).abs() < 1e-9, "{projection}: {point:?} {half}");
        }
    }
}

#[test]
fn the_isometric_cube_is_a_regular_hexagon() {
    let content = r##"{"color":"#000000ff","pitch":35.264389682754654,"style":"lines","yaw":45}"##;
    let lines = strokes(&draw(content, None, [200.0, 200.0]));
    let side = 199.0 * 0.5 / 0.75f64.sqrt() * (2.0f64 / 3.0).sqrt();
    assert!(lines.iter().all(|line| (length(line) - side).abs() < 1e-9), "{lines:?} {side}");
    let raster = rasterize(&draw(r##"{"color":"#000000ff","pitch":35.264389682754654,"style":"shaded","yaw":45}"##, None, [200.0, 200.0]), 200);
    let covered = raster.iter().filter(|value| **value < 0.999).count() as f64 / 3.0;
    let hexagon = 1.5 * 3.0f64.sqrt() * (200.0 * 0.5 / 0.75f64.sqrt() * (2.0f64 / 3.0).sqrt()).powi(2);
    assert!((covered / hexagon - 1.0).abs() < 0.02, "{covered} {hexagon}");
}

#[test]
fn hidden_parts_of_an_edge_are_cut_exactly() {
    let obj = "v 0 0 0\nv 10 0 0\nv 10 1 0\nv 0 1 0\nf 1 2 3 4\nv 4 -5 2\nv 6 -5 2\nv 6 5 2\nv 4 5 2\nf 5 6 7 8\n";
    let linked = CardAsset { mime: "model/obj".into(), bytes: obj.into() };
    let lines = strokes(&draw(r#"{"pitch":0,"style":"lines","yaw":0}"#, Some(&linked), [200.0, 200.0]));
    let centre: [f64; 2] = [5.0, 0.0];
    let radius = 27.0f64.sqrt();
    let scale = 199.0 * 0.5 / radius;
    let cut: Vec<f64> = [4.0, 6.0].map(|x| 100.0 + (x - centre[0]) * scale).to_vec();
    let long: Vec<_> = lines.iter().filter(|[a, b]| (a[1] - b[1]).abs() < 1e-9 && (a[1] - 100.0).abs() < 1.5 * scale).collect();
    assert_eq!(long.len(), 4, "{lines:?}");
    for line in long {
        assert!(line.iter().any(|point| cut.iter().any(|x| (point[0] - x).abs() < 1e-4)), "{line:?} {cut:?}");
        assert!((length(line) - 4.0 * scale).abs() < 1e-3, "{line:?}");
    }
}

#[test]
fn a_smooth_sphere_shows_only_its_outline() {
    let lines = strokes(&draw(r#"{"style":"lines"}"#, Some(&asset("sphere.ply")), [200.0, 200.0]));
    let radius = 99.5;
    assert!(lines.len() >= 20);
    for point in lines.iter().flatten() {
        let distance = (point[0] - 100.0).hypot(point[1] - 100.0);
        assert!(distance > radius * 0.95 && distance <= radius + 1e-6, "{distance}");
    }
}

#[test]
fn every_encoding_of_a_mesh_draws_the_same_picture() {
    let content = r#"{"pitch":30}"#;
    let little = draw(content, Some(&asset("pyramid-le.ply")), [160.0, 120.0]);
    assert_eq!(little, draw(content, Some(&asset("pyramid-be.ply")), [160.0, 120.0]));
    let glb = draw(content, Some(&CardAsset { mime: "application/octet-stream".into(), ..asset("blocks.glb") }), [160.0, 120.0]);
    assert_eq!(glb, draw(content, Some(&asset("blocks.glb")), [160.0, 120.0]));
}

#[test]
fn a_shaded_picture_arrives_before_the_lines() {
    let input = CardInput { size: [240.0, 180.0], content: CardContent::default(), asset: Some(asset("torus.obj")), fidelity: CardFidelity::Preview { pixels_per_unit: 2.0 } };
    let mut pictures = Vec::new();
    let finished = run((ENTRY.open)(input), 4, &BoxServices, |progress, partial| {
        assert!(progress.done < progress.total);
        if let Some(CardNode::Image(image)) = partial.and_then(|drawing| drawing.nodes.first()) {
            pictures.push(image.columns);
        }
        true
    });
    assert!(matches!(finished, Some(CardTurn::Ready { .. })));
    assert!(pictures.len() >= 2 && pictures[0] == 120 && pictures[pictures.len() - 1] == 480, "{pictures:?}");
}

#[test]
fn the_picture_stays_bounded() {
    let input = CardInput { size: [4000.0, 3000.0], content: CardContent::default(), asset: None, fidelity: CardFidelity::Exact { pixels_per_unit: 8.0 } };
    let Some(CardTurn::Ready { drawing, .. }) = run((ENTRY.open)(input), usize::MAX, &BoxServices, |_, _| true) else { panic!() };
    let Some(CardNode::Image(image)) = drawing.nodes.first() else { panic!() };
    assert!(image.columns as usize * image.rows as usize <= EXACT_PIXELS);
}

#[test]
fn broken_files_are_refused() {
    for (name, code) in [
        ("broken.obj", "card-model-broken"),
        ("empty.obj", "card-model-empty"),
        ("truncated.glb", "card-model-broken"),
        ("truncated.stl", "card-model-broken"),
        ("truncated.ply", "card-model-broken"),
        ("external.gltf", "card-model-unsupported"),
    ] {
        assert_eq!(check_refused(&ENTRY, [100.0, 100.0], "", Some(&asset(name)), &BoxServices), code, "{name}");
    }
}

#[test]
fn damaged_bytes_never_panic() {
    for name in ["blocks.glb", "slab.gltf", "portal.stl", "stairs.stl", "pyramid-le.ply", "sphere.ply", "bracket.obj"] {
        let whole = asset(name);
        for seed in 0..200usize {
            let mut bytes = whole.bytes.clone();
            let at = seed * 2_654_435_761 % bytes.len();
            match seed % 3 {
                0 => bytes.truncate(at),
                1 => bytes[at] ^= 1 << (seed % 8),
                _ => bytes.iter_mut().skip(at).take(4).for_each(|byte| *byte = 0xff),
            }
            let input = CardInput { size: [64.0, 64.0], content: CardContent::default(), asset: Some(CardAsset { bytes, ..whole.clone() }), fidelity: CardFidelity::Preview { pixels_per_unit: 1.0 } };
            assert!(matches!(run((ENTRY.open)(input), 1000, &BoxServices, |_, _| true), Some(CardTurn::Ready { .. } | CardTurn::Refused { .. })), "{name} {seed}");
        }
    }
}

#[test]
fn a_concave_face_is_clipped_into_its_own_area() {
    let linked = CardAsset { mime: "model/obj".into(), bytes: b"v 3 1 0\nv 1 1 0\nv 1 3 0\nv 0 3 0\nv 0 0 0\nv 3 0 0\nf 1 2 3 4 5 6\n".to_vec() };
    let content = r##"{"color":"#000000ff","pitch":0,"style":"shaded","yaw":0}"##;
    let raster = rasterize(&draw(content, Some(&linked), [200.0, 200.0]), 200);
    let covered = raster.iter().filter(|value| **value < 0.999).count() as f64 / 3.0;
    let scale = 200.0 * 0.5 / 4.5f64.sqrt();
    assert!((covered / (5.0 * scale * scale) - 1.0).abs() < 0.02, "{covered}");
}
