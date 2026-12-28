import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep";
const parent = `${root}/🦀️.rs`, file = `${root}/📏️line-range/🦀️.rs`, tests = `${root}/🧪️tests/🦀️.rs`;
const manifestPath = "✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml";
const original = readFileSync(parent, "utf8"), oldTests = readFileSync(tests, "utf8"), manifest = readFileSync(manifestPath, "utf8");
const anchor = '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if (original.split(anchor).length !== 2 || manifest.split('brep = ["dep:semio-os-channel"').length !== 2 || manifest.split('[dependencies]\n').length !== 2) throw Error("owner anchors changed");
const next = original.replace(anchor, '#[path = "📏️line-range/🦀️.rs"]\nmod bounded_line_range;\n\n' + anchor);
let nextManifest = manifest.replace('brep = ["dep:semio-os-channel"', 'brep = ["dep:semio-framework-3d-brep-vector", "dep:semio-os-channel"');
nextManifest = nextManifest.replace('[dependencies]\n', '[dependencies]\nsemio-framework-3d-brep-vector = { path = "../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➡️vector/📦️packages/🦀️rust", optional = true }\n');
const source = `//! 📏️ Funded line-only endpoint range for the bounded planar profile.
use super::BrepCurve;
use semio_framework_3d_brep_vector::Pnt3;
use semio_framework_value::{RetainedAllocationEffect,ValueError,ValueRefusalKind};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::{brep_curve_to_native,edge_range};

/// ⛽️ Conservative logical units for one validated line range; measurement remains required.
pub const LINE_RANGE_WORK:u64=128;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported or degenerate BRep line edge")}

/// 📏️ Reuses the native analytic line branch and retains no partial value on denied funding.
pub fn line_range(curve:&BrepCurve,start:&SemioPoint3,end:&SemioPoint3,same_vertex:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(f64,f64)>,ValueError>{
 if effect.remaining_work_units()?<LINE_RANGE_WORK{return Ok(None)}
 if !effect.performed(LINE_RANGE_WORK)?{return Ok(None)}
 let BrepCurve::Line{origin,direction}=curve else{return Err(invalid())};
 let values=[origin.x,origin.y,origin.z,direction.x,direction.y,direction.z,start.x,start.y,start.z,end.x,end.y,end.z];
 let squared=direction.x*direction.x+direction.y*direction.y+direction.z*direction.z;
 if same_vertex||!values.iter().all(|v|v.is_finite())||!squared.is_finite()||squared<=0.0{return Err(invalid())}
 let native=brep_curve_to_native(curve);let point=|v:&SemioPoint3|Pnt3{x:v.x,y:v.y,z:v.z};
 let range=edge_range(&native,point(start),point(end),false);
 if !range.0.is_finite()||!range.1.is_finite()||range.0==range.1{return Err(invalid())}
 Ok(Some(range))
}
`;
const testAddition = `
#[test]
fn bounded_line_range_matches_native_tetrahedron_and_refuses_degeneracy(){
 use super::bounded_line_range::{line_range,LINE_RANGE_WORK};
 use semio_framework_3d_brep_vector::Pnt3;
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::{brep_curve_to_native,edge_range};
 let (_,snapshot)=planar_solid_fixture("vertices");let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};let mut wallet=AuthoringWallet::new(grant,1<<20);
 for edge in &snapshot.edges{
  let a=&snapshot.vertices.iter().find(|v|v.id==edge.start_vertex).unwrap().point;let b=&snapshot.vertices.iter().find(|v|v.id==edge.end_vertex).unwrap().point;
  let native=brep_curve_to_native(&edge.curve);let point=|v:&SemioPoint3|Pnt3{x:v.x,y:v.y,z:v.z};
  for (start,end) in [(a,b),(b,a)]{
   let expected=edge_range(&native,point(start),point(end),false);
   let(turn,_)=wallet.run_settled(grant,LINE_RANGE_WORK,|effect|{let result=line_range(&edge.curve,start,end,false,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
   assert_eq!(turn.result.unwrap(),Some(expected));
  }
  let(turn,_)=wallet.run_settled(grant,0,|effect|{let result=line_range(&edge.curve,a,b,false,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert_eq!(turn.result.unwrap(),None);
  let(turn,_)=wallet.run_settled(grant,LINE_RANGE_WORK,|effect|{let result=line_range(&edge.curve,a,b,true,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
 }
 let first=&snapshot.edges[0];let point=&snapshot.vertices[0].point;let mut zero=first.curve.clone();if let BrepCurve::Line{direction,..}=&mut zero{direction.x=0.0;direction.y=0.0;direction.z=0.0}else{panic!("fixture must be linear")}
 let(turn,_)=wallet.run_settled(grant,LINE_RANGE_WORK,|effect|{let result=line_range(&zero,point,point,false,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
 let circle=BrepCurve::Circle{center:point.clone(),axis:SemioPoint3{x:0.0,y:0.0,z:1.0},radius:1.0};
 let(turn,_)=wallet.run_settled(grant,LINE_RANGE_WORK,|effect|{let result=line_range(&circle,point,point,false,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
}
`;
const output = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "brep-line-range.patch");
mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, createPatch(parent, original, next, "live", "proposed") + createPatch(manifestPath, manifest, nextManifest, "live", "proposed") + createPatch(tests, oldTests, oldTests + testAddition, "live", "proposed") + createTwoFilesPatch("/dev/null", file, "", source, "live", "proposed"));
console.log(`staged ${output}`);
