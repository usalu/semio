import assert from "node:assert/strict";
import { readFile,writeFile,mkdir } from "node:fs/promises";
import { dirname } from "node:path";
const inference="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const paths={
  src:inference+"🛠️machine-planning/🦀️.rs",
  leaf:inference+"🛠️machine-planning/🪚️dado/🦀️.rs",
  fixture:inference+"🧪️tests/🧫️cases/dado.json",
  test:inference+"🧪️tests/🔬️unit/🪚️dado/🦀️.rs",
};
const before=await readFile(paths.src,"utf8");
assert(!before.includes("pub mod dado;"));
const pure=await readFile(import.meta.dir+"/dado-planner.rs","utf8");
const native=`

use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

/// 🛤️ Verifies the actual cutter sweep against all other occupied members.
pub fn dado_travel_is_clear(
    plan: DadoPlan, radius: f64, occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> bool {
    let [[start, _, spindle_z], [end, _, _]] = plan.blade_centers;
    let [low, high] = plan.groove;
    occupied.into_iter().all(|[min,max]| {
        if !min.into_iter().chain(max).all(f64::is_finite) || (0..3).any(|axis| min[axis]>=max[axis]) { return false; }
        if min[1]>=high[1] || max[1]<=low[1] { return true; }
        let dx = (start - max[0]).max(min[0] - end).max(0.0);
        let dz = spindle_z - spindle_z.clamp(min[2], max[2]);
        dx.hypot(dz) >= radius
    })
}

/// 🧱️ Builds the one connected reentrant section in the YZ plane and sweeps it along the full member.
pub fn dado_shape(kernel: &mut Brep, [lo, hi]: [[f64;3];2], plan: DadoPlan) -> Result<GeometryHandle, BrepError> {
    let [[_, left, _], [_, right, floor]] = plan.groove;
    let [x, y, z] = lo;
    let outline = [[x,y,z],[x,left,z],[x,left,floor],[x,right,floor],[x,right,z],[x,hi[1],z],[x,hi[1],hi[2]],[x,y,hi[2]]];
    let section = kernel.planar_face_from_points_sync(&outline)?;
    let cut = kernel.extrude_sync(&section, [1.0,0.0,0.0], hi[0]-x);
    kernel.dispose_sync(&section);
    let output = cut?;
    if let Err(issues) = kernel.validate_gate_sync(&output) {
        kernel.dispose_sync(&output);
        return Err(BrepError::Operation(format!("dado boundary failed validation: {issues:?}")));
    }
    Ok(output)
}
`;
const test=`use super::dado::*;
use semio_framework_3d_brep_engine::Brep;

/// 🧪️ Compares cutter approach and native closed roof and sidewall against the shared dado fixture.
#[test]
fn full_feed_dado_cuts_a_connected_groove_from_the_underside() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/dado.json")).unwrap();
    let bounds: [[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let value = |row: &serde_json::Value,key| row[key].as_f64().unwrap();
    let number = |key| value(&fixture["tool"],key);
    let tool = DadoTool { radius:number("radius"), width:number("width"), exposure:number("exposure"),
        remaining_web:number("remainingWeb"), travel:number("travel") };
    for row in fixture["tests"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let pass = DadoPass { feed:serde_json::from_value(row["feed"].clone()).unwrap(), fence:value(row,"fence") };
        let allowed = fixture["expected"]["accepted"].as_array().unwrap().iter().any(|key| key.as_str()==Some(id));
        let result = plan_dado(bounds,row["material"]==fixture["material"],tool,pass,Brep::annular_drill_tolerance());
        assert_eq!(result.is_some(),allowed,"{id}");
        let Some(plan) = result else { continue; };
        assert!((plan.approach-value(&fixture["expected"],"bottomHalfChord")).abs()<1e-12);
        assert!(dado_travel_is_clear(plan,tool.radius,[[[0.15,0.09,0.0],[0.2,0.11,0.01]]]));
        assert!(!dado_travel_is_clear(plan,tool.radius,[[[0.15,0.065,0.0],[0.2,0.075,0.01]]]));
        let mut kernel = Brep::new();
        let handle = dado_shape(&mut kernel,bounds,plan).expect("exact native dado");
        let blank: f64 = (0..3).map(|axis| bounds[1][axis]-bounds[0][axis]).product();
        let removed = blank-kernel.volume_sync(&handle).unwrap();
        assert!((removed-value(&fixture["expected"],"removedVolume")).abs()<1e-11);
        let class = |p| format!("{:?}",kernel.classify_point_sync(&handle,p).unwrap());
        for x in [0.05,0.2,0.35] {
            assert_eq!(class([x,pass.fence,0.004]),"Outside");
            assert_eq!(class([x,pass.fence,0.012]),"Inside");
            assert_eq!(class([x,pass.fence+tool.width,0.004]),"Inside");
        }
    }
}
`;
const fixture=await readFile(import.meta.dir+"/dado-contract.json","utf8");
const result=before.trimEnd()+`\n\n#[path = "🪚️dado/🦀️.rs"]
pub mod dado;
#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🪚️dado/🦀️.rs"]
mod dado_tests;
`;
const newFiles=[[paths.leaf,pure+native],[paths.fixture,fixture],[paths.test,test]];
for(const [file] of newFiles){assert(!(await Bun.file(file).exists()),file);assert(file.length<=256,file);}
if(Bun.argv.includes("--apply")){
  for(const [file,data] of newFiles){assert(!(await Bun.file(file).exists()),file);await mkdir(dirname(file),{recursive:true});await writeFile(file,data);}
  assert.equal(await readFile(paths.src,"utf8"),before);
  await writeFile(paths.src,result);
}
console.log((Bun.argv.includes("--apply")?"Mounted":"Verified prospective")+" full-feed dado native shape and neutral cases");
