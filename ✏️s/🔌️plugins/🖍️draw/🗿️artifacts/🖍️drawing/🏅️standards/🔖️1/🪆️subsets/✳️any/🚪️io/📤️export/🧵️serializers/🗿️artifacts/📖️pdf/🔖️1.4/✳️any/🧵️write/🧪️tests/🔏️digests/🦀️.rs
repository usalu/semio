//! 🔏️ One committed SHA-256 per PDF case and writer, split into header, objects and cross-reference tail so a change names its first object.
//! `SEMIO_RECORD_PDF_DIGESTS=1` adds missing records and never replaces one. The two writers keep separate records: their byte equality is not a contract.
use super::*;
use semio_framework_hash::Sha256;
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect, DrawingSceneGroup, DrawingSceneShadow};

const RECORDS: &str = "../../🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🧫️fixtures/🔏️digests.json";

struct Case { key: String, plan: DocumentScenePlan, limits: PdfWriteLimits, images: Vec<std::sync::Arc<semio_framework_pixels::PagedRaster>> }

fn hex(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect() }
fn number(value: &Value) -> f64 { value.as_f64().unwrap() }

fn shapes(prefix: &str, fixture: &str) -> Vec<Case> {
 let law: Value = serde_json::from_str(fixture).unwrap();
 let view_box: [f64; 4] = serde_json::from_value(law["viewBox"].clone()).unwrap();
 law["cases"].as_array().unwrap().iter().map(|row| {
  let images: Vec<_> = row["assets"].as_array().unwrap().iter().map(|asset| (asset["id"].as_str().unwrap().to_string(), semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage { width: number(&asset["width"]) as u32, height: number(&asset["height"]) as u32, pixels: serde_json::from_value(asset["pixels"].clone()).unwrap() }))).collect();
  let nodes = row["nodes"].as_array().unwrap().iter().enumerate().map(|(index, node)| {
   let groups = node["groups"].as_array().unwrap().iter().map(|group| DrawingSceneGroup {
    id: group["id"].as_str().unwrap().into(), opacity: number(&group["opacity"]), blend_mode: group["blendMode"].as_str().unwrap().into(),
    effect: group.get("effect").map(|effect| DrawingSceneEffect { blur: number(&effect["blur"]), shadow: effect.get("shadow").map(|shadow| DrawingSceneShadow { dx: number(&shadow["dx"]), dy: number(&shadow["dy"]), blur: number(&shadow["blur"]), color: serde_json::from_value(shadow["color"].clone()).unwrap() }) }),
   }).collect();
   let content = DocumentSceneContent::Path {
    segments: serde_json::from_value(node["segments"].clone()).unwrap(),
    fill_rule: node.get("fillRule").map_or(semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero, |rule| serde_json::from_value(rule.clone()).unwrap()),
    fill: serde_json::from_value(node["fill"].clone()).unwrap(),
    stroke: serde_json::from_value(node["stroke"].clone()).unwrap(),
   };
   DocumentSceneNode { source_path: vec![u16::try_from(index).unwrap()], locked_ancestors: 0, id: node["id"].as_str().unwrap().into(), groups, transform: serde_json::from_value(node["transform"].clone()).unwrap(), opacity: number(&node["opacity"]), blend_mode: node["blendMode"].as_str().unwrap().into(), visible: true, content }
  }).collect();
  let assets = images.iter().map(|(id, image)| RasterSceneAsset {picture:None, id: id.clone(), image: image.clone() }).collect();
  Case { key: format!("{prefix}/{}", row["name"].as_str().unwrap()), plan: DocumentScenePlan { assets, nodes }, limits: PdfWriteLimits { view_box, max_output_bytes: 1 << 22, max_work: 1000000000 }, images: images.into_iter().map(|(_, image)| image).collect() }
 }).collect()
}

fn strokes() -> Vec<Case> {
 let rows: Vec<Value> = serde_json::from_str(fixture_text!("../../🧵️serializers/🧪️tests/🧫️fixtures/✒️stroke-operators/🔣️.json")).unwrap();
 rows.iter().map(|row| {
  let stroke: semio_s_artifact_draw_drawing_model::StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
  let segments = vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to: [0.0, 0.5] }, semio_s_artifact_draw_drawing_model::PathSegment::Line { to: [2.0, 0.5] }];
  let content = DocumentSceneContent::Path { segments, fill_rule: semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero, fill: None, stroke: Some(stroke) };
  let node = DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: "line".into(), groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content };
  Case { key: format!("stroke/{}", row["name"].as_str().unwrap()), plan: DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, limits: limits(), images: Vec::new() }
 }).collect()
}

/// 🧩️ Cuts one file at the offsets its own cross-reference table states.
fn split(bytes: &[u8]) -> Vec<(String, &[u8])> {
 let find = |needle: &[u8]| bytes.windows(needle.len()).rposition(|window| window == needle).unwrap();
 let parse = |value: &[u8]| std::str::from_utf8(value).unwrap().parse::<usize>().unwrap();
 let pointer = &bytes[find(b"startxref\n") + 10..];
 let xref = parse(pointer.split(|&byte| byte == b'\n').next().unwrap());
 let header = &bytes[xref + 7..];
 let end = header.iter().position(|&byte| byte == b'\n').unwrap();
 let count = parse(&header[..end]);
 let rows = &header[end + 1..][..count * 20];
 let mut objects: Vec<(usize, usize)> = rows.chunks_exact(20).enumerate().filter(|(_, row)| row[17] == b'n').map(|(id, row)| (parse(&row[..10]), id)).collect();
 objects.sort_unstable();
 let mut parts = vec![("header".to_string(), &bytes[..objects[0].0])];
 for (index, &(at, id)) in objects.iter().enumerate() {
  parts.push((format!("object {id}"), &bytes[at..objects.get(index + 1).map_or(xref, |next| next.0)]));
 }
 parts.push(("xref and trailer".to_string(), &bytes[xref..]));
 parts
}

fn write(plan: DocumentScenePlan, limits: PdfWriteLimits) -> Vec<u8> {
 let mut job = PdfWriteJob::new(plan, limits);
 let bytes = finish(&mut job, 4096);
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
 bytes
}

#[test]
fn pdf_bytes_match_their_committed_digests() {
 let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(RECORDS);
 let recording = std::env::var("SEMIO_RECORD_PDF_DIGESTS").is_ok_and(|value| value == "1");
 let mut data: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
 let geometry = include_str!("../🧫️fixtures/🔏️digest-cases.json");
 let premises: Value = serde_json::from_str(geometry).unwrap();
 let cases: Vec<Case> = shapes("paints", include_str!("../🧫️fixtures/🖼️paints-masks-effects.json")).into_iter().chain(shapes("geometry", geometry)).chain(strokes()).collect();
 let stale: Vec<_> = data["writers"]["rust"].as_object().into_iter().flat_map(|rows| rows.keys()).filter(|key| !cases.iter().any(|case| case.key == **key)).cloned().collect();
 assert!(stale.is_empty(), "PDF digest records without a case: {stale:?}");
 let mut failures = Vec::new();
 let mut recorded = 0;
 for case in cases {
  let bytes = write(case.plan.clone(), case.limits);
  assert_eq!(write(case.plan, case.limits), bytes, "{} is not deterministic", case.key);
  for image in case.images { close(semio_framework_pixels::retirement::PagedRasterLease(image)); }
  if let Some(premise) = premises["cases"].as_array().unwrap().iter().find(|row| case.key.strip_prefix("geometry/") == row["name"].as_str()) {
   let holds = |token: &Value| bytes.windows(token.as_str().unwrap().len()).any(|window| window == token.as_str().unwrap().as_bytes());
   assert!(premise["contains"].as_array().unwrap().iter().all(holds) && !premise["absent"].as_array().unwrap().iter().any(holds), "{} lost its premise", case.key);
  }
  let pieces = split(&bytes);
  for (label, piece) in &pieces {
   let text = String::from_utf8_lossy(piece);
   let dictionary = text.split("stream\n").next().unwrap();
   for token in ["/ID ", "/Info ", "/CreationDate", "/ModDate"] { assert!(!dictionary.contains(token), "{} {label} holds {token}", case.key); }
  }
  let parts: Vec<Value> = pieces.iter().map(|(label, piece)| serde_json::json!([label, hex(piece)])).collect();
  let actual = serde_json::json!({ "sha256": hex(&bytes), "parts": parts });
  let Some(stored) = data["writers"]["rust"].get(&case.key) else {
   if recording { data["writers"]["rust"][&case.key] = actual; recorded += 1; } else { failures.push(format!("No PDF digest record for \"{}\". Record it once with SEMIO_RECORD_PDF_DIGESTS=1.", case.key)); }
   continue;
  };
  let before = stored["parts"].as_array().unwrap();
  if let Some(at) = (0..before.len().max(parts.len())).find(|&at| before.get(at) != parts.get(at)) {
   let found = pieces.get(at).map_or_else(String::new, |(_, piece)| String::from_utf8_lossy(&piece[..piece.len().min(400)]).into_owned());
   failures.push(format!("PDF bytes changed in \"{}\": first differing part is {}, recorded as {}.\n{found}", case.key, pieces.get(at).map_or("missing", |(label, _)| label.as_str()), before.get(at).and_then(|part| part[0].as_str()).unwrap_or("absent")));
  } else if stored["sha256"] != actual["sha256"] {
   failures.push(format!("PDF bytes changed in \"{}\" outside every part", case.key));
  }
 }
 if recorded > 0 {
  std::fs::write(&path, serde_json::to_string_pretty(&data).unwrap() + "\n").unwrap();
  println!("recorded {recorded} PDF digests");
 }
 assert!(failures.is_empty(), "{}", failures.join("\n"));
}
