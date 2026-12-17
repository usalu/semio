import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs';let old=await fs.readFile(file,'utf8');let s=old+`
/// 🔥 A through-profile flow keeps its machine family, edge-start mode, tool, capacity and line.
#[test]
fn through_profile_flow_round_trips_all_processes_and_rejects_missing_capacity() {
    use semio_s_artifact_process_process3d_model::snapshot::{flow_node_from_process_step,process_step_from_flow_node,ProfileProcess};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/through-profile-line.json")).unwrap();let op=&fixture["operation"];
    let start:[f64;3]=serde_json::from_value(op["start"].clone()).unwrap();let end:[f64;3]=serde_json::from_value(op["end"].clone()).unwrap();let f=|name|op[name].as_f64().unwrap();
    for process in [ProfileProcess::Plasma,ProfileProcess::FiberLaser,ProfileProcess::OxyFuel,ProfileProcess::AbrasiveWaterjet] {
        let measure=ProcessMeasure::ThroughProfile {process,edge_start:true,kerf:f("kerf"),nozzle_diameter:f("nozzleDiameter"),standoff:f("standoff"),max_standoff:f("maxStandoff"),max_thickness:f("maxThickness"),max_length:f("maxLength"),path:[[0.0,0.0],[end[0]-start[0],end[1]-start[1]]],pose:Pose {position:start,..Pose::default()}};
        let step=ProcessStep {id:"profile".into(),label:"Profile".into(),input:"stock".into(),enabled:true,origin:None,measure};
        let node=flow_node_from_process_step(&step,0,None);assert_eq!(process_step_from_flow_node(&node).unwrap(),step);
        let mut malformed=node.clone();malformed.params.retain(|p|p.key!="maxLength");assert!(process_step_from_flow_node(&malformed).is_err());
        let mut invalid=node;invalid.params.iter_mut().find(|p|p.key=="edgeStart").unwrap().value="maybe".into();assert!(process_step_from_flow_node(&invalid).is_err());
    }
}
`;await fs.writeFile(new URL('./profile-flow-test.patch',import.meta.url),createPatch(file,old,s));console.log('profile Flow test staged');
