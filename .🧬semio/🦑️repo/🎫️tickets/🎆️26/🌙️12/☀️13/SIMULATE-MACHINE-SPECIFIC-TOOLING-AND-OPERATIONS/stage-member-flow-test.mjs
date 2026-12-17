import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs';let old=await fs.readFile(file,'utf8');let s=old+`
/// 🧱️ Member placement retains its dimensions, material and lower-corner pose in flow.
#[test]
fn place_member_flow_round_trips_and_rejects_missing_material() {
    use semio_s_artifact_process_process3d_model::snapshot::{flow_node_from_process_step,process_step_from_flow_node,StockMaterial};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/member-placement.json")).unwrap();
    let [width,depth,height]:[f64;3]=serde_json::from_value(fixture["dimensions"].clone()).unwrap();let origin:[f64;3]=serde_json::from_value(fixture["cases"][0]["origin"].clone()).unwrap();
    let measure=ProcessMeasure::PlaceMember {width,depth,height,material:StockMaterial::MildSteel,pose:Pose {position:origin,..Pose::default()}};
    let step=ProcessStep {id:"member".into(),label:"Member".into(),input:"stock".into(),enabled:true,origin:None,measure};
    let node=flow_node_from_process_step(&step,0,None);assert_eq!(process_step_from_flow_node(&node).unwrap(),step);
    let mut missing=node.clone();missing.params.retain(|p|p.key!="height");assert!(process_step_from_flow_node(&missing).is_err());
    let mut invalid=node;invalid.params.iter_mut().find(|p|p.key=="material").unwrap().value="unknown".into();assert!(process_step_from_flow_node(&invalid).is_err());
}
`;await fs.writeFile(new URL('./member-flow-test.patch',import.meta.url),createPatch(file,old,s));console.log('member Flow test staged');
