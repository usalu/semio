import assert from "node:assert/strict";const root="🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/",edits=[],read=async p=>await Bun.file(p).exists()?await Bun.file(p).text():null,put=async(p,a)=>{let b=await read(p);assert.notEqual(a,b);edits.push([p,b,a])},once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};for(const f of ["🏷️classification/🦀️.rs","📏mass-properties/🗺️uv-polygons/🦀️.rs"]){const p=root+f,s=await read(p),a=`        Surface::Cone { frame, half_angle } => {
            let l = frame.to_local(p);
            let u = l.y.atan2(l.x).rem_euclid(std::f64::consts::TAU);
            let v = l.z / half_angle.tan().max(1e-15);
            Pnt2::new(u, v)
        }`,b=`        Surface::Cone { frame, .. } => {
            let l = frame.to_local(p);
            let u = l.y.atan2(l.x).rem_euclid(std::f64::consts::TAU);
            Pnt2::new(u, l.z)
        }`;await put(p,once(s,a,b))}
const fixture=root+"🧪️tests/🔺️cone-uv/cases.csv",test=root+"🧪️tests/🔺️cone-uv/🦀️.rs",manifest=root+"📦️packages/🦀️rust/Cargo.toml";assert.equal(await read(fixture),null);assert.equal(await read(test),null);await put(fixture,await Bun.file(import.meta.dir+"/cone-uv-cases.csv").text());await put(test,`//! 🔺️ Native inverse-cone and solid-classification regression.
use semio_framework_3d_brep_queries::{classification::point_in_solid,mass_properties::surface_uv};
use semio_framework_3d_brep_construction::primitives::make_cone;
use semio_framework_3d_brep_representation::{contract::PointClassification,topology::{Body,history::OpRecorder}};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::{Pnt3,Vec3,matrix::Frame3};
#[test]
fn cone_inverse_preserves_axial_parameter_and_single_nappe(){
 let frame=Frame3{origin:Pnt3::new(2.0,-3.0,4.0),x:Vec3::Y,y:Vec3::Z,z:Vec3::X};
 for line in include_str!("cases.csv").lines().skip(1){let v:Vec<f64>=line.split(',').map(|x|x.parse().unwrap()).collect();let(angle,u,axial)=(v[0],v[1],v[2]);let cone=Surface::Cone{frame,half_angle:angle};let point=cone.eval(u,axial);let inverse=surface_uv(&cone,point);assert!((inverse.y-axial).abs()<1e-12,"{line}");if axial>0.0{assert!(cone.eval(inverse.x,inverse.y).distance(point)<1e-11,"{line}")}else if axial<0.0{assert!(inverse.y<cone.domain().1.0)}else{assert_eq!(inverse.y,0.0)}}
}
#[test]
fn conical_face_classifies_screw_tip_interior_and_exterior(){
 let mut body=Body::new();let mut rec=OpRecorder::new();let solid=make_cone(&mut body,0.0025,0.006,&mut rec).unwrap();for(point,expected)in [(Pnt3::new(0.000625,0.0,0.003),PointClassification::Inside),(Pnt3::new(0.00225,0.0,0.003),PointClassification::Outside),(Pnt3::new(0.0,0.0,0.008),PointClassification::Outside)]{assert_eq!(point_in_solid(&body,solid,point,1e-6).unwrap(),expected,"{point:?}");}
}
`);let m=await read(manifest);m+='\n[[test]]\nname = "cone_uv"\npath = "../../🧪️tests/🔺️cone-uv/🦀️.rs"\n';Bun.TOML.parse(m);await put(manifest,m);for(const[p,,a]of edits)if(p.endsWith('.rs')){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}const testSource = edits.find(([p]) => p === test)[2]; const lineUpperBound = testSource.split("\n").length; assert(lineUpperBound <= 4000, `cone integration target exceeds 4000 source lines: ${lineUpperBound}`); export const plannedEdits=edits;console.log(`Cone UV correction staged; integration source upper bound ${lineUpperBound}/4000 lines.`);