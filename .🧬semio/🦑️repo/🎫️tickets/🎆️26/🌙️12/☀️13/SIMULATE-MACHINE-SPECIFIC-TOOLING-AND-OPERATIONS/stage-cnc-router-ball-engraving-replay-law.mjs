import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import { resolve } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
const read = path => globalThis.cncBallPrefix?.get(path) ?? readDisk(path, "utf8");
const fixture = await readDisk(import.meta.dir + "/cnc-router-ball-engraving.json", "utf8");
const row = JSON.parse(fixture);
const snake = key => key.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());
const fields = [ ["ball", row.ball], ["machine", row.machine] ].flatMap(([owner, source])=>Object.keys(source).map(key =>
    snake(key) + ":" + (Array.isArray(source[key]) ? "serde_json::from_value(fixture["+JSON.stringify(owner)+"]["+JSON.stringify(key)+"].clone()).unwrap()" : "number("+JSON.stringify(owner)+","+JSON.stringify(key)+")")
)).join(",\n            ");
const target = root + "/🔬️unit/🪵️cnc-ball/🦀️.rs";
const casePath = root + "/🧫️cases/cnc-router-ball-engraving.json";
for(const path of [target,casePath]) assert(!(await Bun.file(path).exists())&&!globalThis.cncBallPrefix?.has(path),path);
const source = `//! 🌀️ Exact depth-stopped concrete anchor bore law.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, cnc_ball_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🪵️ Replays the stopped cylindrical and conical boundary and retains stock after a refused setup.
#[test]
fn cnc_ball_replays_the_closed_bore_and_refuses_missing_extraction() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/cnc-router-ball-engraving.json")).unwrap();
    let number=|section:&str,key:&str|fixture[section][key].as_f64().unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let bed:[[f64;3];2]=serde_json::from_value(fixture["support"]["bed"].clone()).unwrap();
    let cups:[[f64;2];3]=serde_json::from_value(fixture["support"]["cups"].clone()).unwrap();
    let depth=number("ball","depth");
    let radius=number("ball","radius");
    let expected=fixture["cases"][0]["reference"]["capVolume"].as_f64().unwrap();
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"stock".into(), material:Some(StockMaterial::Timber),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=ProcessMeasure::CncRouterBallEngraving{
            `+fields+`,
            datum:shift(datum),axis:[0.0,0.0,-1.0],bed_min:shift(bed[0]),bed_max:shift(bed[1]),cup_one:[cups[0][0]+offset[0],cups[0][1]+offset[1]],cup_two:[cups[1][0]+offset[0],cups[1][1]+offset[1]],cup_three:[cups[2][0]+offset[0],cups[2][1]+offset[1]],vacuum_confirmed:true,extraction_confirmed:true,
        };
        let mut refused=request.clone();
        let ProcessMeasure::CncRouterBallEngraving{vacuum_confirmed,..}=&mut refused else {unreachable!()};*vacuum_confirmed=false;
        assert!(cnc_ball_placement_at(&scene,0,"stock",refused,shift(datum)).is_err());
        assert!(cnc_ball_placement_at(&scene,0,"stock",request.clone(),shift([0.01,0.01,datum[2]])).is_err());
        let mut tilted=request.clone();let ProcessMeasure::CncRouterBallEngraving{axis,..}=&mut tilted else {unreachable!()};*axis=[0.1,0.0,-1.0];assert!(cnc_ball_placement_at(&scene,0,"stock",tilted,shift(datum)).is_err());
        let mut initial=ProcessKernelReplay::new();let tree=replay_tree(&mut initial,&scene,None).unwrap();tree.require_no_failure().unwrap();let original_id=tree.leaves().next().unwrap().member_id().map(str::to_owned);
        let (measure,plan)=cnc_ball_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        let origin=Some(StepOrigin {machine_id:"cncRouter".into(),capability_id:"engrave".into()});
        scene.steps.push(ProcessStep {id:"slot".into(),label:"Rotary hammer anchor bore".into(),input:"stock".into(),enabled:true,origin,measure});
        scene.steps[0].origin=Some(StepOrigin {machine_id:"cncRouter".into(),capability_id:"bore".into()});
        let mut wrong=ProcessKernelReplay::new();let rejected=replay_tree(&mut wrong,&scene,None).unwrap();assert!(rejected.require_no_failure().is_err());assert_eq!(rejected.leaves().next().unwrap().id,"stock");
        scene.steps[0].origin=Some(StepOrigin {machine_id:"cncRouter".into(),capability_id:"engrave".into()});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaves:Vec<_>=tree.leaves().collect();
        assert_eq!(leaves.len(),1);
        let output=leaves[0];assert_eq!(output.member_id(),original_id.as_deref());
        assert_eq!(plan.path.len(),3);assert!((plan.removed_volume-expected).abs()<1e-18);
        let volume=dims.into_iter().product::<f64>()-plan.removed_volume;
        assert!((output.volume-volume).abs()<1e-12);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let contains=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        let [x,y,z]=shift(datum);
        assert_eq!(contains([x,y,z-depth*0.5]),"Outside");
        assert_eq!(contains([x+radius*0.97,y,z-depth*0.5]),"Inside");
        assert_eq!(contains([x,y,z-depth-0.001]),"Inside");
        let ProcessMeasure::CncRouterBallEngraving {extraction_confirmed,..}=&mut scene.steps[0].measure else { unreachable!() };
        *extraction_confirmed=false;
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
        assert_eq!(tree.leaves().next().unwrap().id,"stock");
    }
}
`;
const suite=root+"/🔬️machine-replay/🦀️.rs", before=await read(suite);
assert(!before.includes("mod cnc_ball_replay"));
const next=before.trimEnd()+"\n#[path = \"../🔬️unit/🪵️cnc-ball/🦀️.rs\"]\nmod cnc_ball_replay;\n";
const plannedEdits=[[casePath,null,fixture],[target,null,source],[suite,before,next]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export { plannedEdits };
console.log("Rotary hammer fixture and native replay law staged.");
