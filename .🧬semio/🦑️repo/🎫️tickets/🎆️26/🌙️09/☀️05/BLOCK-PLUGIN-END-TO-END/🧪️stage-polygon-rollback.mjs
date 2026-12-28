import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const path="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/📐️polygon-face-publication/🦀️.rs";
const original=readFileSync(path,"utf8");
if(original.includes("fn retained_polygon_face_rollback_keeps_existing_topology"))throw Error("test already exists");
const tests=`
#[cfg(test)]
mod retained_ring_rollback_tests{
 use super::*;
 use semio_framework_3d_brep_representation::topology::{Edge,Vertex};
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};

 #[test]
 fn retained_polygon_face_rollback_keeps_existing_topology(){
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};
  let mut wallet=AuthoringWallet::new(grant,1<<30);let mut registry=BrepRegistry::new();
  let points=[[10.0,20.0,30.0],[10.0,22.0,30.0],[14.0,20.0,30.0]];let mut vertices=Vec::new();let mut existing=Vec::new();
  for p in points{let label=registry.body.new_label();let value=Vertex{position:Pnt3::new(p[0],p[1],p[2]),tol:Tol::DEFAULT,label};let id=registry.body.vertices.insert(value.clone());vertices.push((id,value));}
  for i in 0..3{let a=vertices[i].1.position;let b=vertices[(i+1)%3].1.position;let curve=registry.body.curves3.insert(Curve3::Line{origin:a,dir:b-a});let label=registry.body.new_label();let value=Edge{curve,range:(0.0,1.0),v0:vertices[i].0,v1:vertices[(i+1)%3].0,tol:Tol::DEFAULT,label};let id=registry.body.edges.insert(value.clone());existing.push((id,value));}
  let mut face=registry.plan_polygon_face_points(3).unwrap();
  for _ in 0..10_000{
   if face.journal.iter().any(|e|matches!(e,EntityRef::Coedge(_))){break}
   let point=face.next_point_index().map(|i|points[i]);
   let(turn,_)=wallet.run_settled(grant,1<<20,|effect|{let result=registry.step_polygon_face_topology(&mut face,None,point,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
   let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();
  }
  assert!(face.journal.iter().any(|e|matches!(e,EntityRef::Coedge(_))));assert!(!face.topology_ready());for(id,value)in &existing{assert_eq!(registry.body.edges.get(*id),Some(value));}
  for _ in 0..100_000{if face.terminal_is_empty(){break}let(turn,_)=wallet.run_settled(grant,1<<20,|effect|{let result=registry.close_polygon_face(&mut face,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let receipt=turn.result.unwrap().progress();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();}
  assert!(face.terminal_is_empty());assert_eq!(registry.unpublished_topology,0);for(id,value)in &vertices{assert_eq!(registry.body.vertices.get(*id),Some(value));}for(id,value)in &existing{assert_eq!(registry.body.edges.get(*id),Some(value));}assert_eq!(registry.body.vertices.len(),3);assert_eq!(registry.body.edges.len(),3);assert_eq!(registry.body.coedges.len(),0);assert_eq!(registry.body.loops.len(),0);assert_eq!(registry.body.faces.len(),0);assert_eq!(registry.body.curves2.len(),0);assert_eq!(registry.body.curves3.len(),3);assert_eq!(registry.body.surfaces.len(),0);
  let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::new(registry).unwrap_or_else(|_|panic!("registry retirement"));
  for _ in 0..100_000{if retire.terminal_is_empty(){return}let body=retire.next_demand(0).unwrap().copy_bytes;let(turn,_)=wallet.run_settled(grant,1<<20,|effect|retire.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.progress().fits(grant));wallet.post(receipt.progress()).unwrap();}panic!("registry retirement stalled");
 }
}
`;
const output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","polygon-rollback-test.patch");mkdirSync(dirname(output),{recursive:true});writeFileSync(output,createPatch(path,original,original+tests,"live","proposed"));console.log(`staged ${output}`);
