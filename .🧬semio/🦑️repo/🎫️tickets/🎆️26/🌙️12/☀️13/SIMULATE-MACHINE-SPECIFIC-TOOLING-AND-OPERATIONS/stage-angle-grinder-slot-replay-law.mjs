import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import { resolve } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
const read = path => globalThis.angleGrinderSlotPrefix?.get(path) ?? readDisk(path, "utf8");
const fixture = await readDisk(import.meta.dir + "/angle-grinder-blind-slot.json", "utf8");
const row = JSON.parse(fixture);
const snake = key => key.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());
const settings={width:row.tool.kerf,length:.1,depth:row.depth,minimumWeb:row.minimumWeb,minimumEdge:row.minimumEdge,...row.tool};
const fields=Object.entries(settings).map(([key,value])=>snake(key)+":"+(Array.isArray(value)?JSON.stringify(value).replaceAll(",0, ",",0.0,") : Number.isInteger(value)?value+".0":String(value))).map(line=>line.replace(/(?<=[[,])0(?=[,\]])/g,"0.0")).join(",\n            ");
const target = root + "/🔬️unit/🪚️grinder-slot/🦀️.rs";
const casePath = root + "/🧫️cases/angle-grinder-blind-slot.json";
for(const path of [target,casePath]) assert(!(await Bun.file(path).exists())&&!globalThis.angleGrinderSlotPrefix?.has(path),path);
const source = `//! 🌀️ Exact closed blind angle grinder slot law.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, angle_grinder_slot_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🪵️ Replays the rounded slot ends and retained web, including a refused clamp witness.
#[test]
fn angle_grinder_blind_slot_replays_the_closed_bore_and_refuses_missing_extraction() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/angle-grinder-blind-slot.json")).unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let number=|key:&str|fixture[key].as_f64().unwrap();
    let datum=[number("station"),(number("start")+number("end"))*0.5,stock[1][2]];
    let depth=number("depth");
    let width=fixture["tool"]["kerf"].as_f64().unwrap();
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"stock".into(), material:Some(StockMaterial::MildSteel),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=ProcessMeasure::AngleGrinderBlindSlot{
            `+fields+`,
            station:0.0,feed:[0.0;2],clamp_confirmed:true,
        };
        let (measure,plan)=angle_grinder_slot_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        let origin=Some(StepOrigin {machine_id:"angleGrinder".into(),capability_id:"grindSlot".into()});
        scene.steps.push(ProcessStep {id:"slot".into(),label:"Angle grinder blind slot".into(),input:"stock".into(),enabled:true,origin,measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaves:Vec<_>=tree.leaves().collect();
        assert_eq!(leaves.len(),1);
        let output=leaves[0];
        let volume=dims.into_iter().product::<f64>()-plan.removed;
        assert!((output.volume-volume).abs()<1e-10);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let contains=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        let [x,y,z]=shift(datum);
        let start=plan.centers[0][1];
        assert_eq!(contains([x,y,z-depth*0.5]),"Outside");
        assert_eq!(contains([x,start-plan.chord*0.5,z-depth*0.15]),"Outside");
        assert_eq!(contains([x,start-plan.chord*0.9,z-depth*0.8]),"Inside");
        assert_eq!(contains([x+width,y,z-depth*0.5]),"Inside");
        assert_eq!(contains([x,y,z-depth*1.5]),"Inside");
        let ProcessMeasure::AngleGrinderBlindSlot {clamp_confirmed,..}=&mut scene.steps[0].measure else { unreachable!() };
        *clamp_confirmed=false;
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
        assert_eq!(tree.leaves().next().unwrap().id,"stock");
    }
}
`;
const suite=root+"/🔬️machine-replay/🪚️machining/🦀️.rs", before=await read(suite);
assert(!before.includes("mod angle_grinder_blind_slot_replay"));
const next=before.trimEnd()+"\n#[path = \"../../🔬️unit/🪚️grinder-slot/🦀️.rs\"]\nmod angle_grinder_blind_slot_replay;\n";
const plannedEdits=[[casePath,null,fixture],[target,null,source],[suite,before,next]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export { plannedEdits };
console.log("Angle grinder blind slot fixture and native replay law staged.");
