import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import { resolve } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
const read = path => globalThis.rotaryHammerPrefix?.get(path) ?? readDisk(path, "utf8");
const fixture = await readDisk(import.meta.dir + "/rotary-hammer-anchor-hole.json", "utf8");
const row = JSON.parse(fixture);
const snake = key => key.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());
const fields = [ ["cut", row.cut], ["machine", row.machine] ].flatMap(([owner, source])=>Object.keys(source).map(key =>
    snake(key) + ":" + (Array.isArray(source[key]) ? "serde_json::from_value(fixture["+JSON.stringify(owner)+"]["+JSON.stringify(key)+"].clone()).unwrap()" : "number("+JSON.stringify(owner)+","+JSON.stringify(key)+")")
)).join(",\n            ");
const target = root + "/🔬️unit/🧱️rotary-hammer/🦀️.rs";
const casePath = root + "/🧫️cases/rotary-hammer-anchor-hole.json";
for(const path of [target,casePath]) assert(!(await Bun.file(path).exists())&&!globalThis.rotaryHammerPrefix?.has(path),path);
const source = `//! 🌀️ Exact depth-stopped concrete anchor bore law.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, rotary_hammer_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🪵️ Replays the stopped cylindrical and conical boundary and retains stock after a refused setup.
#[test]
fn rotary_hammer_replays_the_closed_bore_and_refuses_missing_extraction() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/rotary-hammer-anchor-hole.json")).unwrap();
    let number=|section:&str,key:&str|fixture[section][key].as_f64().unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"]["bounds"].clone()).unwrap();
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let table:[[f64;3];2]=serde_json::from_value(fixture["fixture"]["table"].clone()).unwrap();
    let clamp:[[f64;3];2]=serde_json::from_value(fixture["fixture"]["clamp"].clone()).unwrap();
    let depth=number("cut","depth");
    let radius=number("cut","radius");
    let tip=number("cut","tipLength");
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"stock".into(), material:Some(StockMaterial::Concrete),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=ProcessMeasure::RotaryHammerAnchorBore{
            `+fields+`,
            datum:shift(datum),table_min:shift(table[0]),table_max:shift(table[1]),clamp_min:shift(clamp[0]),clamp_max:shift(clamp[1]),dust_extraction_confirmed:true,
        };
        let (measure,plan)=rotary_hammer_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        let origin=Some(StepOrigin {machine_id:"rotaryHammer".into(),capability_id:"anchorHole".into()});
        scene.steps.push(ProcessStep {id:"slot".into(),label:"Rotary hammer anchor bore".into(),input:"stock".into(),enabled:true,origin,measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaves:Vec<_>=tree.leaves().collect();
        assert_eq!(leaves.len(),1);
        let output=leaves[0];
        let volume=dims.into_iter().product::<f64>()-plan.removed_volume;
        assert!((output.volume-volume).abs()<1e-10);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let contains=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        let [x,y,z]=shift(datum);
        assert_eq!(contains([x+radius*0.5,y,z-depth*0.5]),"Outside");
        assert_eq!(contains([x+radius*0.85,y,z-depth+tip*0.5]),"Inside");
        assert_eq!(contains([x,y,z-depth+tip*0.5]),"Outside");
        assert_eq!(contains([x,y,z-depth-tip]),"Inside");
        let ProcessMeasure::RotaryHammerAnchorBore {dust_extraction_confirmed,..}=&mut scene.steps[0].measure else { unreachable!() };
        *dust_extraction_confirmed=false;
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
        assert_eq!(tree.leaves().next().unwrap().id,"stock");
    }
}
`;
const suite=root+"/🔬️machine-replay/🦀️.rs", before=await read(suite);
assert(!before.includes("mod rotary_hammer_replay"));
const next=before.trimEnd()+"\n#[path = \"../🔬️unit/🧱️rotary-hammer/🦀️.rs\"]\nmod rotary_hammer_replay;\n";
const plannedEdits=[[casePath,null,fixture],[target,null,source],[suite,before,next]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export { plannedEdits };
console.log("Rotary hammer fixture and native replay law staged.");
