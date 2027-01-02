//! 🧫️ Native scene fixtures, foreign PNG decoding and exact physical writer custody.
use super::*;
#[path="../../../../../../🧪️tests/🎟️vector/🦀️.rs"]
mod original_vector;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneLimits, DocumentAlgorithmLimits, DocumentSceneNode};
use semio_s_artifact_draw_drawing_scene::{booleans::DocumentBooleanLimits, raster::RasterSceneAsset, trace::DocumentTraceLimits};
use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::RetainedCloneGrant};
use serde_json::Value;
use semio_s_artifact_draw_drawing_io::byte_writer::physical_close as close;
fn limits()->SvgWriteLimits{SvgWriteLimits{view_box:[0.0,0.0,2.0,1.0],max_output_bytes:65536,max_work:1000000000}}
fn algorithms()->DocumentAlgorithmLimits{DocumentAlgorithmLimits{max_work:10000000,trace:DocumentTraceLimits{max_pixels:100000,max_admitted_pixels:100000,max_source_bytes:100000,max_edges:65536,max_segments:65536,max_retained_segments:65536,max_work:10000000},booleans:DocumentBooleanLimits{tolerance:0.005,epsilon:1e-8,max_depth:32,max_references:256,max_edges:65536,max_parameters:262144,max_atomic_edges:65536,max_segments:65536,max_retained_segments:262144,max_work:10000000}}}
fn finish(job:&mut SvgWriteJob,grant:usize)->String{let mut work=0;for _ in 0..1000000{let p=job.advance(grant).unwrap();assert!(p.work-work<=grant as u64);work=p.work;if p.done{let mut bytes=Vec::new();for page in job.result().unwrap().iter(){assert!(page.len()<=PAGE);bytes.extend_from_slice(page);}return String::from_utf8(bytes).unwrap();}assert!(job.result().is_err());}panic!("SVG writer failed to terminate")}
#[test]
fn svg_write_neutral_styles_preserve_authoritative_scene_and_physical_close(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let docs:Vec<Value>=serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();let styles:Vec<Value>=serde_json::from_str(fixture_text!("../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🎨️styles/🔣️.json")).unwrap();
 for row in rows{let source=docs.iter().find(|d|d["name"]==row["source"]).unwrap();let mut raw=source["document"].clone();if row["styles"]!=""{raw["layers"]=styles.iter().find(|s|s["name"]==row["styles"]).unwrap()["layers"].clone();}let document:crate::DrawingSnapshot=serde_json::from_value(raw).unwrap();let before=document.clone();for grant in [1,7,4096]{let l=&source["limits"];let(vector_close,plan)=original_vector::prepare(&document,DocumentSceneLimits{max_nodes:16,max_depth:l["maxDepth"].as_u64().unwrap()as usize,max_segments:l["maxSegments"].as_u64().unwrap()as usize,max_references:l["maxReferences"].as_u64().unwrap()as usize,max_source_bytes:l["maxSourceBytes"].as_u64().unwrap()as usize,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole},algorithms());let mut job=SvgWriteJob::new(plan,limits());let svg=finish(&mut job,grant);assert!(semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::parse_svg_xml(&svg).is_ok());match row["styles"].as_str().unwrap(){"linear gradient"=>assert!(svg.contains("<linearGradient")),"radial gradient"=>assert!(svg.contains("<radialGradient")),"multiply blend"=>assert!(svg.contains("mix-blend-mode:multiply")),"isolated group opacity"=>assert!(svg.contains("opacity=\"0.5\" style=\"isolation:isolate")),"evenodd hole"=>assert!(svg.contains("fill-rule=\"evenodd\"")),_=>assert!(svg.contains("rgb(255,0,0)"))};let(retired,pages)=job.into_retirement();close(retired);close(pages.unwrap());vector_close.close();assert_eq!(document,before);}}
}
#[test]
fn svg_write_shared_image_matches_foreign_png_and_original_lease() {
 let law: Value = serde_json::from_str(fixture_text!("../../🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/📷️image/🔣️.json")).unwrap();
 let width = law["width"].as_u64().unwrap() as u32;
 let height = law["height"].as_u64().unwrap() as u32;
 let samples: Vec<u8> = law["rgba"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
 let image = semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage { width, height, pixels: samples.clone() });
 let pointer = image.samples.get(0).unwrap() as *const [u8;4];
 let plan = || DocumentScenePlan {
  assets: vec![RasterSceneAsset {picture:None, id: "image".into(), image: image.clone() }],
  nodes: vec![DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: law["id"].as_str().unwrap().into(), groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content: DocumentSceneContent::Image { asset: "image".into(), width: f64::from(width), height: f64::from(height),crop:None } }],
 };
 for stop in [0,1,7,40] {
  let mut partial=SvgWriteJob::new(plan(),limits());
  for _ in 0..10000 { if partial.phase==21 { break; } partial.advance(1).unwrap(); }
  assert_eq!(partial.phase,21);
  for _ in 0..stop { if partial.progress().done { break; } partial.advance(1).unwrap(); }
  partial.cancel();let (retired,pages)=partial.into_retirement();assert!(pages.is_none());close(retired);
 }
 let mut standalone = SvgWriteJob::new(plan(), limits());
 let expected = finish(&mut standalone, 1);
 let (retired, pages) = standalone.into_retirement();
 close(retired);
 close(pages.unwrap());

 let mut job = SvgWriteJob::new(plan(), limits());
 let stock = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 };
 let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(41), semio_framework_job::Generation(1), stock, || Some(0), u64::MAX, 1 << 20);
 let mut tested_png_denial = false;
 let fuel = law["fuel"].as_u64().unwrap();
 use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
 for _ in 0..10000 {
  let png_demand = job.next_demand().unwrap();
  if !tested_png_denial && job.phase == 21 && png_demand.capacity_bytes > 0 {
   tested_png_denial = true;
   let before = job.progress();
   caller.bare_turn(RetainedCloneGrant { maximum_capacity_bytes: png_demand.capacity_bytes - 1, ..stock }, |cx| {
    let posted = cx.retained_progress();
    let (result, heap) = observe(|| job.advance_original(cx));
    let after = result.unwrap();
    assert_eq!((after.work, after.bytes), (before.work, before.bytes));
    assert_eq!(cx.retained_progress(), posted);
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    Ok(())
   }).unwrap();
  }
  let done = caller.bare_turn(stock, |cx| cx.with_original_work_loan(fuel, u64::MAX, |cx| {
   let before = cx.retained_progress();
   let (result, heap) = observe(|| job.advance_original(cx));
   let after = cx.retained_progress();
   assert!(!heap.overflowed);
   assert_eq!((heap.requested_bytes, heap.released_bytes), (after.retained_capacity_bytes - before.retained_capacity_bytes, after.released_bytes - before.released_bytes));
   Ok(result.unwrap().done)
  })).unwrap();
  if done { break; }
 }
 assert!(tested_png_denial);
 caller.retire_exact();
 let bytes: Vec<_> = job.result().unwrap().iter().flatten().copied().collect();
 let svg = String::from_utf8(bytes).unwrap();
 assert_eq!(svg, expected);
 assert!(svg.contains(law["escapedId"].as_str().unwrap()));
 assert!(svg.contains("xmlns:xlink=\"http://www.w3.org/1999/xlink\""));
 assert!(svg.contains(" xlink:href=\"data:image/png;base64,"));
 let body = svg.split("data:image/png;base64,").nth(1).unwrap().split('"').next().unwrap();
 let data = base64_codec::base64_standard_decode(body).unwrap();
 let mut reader = png::Decoder::new(std::io::Cursor::new(data)).read_info().unwrap();
 let mut pixels = vec![0; reader.output_buffer_size()];
 let frame = reader.next_frame(&mut pixels).unwrap();
 assert_eq!(&pixels[..frame.buffer_size()], &samples);
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
 assert_eq!(std::sync::Arc::strong_count(&image), 1);
 assert_eq!(image.samples.get(0).unwrap() as *const [u8;4], pointer);
 close(PagedRasterLease(image));
}
#[test]
fn svg_write_interruptions_and_refusals_keep_original_candidate_until_funded_close(){for stop in [0,1,7,40]{let mut job=SvgWriteJob::new(DocumentScenePlan::default(),limits());job.advance(stop.max(1)).unwrap();job.cancel();assert!(job.result().is_err());let(retired,pages)=job.into_retirement();assert!(pages.is_none());close(retired);}for maximum in [1,64]{let mut l=limits();l.max_output_bytes=maximum;let mut job=SvgWriteJob::new(DocumentScenePlan::default(),l);while job.advance(1).is_ok(){}assert!(job.result().is_err());let(retired,pages)=job.into_retirement();assert!(pages.is_none());close(retired);}}

#[test]
fn svg_write_page_bound_ignores_allocator_extra_capacity() {
 let law: Value = serde_json::from_str(fixture_text!("../../🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/📷️image/🔣️.json")).unwrap();
 let bounds = &law["pageBounds"];
 let page_capacity = bounds["pageCapacity"].as_u64().unwrap() as usize;
 let allocator_capacity = bounds["allocatorCapacity"].as_u64().unwrap() as usize;
 let final_page = bounds["finalPageBytes"].as_u64().unwrap() as usize;
 let excess = bounds["excessBytes"].as_u64().unwrap() as usize;
 let limit = page_capacity + final_page;
 let mut job = SvgWriteJob::new(DocumentScenePlan::default(), SvgWriteLimits { max_output_bytes: limit, ..limits() });
 job.owners.pages.try_push(Vec::with_capacity(allocator_capacity)).unwrap();
 job.pending.write_bytes(&vec![b'x'; limit + excess]).unwrap();
 loop {
  if let Err(error) = job.advance(1) {
   assert_eq!(error, "drawing.export.svg-output-byte-limit-exceeded");
   break;
  }
 }
 assert_eq!(job.owners.pages.iter().map(Vec::len).collect::<Vec<_>>(), [page_capacity, final_page]);
 assert_eq!(job.pending.len - job.pending.at, excess);
 let (retired, output) = job.into_retirement();
 assert!(output.is_none());
 close(retired);
}

#[test]
fn svg_write_stroke_attributes_follow_the_shared_vectors() {
 let rows: Vec<Value> = serde_json::from_str(fixture_text!("../../🧵️serializers/🧪️tests/🧫️fixtures/✒️stroke-operators/🔣️.json")).unwrap();
 for row in rows {
  let stroke: semio_s_artifact_draw_drawing_model::StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
  let segments = vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to: [0.0, 0.5] }, semio_s_artifact_draw_drawing_model::PathSegment::Line { to: [2.0, 0.5] }];
  let content = semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent::Path { segments, fill_rule: semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero, fill: None, stroke: Some(stroke) };
  let node = semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: "line".into(), groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content };
  let mut job = SvgWriteJob::new(semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, limits());
  let output = finish(&mut job, 4096);
  assert!(output.contains(row["svg"].as_str().unwrap()), "{} {output}", row["name"]);
  for absent in row["svgAbsent"].as_array().unwrap() {
   assert!(!output.contains(absent.as_str().unwrap()), "{}", row["name"]);
  }
  let (retired, pages) = job.into_retirement();
  close(retired);
  close(pages.unwrap());
 }
}

#[test]
fn svg_write_text_on_a_path_stays_editable_text_along_its_baseline(){
 let law:Value=serde_json::from_str(include_str!("../../../../../../../../📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/🧵️text-path/🔣️.json")).unwrap();
 let number=|key:&str|law[key].as_f64().unwrap();
 let segments=vec![semio_s_artifact_draw_drawing_model::PathSegment::Move{to:[0.0,50.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line{to:[100.0,50.0]}];
 let path=semio_s_artifact_draw_drawing_scene::preparation::SceneTextPath{layer_id:"p".into(),start_offset:number("startOffset"),side:semio_s_artifact_draw_drawing_model::text_path::DrawingTextPathSide::parse(law["side"].as_str().unwrap()).unwrap(),matrix:[1.0,0.0,0.0,1.0,0.0,0.0],segments:segments.clone()};
 let content=DocumentSceneContent::Glyphs{content:law["content"].as_str().unwrap().into(),x:number("x"),y:number("y"),size:number("size"),font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta,typography:None,lines:Vec::new(),path:Some(path),segments,fill_rule:Default::default(),fill:None,stroke:None};
 let plan=DocumentScenePlan{assets:Vec::new(),nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"t".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content}]};
 let mut job=SvgWriteJob::new(plan,limits());let svg=finish(&mut job,7);
 for key in ["head","text","tail"]{assert!(svg.contains(law[key].as_str().unwrap()),"{key}: {svg}");}
 let(retired,pages)=job.into_retirement();close(retired);close(pages.unwrap());
}

#[test]
fn svg_write_filter_covers_the_radius_corrected_arc() {
 let law: Value = serde_json::from_str(include_str!("🧫️fixtures/corrected-arc-filter.json")).unwrap();
 let segments: Vec<PathSegment> = serde_json::from_value(law["segments"].clone()).unwrap();
 let content = DocumentSceneContent::Path {
  segments, fill_rule: semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero,
  fill: Some(FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }), stroke: None,
 };
 let node = DocumentSceneNode {
  source_path: vec![0], locked_ancestors: 0, id: "arc".into(),
  groups: vec![semio_s_artifact_draw_drawing_model::DrawingSceneGroup {
   id: "blurred".into(), opacity: 1.0, blend_mode: "normal".into(),
   effect: Some(DrawingSceneEffect { blur: 1.0, shadow: None }),
  }],
  transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content,
 };
 let mut budget = limits();
 budget.view_box = serde_json::from_value(law["viewBox"].clone()).unwrap();
 let mut job = SvgWriteJob::new(DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, budget);
 let output = finish(&mut job, 1);
 let [x, y, w, h]: [f64;4] = serde_json::from_value(law["filter"].clone()).unwrap();
 let expected = format!("x=\"{x:.4}\" y=\"{y:.4}\" width=\"{w:.4}\" height=\"{h:.4}\"");
 assert!(output.contains(&expected), "{output}");
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
}

#[test]
fn svg_write_conic_covers_the_radius_corrected_arc() {
 let law: Value = serde_json::from_str(include_str!("🧫️fixtures/corrected-arc-conic.json")).unwrap();
 let segments = serde_json::from_value(law["segments"].clone()).unwrap();
 let content = DocumentSceneContent::Path {
  segments, fill_rule: Default::default(), fill: Some(serde_json::from_value(law["fill"].clone()).unwrap()), stroke: None,
 };
 let node = DocumentSceneNode {
  source_path: vec![0], locked_ancestors: 0, id: "conic".into(), groups: Vec::new(),
  transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content,
 };
 let mut budget = limits();
 budget.view_box = serde_json::from_value(law["viewBox"].clone()).unwrap();
 let mut job = SvgWriteJob::new(DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, budget);
 let output = finish(&mut job, 1);
 let [x, y, width, height]: [i32; 4] = serde_json::from_value(law["pattern"].clone()).unwrap();
 let expected = format!("patternUnits=\"userSpaceOnUse\" x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\"");
 assert!(output.contains(&expected));
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
}

#[test]
fn svg_write_inactive_mattes_preserve_empty_coverage() {
 let law: Value = serde_json::from_str(include_str!("🧫️fixtures/inactive-matte.json")).unwrap();
 let segments: Vec<PathSegment> = serde_json::from_value(law["segments"].clone()).unwrap();
 for row in law["cases"].as_array().unwrap() {
  let group = semio_s_artifact_draw_drawing_model::DrawingSceneGroup { id: "g".into(), opacity: 1.0, blend_mode: "normal".into(), effect: None };
  let mask = semio_s_artifact_draw_drawing_model::DrawingSceneGroup { id: "g#mask".into(), opacity: 1.0, blend_mode: "maskAlpha".into(), effect: None };
  let node = |id: &str, groups: Vec<semio_s_artifact_draw_drawing_model::DrawingSceneGroup>, opacity: f64, visible: bool| DocumentSceneNode {
   source_path: vec![0], locked_ancestors: 0, id: id.into(), groups, transform: [1.0,0.0,0.0,1.0,0.0,0.0], opacity, blend_mode: "normal".into(), visible,
   content: DocumentSceneContent::Path { segments: segments.clone(), fill_rule: Default::default(), fill: Some(FillStyle::Solid { color: [1.0,1.0,1.0,1.0] }), stroke: None },
  };
  let mut nodes = vec![node("content", vec![group.clone()], 1.0, true), node("matte", vec![group.clone(),mask.clone()], row["opacity"].as_f64().unwrap(), row["visible"].as_bool().unwrap())];
  let extra = row["extraVisible"].as_bool().unwrap_or(false);
  if extra { nodes.push(node("matte2", vec![group,mask], 1.0, true)); }
  let mut budget = limits(); budget.view_box = serde_json::from_value(law["viewBox"].clone()).unwrap();
  let mut job = SvgWriteJob::new(DocumentScenePlan { assets: Vec::new(), nodes }, budget);
  let output = finish(&mut job, 4096);
  let id = if extra { 2 } else { 1 };
  assert!(output.contains(&format!("clip-path=\"url(#draw-clip-{id})\"")), "{}", row["name"]);
  if !extra { assert!(output.contains(&format!("<defs><clipPath id=\"draw-clip-{id}\"/></defs>"))); }
  let (retired, pages) = job.into_retirement(); close(retired); close(pages.unwrap());
 }
}

#[test]
fn svg_write_image_pattern_opacity_is_separate_for_fill_and_stroke(){
 let law:Value=serde_json::from_str(include_str!("../../../../../../../../📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/🌈️pattern-opacity.json")).unwrap();
 let paint=|key:&str|serde_json::from_value::<FillStyle>(serde_json::json!({"kind":"pattern","asset":"tile","width":4,"height":4,"transform":[1,0,0,1,0,0],"opacity":law["authored"][key]})).unwrap();
 let mut stroke=semio_s_artifact_draw_drawing_model::StrokeStyle::solid([0.0,0.0,0.0,1.0],4.0,semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Butt,semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Miter);stroke.paint=Some(paint("strokeOpacity"));
 let image=semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width:2,height:1,pixels:vec![255,0,0,255,0,0,255,128]});
 let content=DocumentSceneContent::Path{segments:vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[1.0,1.0]}],fill_rule:Default::default(),fill:Some(paint("fillOpacity")),stroke:Some(stroke)};
 let node=DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"pattern".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content};
 let mut job=SvgWriteJob::new(DocumentScenePlan{assets:vec![RasterSceneAsset{picture:None,id:"tile".into(),image}],nodes:vec![node]},limits());let svg=finish(&mut job,7);assert!(svg.contains("fill-opacity=\"0.25\""));assert!(svg.contains("stroke-opacity=\"0.75\""));let(retired,pages)=job.into_retirement();close(retired);close(pages.unwrap());
}

#[test]
fn portable_webp_fallback_opens_one_link() {
 use semio_framework_pixels::Orientation;
 for orientation in [Orientation::NoTransforms,Orientation::Rotate90]{
  let picture=super::ScenePicture::new(2,1,"image/webp",orientation,std::sync::Arc::new(vec![1,2,3]));
  let mut link=String::new();
  super::open_image(&mut link,Some(&picture),2.0,1.0,"").unwrap();
  assert_eq!(link,r#"<image x="0" y="0" width="2" height="1" preserveAspectRatio="none" xlink:href=""#);
 }
}
