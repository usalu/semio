import fs from 'node:fs/promises';import {createPatch} from 'diff';const root='/Users/ueli/Documents/semio/',name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs';let old=await fs.readFile(root+name,'utf8');let s=old+`
/// ⛓️ Round-trips both chain families and all motion and body dimensions from the neutral fixture.
#[test]
fn chain_bar_crosscut_flow_preserves_installed_tool_and_full_feed() {
 use semio_s_artifact_process_process3d_model::snapshot::{ChainBarFamily,flow_node_from_process_step,process_step_from_flow_node};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/chain-saw-square-cut.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap().iter().filter(|row|row["accept"]==true) {
  let tool=&row["tool"];let f=|name|tool[name].as_f64().unwrap();let family=match row["family"].as_str().unwrap(){"timber"=>ChainBarFamily::Timber,"diamond"=>ChainBarFamily::DiamondConcrete,_=>panic!("fixture family")};
  let measure=ProcessMeasure::ChainBarCrosscut {family,kerf:f("kerf"),bar_length:f("barLength"),max_cut_depth:f("maxCutDepth"),bar_width:f("barWidth"),nose_radius:f("noseRadius"),upper_clearance:f("upperClearance"),lower_clearance:f("lowerClearance"),housing:serde_json::from_value(tool["housing"].clone()).unwrap(),handle:serde_json::from_value(tool["handle"].clone()).unwrap(),station:row["station"].as_f64().unwrap(),feed:[row["feed"]["start"].as_f64().unwrap(),row["feed"]["end"].as_f64().unwrap()]};
  let step=ProcessStep {id:"chain".into(),label:"Chain".into(),input:"stock".into(),enabled:true,origin:None,measure};let node=flow_node_from_process_step(&step,0,None);assert!(!node.params.iter().any(|p|p.key.starts_with("pose")));assert_eq!(process_step_from_flow_node(&node).unwrap(),step);
  for (key,value) in [("feedEnd","NaN"),("feedStart","999"),("housingX","0"),("family","unknown")] {let mut invalid=node.clone();invalid.params.iter_mut().find(|p|p.key==key).unwrap().value=value.into();assert!(process_step_from_flow_node(&invalid).is_err(),"{key}");}
 }
}
`;await fs.writeFile(new URL('./chain-bar-flow-tests.patch',import.meta.url),createPatch(name,old,s));console.log('Staged neutral chain Flow law; fixture must be copied to schema cases at coordinated landing');
