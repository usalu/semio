//! 🧪️ Actual encoded source fixtures, shared owners, private publication and every cancellation phase.
use semio_s_artifact_draw_drawing_scene::preparation::testkit::{scene_wallet as wallet, Wallet};
#[allow(unused_imports)] use {semio_s_artifact_draw_drawing_scene::{booleans::*,identity::*,preparation::*,raster::*,retirement::*,text::*,trace::*,view::*},semio_s_artifact_draw_drawing_scene_paint::{*,picking::*,placement::*}};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::preparation::{DocumentScenePlan, DocumentSceneContent, DocumentSceneError};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::PathSegment as DrawingSegment;
use semio_framework_pixels::PagedRaster;
#[allow(unused_imports)] use std::sync::Arc;
#[allow(unused_imports)] use semio_framework_value::retirement::{RetireOwned,RetirementCursor,arc_custody::SharedControlledRetirement};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::trace::*;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneJob, DocumentSceneLimits};
use crate::preparation::tests::{close_plan, close_raster};
use std::collections::BTreeSet;
use serde_json::Value;
fn trace_until_error(job: &mut DocumentTraceJob, bank: &mut Wallet) -> DocumentSceneError {
    for _ in 0..2_000_000 {
        match bank.turn_effect(4096, |work, effect| job.advance(4096, work, effect)) {
            Err(error) => return error,
            Ok(progress) => assert!(!progress.done, "Trace unexpectedly published a result"),
        }
    }
    panic!("Trace did not reach the expected refusal");
}
fn close_trace(job: DocumentTraceJob, bank: &mut Wallet) {
    let (retirement, input, output) = job.into_retirement();
    bank.close_owned(retirement);
    bank.close_owned(input);
    bank.close_owned(output);
}
fn rows()->Vec<Value>{serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🔣️.json")).unwrap()}
fn limits(v:&Value)->DocumentTraceLimits{DocumentTraceLimits{max_pixels:v["maxPixels"].as_u64().unwrap()as usize,max_admitted_pixels:v["maxAdmittedPixels"].as_u64().unwrap()as usize,max_source_bytes:v["maxSourceBytes"].as_u64().unwrap()as usize,max_edges:v["maxEdges"].as_u64().unwrap()as usize,max_segments:v["maxSegments"].as_u64().unwrap()as usize,max_retained_segments:v["maxRetainedSegments"].as_u64().unwrap()as usize,max_work:v["maxWork"].as_u64().unwrap()}}
fn input(row:&Value)->DocumentTraceInput{let document:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let v=&row["preparation"];let mut job=DocumentSceneJob::new(&document,DocumentSceneLimits{max_nodes:v["maxNodes"].as_u64().unwrap()as usize,max_depth:v["maxDepth"].as_u64().unwrap()as usize,max_segments:v["maxSegments"].as_u64().unwrap()as usize,max_references:v["maxReferences"].as_u64().unwrap()as usize,max_source_bytes:v["maxSourceBytes"].as_u64().unwrap()as usize,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole}).unwrap();let mut job_bank=wallet();while !job_bank.turn_effect(4096,|ledger,effect|job.advance(4096,ledger,effect)).unwrap().done{}let plan=job.result().unwrap();let(retirement,_)=job.into_retirement();job_bank.close_owned(retirement);DocumentTraceInput{plan,limits:limits(&row["limits"])}}
fn finish(input:DocumentTraceInput,grant:usize)->(DocumentScenePlan,DocumentTraceProgress){let mut job=DocumentTraceJob::new(input);let mut job_bank=wallet();assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));let mut work=0;loop{let p=job_bank.turn_effect(grant,|ledger,effect|job.advance(grant,ledger,effect)).unwrap();assert!(p.work-work<=grant as u64);work=p.work;if p.done{let(mut close,input,output)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(close,1);close_plan(input);return(output.unwrap(),p);}assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));}}
fn rings(segments:&[DrawingSegment])->Vec<Vec<[f64;2]>>{let mut rings=Vec::new();for s in segments{match s{DrawingSegment::Move{to}=>rings.push(vec![*to]),DrawingSegment::Line{to}=>rings.last_mut().unwrap().push(*to),DrawingSegment::Close=>{},_=>panic!("Unexpected trace curve")}}rings}
fn area(segments:&[DrawingSegment])->f64{rings(segments).into_iter().map(|r|{let mut sum=0.0;for i in 0..r.len(){let(a,b)=(r[i],r[(i+1)%r.len()]);sum+=(a[0]*b[1]-b[0]*a[1])/2.0;}sum}).sum::<f64>().abs()}
fn foreground(segments:&[DrawingSegment],width:usize,height:usize)->Vec<u8>{let rings=rings(segments);(0..width*height).map(|at|{let(x,y)=((at%width)as f64+0.5,(at/width)as f64+0.5);let mut winding=0;for r in &rings{for i in 0..r.len(){let(a,b)=(r[i],r[(i+1)%r.len()]);let cross=(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);if a[1]<=y&&b[1]>y&&cross>0.0{winding+=1;}else if a[1]>y&&b[1]<=y&&cross<0.0{winding-=1;}}}u8::from(winding!=0)}).collect()}
#[test]
fn painted_scenes_actual_image_trace_documents_keep_native_coordinates_and_shared_sources(){
 for row in rows(){let value=input(&row);let mut previous=None;for grant in [1,7,4096]{let(plan,p)=finish(value.clone(),grant);assert_eq!(p.admitted_images,row["expected"]["admittedImages"].as_u64().unwrap()as usize);assert_eq!(p.pixels,row["expected"]["pixels"].as_u64().unwrap()as usize);for expected in row["expected"]["traces"].as_array().unwrap(){let id=expected["id"].as_str().unwrap();let node=plan.nodes.iter().find(|n|n.id==id).unwrap();let original=value.plan.nodes.iter().find(|n|n.id==id).unwrap();assert_eq!(node.transform,original.transform);assert_eq!(node.visible,original.visible);assert_eq!(node.opacity,original.opacity);assert_eq!(node.blend_mode,original.blend_mode);assert_eq!(format!("{:?}",node.groups),format!("{:?}",original.groups));
   let DocumentSceneContent::Path{segments,fill_rule,fill,stroke}=&node.content else{panic!("Unresolved trace")};let DocumentSceneContent::Trace{fill_rule:before_rule,fill:before_fill,stroke:before_stroke,..}=&original.content else{panic!("Expected trace input")};assert_eq!(fill_rule,before_rule);assert_eq!(format!("{fill:?}"),format!("{before_fill:?}"));assert_eq!(format!("{stroke:?}"),format!("{before_stroke:?}"));
   assert_eq!(area(segments),expected["area"].as_f64().unwrap());assert_eq!(rings(segments).len(),expected["contours"].as_u64().unwrap()as usize);assert_eq!(foreground(segments,row["source"]["width"].as_u64().unwrap()as usize,row["source"]["height"].as_u64().unwrap()as usize),expected["foreground"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect::<Vec<_>>());
  }let actual=format!("{plan:?}");if let Some(before)=previous{assert_eq!(actual,before);}previous=Some(actual);}}
}
#[test]
fn painted_scenes_trace_source_params_and_resource_failures_are_private(){
 let source=input(&rows()[0]);for kind in 0..4{let mut v=source.clone();match kind{0=>v.limits.max_work=0,1=>v.limits.max_pixels=0,2=>v.limits.max_admitted_pixels=0,_=>v.limits.max_retained_segments=0}assert!(DocumentTraceJob::validate_limits(v.limits).is_err());}
 for kind in 0..13{let mut v=source.clone();match kind{0=>{let DocumentSceneContent::Trace{source,..}=&mut v.plan.nodes[0].content else{panic!()};*source="absent".into()},1=>v.plan.assets.push(v.plan.assets[0].clone()),2=>v.plan.assets[0].image=Arc::new(PagedRaster{width:0,height:1,..Default::default()}),3=>v.plan.assets[0].image=Arc::new(PagedRaster{width:1,height:1,..Default::default()}),4=>{let DocumentSceneContent::Trace{threshold,..}=&mut v.plan.nodes[0].content else{panic!()};*threshold=f64::NAN},5=>{let DocumentSceneContent::Trace{simplify_epsilon,..}=&mut v.plan.nodes[0].content else{panic!()};*simplify_epsilon=8193.0},6=>v.limits.max_pixels=8,7=>v.limits.max_admitted_pixels=8,8=>v.limits.max_source_bytes=1,9=>v.limits.max_edges=1,10=>v.limits.max_segments=1,11=>v.limits.max_retained_segments=1,_=>v.limits.max_work=1}
  let mut job=DocumentTraceJob::new(v);let mut job_bank=wallet();let error=trace_until_error(&mut job,&mut job_bank);assert_eq!(job.result().unwrap_err(),error);assert_eq!(job_bank.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)).unwrap_err(),error);close_trace(job,&mut job_bank);}
 let mut job=DocumentTraceJob::new(source);
 let mut job_bank=wallet();
 assert!(job_bank.turn_effect(1, |work, effect| job.advance(0, work, effect)).is_err());
 close_trace(job,&mut job_bank);
}
#[test]
fn painted_scenes_trace_aggregate_resources_charge_shared_sources_once(){
 let source=input(&rows()[4]);let mut exact=source.clone();exact.limits.max_source_bytes=source.plan.assets[0].image.samples.len()*4;exact.limits.max_admitted_pixels=9;assert_eq!(finish(exact,7).0.nodes.len(),2);
 for pixels in [false,true]{let mut v=source.clone();let mut a=v.plan.assets[0].clone();a.id="second".into();v.plan.assets.push(a);let DocumentSceneContent::Trace{source,..}=&mut v.plan.nodes[1].content else{panic!()};*source="second".into();if pixels{v.limits.max_admitted_pixels=17}else{v.limits.max_source_bytes=v.plan.assets[0].image.samples.len()*4*2-1}let mut job=DocumentTraceJob::new(v);let mut job_bank=wallet();let _=trace_until_error(&mut job,&mut job_bank);assert!(job.result().is_err());close_trace(job,&mut job_bank);}
}
#[test]
fn painted_scenes_trace_brightness_advances_in_spans(){
 let mut source=input(&rows()[0]);let side=64u32;let samples=semio_framework_value_persistent::list::PagedList::try_from_iter((0..side*side).map(|at|[(at%256) as u8,0,0,255])).unwrap();
 source.plan.assets[0].image=Arc::new(PagedRaster{width:side,height:side,samples});source.limits.max_pixels=1<<20;source.limits.max_admitted_pixels=1<<20;source.limits.max_source_bytes=1<<24;
 let mut job=DocumentTraceJob::new(source);let mut bank=wallet();let mut turns=0;
 for _ in 0..2_000_000{let p=bank.turn_effect(1,|work,effect|job.advance(1,work,effect)).unwrap();if p.phase=="luma"{turns+=1;}if p.phase=="tracing"{break;}}
 assert!(turns<=64,"{turns} turns for {} pixels",side*side);close_trace(job,&mut bank);
}
#[test]
fn painted_scenes_trace_cancellation_and_exact_budgets_keep_owned_output(){
 let source=input(&rows()[0]);let mut probe=DocumentTraceJob::new(source.clone());let mut probe_bank=wallet();let mut seen=BTreeSet::new();let last;loop{let p=probe_bank.turn_effect(1,|ledger,effect|probe.advance(1,ledger,effect)).unwrap();if seen.insert(p.phase){let mut job=DocumentTraceJob::new(source.clone());let mut job_bank=wallet();for _ in 0..2_000_000 {if job_bank.turn_effect(1,|work,effect|job.advance(1,work,effect)).unwrap().phase==p.phase {break;}}job.cancel();assert!(matches!(job.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(job_bank.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)),Err(DocumentSceneError::Cancelled)));close_trace(job,&mut job_bank);}if p.done{last=p;break;}}
 assert_eq!(seen,BTreeSet::from(["assets","indexing","nodes","luma","tracing","publishing","complete"]));let published=probe.result().unwrap().clone();probe.cancel();assert_eq!(published.nodes.len(),1);close_trace(probe,&mut probe_bank);
 let mut exact=source;exact.limits.max_work=last.work;exact.limits.max_admitted_pixels=last.pixels;exact.limits.max_retained_segments=last.segments;exact.limits.max_source_bytes=last.source_bytes;assert_eq!(format!("{:?}",finish(exact,7).0),format!("{published:?}"));
}
fn preparation(v:&Value)->DocumentSceneLimits{DocumentSceneLimits{max_nodes:v["maxNodes"].as_u64().unwrap()as usize,max_depth:v["maxDepth"].as_u64().unwrap()as usize,max_segments:v["maxSegments"].as_u64().unwrap()as usize,max_references:v["maxReferences"].as_u64().unwrap()as usize,max_source_bytes:v["maxSourceBytes"].as_u64().unwrap()as usize,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole}}
fn viewport(v:&Value)->semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneViewport{semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneViewport{width:v["width"].as_u64().unwrap()as u32,height:v["height"].as_u64().unwrap()as u32,origin:[v["origin"][0].as_f64().unwrap(),v["origin"][1].as_f64().unwrap()],tolerance:v["tolerance"].as_f64().unwrap(),max_pixels:v["maxPixels"].as_u64().unwrap()as usize,max_source_bytes:v["maxSourceBytes"].as_u64().unwrap()as usize}}
fn configuration(row:&Value)->semio_s_artifact_draw_drawing_scene::preparation::DocumentAlgorithmLimits{let v=&row["booleans"];semio_s_artifact_draw_drawing_scene::preparation::DocumentAlgorithmLimits{max_work:10000000,trace:limits(&row["limits"]),booleans:semio_s_artifact_draw_drawing_scene::booleans::DocumentBooleanLimits{tolerance:v["tolerance"].as_f64().unwrap(),epsilon:v["epsilon"].as_f64().unwrap(),max_depth:v["maxDepth"].as_u64().unwrap()as usize,max_references:v["maxReferences"].as_u64().unwrap()as usize,max_edges:v["maxEdges"].as_u64().unwrap()as usize,max_parameters:v["maxParameters"].as_u64().unwrap()as usize,max_atomic_edges:v["maxAtomicEdges"].as_u64().unwrap()as usize,max_segments:v["maxSegments"].as_u64().unwrap()as usize,max_retained_segments:v["maxRetainedSegments"].as_u64().unwrap()as usize,max_work:v["maxWork"].as_u64().unwrap()}}}
#[test]
fn painted_scenes_actual_trace_raster_documents_forward_real_source_and_contour_progress(){
 use semio_s_artifact_draw_drawing_scene::preparation::DocumentRasterJob;
 for row in rows(){let doc:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut previous=None;for grant in [1,7,4096]{let mut job=DocumentRasterJob::new(&doc,preparation(&row["preparation"]),viewport(&row["viewport"]),configuration(&row)).unwrap();let mut job_bank=wallet();let(mut work,mut decode,mut trace)=(0,false,false);loop{let p=job_bank.turn_effect(grant,|ledger,effect|job.advance(grant,ledger,effect)).unwrap();assert!(p.work-work<=grant as u64);work=p.work;if p.tracing.is_some_and(|p|p.phase=="luma"){decode=true;assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));}if p.tracing.and_then(|p|p.trace).is_some_and(|p|!p.done){trace=true;assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));}if p.done{break;}}if grant==1{assert!(decode&&trace);}let image=job.result().unwrap();if let Some(before)=previous{assert_eq!(image.pixels,before);}previous=Some(image.pixels);close_raster(job);}}
}
#[test]
fn painted_scenes_whole_trace_document_work_cap_cancels_every_stage_privately(){
 use semio_s_artifact_draw_drawing_scene::preparation::DocumentRasterJob;
 let row=&rows()[0];let doc:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let base=configuration(row);let mut job=DocumentRasterJob::new(&doc,preparation(&row["preparation"]),viewport(&row["viewport"]),base).unwrap();let mut job_bank=wallet();let mut seen=BTreeSet::new();let work;loop{let p=job_bank.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)).unwrap();if seen.insert(p.phase){let mut cancelled=DocumentRasterJob::new(&doc,preparation(&row["preparation"]),viewport(&row["viewport"]),base).unwrap();let mut cancelled_bank=wallet();let reached=(0..2_000_000).any(|_|cancelled_bank.turn_effect(1,|work,effect|cancelled.advance(1,work,effect)).unwrap().phase==p.phase);assert!(reached,"missing trace raster phase {}",p.phase);cancelled.cancel();assert!(matches!(cancelled.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(cancelled_bank.turn_effect(1,|ledger,effect|cancelled.advance(1,ledger,effect)),Err(DocumentSceneError::Cancelled)));close_raster(cancelled);}if p.done{work=p.work;break;}}assert_eq!(seen,BTreeSet::from(["preparing","tracing","text","algorithms","resolving","raster","complete"]));let expected=job.result().unwrap().pixels;close_raster(job);
 let mut config=base;config.max_work=work;let mut exact=DocumentRasterJob::new(&doc,preparation(&row["preparation"]),viewport(&row["viewport"]),config).unwrap();let mut exact_bank=wallet();while !exact_bank.turn_effect(7,|ledger,effect|exact.advance(7,ledger,effect)).unwrap().done{}assert_eq!(exact.result().unwrap().pixels,expected);close_raster(exact);for cap in [1,work-1]{config.max_work=cap;let mut refused=DocumentRasterJob::new(&doc,preparation(&row["preparation"]),viewport(&row["viewport"]),config).unwrap();let mut refused_bank=wallet();let error=loop{match refused_bank.turn_effect(4096,|ledger,effect|refused.advance(4096,ledger,effect)){Err(error)=>break error,Ok(progress)=>assert!(!progress.done)}};assert!(error.to_string().contains("work limit"));assert_eq!(refused.result().unwrap_err(),error);assert_eq!(refused_bank.turn_effect(1,|ledger,effect|refused.advance(1,ledger,effect)).unwrap_err(),error);close_raster(refused);}config.max_work=0;assert!(DocumentRasterJob::new(&doc,preparation(&row["preparation"]),viewport(&row["viewport"]),config).is_err());
}

#[test]
fn document_trace_retirement_composes_actual_kernel_and_private_scene_owners(){

 let fixtures:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🧹️retirement/🔣️.json")).unwrap();
 for sample in fixtures["cases"].as_array().unwrap(){for grant in [1,7,4096]{let row=rows().into_iter().find(|r|r["name"]==*sample.get("source").unwrap_or(&fixtures["source"])).unwrap();let mut source=input(&row);let m=&fixtures["metadata"];for n in &mut source.plan.nodes{n.groups.push(semio_s_artifact_draw_drawing_model::DrawingSceneGroup{id:m["group"]["id"].as_str().unwrap().into(),opacity:m["group"]["opacity"].as_f64().unwrap(),blend_mode:m["group"]["blendMode"].as_str().unwrap().into(),effect:None});}let DocumentSceneContent::Trace{fill,stroke,..}=&mut source.plan.nodes.iter_mut().find(|n|matches!(n.content,DocumentSceneContent::Trace{..})).unwrap().content else{panic!()};*fill=Some(serde_json::from_value(m["fill"].clone()).unwrap());*stroke=Some(serde_json::from_value(m["stroke"].clone()).unwrap());
  if let Some(n)=sample["maxWork"].as_u64(){source.limits.max_work=n;}if let Some(n)=sample["maxRetainedSegments"].as_u64(){source.limits.max_retained_segments=n as usize;}let source_ptr=source.plan.nodes.as_ptr();let shared_source=source.plan.assets[0].image.clone();let mut job=DocumentTraceJob::new(source);let mut job_bank=wallet();let phase=sample["phase"].as_str().unwrap();
  if phase=="failure"{let _=trace_until_error(&mut job,&mut job_bank);}else if phase!="fresh"{if phase!="cancelled"{let mut reached=false;for _ in 0..100000{if job_bank.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)).unwrap().phase==phase&&(sample.get("checkpoint").is_none()||job.tracer_retirement_pending()){reached=true;break;}}assert!(reached);}for _ in 0..sample["offset"].as_u64().unwrap(){job_bank.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)).unwrap();}}
  if phase=="cancelled"{job.cancel();}let published=if phase=="complete"{Some(job.result().unwrap().nodes.as_ptr())}else{None};let(mut close,input,output)=job.into_retirement();if let Some(ptr)=published{assert!(input.nodes.is_empty());assert_eq!(output.as_ref().unwrap().nodes.as_ptr(),ptr);close_plan(output.unwrap());}else{assert!(output.is_none());if phase!="cancelled"{assert_eq!(input.nodes.as_ptr(),source_ptr);}}
  let work=semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(close,grant);assert!(close.terminal_is_empty());assert!(work>=fixtures["minimumWork"].as_u64().unwrap());close_plan(input);assert_eq!(Arc::strong_count(&shared_source),1);
 }}
}
