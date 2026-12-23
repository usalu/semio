//! 📥️ Law: an imported file becomes one source of the graph that `draw.io.scene` paints, undo removes it, and for SVG resvg
//! paints the imported scene like the file itself.
//!
//! @see https://www.w3.org/TR/SVG11/

use neural_engine::{Atom, ColdOwner, Dictionary, Value};
use resvg::{tiny_skia, usvg};
use semio_framework_pack_json::{parse, JsonMemberPolicy, Value as Json};
use semio_s_artifact_procedural_2d_io::import::drawing::{drawing_source_leaves, DrawingImport, DrawingImportRefusal, PART_MAXIMUM_WIRE_BYTES};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_mutations::central_apply::apply_generation2d_mutation;
use semio_s_artifact_procedural_2d_mutations::inverse_generation2d_mutation;
use std::fmt::Write;

const CASES: &str = include_str!("🔣️.json");

fn list(value: Option<&Json>) -> &[Json] {
    value.and_then(Json::as_array).map(|items| &items[..]).unwrap_or_default()
}

fn text<'a>(value: &'a Json, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Json::as_str)
}

fn import(name: &str, payload: &str) -> Result<(Vec<String>, Vec<String>), DrawingImportRefusal> {
    let mut job = DrawingImport::new(name, payload);
    for _ in 0..10_000 {
        if let Some(done) = job.step()? {
            return Ok((done.value, done.notices.iter().map(|notice| notice.code.0.clone()).collect()));
        }
    }
    panic!("{name}: the import never ends");
}

fn joined(value: Option<&Json>) -> String {
    list(value).iter().map(|number| number.as_f64().expect("number").to_string()).collect::<Vec<_>>().join(",")
}

fn color(value: Option<&Json>) -> (String, f64) {
    let channels: Vec<f64> = list(value).iter().map(|channel| channel.as_f64().expect("channel")).collect();
    let byte = |channel: f64| (channel * 255.0).round() as u8;
    (format!("#{:02x}{:02x}{:02x}", byte(channels[0]), byte(channels[1]), byte(channels[2])), channels[3])
}

/// 🖌️ One scene node in SVG, by the meaning its schema gives it.
fn paint(node: &Json, out: &mut String, serial: &mut usize) {
    let matrix = node.get("matrix").map(|matrix| format!(r#" transform="matrix({})""#, joined(Some(matrix)))).unwrap_or_default();
    if let Some(children) = node.get("group") {
        let _ = write!(out, "<g{matrix}>");
        list(Some(children)).iter().for_each(|child| paint(child, out, serial));
        out.push_str("</g>");
        return;
    }
    *serial += 1;
    let mut attributes = format!(r#" d="{}"{matrix}"#, text(node, "path").expect("path"));
    match node.get("fill") {
        None => attributes.push_str(r#" fill="none""#),
        Some(fill) if fill.get("color").is_some() => {
            let (hex, alpha) = color(fill.get("color"));
            let _ = write!(attributes, r#" fill="{hex}" fill-opacity="{alpha}""#);
        }
        Some(fill) => {
            let line = list(fill.get("linear")).iter().map(|number| number.as_f64().expect("number")).collect::<Vec<_>>();
            let _ = write!(out, r#"<linearGradient id="f{serial}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}">"#, line[0], line[1], line[2], line[3]);
            for stop in list(fill.get("stops")) {
                let parts = list(Some(stop));
                let (hex, alpha) = color(Some(&Json::Array(parts[1..].to_vec())));
                let _ = write!(out, r#"<stop offset="{}" stop-color="{hex}" stop-opacity="{alpha}"/>"#, parts[0].as_f64().expect("offset"));
            }
            out.push_str("</linearGradient>");
            let _ = write!(attributes, r#" fill="url(#f{serial})""#);
        }
    }
    if let Some(rule) = text(node, "rule") {
        let _ = write!(attributes, r#" fill-rule="{rule}""#);
    }
    if let Some(stroke) = node.get("stroke") {
        let (hex, alpha) = color(stroke.get("color"));
        let _ = write!(attributes, r#" stroke="{hex}" stroke-opacity="{alpha}" stroke-width="{}""#, stroke.get("width").and_then(Json::as_f64).expect("width"));
        if stroke.get("dash").is_some() {
            let _ = write!(attributes, r#" stroke-dasharray="{}""#, joined(stroke.get("dash")));
        }
    }
    if let Some(opacity) = node.get("opacity").and_then(Json::as_f64) {
        let _ = write!(attributes, r#" opacity="{opacity}""#);
    }
    if let Some(clip) = text(node, "clip") {
        let _ = write!(out, r#"<clipPath id="c{serial}"><path d="{clip}"/></clipPath>"#);
        let _ = write!(attributes, r#" clip-path="url(#c{serial})""#);
    }
    let _ = write!(out, "<path{attributes}/>");
}

fn raster(svg: &str) -> tiny_skia::Pixmap {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).unwrap_or_else(|error| panic!("resvg refuses the document: {error}: {svg}"));
    let size = tree.size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width().ceil() as u32, size.height().ceil() as u32).expect("pixmap");
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    pixmap
}

fn evaluates(name: &str, scene: &str) {
    let registry = ColdOwner::new(semio_s_plugin_flow_draw::module_registry());
    let input = Dictionary::new().insert("scene", Value::Dictionary(Dictionary::with_schema("text").insert("value", Value::Atom(Atom::String(scene.to_string())))));
    let output = registry.dispatch_cold("draw.io.scene", input).map(ColdOwner::into_inner).unwrap_or_else(|error| panic!("{name}: {error}"));
    assert!(output.get("draw.drawing").is_some(), "{name}");
}

fn lands_and_undoes(name: &str, scenes: Vec<String>) {
    let parts = scenes.len();
    let mut document = Generation2dSnapshot::default();
    let before = document.clone();
    let mut inverses = Vec::new();
    for leaf in drawing_source_leaves(&before.host_snapshot, scenes) {
        inverses.push(inverse_generation2d_mutation(&document, &leaf).expect("inverse"));
        apply_generation2d_mutation(&mut document, &leaf).unwrap_or_else(|refused| panic!("{name}: {refused:?}"));
    }
    assert_eq!((document.host_snapshot.widgets.len(), document.host_snapshot.synapses.len()), (before.host_snapshot.widgets.len() + 2 * parts, before.host_snapshot.synapses.len() + parts), "{name}");
    for leaves in inverses.into_iter().rev() {
        for leaf in leaves {
            apply_generation2d_mutation(&mut document, &leaf).unwrap_or_else(|refused| panic!("{name}: {refused:?}"));
        }
    }
    assert_eq!((document.host_snapshot.widgets.len(), document.host_snapshot.synapses.len()), (before.host_snapshot.widgets.len(), before.host_snapshot.synapses.len()), "{name}: undo");
    document.retire_cold();
    before.retire_cold();
}

#[test]
fn imported_files_become_painted_undoable_sources() {
    let cases = parse(CASES, JsonMemberPolicy::Reject).expect("cases");
    for case in list(Some(&cases)) {
        let name = text(case, "name").expect("name");
        let content = text(case, "content").expect("content");
        let transferred = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(content.as_bytes()));
        for payload in [content, transferred.as_str()] {
            match (import(name, payload), text(case, "refuses")) {
                (Err(refusal), Some(code)) => assert_eq!(refusal.code(), code, "{name}"),
                (Err(refusal), None) => panic!("{name}: {refusal}"),
                (Ok(_), Some(code)) => panic!("{name}: should refuse with {code}"),
                (Ok((scenes, notices)), None) => {
                    let expected: Vec<&str> = list(case.get("notices")).iter().filter_map(Json::as_str).collect();
                    assert_eq!(notices, expected, "{name}");
                    assert_eq!(scenes.len(), 1, "{name}");
                    let scene = scenes[0].as_str();
                    evaluates(name, scene);
                    let value = parse(scene, JsonMemberPolicy::Reject).expect("scene");
                    for path in list(case.get("paths")).iter().filter_map(Json::as_str) {
                        assert!(scene.contains(&format!("\"{path}\"")), "{name}: {path} is missing in {scene}");
                    }
                    if let Some(head) = text(case, "head") {
                        let mut body = String::new();
                        let mut serial = 0;
                        list(value.get("nodes")).iter().for_each(|node| paint(node, &mut body, &mut serial));
                        let (source, painted) = (raster(content), raster(&format!("{head}{body}</svg>")));
                        let covered = source.data().chunks(4).filter(|pixel| pixel[3] > 0).count();
                        let differing = source.data().chunks(4).zip(painted.data().chunks(4)).filter(|(left, right)| left.iter().zip(right.iter()).any(|(a, b)| a.abs_diff(*b) > 48)).count();
                        assert!(covered > 0 && differing <= covered / 100 + 4, "{name}: {differing} of {covered} pixels differ: {scene}");
                    }
                    lands_and_undoes(name, scenes);
                }
            }
        }
    }
}

#[test]
fn a_large_drawing_is_split_into_parts_one_evaluation_takes() {
    let shapes = 1_000;
    let rects: String = (0..shapes).map(|at| format!(r##"<rect x="{at}" y="1" width="1" height="1" fill="#000"/>"##)).collect();
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="10"><!--{}--><g transform="translate(1 2)">{rects}</g></svg>"#, "x".repeat(300_000));
    let (scenes, notices) = import("large.svg", &svg).expect("import");
    assert!(scenes.len() > 1);
    assert!(notices.iter().any(|code| code == "import.drawing.split"), "{notices:?}");
    assert_eq!(scenes.iter().map(|scene| scene.matches("\"path\":").count()).sum::<usize>(), shapes);
    for scene in &scenes {
        let escaped = scene.bytes().filter(|byte| matches!(byte, b'"' | b'\\')).count();
        assert!(scene.len() + 3 * escaped <= PART_MAXIMUM_WIRE_BYTES);
        evaluates("large.svg", scene);
    }
    lands_and_undoes("large.svg", scenes);
}

#[test]
fn a_drawing_over_a_limit_is_refused_with_its_size_the_limit_and_the_reason() {
    let svg = |body: String| format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="10">{body}</svg>"#);
    let rects = svg((0..4_000).map(|at| format!(r##"<rect x="{at}" y="1" width="1" height="1" fill="#000"/>"##)).collect());
    let line: String = (1..8_000).map(|at| format!("L{at} {}", at % 7)).collect();
    let path = svg(format!(r##"<path d="M0 0{line}" fill="#000"/>"##));
    for (source, facts) in [(rects, ["96 KiB", "graph nodes", "Graphknoten"]), (path, ["30 KiB", "evaluation request", "Auswertungsanfrage"])] {
        let refusal = import("over.svg", &source).expect_err("over the limit");
        assert_eq!(refusal.code(), "generation2d.import.size");
        let text = refusal.to_string();
        let needed = match refusal {
            DrawingImportRefusal::TooLarge { scene_bytes, .. } => scene_bytes,
            DrawingImportRefusal::ShapeTooLarge { shape_bytes } => shape_bytes,
            other => panic!("{other}"),
        };
        let needed = format!("{} KiB", needed.div_ceil(1024));
        assert_eq!(text.matches(&needed).count(), 2, "{text}");
        assert!(facts.iter().all(|fact| text.contains(fact)), "{text}");
    }
}
