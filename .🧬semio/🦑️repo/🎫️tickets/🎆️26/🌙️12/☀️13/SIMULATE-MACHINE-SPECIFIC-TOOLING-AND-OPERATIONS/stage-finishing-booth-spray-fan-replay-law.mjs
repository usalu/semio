import assert from "node:assert/strict";
import {resolve} from "node:path";
import {tool,arrays,snake} from "./finishing-booth-spray-fan-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
const target=root+"/🔬️unit/🎨️spray-fan/🦀️.rs";
const corpus=root+"/🧫️cases/finishing-booth-spray-fan.json";
const suite=root+"/🔬️machine-replay/🦀️.rs";
const prefix=globalThis.finishingSprayReplayPrefix;
const before=prefix?.get(suite)??await Bun.file(suite).text();
const fixture=await Bun.file(import.meta.dir+"/finishing-booth-spray-fan.json").text();
for(const path of [target,corpus])assert(!prefix?.has(path)&&!await Bun.file(path).exists(),path);

const fields=tool.map(key=>snake(key)+":"+(arrays[key]?"vector":"number")+"("+JSON.stringify(key)+")").join(",\n            ");
const source=`//! 🎨️ Replays each finishing-booth coat against the selected timber and actual earlier coverage.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, finishing_spray_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🫗️ Keeps the substrate intact and refuses a coat that overlaps a wet pass.
#[test]
fn finishing_spray_fan_replays_masked_coats_and_preserves_the_timber() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/finishing-booth-spray-fan.json")).unwrap();
    let number=|key:&str|fixture["settings"][key].as_f64().unwrap();
    let vector=|key:&str|-> [f64;3] {serde_json::from_value(fixture["settings"][key].clone()).unwrap()};
    let bounds:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let support:[[f64;3];2]=serde_json::from_value(fixture["setup"]["support"].clone()).unwrap();
    let booth:[[f64;3];2]=serde_json::from_value(fixture["setup"]["booth"].clone()).unwrap();
    for offset in [[0.0,0.0,0.0],[14.0,-22.0,5.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=bounds.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene{
            stock:Stock{id:"stock".into(),material:Some(StockMaterial::Timber),
                solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},
                pose:Pose{position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default()},..Stock::default()},
            steps:Vec::new(),
        };
        let request=ProcessMeasure::FinishingBoothSprayFan{
            `+fields+`,
            datum:shift(datum),support_min:shift(support[0]),support_max:shift(support[1]),
            booth_min:shift(booth[0]),booth_max:shift(booth[1]),seconds_since_prior_coat:0.0,
            ventilated:true,mask_confirmed:true,surface_clean:true,
        };
        let mut invalid=request.clone();
        let ProcessMeasure::FinishingBoothSprayFan{mask_confirmed,..}=&mut invalid else{unreachable!()};
        *mask_confirmed=false;
        assert!(finishing_spray_placement_at(&scene,0,"stock",invalid,shift(datum)).is_err());
        assert!(finishing_spray_placement_at(&scene,0,"stock",request.clone(),shift([datum[0],datum[1],datum[2]+0.001])).is_err());
        let (measure,plan)=finishing_spray_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        assert_eq!(plan.gun_lanes.len(),2);
        assert!((plan.film_volume-0.0000045).abs()<1e-14);
        assert!((plan.fan_width-0.18).abs()<1e-10);
        let mut replay=ProcessKernelReplay::new();
        let initial=replay_tree(&mut replay,&scene,None).unwrap();
        initial.require_no_failure().unwrap();
        let original=initial.leaves().next().unwrap();
        let handle=original.handle.clone();
        let volume=original.volume;
        let origin=Some(StepOrigin{machine_id:"finishingBooth".into(),capability_id:"sprayFinish".into()});
        scene.steps.push(ProcessStep{id:"spray-1".into(),label:"Spray finish".into(),input:"stock".into(),enabled:true,origin:origin.clone(),measure:measure.clone()});
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaf=tree.leaves().next().unwrap();
        let first=leaf.id.clone();
        assert_eq!(leaf.handle,handle);
        assert_eq!(leaf.volume,volume);
        assert_eq!(leaf.spray_coats.len(),1);
        assert_eq!(leaf.spray_coats[0].film_bounds,plan.film_bounds);
        assert_eq!(leaf.spray_coats[0].recoat_after,number("recoatTime"));
        assert!(finishing_spray_placement_at(&scene,1,&first,measure.clone(),shift(datum)).is_err());
        scene.steps.push(ProcessStep{id:"spray-2".into(),label:"Second coat".into(),input:first.clone(),enabled:true,origin,measure});
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
        let leaf=tree.leaves().next().unwrap();
        assert_eq!(leaf.id,first);
        assert_eq!(leaf.spray_coats.len(),1);
        let ProcessMeasure::FinishingBoothSprayFan{seconds_since_prior_coat,..}=&mut scene.steps[1].measure else{unreachable!()};
        *seconds_since_prior_coat=number("recoatTime");
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaf=tree.leaves().next().unwrap();
        assert_eq!(leaf.handle,handle);
        assert_eq!(leaf.volume,volume);
        assert_eq!(leaf.spray_coats.len(),2);
        let undo=replay_tree(&mut replay,&scene,Some(1)).unwrap();
        assert_eq!(undo.leaves().next().unwrap().spray_coats.len(),1);
    }
}
`;
assert(!before.includes("mod finishing_spray_replay;"));
const after=before.trimEnd()+'\n#[path = "../🔬️unit/🎨️spray-fan/🦀️.rs"]\nmod finishing_spray_replay;\n';
export const plannedEdits=[[target,null,source],[corpus,null,fixture],[suite,before,after]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs"))continue;
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Finishing Booth spray fan native replay and failure/undo law staged.");
