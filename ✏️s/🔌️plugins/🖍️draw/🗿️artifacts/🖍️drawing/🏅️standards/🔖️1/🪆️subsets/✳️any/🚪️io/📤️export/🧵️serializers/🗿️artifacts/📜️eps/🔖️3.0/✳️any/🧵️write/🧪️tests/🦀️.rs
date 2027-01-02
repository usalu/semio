//! 🧪️ EPS export: the same fixture as the TypeScript twin; bytes, structure, counts, limits and cancellation.
use super::*;
use semio_s_artifact_draw_drawing_model::{DrawingSceneGroup, DrawingSceneShadow, DrawingSceneEffect};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
use semio_s_artifact_draw_drawing_io::byte_writer::physical_close as close;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }
fn numbers<const N: usize>(value: &Value) -> [f64; N] { std::array::from_fn(|at| value[at].as_f64().unwrap()) }
fn text(value: &Value) -> String { value.as_str().unwrap().to_owned() }
fn effect(value: &Value) -> Option<DrawingSceneEffect> {
    (!value.is_null()).then(|| DrawingSceneEffect { blur: value["blur"].as_f64().unwrap(), shadow: value.get("shadow").map(|shadow| DrawingSceneShadow { dx: shadow["dx"].as_f64().unwrap(), dy: shadow["dy"].as_f64().unwrap(), blur: shadow["blur"].as_f64().unwrap(), color: numbers(&shadow["color"]) }) })
}
/// ✒️ Fixture segments use the TypeScript field names.
fn segment(value: &Value) -> PathSegment {
    match value["kind"].as_str().unwrap() {
        "move" => PathSegment::Move { to: numbers(&value["to"]) },
        "line" => PathSegment::Line { to: numbers(&value["to"]) },
        "quad" => PathSegment::Quad { ctrl: numbers(&value["ctrl"]), to: numbers(&value["to"]) },
        "cubic" => PathSegment::Cubic { ctrl1: numbers(&value["ctrl1"]), ctrl2: numbers(&value["ctrl2"]), to: numbers(&value["to"]) },
        "arc" => PathSegment::Arc { rx: value["rx"].as_f64().unwrap(), ry: value["ry"].as_f64().unwrap(), rotation: value["rotation"].as_f64().unwrap(), large_arc: value["largeArc"].as_bool().unwrap(), sweep: value["sweep"].as_bool().unwrap(), to: numbers(&value["to"]) },
        _ => PathSegment::Close,
    }
}
fn plan(case: &Value) -> DocumentScenePlan {
    let assets = case["assets"].as_array().unwrap().iter().map(|asset| {
        let pixels = asset["pixels"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let image = semio_framework_pixels::RasterImage { width: asset["width"].as_u64().unwrap() as u32, height: asset["height"].as_u64().unwrap() as u32, pixels };
        RasterSceneAsset {picture:None, id: text(&asset["id"]), image: std::sync::Arc::new(semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(image)) }
    }).collect();
    let nodes = case["nodes"].as_array().unwrap().iter().enumerate().map(|(index, node)| {
        let content = &node["content"];
        let content = if content["kind"] == "image" {
            DocumentSceneContent::Image { asset: text(&content["asset"]), width: content["width"].as_f64().unwrap(), height: content["height"].as_f64().unwrap(), crop: content.get("crop").map(|crop| numbers(crop)) }
        } else {
            DocumentSceneContent::Path { segments: content["segments"].as_array().unwrap().iter().map(segment).collect(), fill_rule: FillRule::parse(content["fillRule"].as_str().unwrap()).unwrap(), fill: serde_json::from_value(content["fill"].clone()).unwrap(), stroke: serde_json::from_value(content["stroke"].clone()).unwrap() }
        };
        let groups = node["groups"].as_array().unwrap().iter().map(|group| DrawingSceneGroup { id: text(&group["id"]), opacity: group["opacity"].as_f64().unwrap(), blend_mode: text(&group["blendMode"]), effect: effect(&group["effect"]) }).collect();
        DocumentSceneNode { source_path: vec![index as u16], locked_ancestors: 0, id: text(&node["id"]), groups, transform: numbers(&node["transform"]), opacity: node["opacity"].as_f64().unwrap(), blend_mode: text(&node["blendMode"]), visible: node["visible"].as_bool().unwrap_or(true), content }
    }).collect();
    DocumentScenePlan { assets, nodes }
}
fn job(case: &Value, max_output_bytes: usize, max_work: u64) -> EpsWriteJob {
    EpsWriteJob::new(plan(case), EpsWriteLimits { view_box: numbers(&case["viewBox"]), max_output_bytes, max_work }, text(&case["title"]))
}
fn run(mut job: EpsWriteJob, grant: usize) -> Result<(Vec<u8>, usize), String> {
    let mut progress = job.advance(grant)?;
    while !progress.done { progress = job.advance(grant)?; }
    let pages = job.result()?;
    let bytes = pages.iter().flat_map(|page| page.iter().copied()).collect();
    let (retired, _) = job.into_retirement();
    close(retired);
    Ok((bytes, progress.rasterised))
}

#[test]
fn eps_write_matches_the_shared_fixture() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (bytes, rasterised) = run(job(case, 4_194_304, 1_000_000_000), 4096).unwrap();
        assert_eq!(run(job(case, 4_194_304, 1_000_000_000), 1).unwrap().0, bytes, "{name}");
        assert_eq!(rasterised as u64, case["rasterised"].as_u64().unwrap(), "{name}");
        assert!(bytes.iter().all(|&byte| byte == b'\n' || (32..127).contains(&byte)), "{name}");
        let written = String::from_utf8(bytes).unwrap();
        if case["merged"].as_bool() == Some(true) {
            let mut apart = job(case, 4_194_304, 1_000_000_000);
            apart.keep_rasters_apart();
            let separate = String::from_utf8(run(apart, 4096).unwrap().0).unwrap();
            assert_eq!(separate.matches("/SemioRasterR exch def").count() as u64, rasterised as u64, "{name}");
        }
        if let Some(expected) = case["expected"].as_str() { assert_eq!(written, expected, "{name}"); }
        assert!(written.lines().all(|line| line.len() as u64 <= fixture["maxLineBytes"].as_u64().unwrap()), "{name}");
        assert!(written.starts_with("%!PS-Adobe-3.0 EPSF-3.0\n") && written.ends_with(&format!("end\nrestore\n%%Trailer\n%%SemioRasterisedScopes: {rasterised}\n%%EOF\n")), "{name}");
        if let Some(minimum) = case["meshMinimumRadius"].as_f64() {
            let vertex: Vec<f64> = written.split("/DataSource [\n").nth(1).unwrap().lines().nth(1).unwrap().split_whitespace().map(|value| value.parse().unwrap()).collect();
            let center = numbers::<2>(&case["meshCenter"]);
            assert!((vertex[1] - center[0]).hypot(vertex[2] - center[1]) >= minimum, "{name}");
        }
        for wanted in case["contains"].as_array().unwrap() { assert!(written.contains(wanted.as_str().unwrap()), "{name}: {wanted}"); }
        for absent in case["absent"].as_array().unwrap() { assert!(!written.contains(absent.as_str().unwrap()), "{name}: {absent}"); }
        for (word, count) in case["counts"].as_object().unwrap() { assert_eq!(written.matches(word.as_str()).count() as u64, count.as_u64().unwrap(), "{name}: {word}"); }
    }
}

#[test]
fn eps_write_limits_name_their_cause() {
    let fixture = fixture();
    for limit in fixture["limits"].as_array().unwrap() {
        let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == limit["case"]).unwrap();
        let refused = run(job(case, limit["maxOutputBytes"].as_u64().unwrap_or(4_194_304) as usize, limit["maxWork"].as_u64().unwrap_or(1_000_000_000)), 4096);
        assert_eq!(refused.unwrap_err(), limit["reason"].as_str().unwrap());
    }
}

#[test]
fn eps_write_cancellation_publishes_nothing() {
    let fixture = fixture();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["rasterised"].as_u64().unwrap() > 0).unwrap();
    for turns in [0, 3, 40, 400] {
        let mut cancelled = job(case, 4_194_304, 1_000_000_000);
        if turns > 0 { cancelled.advance(turns).unwrap(); }
        cancelled.cancel();
        assert!(cancelled.advance(1).is_err() && cancelled.result().is_err());
        let (retired, pages) = cancelled.into_retirement();
        assert!(pages.is_none());
        close(retired);
    }
}

#[test]
fn eps_thin_raster_respects_child_side_limit() {
    let fixture = fixture();
    let case = &fixture["thinCase"];
    let (bytes, _) = run(job(case, 4_194_304, 1_000_000_000), 4096).unwrap();
    let written = String::from_utf8(bytes).unwrap();
    let header = written.split("/ImageType 4 /Width ").nth(1).unwrap();
    let mut parts = header.split_whitespace();
    let width: u64 = parts.next().unwrap().parse().unwrap();
    assert_eq!(parts.next(), Some("/Height"));
    let height: u64 = parts.next().unwrap().parse().unwrap();
    assert!(width.max(height) <= case["maxSide"].as_u64().unwrap());
}

#[test]
fn eps_inactive_matte_uses_empty_clip() {
 let fixture: Value = serde_json::from_str(include_str!("../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/inactive-matte.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let group = serde_json::json!({"id":"g","opacity":1,"blendMode":"normal"});
  let mask = serde_json::json!({"id":"g#mask","opacity":1,"blendMode":"maskAlpha"});
  let node = |id: &str, groups: Vec<Value>, opacity: f64, visible: bool| serde_json::json!({
   "id":id,"groups":groups,"transform":[1,0,0,1,0,0],"visible":visible,"opacity":opacity,"blendMode":"normal",
   "content":{"kind":"path","segments":fixture["segments"],"fillRule":"nonzero","fill":{"kind":"solid","color":[1,1,1,1]},"stroke":null}
  });
  let mut nodes = vec![node("content",vec![group.clone()],1.0,true),node("matte",vec![group.clone(),mask.clone()],row["opacity"].as_f64().unwrap(),row["visible"].as_bool().unwrap())];
  let extra = row["extraVisible"].as_bool().unwrap_or(false);
  if extra { nodes.push(node("matte2",vec![group,mask],1.0,true)); }
  let case = serde_json::json!({"viewBox":fixture["viewBox"],"title":"","assets":[],"nodes":nodes});
  let (bytes, _) = run(job(&case,4_194_304,1_000_000_000),4096).unwrap();
  let text = String::from_utf8(bytes).unwrap();
  assert_eq!(text.contains("gsave\nnewpath\nclip\nnewpath\n"), !extra, "{}",row["name"]);
 }
}

#[test]
fn eps_flattens_fractional_pattern_opacity_with_opaque_tile(){
 let law:Value=serde_json::from_str(include_str!("../../../../../../../🧪️tests/🧫️fixtures/🧱️pattern-opacity/🔣️.json")).unwrap();let mut case=law["scene"].clone();case["assets"][0]["pixels"]=serde_json::json!([255,0,0,255,0,0,255,255]);case["nodes"][0]["opacity"]=serde_json::json!(1);case["nodes"][0]["groups"]=serde_json::json!([]);let(_,rasterised)=run(job(&case,4_194_304,1_000_000_000),4096).unwrap();assert!(rasterised>0);
}
