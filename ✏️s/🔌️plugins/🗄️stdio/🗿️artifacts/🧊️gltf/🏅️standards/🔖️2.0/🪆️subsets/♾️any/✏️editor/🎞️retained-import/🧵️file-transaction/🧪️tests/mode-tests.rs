//! 🧪️ Final pick metadata remains with its original operation and exact target.
use super::*;
use super::super::pending::{with_session,ImportMode};
use semio_plugin::{ArtifactInferenceSessionAccess,ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
fn control(owner:&ArtifactInstanceOperationOwnerHandle,sequence:&str,end:Option<bool>,caller:&mut OriginalWorkFixture){
 let grant=OriginalWorkFixture::stock();let mut access=ArtifactInferenceSessionAccess::default();let mut done=false;
 for _ in 0..10_000{if done{break}caller.work_turn(grant,4096,|cx|{done=with_session(owner,&mut access,cx,|session,cx|match end{Some(finish)=>session.end_sequence(sequence,finish,cx),None=>session.begin_sequence(sequence,cx)})?.unwrap_or(false);Ok(())}).unwrap()}assert!(done);caller.retire_owned(access,grant);
}
fn args(fields:&serde_json::Value,index:usize)->DslValue{
 let mut values=vec![("index".into(),DslValue::uint(index as u64)),("total".into(),DslValue::uint(2)),("name".into(),DslValue::String(format!("file-{index}.gltf"))),("payload".into(),DslValue::String("data:application/octet-stream;base64,AQID".into())),("pickSequence".into(),DslValue::String(fields["sequence"].as_str().unwrap_or("42").into()))];
 for name in ["mode","id","slot"]{if let Some(value)=fields[name].as_str(){values.push((name.into(),DslValue::String(value.into())))}}DslValue::object(values)
}
fn retire_owner(owner:ArtifactInstanceOperationOwnerHandle,caller:&mut OriginalWorkFixture){let grant=OriginalWorkFixture::stock();let mut alias=ArtifactInstanceOperationOwnerAliasRetirement::new(owner);for _ in 0..10_000{if alias.terminal_is_empty(){break}caller.turn(grant,|cx|{alias.step(cx,grant).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(alias.terminal_is_empty())}
#[test]
fn completed_pick_carries_typed_mode_and_exact_validated_target(){
 let law:serde_json::Value=serde_json::from_str(include_str!("mode.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let owner=ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));let foreign=ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));control(&owner,"42",None,&mut caller);
  let first=&case["first"];let second=case.get("second").unwrap_or(first);let mut failed=false;
  for index in 0..2{let fields=if index==0{first}else{second};let mut original=args(fields,index);let mut work=FileTransaction::new(1024,4096);
   caller.work_turn(grant,4096,|cx|{assert!(work.decision(cx).is_none());Ok(())}).unwrap();for _ in 0..10_000{if work.received(){break}caller.work_turn(grant,4096,|cx|{work.receive(&mut original,cx)?;Ok(())}).unwrap()}assert!(work.received());
   let selected=if index==1&&case["foreign"]==true{&foreign}else{&owner};let mut result=FileOutcome::Pending;
   for _ in 0..100_000{if result!=FileOutcome::Pending{break}match caller.work_turn(grant,4096,|cx|work.step(selected,&original,cx)){Ok(outcome)=>result=outcome,Err(error)=>{caller.retire_owned(error,grant);failed=true;break}}}
   if index==0{assert!(!failed);assert_eq!(result,FileOutcome::Staged)}else if case["error"]==true{assert!(failed);assert_eq!(result,FileOutcome::Pending);caller.work_turn(grant,4096,|cx|{assert!(work.decision(cx).is_none());Ok(())}).unwrap()}else{
    assert!(!failed);assert_eq!(result,FileOutcome::ReadyForAssembly);caller.work_turn(grant,4096,|cx|{let decision=work.decision(cx).unwrap();let expected=match case["expected"].as_str().unwrap(){"add"=>ImportMode::Add,"image"=>ImportMode::Image,_=>ImportMode::Open};assert_eq!(decision.mode,expected);assert_eq!(decision.id,first["id"].as_str());assert_eq!(decision.slot,first["slot"].as_str());Ok(())}).unwrap();
    let files=work.files_mut().unwrap().take().unwrap();assert_eq!(files.len(),2);caller.retire_owned(files,grant);
   }
   for _ in 0..100_000{if work.empty(){break}caller.turn(grant,|cx|{work.close(cx)?;assert!(work.decision(cx).is_none());Ok(())}).unwrap()}assert!(work.empty());caller.retire_owned(original,grant);
   if failed{break}
  }
  assert_eq!(failed,case["error"]==true);control(&owner,"42",Some(!failed),&mut caller);if failed{control(&owner,"43",None,&mut caller);control(&owner,"43",Some(false),&mut caller)}retire_owner(owner,&mut caller);retire_owner(foreign,&mut caller);caller.finish();
 }
}
