import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import { resolve } from "node:path";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
const read=path=>globalThis.floorSawJointPrefix?.get(path)??readDisk(path,"utf8");
const fixture=await readDisk(import.meta.dir+"/floor-saw-control-joint.json","utf8");
const row=JSON.parse(fixture);
const {supportLeft,supportRight,...machine}=row.machine;
const fields=Object.keys({width:machine.kerf,length:0,depth:row.depth,minimumWeb:row.minimumWeb,minimumEdge:row.minimumEdge,retraction:row.retraction,...machine}).map(key=>{
    const name=key.replace(/[A-Z]/g,letter=>"_"+letter.toLowerCase());
    const expr=key==="width"?"number(&fixture[\"machine\"],\"kerf\")":key==="length"?"end-start+2.0*chord":
        Array.isArray(machine[key])?'serde_json::from_value(fixture["machine"]["'+key+'"].clone()).unwrap()':
        Object.hasOwn(machine,key)?'number(&fixture["machine"],"'+key+'")':'number(&fixture,"'+key+'")';
    return name+":"+expr;
}).join(",\n            ");
const target=root+"/🔬️unit/🪚️floor-joint/🦀️.rs";
const casePath=root+"/🧫️cases/floor-saw-control-joint.json";
for(const path of [target,casePath]) assert(!(await Bun.file(path).exists())&&!globalThis.floorSawJointPrefix?.has(path),path);
const source=`//! 🛣️ Closed stopped concrete contraction joint replay.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, floor_saw_joint_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🛞️ Verifies the two rounded ends, uncut slab web and independent wheel support witnesses in translated replay.
#[test]
fn floor_saw_control_joint_replays_one_closed_slab_and_refuses_invalid_supports() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/floor-saw-control-joint.json")).unwrap();
    let number=|record:&serde_json::Value,key:&str|record[key].as_f64().unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let [start,y,z]:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let end=number(&fixture,"end");
    let depth=number(&fixture,"depth");
    let radius=number(&fixture["machine"],"radius");
    let width=number(&fixture["machine"],"kerf");
    let chord=(depth*(2.0*radius-depth)).sqrt();
    let left:[[f64;2];2]=serde_json::from_value(fixture["machine"]["supportLeft"].clone()).unwrap();
    let right:[[f64;2];2]=serde_json::from_value(fixture["machine"]["supportRight"].clone()).unwrap();
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let shift2=|[x,y]:[f64;2]|[x+offset[0],y+offset[1]];
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"stock".into(),material:Some(StockMaterial::Concrete),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=ProcessMeasure::FloorSawControlJoint{
            `+fields+`,
            station:0.0,feed:[0.0;2],
            support_left_min:shift2(left[0]),support_left_max:shift2(left[1]),
            support_right_min:shift2(right[0]),support_right_max:shift2(right[1]),
        };
        let midpoint=[(start+end)*0.5,y,z];
        assert!(floor_saw_joint_placement_at(&scene,0,"stock",request.clone(),shift([midpoint[0],y,z-depth])).is_err());
        let (measure,plan)=floor_saw_joint_placement_at(&scene,0,"stock",request.clone(),shift(midpoint)).unwrap();
        let origin=Some(StepOrigin {machine_id:"floorSaw".into(),capability_id:"jointCut".into()});
        scene.steps.push(ProcessStep {id:"joint".into(),label:"Floor saw control joint".into(),input:"stock".into(),enabled:true,origin:origin.clone(),measure:measure.clone()});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaves:Vec<_>=tree.leaves().collect();
        assert_eq!(leaves.len(),1);
        let output=leaves[0];
        let volume=dims.into_iter().product::<f64>()-plan.removed;
        assert!((output.volume-volume).abs()<1e-10);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        assert_eq!(output.declared_material(),Some(StockMaterial::Concrete));
        let contains=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,shift(point)).unwrap());
        assert_eq!(contains([midpoint[0],y,z-depth*0.5]),"Outside");
        for (center,sign) in [(start,-1.0),(end,1.0)]{
            assert_eq!(contains([center+sign*chord*0.5,y,z-depth*0.15]),"Outside");
            assert_eq!(contains([center+sign*chord*0.9,y,z-depth*0.8]),"Inside");
        }
        assert_eq!(contains([midpoint[0],y+width,z-depth*0.5]),"Inside");
        assert_eq!(contains([midpoint[0],y,z-depth*1.5]),"Inside");
        let ProcessMeasure::FloorSawControlJoint {support_left_max,..}=&mut scene.steps[0].measure else { unreachable!() };
        support_left_max[0]=shift2([start,0.0])[0];
        let refused=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(refused.require_no_failure().is_err());
        assert_eq!(refused.leaves().next().unwrap().id,"stock");
        scene.steps[0].measure=measure.clone();
        scene.steps[0].origin=Some(StepOrigin {machine_id:"floorSaw".into(),capability_id:"crosscut".into()});
        assert!(replay_tree(&mut replay,&scene,None).unwrap().require_no_failure().is_err());
        scene.steps.clear();
        scene.stock.material=Some(StockMaterial::FreshConcrete);
        assert!(floor_saw_joint_placement_at(&scene,0,"stock",request.clone(),shift(midpoint)).is_err());
        scene.stock.material=Some(StockMaterial::Concrete);
        scene.steps.push(ProcessStep{id:"obstacle".into(),label:"Obstacle".into(),input:"stock".into(),enabled:true,origin:None,
            measure:ProcessMeasure::PlaceMember{width:0.02,depth:0.04,height:0.02,material:StockMaterial::Concrete,
                pose:Pose{position:shift([0.40,0.43,0.30]),..Pose::default()}}});
        let retained=piece_id("obstacle",0);
        assert!(floor_saw_joint_placement_at(&scene,1,&retained,request,shift(midpoint)).is_err());
        scene.steps.push(ProcessStep{id:"blocked".into(),label:"Blocked".into(),input:retained.clone(),enabled:true,origin,measure});
        let refused=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(refused.require_no_failure().is_err());
        assert!(refused.leaves().any(|piece|piece.id==retained));
    }
}
`;
const suite=root+"/🔬️machine-replay/🪚️machining/🦀️.rs",before=await read(suite);
assert(!before.includes("mod floor_saw_joint_replay"));
const next=before.trimEnd()+"\n#[path = \"../../🔬️unit/🪚️floor-joint/🦀️.rs\"]\nmod floor_saw_joint_replay;\n";
const plannedEdits=[[casePath,null,fixture],[target,null,source],[suite,before,next]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export { plannedEdits };
console.log("Floor saw stopped control-joint replay law staged.");
