//! 🎚️ Funded fixed-intent binding for optional IFC Name presence.
use super::*;
use semio_framework_job::{admit_original_construction_settled,original_construction_settled_quote,OriginalConstructionAdmission,OriginalConstructionDemand};
use semio_plugin::action_staging::{StagedFormBinding,StagedFormBindingEdit,StagedFormEdit,StagedFormLayout,StagedFormToken};

fn demand(token:&StagedFormToken)->Result<OriginalConstructionDemand,ValueError>{
 let texts=[token.action.as_str(),token.generation.as_str(),token.revision.as_str(),token.window.as_str()];if texts.iter().any(|text|text.len()>512){return Err(invalid("name.presence-token"))}
 let capacity=texts.iter().map(|text|text.len()).sum::<usize>()+"name".len()+size_of::<String>()+size_of::<StagedFormBindingEdit>();
 Ok(OriginalConstructionDemand{items:7,copy_bytes:capacity+size_of::<StagedFormBinding>(),capacity_bytes:capacity,release_bytes:0,depth:3})
}
pub(super) fn quote(token:&StagedFormToken)->Result<(OriginalConstructionDemand,u64),ValueError>{original_construction_settled_quote::<StagedFormBinding>(demand(token)?,1)}
pub(super) fn build(token:&StagedFormToken,set_present:bool,target:&mut Option<StagedFormBinding>,admission:&mut OriginalConstructionAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.presence-cancelled").into())}
 let (required,fuel)=quote(token)?;if cx.should_yield()||cx.fuel_remaining()<fuel||!required.fits(cx.retained_grant()){return Ok(false)}let demand=demand(token)?;
 admit_original_construction_settled(cx,admission,target,demand,1,|_,_|crate::details::costed((||{
  let mut capacity=0usize;let mut text=|value:&str|->Result<String,ValueError>{let mut out=String::new();out.try_reserve_exact(value.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.presence-text"))?;out.push_str(value);capacity+=out.capacity();Ok(out)};
  let token=StagedFormToken{action:text(&token.action)?,generation:text(&token.generation)?,revision:text(&token.revision)?,window:text(&token.window)?};let key=text("name")?;
  let mut path=Vec::new();path.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.presence-path"))?;capacity+=path.capacity()*size_of::<String>();path.push(key);
  let mut edits=Vec::new();edits.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.presence-edits"))?;capacity+=edits.capacity()*size_of::<StagedFormBindingEdit>();
  edits.push(StagedFormBindingEdit::Fixed{edit:StagedFormEdit::Set{path,value:if set_present{DslValue::String(String::new())}else{DslValue::Null}}});
  let progress=RetainedCloneProgress{copied_items:demand.items,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()};Ok((StagedFormBinding{token,layout:StagedFormLayout::Replace,edits,text_prefill:None},progress))
 })()))
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
 #[test]
 fn fixed_presence_binding_is_funded_and_preserves_exact_token(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-presence-cases.json")).unwrap();
  for set_present in [false,true]{
   let expected=fixture["cases"].as_array().unwrap().iter().find(|row|row["id"]==(if set_present{"set-empty"}else{"unset"})).unwrap();
   let token=StagedFormToken{action:ACTION.into(),generation:"1".into(),revision:"ab".repeat(32),window:"ifc-inspector-1".into()};let mut target=None;let mut admission=OriginalConstructionAdmission::default();let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(932),semio_framework_job::Generation(1));
   let (required,fuel)=quote(&token).unwrap();let denied=RetainedCloneGrant{maximum_copy_bytes:required.copy_bytes-1,..grant()};assert!(!caller.work_turn(denied,1_000_000,|cx|build(&token,set_present,&mut target,&mut admission,cx)).unwrap());assert!(!caller.work_turn(grant(),fuel-1,|cx|build(&token,set_present,&mut target,&mut admission,cx)).unwrap());assert!(target.is_none());assert!(admission.terminal_is_empty());
   let mut ready=false;for _ in 0..100_000{if caller.work_turn(grant(),1_000_000,|cx|build(&token,set_present,&mut target,&mut admission,cx)).unwrap(){ready=true;break}}assert!(ready);
   let binding=target.as_ref().unwrap();assert_eq!(binding.token,token);assert_eq!(binding.layout,StagedFormLayout::Replace);assert_eq!(binding.edits.len(),1);
   let StagedFormBindingEdit::Fixed{edit:StagedFormEdit::Set{path,value}}=&binding.edits[0]else{panic!("fixed Name intent")};assert_eq!(path.len(),1);assert_eq!(path[0],"name");if expected["value"].is_null(){assert!(matches!(value,DslValue::Null));}else{assert_eq!(value.as_str(),expected["value"].as_str());}
   caller.retire_owned(target,grant());caller.retire_owned(admission,grant());caller.retire_owned(token,grant());caller.finish();
  }
 }
}
