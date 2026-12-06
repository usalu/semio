//! 🩹️ A revision patches the previous complete scene in place: the result equals a full rebuild while only the changed roots cost work.
use super::{limits,scene_funding};
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedScene,PreparedSceneCloseJob,ScenePaintJob};
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::keys::{scene_delta,SceneDelta,SceneKeyScan,SceneKeys};
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentAlgorithmLimits,DocumentSceneLimits,DocumentScenePlan,DocumentVectorJob};
use serde_json::{json,Value};

/// 🧾️ A finite stock large enough to prepare and paint the largest fixture document.
fn wallet()->scene_funding::Wallet{scene_funding::Wallet::from_grant(RetainedCloneGrant{maximum_items:1<<28,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<31,maximum_release_bytes:1<<31,maximum_depth:256},2_000_000)}
fn paint(plan:DocumentScenePlan,grant:usize)->(scene_funding::Funded<PreparedScene>,u64){
 let mut job=ScenePaintJob::new(plan,0.001,limits());let mut ledger=wallet();let mut work=0;let mut done=false;
 for _ in 0..4000000{let progress=ledger.turn_effect(grant,|ledger,effect|job.advance(grant,ledger,effect)).unwrap();work=progress.work;if progress.done{done=true;break;}}
 assert!(done);
 let(mut retirement,output)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(retirement,ledger,grant);assert!(retirement.terminal_is_empty());
 (scene_funding::Funded::from_parts(output.unwrap(),ledger),work)
}
fn close(scene:scene_funding::Funded<PreparedScene>,grant:usize){let(scene,mut ledger)=scene.into_parts();let mut retirement=PreparedSceneCloseJob::new(scene);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(retirement,ledger,grant);}
fn spec()->Value{serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🩹️patch/🔣️.json")).unwrap()}
fn merged(mut layer:Value,edit:&Value)->Value{for(key,value)in edit.as_object().unwrap(){layer[key]=value.clone();}layer}
fn document(spec:&Value,size:usize,edit:Option<&Value>)->DrawingSnapshot{
 let layers:Vec<Value>=(0..size).map(|index|{let mut layer=spec["layer"].clone();layer["id"]=json!(format!("l{index}"));layer["name"]=json!(format!("l{index}"));layer["transform"]["x"]=json!(index);match edit{Some(edit)if index==size/2=>merged(layer,edit),_=>layer}}).collect();
 serde_json::from_value(json!({"schema":"drawing.document","id":"document","layers":layers,"assets":{}})).unwrap()
}
fn keys(document:&DrawingSnapshot)->SceneKeys{let mut scan=SceneKeyScan::new(1024,32768);loop{let(done,_)=scan.step(document);if done{return scan.finish();}}}
fn prepare(document:&DrawingSnapshot,roots:Option<&[usize]>)->(DocumentScenePlan,u64){
 let mut job=DocumentVectorJob::new(document,DocumentSceneLimits::default(),DocumentAlgorithmLimits::default()).unwrap();
 if let Some(roots)=roots{job.restrict(roots).unwrap();}
 let mut wallet=wallet();let mut work=0;let mut done=false;
 for _ in 0..4000000{let progress=wallet.turn_effect(7,|ledger,effect|job.advance(7,ledger,effect)).unwrap();work=progress.work;if progress.done{done=true;break;}}
 assert!(done);
 let plan=job.result().unwrap();let(mut retirement,rest)=job.into_retirement();assert!(rest.is_none());
 semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(retirement,wallet,1);
 (plan,work)
}
fn patched_equals_full(before:&DrawingSnapshot,after:&DrawingSnapshot,name:&str)->(SceneDelta,u64,u64){
 let delta=scene_delta(&keys(before),&keys(after)).unwrap_or_else(||panic!("{name}: the revision must be patchable"));
 let(base_plan,_)=prepare(before,None);let(scene,_)=paint(base_plan,4096);
 let(full_plan,full_units)=prepare(after,None);let(full,_)=paint(full_plan,4096);
 let(mini_plan,plan_units)=prepare(after,Some(&delta.roots));
 let(mut base,base_wallet)=scene.into_parts();let paint_units;
 if delta.geometry{
  let(mini,painted)=paint(mini_plan,4096);paint_units=painted;
  let(mut mini,wallet)=mini.into_parts();
  assert!(base.patch_roots(&delta.roots,&mut mini.plan,Some(&mut mini.geometry),&limits()),"{name}");
  close(scene_funding::Funded::from_parts(mini,wallet),4096);
 }else{
  paint_units=0;let mut plan=mini_plan;
  assert!(base.patch_roots(&delta.roots,&mut plan,None,&limits()),"{name}");
  wallet().close_owned(plan);
 }
 assert_eq!(base.plan.nodes,full.plan.nodes,"{name}: plan nodes");
 assert_eq!(base.geometry,full.geometry,"{name}: geometry");
 assert_eq!(base.counts,full.counts,"{name}: counts");
 assert_eq!(base.flatness.to_bits(),full.flatness.to_bits(),"{name}: flatness");
 close(scene_funding::Funded::from_parts(base,base_wallet),4096);close(full,4096);
 (delta,plan_units+paint_units,full_units)
}
#[test]
fn a_style_or_geometry_revision_equals_a_full_rebuild_and_costs_work_independent_of_the_document_size(){
 let spec=spec();let sizes:Vec<usize>=spec["sizes"].as_array().unwrap().iter().map(|size|size.as_u64().unwrap() as usize).collect();
 for case in spec["cases"].as_array().unwrap(){
  let name=case["name"].as_str().unwrap();let mut costs=Vec::new();
  for &size in &sizes{
   let(delta,units,full)=patched_equals_full(&document(&spec,size,None),&document(&spec,size,Some(&case["edit"])),name);
   assert_eq!(delta.roots.len(),case["roots"].as_u64().unwrap() as usize,"{name} at {size} layers");
   assert_eq!(delta.geometry,case["geometry"].as_bool().unwrap(),"{name} at {size} layers");
   if !delta.roots.is_empty(){assert_eq!(delta.roots,[size/2],"{name}: exactly the edited root");}
   costs.push((units,full));
  }
  let(small,large)=(costs[0],costs[costs.len()-1]);
  assert_eq!(small.0,large.0,"{name}: patch units must not depend on the document size");
  if large.0>0{assert!(large.1>20*large.0,"{name}: a full rebuild of the large document ({}) must cost far more than its patch ({})",large.1,large.0);}
 }
}
#[test]
fn a_revision_that_changes_the_root_set_or_an_operand_component_is_planned_exactly(){
 let spec=spec();
 assert!(scene_delta(&keys(&document(&spec,1,None)),&keys(&document(&spec,2,None))).is_none(),"adding a root rebuilds everything");
 let rows:Value=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();
 let operands=&spec["operands"];let row=rows.as_array().unwrap().iter().find(|row|row["name"]==operands["source"]).unwrap();
 for case in operands["cases"].as_array().unwrap(){
  let name=case["name"].as_str().unwrap();let before:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();
  let mut edited=row["document"].clone();let at=case["layer"].as_u64().unwrap() as usize;edited["layers"][at]=merged(edited["layers"][at].clone(),&case["edit"]);
  let after:DrawingSnapshot=serde_json::from_value(edited).unwrap();
  let(delta,_,_)=patched_equals_full(&before,&after,name);
  assert_eq!(delta.roots,case["roots"].as_array().unwrap().iter().map(|root|root.as_u64().unwrap() as usize).collect::<Vec<_>>(),"{name}");
  assert_eq!(delta.geometry,case["geometry"].as_bool().unwrap(),"{name}");
 }
}
