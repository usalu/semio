import assert from "node:assert/strict";
import { readFile,writeFile,mkdir } from "node:fs/promises";
import { dirname } from "node:path";
const inference="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const paths={
  src:inference+"🛠️machine-planning/🦀️.rs",
  leaf:inference+"🛠️machine-planning/🪚️plunge-groove/🦀️.rs",
  fixture:inference+"🧪️tests/🧫️cases/plunge-groove.json",
  test:inference+"🧪️tests/🔬️unit/🪚️plunge-groove/🦀️.rs",
};
const before=await readFile(paths.src,"utf8");
assert(!before.includes("pub mod plunge_groove;"));
const pure=await readFile(import.meta.dir+"/plunge-groove-planner.rs","utf8");
const native=`

use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

/// 🧱️ Keeps the installed wheel clear during plunge, feed, and retraction.
pub fn plunge_travel_is_clear(
    plan: &PlungePlan, tool: PlungeTool, occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> bool {
    let [[x,y,z],[end_x,end_y,_]]=plan.centers;
    let [dx,dy]=[end_x-x,end_y-y];
    let length=dx.hypot(dy);
    let [u,v]=[dx/length,dy/length];
    let half=0.5*tool.kerf;
    occupied.into_iter().all(|[min,max]| {
        if !min.into_iter().chain(max).all(f64::is_finite)||(0..3).any(|axis|min[axis]>=max[axis]){return false;}
        let local=[[min[0],min[1]],[min[0],max[1]],[max[0],min[1]],[max[0],max[1]]]
            .map(|[a,b]| { let [a,b]=[a-x,b-y]; [a*u+b*v,-a*v+b*u] });
        let lo=|axis:usize|local.iter().map(|point|point[axis]).fold(f64::INFINITY,f64::min);
        let hi=|axis:usize|local.iter().map(|point|point[axis]).fold(f64::NEG_INFINITY,f64::max);
        if lo(1)>=half||hi(1)<=-half{return true;}
        let dz=z-z.clamp(min[2],max[2]);
        let dx=(-hi(0)).max(lo(0)-length).max(0.0);
        let approach_dz=(min[2]-z-tool.depth).max(z-max[2]).max(0.0);
        let approach_dx=(-hi(0)).max(lo(0)).max(0.0);
        let retract_dx=(length-hi(0)).max(lo(0)-length).max(0.0);
        dx.hypot(dz)>=tool.radius
            && approach_dx.hypot(approach_dz)>=tool.radius
            && retract_dx.hypot(approach_dz)>=tool.radius
    })
}

/// 🌀️ Applies the finite disk sweep and publishes its single closed remainder.
pub fn plunge_shape(kernel: &mut Brep, blank: &GeometryHandle, plan: &PlungePlan, tool: PlungeTool) -> Result<GeometryHandle,BrepError> {
    let [[x,y,z],[end_x,end_y,_]]=plan.centers;
    let [dx,dy]=[end_x-x,end_y-y];
    let length=dx.hypot(dy);
    let half_kerf=0.5*tool.kerf;
    let mut intermediate=vec![];
    let result=(|| {
        let axial=kernel.capsule_prism_sync(length,tool.radius,tool.kerf)?;
        intermediate.push(axial.clone());
        let vertical=kernel.rotate_sync(&axial,[1.0,0.0,0.0],std::f64::consts::FRAC_PI_2)?;
        intermediate.push(vertical.clone());
        let pointing=kernel.rotate_sync(&vertical,[0.0,0.0,1.0],dy.atan2(dx))?;
        intermediate.push(pointing.clone());
        let cutter=kernel.translate_sync(&pointing,[x-half_kerf*dy/length,y+half_kerf*dx/length,z])?;
        intermediate.push(cutter.clone());
        let cut=kernel.cut_sync(blank,&cutter)?;
        if let Err(issues)=kernel.validate_gate_sync(&cut) {
            kernel.dispose_sync(&cut);
            return Err(BrepError::Operation(format!("stopped groove boundary failed validation: {issues:?}")));
        }
        let mass_agrees=(|| {
            let removed=kernel.volume_sync(blank)?-kernel.volume_sync(&cut)?;
            Ok::<_,BrepError>((removed-plan.removed_volume).abs()<=plan.removed_volume*0.005)
        })();
        if !matches!(mass_agrees,Ok(true)) {
            kernel.dispose_sync(&cut);
            return Err(BrepError::Operation("stopped groove removal disagrees with the finite disk sweep".into()));
        }
        let count=kernel.lumps_sync(&cut).map(|lumps| {
            let count=lumps.len();
            for lump in lumps { if lump != cut { kernel.dispose_sync(&lump); } }
            count
        });
        if !matches!(count,Ok(1)) {
            kernel.dispose_sync(&cut);
            return Err(BrepError::Operation("stopped groove did not leave one connected timber member".into()));
        }
        Ok(cut)
    })();
    for handle in intermediate { kernel.dispose_sync(&handle); }
    result
}
`;
const test=`use super::plunge_groove::*;
use semio_framework_3d_brep_engine::Brep;

/// 🧪️ Proves the rotated stopped cut has a closed remainder and an intact web.
#[test]
fn circular_plunge_cuts_both_curved_ends_without_breakthrough() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/plunge-groove.json")).unwrap();
    let bounds:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let number=|key|fixture["tool"][key].as_f64().unwrap();
    let tool=PlungeTool{radius:number("radius"),kerf:number("kerf"),depth:number("depth"),min_web:number("minWeb"),travel:number("travel")};
    let tolerance=Brep::annular_drill_tolerance();
    for row in fixture["tests"].as_array().unwrap() {
        let id=row["id"].as_str().unwrap();
        let picks:[[_;3];2]=["start","end"].map(|key|serde_json::from_value(row[key].clone()).unwrap());
        let expected=fixture["expected"]["fits"].as_array().unwrap().iter().any(|entry|entry.as_str()==Some(id));
        let plan=plan_plunge_groove(bounds,row["timber"].as_bool().unwrap(),tool,picks,tolerance);
        assert_eq!(plan.is_some(),expected,"{id}");
        let Some(plan)=plan else {continue;};
        let [lo,hi]=bounds;
        let mut kernel=Brep::new();
        let local=kernel.box_prim_sync(hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]).unwrap();
        let blank=kernel.translate_sync(&local,lo).unwrap();
        let cut=plunge_shape(&mut kernel,&blank,&plan,tool).expect("exact native stopped groove");
        let removed=kernel.volume_sync(&blank).unwrap()-kernel.volume_sync(&cut).unwrap();
        assert!((removed-plan.removed_volume).abs()<plan.removed_volume*0.005);
        let [x,y,z]=picks[0];
        let class=|p|format!("{:?}",kernel.classify_point_sync(&cut,p).unwrap());
        assert_eq!(class([x,y,z-tool.depth/2.0]),"Outside");
        assert_eq!(class([x,y,z-tool.depth*1.5]),"Inside");
        assert_eq!(class([x,y+tool.kerf*2.0,z-tool.depth/2.0]),"Inside");
        let [dx,dy]=[picks[1][0]-x,picks[1][1]-y];
        let length=dx.hypot(dy);
        for ([a,b,_],sense) in [(picks[0],-1.0),(picks[1],1.0)] {
            let corner=[a+sense*0.75*plan.chord*dx/length,b+sense*0.75*plan.chord*dy/length];
            assert_eq!(class([corner[0],corner[1],z-0.001]),"Outside");
            assert_eq!(class([corner[0],corner[1],z-0.006]),"Inside");
        }
    }
}
`;
const fixture=await readFile(import.meta.dir+"/plunge-groove-contract.json","utf8");
const result=before.trimEnd()+`\n\n#[path = "🪚️plunge-groove/🦀️.rs"]
pub mod plunge_groove;
#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🪚️plunge-groove/🦀️.rs"]
mod plunge_groove_tests;
`;
const files=[[paths.leaf,pure+native],[paths.fixture,fixture],[paths.test,test]];
for(const [file] of files){assert(!(await Bun.file(file).exists()),file);assert(file.length<=256,file);}
if(Bun.argv.includes("--apply")){
  for(const [file,data] of files){assert(!(await Bun.file(file).exists()),file);await mkdir(dirname(file),{recursive:true});await writeFile(file,data);}
  assert.equal(await readFile(paths.src,"utf8"),before);
  await writeFile(paths.src,result);
}
console.log((Bun.argv.includes("--apply")?"Mounted":"Verified prospective")+" exact stopped-groove cutter and neutral native cases");

export const plannedEdits=[[paths.src,before,result],...files.map(([file,data])=>[file,null,data])];
