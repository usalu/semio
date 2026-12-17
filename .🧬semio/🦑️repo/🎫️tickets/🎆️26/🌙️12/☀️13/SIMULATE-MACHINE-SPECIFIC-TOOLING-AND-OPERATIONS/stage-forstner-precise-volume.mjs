import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const engine="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔍️intersection-evaluation-and-measure/🦀️.rs",inf="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌳tree/🧮️evaluation/🦀️.rs",test="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🪚️forstner/replay/🦀️.rs",once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)},[e,i,t]=await Promise.all([engine,inf,test].map(p=>readFile(p,"utf8")));
let start=e.indexOf('    pub fn volume_sync('),end=e.indexOf('    pub fn area_sync(',start);assert(start>=0&&end>start);let original=e.slice(start,end),inner=original.replace('pub fn volume_sync(&self, shape: &GeometryHandle)','fn volume_with_tolerance_sync(&self, shape: &GeometryHandle, tolerance: f64)').replaceAll('1e-6','tolerance');let replacement=`    /// 📏️ Measures a solid with the standard bounded sampling profile.
    pub fn volume_sync(&self, shape: &GeometryHandle) -> Result<f64, BrepError> {
        self.volume_with_tolerance_sync(shape, 1e-6)
    }

    /// 🔬️ Measures a solid with the fixed finer 1e-8 sampling profile.
    pub fn precise_volume_sync(&self, shape: &GeometryHandle) -> Result<f64, BrepError> {
        self.volume_with_tolerance_sync(shape, 1e-8)
    }

`+inner;let engineAfter=e.slice(0,start)+replacement+e.slice(end);
start=i.indexOf('    if matches!(measure,ProcessMeasure::ForstnerBore { .. }) {');end=i.indexOf('    if matches!(measure,ProcessMeasure::DiamondPowerCrosscut { .. }) {',start);assert(start>=0&&end>start);let block=i.slice(start,end);for(const shape of ['local','cut']){let a='kernel.volume_sync(&'+shape+')?',b='kernel.precise_volume_sync(&'+shape+')?';block=once(block,a,b)}let infAfter=i.slice(0,start)+block+i.slice(end);
let law=`
/// 🔬️ Fine sampling agrees with independent analytic cylinder and cone volumes.
#[test]
fn forstner_precise_volume_agrees_with_analytic_primitives() {
 let mut kernel=semio_framework_3d_brep_engine::Brep::new();
 for (radius,height,cone) in [(0.0175,0.02,false),(0.0024,0.002,true)] {
  let shape=if cone{kernel.cone_prim_sync(radius,height)}else{kernel.cylinder_prim_sync(radius,height)}.unwrap();
  let expected=std::f64::consts::PI*radius*radius*height/if cone{3.0}else{1.0};let measured=kernel.precise_volume_sync(&shape).unwrap();
  assert!((measured-expected).abs()<1e-12_f64.max(expected*1e-5),"measured {measured:.17e}, expected {expected:.17e}");
  kernel.dispose_sync(&shape);
 }
}
`;let testAfter=t+law;
for(const [p,a] of [[engine,engineAfter],[inf,infAfter],[test,testAfter]]){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}assert(!Bun.argv.includes("--apply"));export const plannedEdits=[[engine,e,engineAfter],[inf,i,infAfter],[test,t,testAfter]];console.log("Fixed 1e-8 volume profile and Forstner primitive/near-floor laws staged; native validation required.");
