import assert from "node:assert/strict";
import {tool,authored,booleans,arrays,snake} from "./wood-dowel-jig-mating-contract.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",manifest=root+"📦️packages/🦀️rust/Cargo.toml",test=root+"🧪️tests/🔬️dowel-joint/🦀️.rs",fixture=root+"🧪️tests/🧫️cases/wood-dowel-jig-mating.json",read=async p=>globalThis.dowelJigPrefix?.get(p)??(await Bun.file(p).exists()?await Bun.file(p).text():null),before=await read(manifest);assert.equal(await read(test),null);assert.equal(await read(fixture),null);let after=before+'\n[[test]]\nname = "process3d_dowel_joint"\npath = "../../🧪️tests/🔬️dowel-joint/🦀️.rs"\n';Bun.TOML.parse(after);
const numeric=k=>k==="dowelRadius"?'number("dowel","radius")':k==="dowelLength"?'number("dowel","length")':'number("machine","'+k+'")';
const field=k=>{if(k==="secondInput")return snake(k)+':piece_id("place",1)';if(booleans.has(k))return snake(k)+':true';if(k==="assemblyOffset")return snake(k)+':offset';if(k==="datumA"||k==="datumB")return snake(k)+':shift(point(&f["'+k+'"]))';if(/^(body|fence)[AB](Min|Max)$/.test(k)){let base=k.slice(0,-3),i=k.endsWith("Min")?0:1;return snake(k)+':shift(point(&f["machine"]["'+base+'"]['+i+']))'}return snake(k)+':'+numeric(k)};
const fields=[...tool,...authored].map(field).join(",");
const law=`//! 🪵️ Durable two-member dowel replay and coupling.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,dowel_jig_placement_at,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id,Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,Stock,StockMaterial,WorkingSolid};
fn point(v:&serde_json::Value)->[f64;3]{serde_json::from_value(v.clone()).unwrap()}
#[test]
fn dowel_join_keeps_distinct_members_and_rejects_stale_or_independent_revisions(){
 let f:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/wood-dowel-jig-mating.json")).unwrap();
 let number=|section:&str,key:&str|f[section][key].as_f64().unwrap();
 let bounds=|i:usize|serde_json::from_value::<[[f64;3];2]>(f["members"][i]["bounds"].clone()).unwrap();
 let a=bounds(0);let b=bounds(1);let offset=point(&f["assemblyOffset"]);let size=|b:[[f64;3];2]|std::array::from_fn::<_,3,_>(|i|b[1][i]-b[0][i]);
 for delta in [[0.0;3],[4.1,-3.3,1.3]]{
  let shift=|v:[f64;3]|std::array::from_fn::<_,3,_>(|i|v[i]+delta[i]);let da=size(a);let db=size(b);
  let stock=Stock{id:"stock".into(),label:"Timber".into(),solid:WorkingSolid::Box{width:da[0],depth:da[1],height:da[2]},pose:Pose{position:shift(std::array::from_fn(|i|(a[0][i]+a[1][i])*0.5)),..Pose::default()},material:Some(StockMaterial::Timber)};
  let place=ProcessStep{id:"place".into(),label:"Second".into(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::PlaceMember{width:db[0],depth:db[1],height:db[2],material:StockMaterial::Timber,pose:Pose{position:shift(b[0]),..Pose::default()}}};
  let measure=ProcessMeasure::DowelJigMating{`+fields+`};
  let first=piece_id("place",0);let second=piece_id("place",1);let mut scene=ProcessWorkingScene{stock,steps:vec![place,ProcessStep{id:"mate".into(),label:"Dowel".into(),input:first.clone(),enabled:true,origin:None,measure:measure.clone()}]};
  dowel_jig_placement_at(&scene,1,&first,&measure).unwrap();
  let mut kernel=ProcessKernelReplay::new();let before=replay_tree(&mut kernel,&scene,Some(1)).unwrap();before.require_no_failure().unwrap();let first_id=before.leaves().find(|p|p.id==first).unwrap().member_id().unwrap().to_owned();let second_id=before.leaves().find(|p|p.id==second).unwrap().member_id().unwrap().to_owned();
  let result=replay_tree(&mut kernel,&scene,None).unwrap();result.require_no_failure().unwrap();assert_eq!(result.dowel_joints.len(),1);let joint=&result.dowel_joints[0];assert_eq!(joint.first_member.as_ref(),first_id);assert_eq!(joint.second_member.as_ref(),second_id);assert!(joint.sockets[0].matches(&result.leaves().find(|p|p.id==piece_id("mate",0)).unwrap().handle));assert!(joint.sockets[1].matches(&result.leaves().find(|p|p.id==piece_id("mate",1)).unwrap().handle));assert_eq!(result.leaves().count(),3);
  let undo=replay_tree(&mut kernel,&scene,Some(1)).unwrap();undo.require_no_failure().unwrap();assert_eq!(undo.leaves().count(),2);assert!(undo.dowel_joints.is_empty());
  scene.steps.push(ProcessStep{id:"move".into(),label:"Move".into(),input:piece_id("mate",1),enabled:true,origin:None,measure:ProcessMeasure::MoveMember{offset:[0.02,0.0,0.0]}});assert!(replay_tree(&mut kernel,&scene,None).unwrap().require_no_failure().is_err());scene.steps.pop();
  let ProcessMeasure::DowelJigMating{second_input,..}=&mut scene.steps[1].measure else{unreachable!()};*second_input="missing".into();let failed=replay_tree(&mut kernel,&scene,None).unwrap();assert!(failed.require_no_failure().is_err());assert!(failed.dowel_joints.is_empty());assert_eq!(failed.leaves().count(),2);
 }
}
`;
const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(law),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[manifest,before,after],[test,null,law],[fixture,null,await Bun.file(import.meta.dir+"/wood-dowel-jig-mating.json").text()]];console.log("Dowel replay coupling, undo, stale revision and independent move native law staged.");
