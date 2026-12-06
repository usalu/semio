//! 🖊️ Defining stroke-union phase custody and single-pass region exactness remain private to the real scene owner.
use super::*;
use semio_framework_test_fixtures::fixture_text;
#[path="../🧫️fixtures/🦀️.rs"]
mod paint_input;
use paint_input::input;
#[path="../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod funding;
funding::physical_close!(PaintedPreparationRetirement,funding::PhysicalClose);
use semio_framework_value_testing_allocator as _;
#[path="🔮️reference/🦀️.rs"]
mod reference;
use reference::{contour_area,Contours,IOverlay,ReferenceRegion};
fn sources()->serde_json::Value{serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎯️picking/🎨️paint/🔣️.json")).unwrap()}
fn test_work()->funding::Wallet{let value:serde_json::Value=serde_json::from_str(include_str!("../../../🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&value["stock"];funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize,maximum_release_bytes:v["release"].as_u64().unwrap()as usize,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}
fn big_work()->funding::Wallet{funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:1<<28,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<31,maximum_release_bytes:1<<31,maximum_depth:256},50_000_000)}
fn owned(child:&StrokeCanonicalJob)->(usize,usize,usize,usize,usize,usize,bool,bool){(child.source.len(),child.operands.len(),child.owned_operands.len(),child.region.contours.len(),child.segments.len(),child.pending_points.len(),child.child.is_some(),child.child_retirement.is_some())}
#[test]
fn prepared_regions_stroke_cancel_actual_union_sources_frontiers_and_partial_output_in_every_phase(){
 let source=&sources()[6];let segments:Vec<semio_s_artifact_draw_drawing_model::PathSegment>=serde_json::from_value(source["segments"].clone()).unwrap();let phases:Vec<String>=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🧹️retirement/🖊️stroke/🔣️.json")).unwrap();
 for phase in phases{for grant in [1,7,4096]{let mut wallet=test_work();let mut job=PaintedPathPrepareJob::new(input(source));let mut reached=false;for _ in 0..2000000{if job.stroke_canonical.as_ref().is_some_and(|child|child.phase==phase){reached=true;break;}wallet.turn_effect(1,|work,effect|job.advance(1,|at|segments.get(at).cloned(),work,effect)).unwrap();}assert!(reached,"{phase}");let child=job.stroke_canonical.as_ref().unwrap();let owners=owned(child);job.cancel();let child=job.stroke_canonical.as_ref().unwrap();assert_eq!(owners,owned(child));let(close,output)=job.into_retirement();let mut close=funding::Funded::from_parts(close,wallet);assert!(output.is_none());let mut work=0;while !close.terminal_is_empty(){let p=close.close_turn(grant).unwrap();assert!(p.work>work&&p.work-work<=grant as u64);work=p.work;}assert!(close.owner.original().is_none());close.finish_closed();}}
}
/// 📏️ Relative area agreement of the reference, which snaps every coordinate to its fixed-point grid.
const REFERENCE_GRID:f64=1e-6;
/// ⏱️ Stroke work ceiling of the ellipse: the primitive single pass cost 2 093 325 units; the direct outline measured 649 312 (one boolean pass over 3 072 ring points, about 211 units per point).
const BUDGET:u64=700_000;
fn cases()->serde_json::Value{serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🖊️stroke/🔣️.json")).unwrap()}
struct Measured{regions:funding::Funded<PaintedPathRegions>,rings:Contours,primitives:Contours,direct:usize,fallback:usize,stroke_work:u64,total_work:u64}
fn style(row:&serde_json::Value)->StrokeGeometryStyle{let stroke=input(row).stroke.unwrap();StrokeGeometryStyle{width:stroke.width,cap:match stroke.cap{StrokeCap::Butt=>StrokeGeometryCap::Butt,StrokeCap::Round=>StrokeGeometryCap::Round,StrokeCap::Square=>StrokeGeometryCap::Square},join:match stroke.join{StrokeJoin::Miter=>StrokeGeometryJoin::Miter,StrokeJoin::Round=>StrokeGeometryJoin::Round,StrokeJoin::Bevel=>StrokeGeometryJoin::Bevel},miter_limit:4.0,dash:stroke.dash,dash_offset:0.0}}
fn outline(job:StrokeOutlineJob)->(Contours,usize,usize){let mut job=job;let mut wallet=big_work();for _ in 0..50_000_000u64{if wallet.turn_effect(4096,|work,effect|job.advance(4096,work,effect)).unwrap().done{break;}}let counts=(job.direct_vertices(),job.fallback_vertices());let(close,output)=job.into_retirement();wallet.close_owned(close);(output.unwrap(),counts.0,counts.1)}
fn single_pass(primitives:&Contours)->u64{let mut wallet=big_work();let mut job=StrokeCanonicalJob::new(primitives.clone(),1e-12,1_000_000_000);let mut cpu=0;for _ in 0..200_000_000u64{let done=wallet.turn_effect(1,|work,effect|job.advance(work,effect)).unwrap();cpu+=job.last_turn_work;if done{break;}}let(close,output)=job.into_retirement();wallet.close_owned(close);drop(output);cpu}
fn measure(row:&serde_json::Value,grant:usize)->Measured{
 let segments:Vec<semio_s_artifact_draw_drawing_model::PathSegment>=serde_json::from_value(row["segments"].clone()).unwrap();let mut wallet=big_work();let mut job=PaintedPathPrepareJob::new(input(row));let(mut rings,mut source,mut stroke_work,mut total_work)=(Vec::new(),None,0,0);
 for _ in 0..50_000_000u64{if source.is_none()&&job.outline.is_some(){source=Some(StrokeOutlineInput{contours:job.flat.iter().map(|c|StrokeContour{points:c.points.clone(),closed:c.closed}).collect(),transform:job.input.transform,tolerance:job.input.flatness,style:style(row)});}if rings.is_empty(){if let Some(child)=job.stroke_canonical.as_ref().filter(|child|child.phase=="operand"){rings=child.source.clone();}}let in_stroke=job.phase=="strokeCanonical";let p=wallet.turn_effect(grant,|work,effect|job.advance(grant,|at|segments.get(at).cloned(),work,effect)).unwrap();total_work+=job.last_turn_work();if in_stroke{stroke_work+=job.last_turn_work();}if p.done{break;}}
 let(close,output)=job.into_retirement();wallet.close_owned(close);let source=source.unwrap();let(primitives,..)=outline(StrokeOutlineJob::reference(source.clone()));let(direct_rings,direct,fallback)=outline(StrokeOutlineJob::new(source));assert_eq!(direct_rings,rings,"{}",row["name"]);
 Measured{regions:funding::Funded::from_parts(output.unwrap(),wallet),rings,primitives,direct,fallback,stroke_work,total_work}
}
#[test]
fn reference_primitives_are_positive_and_direct_rings_never_exceed_their_contour_count(){
 for row in cases().as_array().unwrap(){let measured=measure(row,1);assert!(!measured.primitives.is_empty(),"{}",row["name"]);for primitive in &measured.primitives{assert!(contour_area(primitive)>0.0,"{}",row["name"]);}assert!(!measured.rings.is_empty()&&measured.rings.len()<=measured.primitives.len(),"{}: {} rings for {} primitives",row["name"],measured.rings.len(),measured.primitives.len());for ring in &measured.rings{assert!(ring.len()>=3,"{}",row["name"]);}measured.regions.finish();}
}
#[test]
fn stroke_region_equals_reference_buffer_and_primitive_union_by_area_and_symmetric_difference(){
 let reference=IOverlay;
 for row in cases().as_array().unwrap(){let name=row["name"].as_str().unwrap();let expected=&row["expected"];let area=expected["area"].as_f64().unwrap();let tolerance=expected["relativeTolerance"].as_f64().unwrap();let measured=measure(row,1);let ours:Contours=measured.regions.stroke.clone();
  let signed:f64=ours.iter().map(|contour|contour_area(contour)).sum();assert!((signed-area).abs()<=area*tolerance,"{name}: signed {signed} expected {area}");
  let union=reference.union_area(&ours);assert!((union-area).abs()<=area*tolerance,"{name}: union {union} expected {area}");
  let rings=reference.union_area(&measured.rings);assert!((rings-signed).abs()<=area*REFERENCE_GRID,"{name}: direct rings {rings} ours {signed}");
  let primitives=reference.union_area(&measured.primitives);assert!((primitives-signed).abs()<=area*REFERENCE_GRID,"{name}: primitives {primitives} ours {signed}");
  let difference=reference.symmetric_difference_area(&ours,&measured.primitives);assert!(difference<=area*REFERENCE_GRID,"{name}: symmetric difference {difference}");
  let ring_difference=reference.symmetric_difference_area(&measured.rings,&measured.primitives);assert!(ring_difference<=area*REFERENCE_GRID,"{name}: raw ring symmetric difference {ring_difference}");
  for grant in [7,4096]{let again=measure(row,grant);assert_eq!(again.regions.stroke,ours,"{name} grant {grant}");again.regions.finish();}
  measured.regions.finish();}
}
#[test]
fn smooth_runs_join_directly_and_folded_inner_sides_fall_back_to_the_exact_decomposition(){
 let rows=cases();let rows=rows.as_array().unwrap();let by=|name:&str|rows.iter().find(|row|row["name"]==name).unwrap();
 for name in ["ellipse-round-round","rectangle-closed-miter","rectangle-closed-round","polyline-miter-butt"]{let row=by(name);let measured=measure(row,4096);let fallback=measured.fallback;let direct=measured.direct;measured.regions.finish();assert_eq!(fallback,0,"{name}");assert!(direct>0,"{name}");}
 for name in ["ellipse64-thick-tight-round","polygon24-short-segments-round","polygon24-short-segments-miter","hairpin-round-round","zigzag-short-round","spike-thick-round","retraced-round-join"]{let row=by(name);let measured=measure(row,4096);let fallback=measured.fallback;measured.regions.finish();assert!(fallback>0,"{name}");}
}
#[test]
fn stroke_union_of_the_ellipse_is_one_boolean_pass_within_the_work_budget(){
 let rows=cases();let row=&rows[0];let measured=measure(row,1);assert_eq!(row["name"],"ellipse-round-round");assert!(measured.primitives.len()>=2048);assert!(measured.rings.len()<=2);eprintln!("ellipse stroke work {} total work {}",measured.stroke_work,measured.total_work);assert!(measured.stroke_work<=BUDGET,"{}",measured.stroke_work);measured.regions.finish();
}
#[test]
fn work_counts_of_the_direct_outline_versus_the_primitive_single_pass(){
 for row in cases().as_array().unwrap(){let measured=measure(row,1);let single=single_pass(&measured.primitives);let points:usize=measured.rings.iter().map(Vec::len).sum();let primitive_points:usize=measured.primitives.iter().map(Vec::len).sum();
  eprintln!("WORK {} rings={} ring_points={} primitives={} primitive_points={} direct_vertices={} fallback_vertices={} single_pass={} direct_pass={}",row["name"].as_str().unwrap(),measured.rings.len(),points,measured.primitives.len(),primitive_points,measured.direct,measured.fallback,single,measured.stroke_work);measured.regions.finish();}
}
