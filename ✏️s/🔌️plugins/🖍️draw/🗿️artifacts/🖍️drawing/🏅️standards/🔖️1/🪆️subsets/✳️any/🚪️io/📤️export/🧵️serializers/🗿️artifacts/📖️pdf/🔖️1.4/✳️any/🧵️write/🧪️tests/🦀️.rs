//! 🧫️ PDFium renders native paged bytes from shared authored styles under exact allocator custody.
use super::*;
#[path="../../../../../../🧪️tests/🎟️vector/🦀️.rs"]
mod original_vector;
#[path="🔏️digests/🦀️.rs"]
mod digests;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneLimits, DocumentAlgorithmLimits};
use semio_s_artifact_draw_drawing_scene::{booleans::DocumentBooleanLimits, raster::RasterSceneAsset, trace::DocumentTraceLimits};
use semio_s_artifact_draw_drawing_io::byte_writer::physical_close as close;
use serde_json::Value;
use std::io::Write as _;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_value::RetainedCloneGrant;

fn finish_original(job: &mut PdfWriteJob, law: &Value) -> Vec<u8> {
 let fuel = law["fuel"].as_u64().unwrap();
 let page_capacity = law["pageCapacity"].as_u64().unwrap() as usize;
 let stock = RetainedCloneGrant { maximum_items: 1 << 17, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 256 };
 let mut caller = OriginalJobFixtureCaller::admit(OperationId(31), Generation(1), stock, || Some(0), u64::MAX, 1 << 24);
 let mut tested_page_denial = false;
 for _ in 0..100000 {
  let check_page_birth = job.next_demand().unwrap().capacity_bytes == page_capacity && !tested_page_denial;
  let grant = if check_page_birth {
   tested_page_denial = true;
   let previous = job.progress();
   caller.bare_turn(RetainedCloneGrant { maximum_capacity_bytes: page_capacity - 1, ..stock }, |cx| {
    let before = cx.retained_progress();
    let (result, heap) = observe(|| job.advance_original(cx));
    let after = result.unwrap();
    assert_eq!((after.phase, after.work, after.bytes), (previous.phase, previous.work, previous.bytes));
    assert_eq!(cx.retained_progress(), before);
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    Ok(())
   }).unwrap();
   RetainedCloneGrant { maximum_capacity_bytes: page_capacity, ..stock }
  } else { stock };
  let done = caller.bare_turn(grant, |cx| cx.with_original_work_loan(fuel, u64::MAX, |cx| {
   let before = cx.retained_progress();
   let (result, heap) = observe(|| job.advance_original(cx));
   let after = cx.retained_progress();
   assert!(!heap.overflowed);
   assert_eq!(heap.requested_bytes, after.retained_capacity_bytes - before.retained_capacity_bytes);
   assert_eq!(heap.released_bytes, after.released_bytes - before.released_bytes);
   if check_page_birth { assert_eq!(heap.requested_bytes, page_capacity); }
   Ok(result.unwrap().done)
  })).unwrap();
  if done {
   assert!(tested_page_denial);
   caller.retire_exact();
   return job.result().unwrap().iter().flatten().copied().collect();
  }
 }
 panic!("Original PDF writer failed to terminate")
}
fn limits()->PdfWriteLimits{PdfWriteLimits{view_box:[0.0,0.0,2.0,1.0],max_output_bytes:65536,max_work:1000000000}}
fn algorithms()->DocumentAlgorithmLimits{DocumentAlgorithmLimits{max_work:10000000,trace:DocumentTraceLimits{max_pixels:100000,max_admitted_pixels:100000,max_source_bytes:100000,max_edges:65536,max_segments:65536,max_retained_segments:65536,max_work:10000000},booleans:DocumentBooleanLimits{tolerance:0.005,epsilon:1e-8,max_depth:32,max_references:256,max_edges:65536,max_parameters:262144,max_atomic_edges:65536,max_segments:65536,max_retained_segments:262144,max_work:10000000}}}
fn finish(job:&mut PdfWriteJob,grant:usize)->Vec<u8>{let mut work=0;for _ in 0..1000000{let p=job.advance(grant).unwrap();assert!(p.work-work<=grant as u64);work=p.work;if p.done{let mut bytes=Vec::new();for page in job.result().unwrap().iter(){assert!(page.len()<=PAGE);bytes.extend_from_slice(page);}return bytes;}assert!(job.result().is_err());}panic!("PDF writer failed to terminate")}
fn render(documents: &[Vec<u8>]) -> Vec<[u8; 8]> {
 let mut process = std::process::Command::new("repo")
  .args(["tools", "exec", "--light", "uv", "--", "run", "--quiet", "--isolated", "--no-project", "--no-build", "--with", "pypdfium2==5.15.2", "python", "-I", "-c", include_str!("🔮️oracle/🐍️.py")])
  .stdin(std::process::Stdio::piped())
  .stdout(std::process::Stdio::piped())
  .stderr(std::process::Stdio::piped())
  .spawn()
  .expect("repo-provisioned PDFium oracle");
 let mut input = process.stdin.take().unwrap();
 for bytes in documents {
  input.write_all(&u32::try_from(bytes.len()).unwrap().to_be_bytes()).unwrap();
  input.write_all(bytes).unwrap();
 }
 drop(input);
 let output = process.wait_with_output().unwrap();
 assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
 assert_eq!(output.stdout.len(), documents.len() * 8);
 output.stdout.chunks_exact(8).map(|pixel| pixel.try_into().unwrap()).collect()
}
#[test]
fn pdf_write_neutral_styles_match_pdfium_and_exact_physical_close(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let docs:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();let mut styles:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🎨️styles/🔣️.json")).unwrap();styles.extend(serde_json::from_str::<Vec<Value>>(fixture_text!("../../🧪️tests/🧫️fixtures/🎨️paint/🔣️.json")).unwrap());
 let mut documents = Vec::new();
 for row in &rows {
  let source = docs.iter().find(|document| document["name"] == row["source"]).unwrap();
  let mut raw = source["document"].clone();
  if row["styles"] != "" {
   raw["layers"] = styles.iter().find(|style| style["name"] == row["styles"]).unwrap()["layers"].clone();
  }
  let document: crate::DrawingSnapshot = serde_json::from_value(raw).unwrap();
  let before = document.clone();
  let row_start = documents.len();
  for grant in [1, 7, 4096] {
   let limits = &source["limits"];
   let (vector_close, plan) = original_vector::prepare(&document, DocumentSceneLimits {
    max_nodes: 16,
    max_depth: limits["maxDepth"].as_u64().unwrap() as usize,
    max_segments: limits["maxSegments"].as_u64().unwrap() as usize,
    max_references: limits["maxReferences"].as_u64().unwrap() as usize,
    max_source_bytes: limits["maxSourceBytes"].as_u64().unwrap() as usize,
    pictures: semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole,
   }, algorithms());
   let mut job = PdfWriteJob::new(plan, self::limits());
   let bytes = if grant == 1 && row.get("originalFunding").is_some() {
    finish_original(&mut job, &row["originalFunding"])
   } else { finish(&mut job, grant) };
   if grant != 1 { assert_eq!(&bytes, &documents[row_start]); }
   documents.push(bytes);
   let (retired, pages) = job.into_retirement();
   close(retired);
   close(pages.unwrap());
   vector_close.close();
   assert_eq!(document, before);
  }
 }
 let samples = render(&documents);
 for (row, sample) in rows.iter().zip(samples.chunks_exact(3)) {
  let tolerance = row["channelTolerance"].as_u64().unwrap() as u8;
  for pixels in sample {
   for (at, expected) in row["expected"].as_array().unwrap().iter().enumerate() {
    assert!(pixels[at].abs_diff(expected.as_u64().unwrap() as u8) <= tolerance, "{} {at}: {} != {expected}", row["styles"], pixels[at]);
   }
  }
 }
}
#[test]
fn pdf_write_shared_image_preserves_channels_alpha_and_original_lease(){let image=semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width:2,height:1,pixels:vec![255,0,0,255,0,0,255,128]});let pointer=image.samples.get(0).unwrap() as *const [u8;4];let plan=DocumentScenePlan{assets:vec![RasterSceneAsset{picture:None,id:"image".into(),image:image.clone()}],nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"image-layer".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Image{asset:"image".into(),width:2.0,height:1.0,crop:None}}]};let mut job=PdfWriteJob::new(plan,limits());assert_eq!(render(&[finish(&mut job,1)])[0],[255,0,0,255,127,127,255,255]);assert_eq!(image.samples.get(0).unwrap() as *const [u8;4],pointer);let(retired,pages)=job.into_retirement();close(retired);close(pages.unwrap());assert_eq!(std::sync::Arc::strong_count(&image),1);close(semio_framework_pixels::retirement::PagedRasterLease(image));}
#[test]
fn pdf_write_interruptions_and_refusals_keep_original_candidate_until_funded_close(){for stop in [0,1,7,40,300]{let mut job=PdfWriteJob::new(DocumentScenePlan::default(),limits());if stop>0{job.advance(stop).unwrap();}job.cancel();assert!(job.result().is_err());let(retired,pages)=job.into_retirement();assert!(pages.is_none());close(retired);}for patch in [0,1,2]{let mut l=limits();if patch==0{l.max_output_bytes=64;}else if patch==1{l.max_work=1;}else{l.view_box[2]=0.0;}let mut job=PdfWriteJob::new(DocumentScenePlan::default(),l);while job.advance(1).is_ok(){}assert!(job.result().is_err());let(retired,pages)=job.into_retirement();assert!(pages.is_none());close(retired);}}

#[test]
fn pdf_write_shared_public_phase_cancellation_retains_original_candidate(){let law:Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/⏹️cancellation/🔣️.json")).unwrap();let docs:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();let styles:Vec<Value>=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🎨️paint/🔣️.json")).unwrap();let source=docs.iter().find(|row|row["name"]=="rectangle").unwrap();let mut raw=source["document"].clone();raw["layers"]=styles.iter().find(|row|row["name"]==law["styles"]).unwrap()["layers"].clone();let document:crate::DrawingSnapshot=serde_json::from_value(raw).unwrap();for phase in law["phases"].as_array().unwrap(){let l=&source["limits"];let(vector_close,plan)=original_vector::prepare(&document,DocumentSceneLimits{max_nodes:16,max_depth:l["maxDepth"].as_u64().unwrap()as usize,max_segments:l["maxSegments"].as_u64().unwrap()as usize,max_references:l["maxReferences"].as_u64().unwrap()as usize,max_source_bytes:l["maxSourceBytes"].as_u64().unwrap()as usize,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole},algorithms());let mut job=PdfWriteJob::new(plan,limits());let mut reached=false;for _ in 0..100000{let p=job.advance(1).unwrap();if p.phase==phase.as_str().unwrap(){reached=true;break;}if p.done{break;}}assert!(reached,"{phase}");job.cancel();assert!(job.result().is_err());let(retired,pages)=job.into_retirement();assert!(pages.is_none());close(retired);vector_close.close();}}

#[test]
fn pdf_write_reuses_default_state_and_preserves_layer_opacity() {
 let law: Value = serde_json::from_str(include_str!("default-state.json")).unwrap();
 let image = semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage {
  width: 1, height: 1, pixels: vec![255, 0, 0, 255],
 });
 let nodes = law["opacities"].as_array().unwrap().iter().enumerate().map(|(index, opacity)| {
  DocumentSceneNode {
   source_path: vec![index], locked_ancestors: 0, id: index.to_string(), groups: Vec::new(),
   transform: [1.0, 0.0, 0.0, 1.0, index as f64, 0.0],
   opacity: opacity.as_f64().unwrap(), blend_mode: "normal".into(), visible: true,
   content: DocumentSceneContent::Image { asset: "red".into(), width: 1.0, height: 1.0,crop:None },
  }
 }).collect();
 let plan = DocumentScenePlan { nodes, assets: vec![RasterSceneAsset {picture:None, id: "red".into(), image: image.clone() }] };
 let mut job = PdfWriteJob::new(plan, limits());
 let pdf = finish(&mut job, 1);
 let text = String::from_utf8_lossy(&pdf);
 assert_eq!(text.matches("/Type /ExtGState").count() as u64, law["expectedStates"].as_u64().unwrap());
 assert!(text.contains("q /G4 gs /X7 Do Q"));
 assert!(text.contains("q /G11 gs /X10 Do Q"));
 let pixels = render(&[pdf])[0];
 for (actual, expected) in pixels.into_iter().zip([255u8, 0, 0, 255, 255, 127, 127, 255]) {
  assert!(actual.abs_diff(expected) <= 1, "{pixels:?}");
 }
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
 assert_eq!(std::sync::Arc::strong_count(&image), 1);
 close(semio_framework_pixels::retirement::PagedRasterLease(image));
}

#[test]
fn pdf_write_paged_xref_records_match_document_and_work_bound() {
 let law: Value = serde_json::from_str(include_str!("xref-records.json")).unwrap();
 let count = law["vectorCount"].as_u64().unwrap() as usize;
 let image = semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage {
  width: 1, height: 1, pixels: vec![255, 0, 0, 255],
 });
 let plan = || DocumentScenePlan {
  nodes: (0..count).map(|index| DocumentSceneNode {
   source_path: vec![u16::try_from(index).unwrap()], locked_ancestors: 0, id: index.to_string(), groups: Vec::new(),
   transform: [1.0, 0.0, 0.0, 1.0, (index % 2) as f64, 0.0],
   opacity: law["opacity"].as_f64().unwrap(), blend_mode: "normal".into(), visible: true,
   content: DocumentSceneContent::Image { asset: "red".into(), width: 1.0, height: 1.0,crop:None },
  }).collect(),
  assets: vec![RasterSceneAsset {picture:None, id: "red".into(), image: image.clone() }],
 };
 let limits = PdfWriteLimits { max_output_bytes: 1 << 20, ..limits() };
 let mut output = None;
 for grant in law["grants"].as_array().unwrap() {
  let grant = grant.as_u64().unwrap() as usize;
  let mut job = PdfWriteJob::new(plan(), limits);
  let mut xref_work = 0;
  let bytes = if grant == 1 {
   loop {
    let before = job.progress();
    let after = job.advance(1).unwrap();
    if before.phase == "xref" { xref_work += after.work - before.work; }
    if after.done { break job.result().unwrap().iter().flatten().copied().collect::<Vec<_>>(); }
   }
  } else {
   finish(&mut job, grant)
  };
  let trailer = bytes.windows(b"startxref\n".len()).rposition(|value| value == b"startxref\n").unwrap();
  let pointer = &bytes[trailer + b"startxref\n".len()..];
  let parse = |value: &[u8]| std::str::from_utf8(value).unwrap().parse::<usize>().unwrap();
  let start = parse(pointer.split(|&byte| byte == b'\n').next().unwrap());
  let xref = &bytes[start..trailer];
  assert!(xref.starts_with(b"xref\n0 "));
  let header_end = 7 + xref[7..].iter().position(|&byte| byte == b'\n').unwrap();
  let count = parse(&xref[7..header_end]);
  let entries = &xref[header_end+1..][..count*20];
  assert!(entries.len() > PAGE * 2);
  assert_eq!(&entries[..20][10..], b" 65535 f \n");
  let mut free = Vec::new();
  for (id, row) in entries.chunks_exact(20).enumerate().skip(1) {
   let offset = parse(&row[..10]);
   match &row[10..] {
    b" 00000 n \n" => assert!(bytes[offset..].starts_with(format!("{id} 0 obj\n").as_bytes())),
    b" 00000 f \n" => free.push((id, offset)),
    _ => panic!("invalid xref record"),
   }
  }
  assert_eq!(parse(&entries[..10]), free.first().unwrap().0);
  assert!(free.windows(2).all(|pair| pair[0].1 == pair[1].0));
  assert_eq!(free.last().unwrap().1, 0);
  if grant == 1 {
   assert!(xref_work <= count as u64 + law["maximumOverheadSteps"].as_u64().unwrap(), "{xref_work} work for {count} records");
  }
  if let Some(expected) = output.as_ref() { assert_eq!(expected, &bytes); } else { output = Some(bytes); }
  let (retired, pages) = job.into_retirement();
  close(retired);
  close(pages.unwrap());
 }
 let mut original = PdfWriteJob::new(plan(), limits);
 let actual = finish_original(&mut original, &law);
 let expected = output.unwrap();
 assert_eq!(actual, expected);
 let pixels: [u8; 8] = serde_json::from_value(law["pixels"].clone()).unwrap();
 assert_eq!(render(&[actual])[0], pixels);
 let (retired, pages) = original.into_retirement();
 close(retired);
 close(pages.unwrap());
 assert_eq!(std::sync::Arc::strong_count(&image), 1);
 close(semio_framework_pixels::retirement::PagedRasterLease(image));
}

#[test]
fn pdf_xref_split_denial_and_cancel_never_publish() {
 let image=semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width:1,height:1,pixels:vec![255,0,0,255]});
 let nodes=(0..48).map(|index|DocumentSceneNode{source_path:vec![index],locked_ancestors:0,id:index.to_string(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Image{asset:"red".into(),width:1.0,height:1.0,crop:None}}).collect();
 let mut job=PdfWriteJob::new(DocumentScenePlan{nodes,assets:vec![RasterSceneAsset{picture:None,id:"red".into(),image:image.clone()}]},PdfWriteLimits{max_output_bytes:1<<20,..limits()});
 let stock=RetainedCloneGrant{maximum_items:1<<17,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:256};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(31),Generation(1),stock,||Some(0),u64::MAX,1<<24);
 let mut reached=false;
 for _ in 0..100000 {
  caller.bare_turn(stock,|cx|cx.with_original_work_loan(1,u64::MAX,|cx|{job.advance_original(cx).unwrap();Ok(())})).unwrap();
  if job.phase==51 && job.xref_record_at>0 {reached=true;break;}
 }
 assert!(reached);let before=(job.object,job.xref_record_at,job.owners.output.length,job.work);
 caller.bare_turn(RetainedCloneGrant{maximum_copy_bytes:0,..stock},|cx|{let progress=cx.retained_progress();let result=job.advance_original(cx).unwrap();assert_eq!((job.object,job.xref_record_at,job.owners.output.length,job.work),before);assert_eq!(cx.retained_progress(),progress);assert!(!result.done);Ok(())}).unwrap();
 job.cancel();assert!(job.result().is_err());let(retired,output)=job.into_retirement();assert!(output.is_none());close(retired);caller.retire_exact();assert_eq!(std::sync::Arc::strong_count(&image),1);close(semio_framework_pixels::retirement::PagedRasterLease(image));
}

#[test]
fn pdf_paged_image_spans_preserve_wire() {
 let fixture:Value=serde_json::from_str(include_str!("paged-raster-span.json")).unwrap();
 let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
 let rgba:Vec<u8>=serde_json::from_value(fixture["rgba"].clone()).unwrap();let pixels=rgba.repeat(width as usize * height as usize);
 let image=semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width,height,pixels});
 let plan=DocumentScenePlan{assets:vec![RasterSceneAsset{picture:None,id:"image".into(),image:image.clone()}],nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"layer".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Image{asset:"image".into(),width:width as f64,height:height as f64,crop:None}}]};
 let mut job=PdfWriteJob::new(plan,limits());for _ in 0..10000{if job.phase==33 {break}job.advance(1).unwrap();}assert_eq!(job.phase,33);
 let output=finish(&mut job,4096);assert!(output.windows(width as usize * 3).any(|window|window.chunks_exact(3).all(|p|p==&rgba[..3])));assert!(output.windows(width as usize).any(|window|window.iter().all(|v|*v==rgba[3])));
 let(retired,pages)=job.into_retirement();close(retired);close(pages.unwrap());close(semio_framework_pixels::retirement::PagedRasterLease(image));
}

#[test]
fn pdf_write_stroke_operators_follow_the_shared_vectors() {
 let rows: Vec<Value> = serde_json::from_str(fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/✒️stroke-operators/🔣️.json")).unwrap();
 for row in rows {
  let stroke: semio_s_artifact_draw_drawing_model::StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
  let segments = vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to: [0.0, 0.5] }, semio_s_artifact_draw_drawing_model::PathSegment::Line { to: [2.0, 0.5] }];
  let content = semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent::Path { segments, fill_rule: semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero, fill: None, stroke: Some(stroke) };
  let node = semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: "line".into(), groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content };
  let mut job = PdfWriteJob::new(semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, limits());
  let output = finish(&mut job, 4096);
  let expected = row["pdf"].as_str().unwrap().as_bytes();
  assert!(output.windows(expected.len()).any(|window| window == expected), "{}", row["name"]);
  let (retired, pages) = job.into_retirement();
  close(retired);
  close(pages.unwrap());
 }
}

/// 🧫️ Paints, masks, clips and group compositing of the shared fixture, sampled by PDFium at one pixel per unit.
#[test]
fn pdf_write_paints_masks_and_native_effects_match_pdfium() {
 use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect, DrawingSceneGroup, DrawingSceneShadow};
 let law: Value = serde_json::from_str(include_str!("🧫️fixtures/🖼️paints-masks-effects.json")).unwrap();
 let view: [f64; 4] = serde_json::from_value(law["viewBox"].clone()).unwrap();
 let tolerance = law["channelTolerance"].as_u64().unwrap() as u8;
 let number = |value: &Value| value.as_f64().unwrap();
 let limits = law["limits"].as_array().unwrap();
 for row in law["cases"].as_array().unwrap() {
  let name = row["name"].as_str().unwrap();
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
  let plan = DocumentScenePlan { assets: images.iter().map(|(id, image)| RasterSceneAsset {picture:None, id: id.clone(), image: image.clone() }).collect(), nodes };
  for limit in limits.iter().filter(|limit| limit["case"] == row["name"]) {
   let mut refused = PdfWriteJob::new(plan.clone(), PdfWriteLimits { view_box: view, max_output_bytes: limit["maxOutputBytes"].as_u64().unwrap() as usize, max_work: 1000000000 });
   let reason = loop { match refused.advance(4096) { Ok(progress) => assert!(!progress.done, "{name}: limit admitted"), Err(error) => break error } };
   assert_eq!(reason, limit["reason"].as_str().unwrap(), "{name}");
   let (retired, pages) = refused.into_retirement();
   assert!(pages.is_none());
   close(retired);
  }
  let mut job = PdfWriteJob::new(plan, PdfWriteLimits { view_box: view, max_output_bytes: 1 << 22, max_work: 1000000000 });
  let bytes = finish(&mut job, 4096);
  let text = String::from_utf8_lossy(&bytes);
  for wanted in row["contains"].as_array().unwrap() { assert!(bytes.windows(wanted.as_str().unwrap().len()).any(|window| window == wanted.as_str().unwrap().as_bytes()), "{name}: {wanted}"); }
  for absent in row["absent"].as_array().unwrap() { assert!(!text.contains(absent.as_str().unwrap()), "{name}: {absent}"); }
  for (token, count) in row["counts"].as_object().unwrap() { assert_eq!(text.matches(token.as_str()).count() as u64, count.as_u64().unwrap(), "{name}: {token}"); }
  let (width, height) = (view[2] as usize, view[3] as usize);
  let pixels = render_page(&bytes, width, height);
  for sample in row["samples"].as_array().unwrap() {
   let [x, y]: [usize; 2] = serde_json::from_value(sample["at"].clone()).unwrap();
   let expected: [u8; 3] = serde_json::from_value(sample["rgb"].clone()).unwrap();
   for channel in 0..3 {
    let actual = pixels[(y * width + x) * 4 + channel];
    assert!(actual.abs_diff(expected[channel]) <= tolerance, "{name} ({x},{y}) {channel}: {actual} != {}", expected[channel]);
   }
  }
  let (retired, pages) = job.into_retirement();
  close(retired);
  close(pages.unwrap());
  for (_, image) in images { close(semio_framework_pixels::retirement::PagedRasterLease(image)); }
 }
}
fn render_page(document: &[u8], width: usize, height: usize) -> Vec<u8> {
 let mut process = std::process::Command::new("repo")
  .args(["tools", "exec", "--light", "uv", "--", "run", "--quiet", "--isolated", "--no-project", "--no-build", "--with", "pypdfium2==5.15.2", "python", "-I", "-c", include_str!("🔮️oracle/🐍️.py")])
  .args([width.to_string(), height.to_string()])
  .stdin(std::process::Stdio::piped())
  .stdout(std::process::Stdio::piped())
  .stderr(std::process::Stdio::piped())
  .spawn()
  .expect("repo-provisioned PDFium oracle");
 let mut input = process.stdin.take().unwrap();
 input.write_all(&u32::try_from(document.len()).unwrap().to_be_bytes()).unwrap();
 input.write_all(document).unwrap();
 drop(input);
 let output = process.wait_with_output().unwrap();
 assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
 assert_eq!(output.stdout.len(), width * height * 4);
 output.stdout
}

#[test]
fn pdf_write_conic_covers_the_radius_corrected_arc() {
 let law: Value = serde_json::from_str(include_str!("../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/corrected-arc-conic.json")).unwrap();
 let content = DocumentSceneContent::Path {
  segments: serde_json::from_value(law["segments"].clone()).unwrap(),
  fill_rule: Default::default(), fill: Some(serde_json::from_value(law["fill"].clone()).unwrap()), stroke: None,
 };
 let node = DocumentSceneNode {
  source_path: vec![0], locked_ancestors: 0, id: "conic".into(), groups: Vec::new(),
  transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content,
 };
 let mut budget = limits();
 budget.view_box = serde_json::from_value(law["viewBox"].clone()).unwrap();
 let mut job = PdfWriteJob::new(DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, budget);
 let output = finish(&mut job, 1);
 let radius = 2.0 * law["explicitRadii"][0].as_f64().unwrap();
 let expected = format!("/Decode [-{radius} {radius} -{radius} {radius} 0 1 0 1 0 1]");
 assert!(output.windows(expected.len()).any(|bytes| bytes == expected.as_bytes()));
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
}

#[test]
fn pdf_write_effect_retains_the_radius_corrected_arc() {
 let law: Value = serde_json::from_str(include_str!("../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/corrected-arc-conic.json")).unwrap();
 let blur = DrawingSceneEffect { blur: 1.0, shadow: None };
 assert_pdf_effect_exports_raster(&law, &[blur]);
 let mut law: Value = serde_json::from_str(include_str!("../🎟️work/🧪️tests/nested-shadow-crop.json")).unwrap();
 let inner = &law["inner"];
 let parameters = &inner["shadow"];
 let shadow = DrawingSceneEffect {
  blur: inner["blur"].as_f64().unwrap(),
  shadow: Some(DrawingSceneShadow {
   dx: parameters["dx"].as_f64().unwrap(),
   dy: parameters["dy"].as_f64().unwrap(),
   blur: parameters["blur"].as_f64().unwrap(),
   color: serde_json::from_value(parameters["color"].clone()).unwrap(),
  }),
 };
 assert_pdf_effect_exports_raster(&law, &[blur, shadow]);
 law["viewBox"] = law["widerViewBox"].clone();
 let output = assert_pdf_effect_exports_raster(&law, &[blur, shadow]);
 let [width, height]: [u32; 2] = serde_json::from_value(law["effectImage"].clone()).unwrap();
 let expected = format!("/Subtype /Image /Width {width} /Height {height}");
 assert!(output.windows(expected.len()).any(|bytes| bytes == expected.as_bytes()));
}

#[test]
fn pdf_write_thin_effect_respects_the_image_side_limit() {
 let law: Value = serde_json::from_str(include_str!("../../../../../../🎟️work/📐️scope-geometry/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let thin = &law["effectRaster"]["thin"];
 let [_, _, width, height]: [f64; 4] = serde_json::from_value(thin["page"].clone()).unwrap();
 let input = serde_json::json!({"viewBox": thin["page"], "segments": [
  {"kind":"move","to":[0.0,0.0]}, {"kind":"line","to":[width,0.0]},
  {"kind":"line","to":[width,height]}, {"kind":"line","to":[0.0,height]}, {"kind":"close"}
 ]});
 let output = assert_pdf_effect_exports_raster(&input, &[DrawingSceneEffect { blur: 0.1, shadow: None }]);
 let body = String::from_utf8_lossy(&output);
 let width_in_pixels: u64 = body.split("/Subtype /Image /Width ").nth(1).unwrap().split_ascii_whitespace().next().unwrap().parse().unwrap();
 assert!(width_in_pixels > width as u64 && width_in_pixels <= thin["maxSide"].as_u64().unwrap());
}

fn assert_pdf_effect_exports_raster(law: &Value, effects: &[DrawingSceneEffect]) -> Vec<u8> {
 let content = DocumentSceneContent::Path {
  segments: serde_json::from_value(law["segments"].clone()).unwrap(),
  fill_rule: Default::default(), fill: Some(FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] }), stroke: None,
 };
 let groups = effects.iter().copied().enumerate().map(|(index, effect)| semio_s_artifact_draw_drawing_model::DrawingSceneGroup {
  id: index.to_string(), opacity: 1.0, blend_mode: "normal".into(), effect: Some(effect),
 }).collect();
 let node = DocumentSceneNode {
  source_path: vec![0], locked_ancestors: 0, id: "blurred".into(), groups,
  transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content,
 };
 let mut budget = limits();
 budget.max_output_bytes = 1 << 20;
 budget.view_box = serde_json::from_value(law["viewBox"].clone()).unwrap();
 let mut job = PdfWriteJob::new(DocumentScenePlan { assets: Vec::new(), nodes: vec![node] }, budget);
 let output = finish(&mut job, 1);
 let image = b"/Subtype /Image";
 assert!(output.windows(image.len()).any(|bytes| bytes == image));
 let (retired, pages) = job.into_retirement();
 close(retired);
 close(pages.unwrap());
 output
}

#[test]
fn pdf_write_inactive_matte_preserves_empty_clip() {
 let law: Value = serde_json::from_str(include_str!("../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/inactive-matte.json")).unwrap();
 let conic: Value = serde_json::from_str(include_str!("../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/corrected-arc-conic.json")).unwrap();
 let layer = |id: &str, mask: bool, visible: bool, opacity: f64| {
  let ordinary = semio_s_artifact_draw_drawing_model::DrawingSceneGroup {
   id: "painted".into(), opacity: 1.0, blend_mode: "normal".into(), effect: None,
  };
  let mut groups = vec![ordinary];
  if mask {
   groups.push(semio_s_artifact_draw_drawing_model::DrawingSceneGroup {
    id: "painted#mask".into(), opacity: 1.0, blend_mode: "maskAlpha".into(), effect: None,
   });
  }
  let color = if mask { [1.0; 4] } else { [1.0, 0.0, 0.0, 1.0] };
  DocumentSceneNode {
   source_path: vec![usize::from(mask)], locked_ancestors: 0, id: id.into(), groups,
   transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity, blend_mode: "normal".into(), visible,
   content: DocumentSceneContent::Path {
    segments: serde_json::from_value(law["segments"].clone()).unwrap(),
    fill_rule: Default::default(), fill: Some(FillStyle::Solid { color }), stroke: None,
   },
  }
 };
 for row in law["cases"].as_array().unwrap() {
  let active = row["extraVisible"].as_bool().unwrap_or_default();
  let mut nodes = vec![layer("painted",false,true,1.0), layer("matte",true,row["visible"].as_bool().unwrap(),row["opacity"].as_f64().unwrap())];
  if active {
   nodes.push(layer("active",true,true,1.0));
  } else if let DocumentSceneContent::Path { fill, .. } = &mut nodes[0].content {
   *fill = Some(serde_json::from_value(conic["fill"].clone()).unwrap());
  }
  let mut budget = limits();
  if !active { budget.max_output_bytes = 4096; }
  budget.view_box = serde_json::from_value(law["viewBox"].clone()).unwrap();
  let mut job = PdfWriteJob::new(DocumentScenePlan { assets: Vec::new(), nodes }, budget);
  let output = finish(&mut job, 1);
  let clip = b"0 0 0 0 re W n";
  assert_eq!(output.windows(clip.len()).any(|bytes| bytes == clip), active, "{}", row["name"]);
  let outline = b"8 8 l";
  let outline_count = output.windows(outline.len()).filter(|bytes| *bytes == outline).count();
  assert_eq!(outline_count, 2 * usize::from(active), "{}", row["name"]);
  let (retired, pages) = job.into_retirement();
  close(retired);
  close(pages.unwrap());
 }
}

#[test]
fn pdf_pattern_fill_and_stroke_keep_independent_opacity_and_image_mask(){
 let law:Value=serde_json::from_str(include_str!("../../../../../../../🧪️tests/🧫️fixtures/🧱️pattern-opacity/🔣️.json")).unwrap();let node=&law["scene"]["nodes"][0];let body=&node["content"];
 let content=DocumentSceneContent::Path{segments:serde_json::from_value(body["segments"].clone()).unwrap(),fill_rule:Default::default(),fill:serde_json::from_value(body["fill"].clone()).unwrap(),stroke:serde_json::from_value(body["stroke"].clone()).unwrap()};
 let image=semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width:2,height:1,pixels:vec![255,0,0,255,0,0,255,128]});let node=DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"path".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content};
 let mut job=PdfWriteJob::new(DocumentScenePlan{assets:vec![RasterSceneAsset{picture:None,id:"tile".into(),image}],nodes:vec![node]},PdfWriteLimits{view_box:[0.0,0.0,32.0,32.0],max_output_bytes:1048576,max_work:1000000000});let bytes=finish(&mut job,4096);let text=String::from_utf8_lossy(&bytes);assert!(text.contains("/ca 0.25 /CA 1 /BM /Normal"));assert!(text.contains("/ca 1 /CA 0.75 /BM /Normal"));assert!(text.contains("/SMask"));let(retired,pages)=job.into_retirement();close(retired);close(pages.unwrap());
}
