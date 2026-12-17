import fs from 'node:fs/promises';import {applyPatch,createPatch,parsePatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const root='/Users/ueli/Documents/semio/';const name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs';let old=await fs.readFile(root+name,'utf8');let s=old+`
/// ⚡️ Spot welding flow retains both member references and the installed tool dimensions.
#[test]
fn spot_weld_flow_round_trips_and_rejects_missing_lower_input() {
    use semio_s_artifact_process_process3d_model::snapshot::{flow_node_from_process_step,process_step_from_flow_node};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/spot-weld-contact.json")).unwrap();let tool=&fixture["tool"];let f=|name|tool[name].as_f64().unwrap();
    let measure=ProcessMeasure::SpotWeld {lower_input:fixture["lower"]["id"].as_str().unwrap().into(),electrode_radius:f("electrodeRadius"),nugget_radius:f("nuggetRadius"),lower_penetration:f("lowerPenetration"),upper_penetration:f("upperPenetration"),stroke:f("stroke"),max_stack:f("maxStack"),throat_reach:f("throatReach"),pose:Pose {position:serde_json::from_value(tool["entry"].clone()).unwrap(),..Pose::default()}};
    let step=ProcessStep {id:"weld".into(),label:"Weld".into(),input:fixture["upper"]["id"].as_str().unwrap().into(),enabled:true,origin:None,measure};
    let node=flow_node_from_process_step(&step,0,None);assert_eq!(process_step_from_flow_node(&node).unwrap(),step);
    let mut missing=node.clone();missing.params.retain(|p|p.key!="lowerInput");assert!(process_step_from_flow_node(&missing).is_err());
    let mut invalid=node;invalid.params.iter_mut().find(|p|p.key=="lowerInput").unwrap().value.clear();assert!(process_step_from_flow_node(&invalid).is_err());
}
`;await fs.writeFile(new URL('./spot-flow-test.patch',import.meta.url),createPatch(name,old,s));console.log('spot Flow test staged atop member overlay');
