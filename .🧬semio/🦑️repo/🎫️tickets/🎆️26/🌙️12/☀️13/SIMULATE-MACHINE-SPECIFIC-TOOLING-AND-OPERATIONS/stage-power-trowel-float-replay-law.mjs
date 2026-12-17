import assert from "node:assert/strict";
import { readFile as disk } from "node:fs/promises";
import { resolve } from "node:path";
import {tool,arrays,snake} from "./power-trowel-float-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
const prefix=globalThis.powerTrowelPrefix;
const read=path=>prefix?.get(path)??disk(path,"utf8");
const fixture=await disk(import.meta.dir+"/power-trowel-float.json","utf8");
const fields=tool.map(key=>snake(key)+":"+(arrays[key]?'serde_json::from_value(fixture["machine"]["'+key+'"].clone()).unwrap()':'fixture["machine"]["'+key+'"].as_f64().unwrap()')).join(",\n        ");
const target=root+"/🔬️unit/🧱️power-trowel/🦀️.rs";
const casePath=root+"/🧫️cases/power-trowel-float.json";
const source=`//! 🧱️ Replays a guarded fresh-concrete float pass as surface evidence.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, power_trowel_float_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

fn measure(fixture:&serde_json::Value,substrate:[[f64;3];2])->ProcessMeasure{
    ProcessMeasure::PowerTrowelFloat {
        `+fields+`,
        datum:[0.0;3],end:0.0,substrate_min:substrate[0],substrate_max:substrate[1],
        consolidated:true,surface_ready:true,
    }
}

/// 💿️ Validates that translated troweling retains the same solid and bounded treatment witness.
#[test]
fn guarded_trowel_preserves_stock_volume_and_refuses_mismatched_readiness(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/power-trowel-float.json")).unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let start:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let end=fixture["end"].as_f64().unwrap();
    let finish=[end,start[1],start[2]];
    let substrate:[[f64;3];2]=serde_json::from_value(fixture["fixture"]["substrate"].clone()).unwrap();
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"slab".into(),material:Some(StockMaterial::FreshConcrete),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=measure(&fixture,substrate.map(shift));
        assert!(power_trowel_float_placement_at(&scene,0,"slab",request.clone(),shift(start),shift([end,start[1]+0.01,start[2]])).is_err());
        let (placed,plan)=power_trowel_float_placement_at(&scene,0,"slab",request.clone(),shift(start),shift(finish)).unwrap();
        assert_eq!(plan.removed,0.0);
        let mut replay=ProcessKernelReplay::new();
        let initial=replay_tree(&mut replay,&scene,None).unwrap();
        let initial=initial.leaves().next().unwrap();
        let original=(initial.handle.clone(),initial.volume,initial.member_id().map(str::to_owned));
        let origin=Some(StepOrigin {machine_id:"powerTrowel".into(),capability_id:"troweling".into()});
        scene.steps.push(ProcessStep {id:"float".into(),label:"Surface float".into(),input:"slab".into(),enabled:true,origin:origin.clone(),measure:placed.clone()});
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let output=tree.leaves().next().unwrap();
        assert_eq!(output.handle,original.0);
        assert_eq!(output.volume,original.1);
        assert_eq!(output.member_id(),original.2.as_deref());
        assert_eq!(output.declared_material(),Some(StockMaterial::FreshConcrete));
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        assert_eq!(output.trowel_coverage.len(),1);
        assert_eq!(output.trowel_coverage[0].swath,plan.swath);
        assert_eq!(output.trowel_coverage[0].blade_count,4);
        assert!(!output.trowel_coverage[0].compacted_in_replay);
        let ProcessMeasure::PowerTrowelFloat {surface_ready,..}=&mut scene.steps[0].measure else {unreachable!()};
        *surface_ready=false;
        let refused=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(refused.require_no_failure().is_err());
        assert_eq!(refused.leaves().next().unwrap().id,"slab");
        scene.steps.clear();
        let make_vibration=|id:&str,action_radius:f64|ProcessStep{
            id:id.into(),label:"Compaction".into(),input:"slab".into(),enabled:true,origin:None,
            measure:ProcessMeasure::VibrateConcrete{needle_radius:0.02,needle_length:0.2,immersion_depth:0.1,action_radius,duration_seconds:8.0,
                pose:Pose{position:shift([(start[0]+end)*0.5,start[1],start[2]]),..Pose::default()}},
        };
        scene.steps.push(make_vibration("compact",0.35));
        let compact=piece_id("compact",0);
        assert!(power_trowel_float_placement_at(&scene,1,&compact,request.clone(),shift(start),shift(finish)).is_err());
        scene.steps[0]=make_vibration("compact",1.3);
        let (placed,_)=power_trowel_float_placement_at(&scene,1,&compact,request.clone(),shift(start),shift(finish)).unwrap();
        scene.steps.push(ProcessStep {id:"proved".into(),label:"Witnessed face".into(),input:compact,enabled:true,origin,measure:placed});
        let proved=replay_tree(&mut replay,&scene,None).unwrap();
        proved.require_no_failure().unwrap();
        assert!(proved.leaves().next().unwrap().trowel_coverage[0].compacted_in_replay);
        scene.steps.clear();
        scene.stock.material=Some(StockMaterial::Concrete);
        assert!(power_trowel_float_placement_at(&scene,0,"slab",request,shift(start),shift(finish)).is_err());
    }
}
`;
const suite=root+"/🔬️machine-replay/🪚️machining/🦀️.rs",before=await read(suite);
assert(!before.includes("mod power_trowel_float_replay"));
const next=before.trimEnd()+"\n#[path = \"../../🔬️unit/🧱️power-trowel/🦀️.rs\"]\nmod power_trowel_float_replay;\n";
const plannedEdits=[[target,null,source],[suite,before,next]];
if(prefix?.has(casePath))assert.equal(prefix.get(casePath),fixture,casePath);
else plannedEdits.unshift([casePath,null,fixture]);
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Power Trowel retained geometry, readiness and vibration ancestry law staged.");
export {plannedEdits};
