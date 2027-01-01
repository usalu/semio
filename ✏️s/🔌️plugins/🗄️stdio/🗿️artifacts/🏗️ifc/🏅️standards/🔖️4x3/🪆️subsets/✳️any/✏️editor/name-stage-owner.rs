//! 🧷️ Original-owned selected Name stage admission and unique IFC entity traversal.
use super::*;
use semio_framework_job::OriginalSourceBinding;
use semio_plugin::action_staging::StagedFormRequest;
use std::sync::Arc;

#[derive(Clone,Copy)]
pub(super) struct Binding{pub(super) original:OriginalSourceBinding,pub(super) revision:[u8;32],pub(super) instance:u32}
semio_framework_value::artifact_retire_leaf!(Binding);

#[derive(Default,semio_framework_value::RetireOwned)]
pub(super) struct NameStageOwner{
 pub(super) request:Option<StagedFormRequest>,pub(super) loan:semio_s_artifact_stdio_ifc_details::source_loan::SourceLoan,pub(super) binding:Option<Binding>,
 pub(super) phase:u8,index:usize,id:u64,found:Option<usize>,pub(super) selection:Option<NameStageSelection>,
}
impl NameStageOwner{

 pub(super) fn prepared<'a>(&'a self,revision:[u8;32],instance:u32,view:&semio_plugin::ViewModel,interaction:&InteractionView<'_>,cx:&mut StepContext<'_>)->Result<Option<(&'a StagedFormRequest,&'a Entity,NameStageSelection)>,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.stage-cancelled").into())}
  let binding=self.binding.ok_or_else(||invalid("name.stage-source"))?;
  if !binding.original.matches(cx)||binding.revision!=revision||binding.instance!=instance||self.phase!=3{return Err(invalid("name.stage-source").into())}
  let request=self.request.as_ref().ok_or_else(||invalid("name.stage-original"))?;
  if request.token.window.len()>512||name_stage_context(request,view,interaction)?!=self.selection.ok_or_else(||invalid("name.stage-selection"))?.id{return Err(invalid("name.stage-context").into())}
  let demand=fixed(128);if !fits(cx,demand){return Ok(None)}pay(cx,demand)?;
  let source=self.loan.source().ok_or_else(||invalid("name.stage-source"))?.try_authority()?.get()?;
  let entity=source.entities.get(self.found.ok_or_else(||invalid("name.stage-missing"))?).ok_or_else(||invalid("name.stage-source"))?;
  Ok(Some((request,entity,self.selection.ok_or_else(||invalid("name.stage-source"))?)))
 }
 pub(super) fn receive(&mut self,donor:&mut Option<StagedFormRequest>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.stage-cancelled").into())}
  if self.request.is_some()||self.binding.is_some()||donor.is_none(){return Err(invalid("name.stage-original").into())}
  let demand=fixed(2*size_of::<StagedFormRequest>()+size_of::<Binding>());if !fits(cx,demand){return Ok(false)}
  pay(cx,demand)?;self.request=donor.take();Ok(true)
 }
 pub(super) fn advance(&mut self,owner:&Arc<IfcSnapshot>,snapshot:&IfcSnapshot,revision:[u8;32],instance:u32,view:&semio_plugin::ViewModel,interaction:&InteractionView<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.stage-cancelled").into())}
  let request=self.request.as_ref().ok_or_else(||invalid("name.stage-original"))?;
  if request.token.window.len()>512{return Err(invalid("name.stage-context").into())}
  let selected=name_stage_context(request,view,interaction)?;
  if self.phase>0&&self.id!=selected{return Err(invalid("name.stage-selection").into())}
  if self.binding.is_some_and(|binding|!binding.original.matches(cx)||binding.revision!=revision||binding.instance!=instance){return Err(invalid("name.stage-source").into())}
  if self.binding.is_none(){let demand=fixed(size_of::<Binding>());if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;self.binding=Some(Binding{original:OriginalSourceBinding::borrow(cx),revision,instance});return Ok(false)}
  if !self.loan.advance(owner,snapshot,revision,cx)?{return Ok(false)}
  if self.phase==3{return Ok(true)}
  if self.phase==2{
   let authority=self.loan.source().ok_or_else(||invalid("name.stage-source"))?.try_authority()?;
   let entity=authority.get()?.entities.get(self.found.ok_or_else(||invalid("name.stage-missing"))?).ok_or_else(||invalid("name.stage-source"))?;
   if let Some(selected)=stage_selection(request,entity,revision,instance,view.window_id.as_deref(),view.locale,cx)?{self.selection=Some(selected);self.phase=3;return Ok(true)}return Ok(false)
  }
  let demand=fixed(128);if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;
  if self.phase==0{
   let DslValue::Object(fields)=&request.args else{return Err(invalid("name.stage-fields").into())};if fields.len()!=5{return Err(invalid("name.stage-fields").into())}
   let mut id=None;for(key,value)in fields{if key=="entityId"{if id.is_some(){return Err(invalid("name.stage-id").into())}let text=value.as_str().ok_or_else(||invalid("name.stage-id"))?;if text.is_empty()||text.len()>20||text.starts_with('0')||!text.bytes().all(|byte|byte.is_ascii_digit()){return Err(invalid("name.stage-id").into())}id=Some(text.parse::<u64>().map_err(|_|invalid("name.stage-id"))?);}}
   self.id=id.ok_or_else(||invalid("name.stage-id"))?;self.phase=1;return Ok(false)
  }
  let authority=self.loan.source().ok_or_else(||invalid("name.stage-source"))?.try_authority()?;
  let source=authority.get()?;
  if let Some(entity)=source.entities.get(self.index){
   if entity.id==self.id&&self.found.replace(self.index).is_some(){return Err(invalid("name.stage-duplicate").into())}
   self.index+=1;
  }else if self.found.is_none(){return Err(invalid("name.stage-missing").into())}else{self.phase=2;}
  Ok(false)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::action_staging::StagedFormToken;
 use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
 #[test]
 fn original_source_scan_matches_neutral_owner_cases_and_retires(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("name-stage-owner-cases.json")).unwrap();
  for row in cases["cases"].as_array().unwrap(){
   let mut snapshot=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
   let wall=snapshot.entities.iter().find(|entity|entity.id==16).unwrap().clone();
   snapshot.entities=row["records"].as_array().unwrap().iter().map(|value|{let mut entity=wall.clone();entity.id=value.as_u64().unwrap();entity}).collect();
   let snapshot=Arc::new(snapshot);let revision=[0xab;32];let revision_text="ab".repeat(32);
   let args=serde_json::json!({"entityId":"16","baseName":"Demo Wall","name":"Edited","expectedRevision":revision_text,"instanceId":7});
   let mut donor=Some(StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:"ifc-inspector-1".into(),generation:"1".into(),revision:"ab".repeat(32)},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale:semio_ui_locale::Locale::En,page:None});
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(920),semio_framework_job::Generation(1));
   let mut work=NameStageOwner::default();
   let view=name_stage_test_view(semio_ui_locale::Locale::En);let state=name_stage_test_selection();let hover=Default::default();let peers=Default::default();let drafts=Default::default();let interaction=InteractionView::new(&state,&hover,&peers,&drafts);
   let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};assert!(!caller.work_turn(denied,1,|cx|work.receive(&mut donor,cx)).unwrap());assert!(donor.is_some());
   assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive(&mut donor,cx)).unwrap());assert!(donor.is_none());
   if row["result"]=="ready"{
    let mut wrong_view=view.clone();wrong_view.active_window_kind_id=Some("s.stdio.window.snapshot-details".into());
    assert!(caller.work_turn(grant(),1_000_000,|cx|work.advance(&snapshot,snapshot.as_ref(),revision,7,&wrong_view,&interaction,cx)).is_err());
    let mut wrong_state=state.clone();wrong_state.selection.values_mut().next().unwrap().ids=vec!["ifc-17".into()];let wrong=InteractionView::new(&wrong_state,&hover,&peers,&drafts);
    assert!(caller.work_turn(grant(),1_000_000,|cx|work.advance(&snapshot,snapshot.as_ref(),revision,7,&view,&wrong,cx)).is_err());
   }
   let expected=row["result"].as_str().unwrap();let mut result="pending";let mut checked_change=false;
   for _ in 0..100_000{
    if expected=="ready"&&work.index==1&&!checked_change{
     let mut changed=state.clone();changed.selection.values_mut().next().unwrap().ids=vec!["ifc-17".into()];let changed=InteractionView::new(&changed,&hover,&peers,&drafts);
     assert!(caller.work_turn(grant(),1_000_000,|cx|work.advance(&snapshot,snapshot.as_ref(),revision,7,&view,&changed,cx)).is_err());checked_change=true;
    }
    if expected=="cancelled"&&work.index==1{caller.cancel().cancel_now();}
    let foreign=if expected=="foreign-source"&&work.index==1{Some(Arc::new(snapshot.as_ref().clone()))}else{None};
    let active=foreign.as_ref().unwrap_or(&snapshot);let mut active_revision=revision;if expected=="foreign-revision"&&work.index==1{active_revision[31]^=1;}
    match caller.work_turn(grant(),1_000_000,|cx|work.advance(active,active.as_ref(),active_revision,7,&view,&interaction,cx)){
     Ok(true)=>{result="ready";break},Ok(false)=>{},Err(error)=>{let text=format!("{error:?}");result=if text.contains("name.stage-duplicate"){"duplicate"}else if text.contains("name.stage-missing"){"missing"}else if text.contains("name.stage-cancelled"){"cancelled"}else if text.contains("staging.original-source-loan"){"foreign-source"}else if text.contains("name.stage-source"){"foreign-revision"}else{"unexpected"};break},
    }
   }
   assert_eq!(result,expected,"{}",row["id"]);if expected=="ready"{assert!(checked_change);}
   if expected=="ready"{
    let prepared=caller.work_turn(grant(),1_000_000,|cx|work.prepared(revision,7,&view,&interaction,cx).map(|value|value.map(|(request,entity,selection)|(request.token.action==ACTION,entity.id,selection.id)))).unwrap();
    assert_eq!(prepared,Some((true,16,16)));
    assert!(caller.work_turn(grant(),1_000_000,|cx|work.prepared(revision,8,&view,&interaction,cx).map(|value|value.is_some())).is_err());
   }
   caller.retire_owned(work,grant());caller.finish();
  }
 }
}
