import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs';let old=await fs.readFile(file,'utf8');let s=old+`
/// 🧵️ A thread-tap flow retains every tool setting, material and pilot contact.
#[test]
fn thread_tap_flow_round_trips_and_rejects_missing_material() {
    use semio_s_artifact_process_process3d_model::snapshot::{flow_node_from_process_step,process_step_from_flow_node,StockMaterial};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/tap-engagement.json")).unwrap();let tool=&fixture["tap"];
    let f=|name|tool[name].as_f64().unwrap();
    let measure=ProcessMeasure::ThreadTap {minor_radius:f("minorRadius"),major_radius:f("majorRadius"),pitch:f("pitch"),stroke_depth:f("strokeDepth"),lead_length:f("leadLength"),required_material:StockMaterial::MildSteel,pose:Pose {position:serde_json::from_value(tool["entry"].clone()).unwrap(),..Pose::default()}};
    let step=ProcessStep {id:"tap".into(),label:"Tap".into(),input:"stock".into(),enabled:true,origin:None,measure};
    let node=flow_node_from_process_step(&step,0,None);assert_eq!(process_step_from_flow_node(&node).unwrap(),step);
    let mut missing=node.clone();missing.params.retain(|p|p.key!="leadLength");assert!(process_step_from_flow_node(&missing).is_err());
    let mut invalid=node;invalid.params.iter_mut().find(|p|p.key=="requiredMaterial").unwrap().value="concrete".into();assert!(process_step_from_flow_node(&invalid).is_err());
}
`;await fs.writeFile(new URL('./tap-flow-test.patch',import.meta.url),createPatch(file,old,s));console.log('tap Flow test staged');
