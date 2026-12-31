#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;
use super::*;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value_testing_admission::{EffectBank,Wallet};
use semio_framework_value_testing_allocator::observe_retirement_allocations;

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:32}}
fn name(location:JsonRootLocation)->String{
 let f=location.frame;let owner=match f.kind{
  JsonRootOwner::Document=>String::new(),JsonRootOwner::Asset=>"asset/".into(),
  JsonRootOwner::Scene=>format!("scenes/{}/",f.a),JsonRootOwner::Mesh=>format!("meshes/{}/",f.a),
  JsonRootOwner::Primitive=>format!("meshes/{}/primitives/{}/",f.a,f.b),
  JsonRootOwner::Material=>format!("materials/{}/",f.a),JsonRootOwner::Pbr=>format!("materials/{}/pbrMetallicRoughness/",f.a),
  JsonRootOwner::BaseColor=>format!("materials/{}/pbrMetallicRoughness/baseColorTexture/",f.a),
  JsonRootOwner::Normal=>format!("materials/{}/normalTexture/",f.a),_=>panic!("unexpected fixture owner")
 };format!("{}{}",owner,if location.extra{"extras"}else{"extensions"})
}
#[test]
fn catalogue_resumes_denied_turns_and_preserves_explicit_null(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("root-catalogue.json")).unwrap();
 let mut document:GltfDocument=serde_json::from_value(fixture["document"].clone()).unwrap();
 document.asset.extras=Some(GltfJson::Null);document.meshes[0].primitives[1].extensions=Some(GltfJson::Null);document.extras=Some(GltfJson::Null);
 let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));
 let source=driver::admit(&mut bank,document);let other=driver::admit(&mut bank,GltfDocument::default());
 let mut cursor=JsonRootCatalogue::default();let mut actual=Vec::new();let g=bank.loan(1,65536);
 loop{
  let (_,work)=cursor.next_demand();if work==0{break}
  if cursor.identity.is_some(){let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work,|effect,_|{let before=effect.performed_work();let result=cursor.next(other.borrow(),effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.work==0&&turn.result.is_err()));bank.post(Default::default(),g,heap);}
  let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work-1,|effect,_|{let before=effect.performed_work();let result=cursor.next(source.borrow(),effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));
  assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.work==0&&matches!(turn.result,Ok(JsonRootStep::Denied))));bank.post(Default::default(),g,heap);
  let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work,|effect,_|{let before=effect.performed_work();let result=cursor.next(source.borrow(),effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));
  assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));let RetainedWorkPoll::Complete(turn)=poll else{panic!("catalogue suspended")};assert_eq!(turn.work,u128::from(work));let step=turn.result.unwrap();bank.post(step.progress(),g,heap);
  if let JsonRootStep::Root(location)=step{
   let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,WORK,|effect,_|{let before=effect.performed_work();let result=cursor.view(source.borrow(),location,effect).map(|v|v.map(|v|matches!(v,GltfJson::Null)));RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));
   assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("view suspended")};let null=turn.result.unwrap().unwrap();let key=name(location);assert_eq!(null,matches!(key.as_str(),"asset/extras"|"meshes/0/primitives/1/extensions"|"extras"));actual.push(key);bank.post(Default::default(),g,heap);
  }
 }
 let expected:Vec<&str>=fixture["expected"].as_array().unwrap().iter().map(|x|x.as_str().unwrap()).collect();assert_eq!(actual,expected);
 let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,0,|effect,_|{let before=effect.performed_work();let result=cursor.close(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.work==0&&matches!(turn.result,Ok(None))));bank.post(Default::default(),g,heap);
 let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,1,|effect,_|{let before=effect.performed_work();let result=cursor.close(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("close suspended")};let progress=turn.result.unwrap().unwrap();assert_ne!(progress,RetainedCloneProgress::default());bank.post(progress,g,heap);
 let mut cancelled=JsonRootCatalogue::default();
 let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,WORK,|effect,_|{let before=effect.performed_work();let result=cancelled.next(source.borrow(),effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("initial step suspended")};let step=turn.result.unwrap();bank.post(step.progress(),g,heap);assert_ne!(cancelled.next_demand().1,0);
 let ((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,1,|effect,_|{let before=effect.performed_work();let result=cancelled.close(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("cancel suspended")};bank.post(turn.result.unwrap().unwrap(),g,heap);assert_eq!(cancelled.next_demand().1,0);
 driver::close_source(other,&mut bank);driver::close_source(source,&mut bank);
}
