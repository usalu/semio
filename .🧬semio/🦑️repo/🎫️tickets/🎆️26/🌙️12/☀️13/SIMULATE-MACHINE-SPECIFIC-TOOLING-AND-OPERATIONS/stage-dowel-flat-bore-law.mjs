import assert from "node:assert/strict";
const root="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/",manifest=root+"📦️packages/🦀️rust/Cargo.toml",test=root+"🧪️flat-x-bore/🦀️.rs",fixture=root+"🧪️flat-x-bore/🔣️.json";
let before=await Bun.file(manifest).text();assert(!await Bun.file(test).exists());assert(!await Bun.file(fixture).exists());
let after=before+'\n[[test]]\nname = "flat_x_bore"\npath = "../../🧪️flat-x-bore/🦀️.rs"\n';Bun.TOML.parse(after);
let data=JSON.stringify({size:[0.12,0.08,0.06],origin:[4.1,-3.3,1.3],radius:0.004,depth:0.022,web:0.098},null,2)+"\n";
let law=`//! 🧪️ Signed X-axis blind-bore closed-boundary law.
use semio_framework_3d_brep_engine::Brep;
#[test]
fn signed_x_faces_preserve_both_webs_and_exact_volume(){
 let f:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let a=|k:&str|-> [f64;3] {serde_json::from_value(f[k].clone()).unwrap()};
 let size=a("size");let origin=a("origin");let radius=f["radius"].as_f64().unwrap();let depth=f["depth"].as_f64().unwrap();let expected=std::f64::consts::PI*radius*radius*depth;
 for from_max in [false,true]{
  let mut kernel=Brep::new();let box0=kernel.box_prim_sync(size[0],size[1],size[2]).unwrap();let stock=kernel.translate_sync(&box0,origin).unwrap();
  let face=origin[0]+if from_max{size[0]}else{0.0};let entry=[face,origin[1]+0.04,origin[2]+0.03];let sign=if from_max{-1.0}else{1.0};
  let cut=kernel.flat_x_bore_sync(&stock,entry,radius,depth,from_max).unwrap();kernel.validate_gate_sync(&cut).unwrap();
  let removed=kernel.precise_volume_sync(&stock).unwrap()-kernel.precise_volume_sync(&cut).unwrap();assert!((removed-expected).abs()<expected*1e-5);
  for (x,y,classification) in [(face+sign*depth*0.5,entry[1],"Outside"),(face+sign*(depth+0.001),entry[1],"Inside"),(face+sign*depth*0.5,entry[1]+radius*2.0,"Inside")]{
   assert_eq!(format!("{:?}",kernel.classify_point_sync(&cut,[x,y,entry[2]]).unwrap()),classification);
  }
  assert!(kernel.flat_x_bore_sync(&stock,[face+sign*0.002,entry[1],entry[2]],radius,depth,from_max).is_err());
  assert!(kernel.flat_x_bore_sync(&stock,entry,radius,size[0],from_max).is_err());
 }
}
`;
let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(law),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());
export const plannedEdits=[[manifest,before,after],[test,null,law],[fixture,null,data]];console.log("Independent signed X-axis closed-bore native law staged; not executed.");
