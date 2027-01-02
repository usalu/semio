//! 🧷️ Original-owned selected Name stage admission and unique IFC entity traversal.
use super::*;
use semio_framework_job::{OriginalSourceBinding,admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,original_construction_settled_quote};
use semio_plugin::action_staging::StagedFormRequest;
use std::sync::Arc;

#[derive(Clone,Copy)]
pub(super) struct Binding{pub(super) original:OriginalSourceBinding,pub(super) revision:[u8;32],pub(super) instance:u32}
semio_framework_value::artifact_retire_leaf!(Binding);

#[derive(Default,semio_framework_value::RetireOwned)]
pub(in super::super) struct NameStageOwner{
 pub(super) request:Option<StagedFormRequest>,pub(super) loan:semio_s_artifact_stdio_ifc_details::source_loan::SourceLoan,pub(super) binding:Option<Binding>,
 pub(super) phase:u8,index:usize,id:u64,found:Option<usize>,pub(super) selection:Option<NameStageSelection>,
 seed:Option<DslValue>,discarded:Option<DslValue>,construction:Option<OriginalConstructionAdmission>,
}

fn seed_values<'a>(entity:&'a Entity,id:u64,fields:&'a [(String,DslValue)])->Result<(Option<&'a str>,Option<&'a str>),ValueError>{
 let base=selected_name_state(entity,id).ok_or_else(||invalid("name.stage-base"))?;
 let draft=match fields.iter().find(|(key,_)|key=="name"){None=>base,Some((_,DslValue::Null))=>None,Some((_,value))=>Some(value.as_str().ok_or_else(||invalid("name.stage-value"))?)};
 Ok((base,draft))
}
fn seed_demand(id:&str,base:Option<&str>,draft:Option<&str>,revision:&str)->Result<OriginalConstructionDemand,ValueError>{
 let base=base.unwrap_or("");let draft=draft.unwrap_or("");
 if id.len()>20||base.len()>1020||draft.len()>1020||revision.len()!=64{return Err(invalid("name.stage-seed"))}
 let capacity=5*size_of::<(String,DslValue)>()+["entityId","baseName","name","expectedRevision","instanceId"].iter().map(|key|key.len()).sum::<usize>()+id.len()+base.len()+draft.len()+revision.len();
 Ok(OriginalConstructionDemand{items:10,copy_bytes:capacity+size_of::<DslValue>(),capacity_bytes:capacity,release_bytes:0,depth:2})
}
fn seed_quote(demand:OriginalConstructionDemand)->Result<(OriginalConstructionDemand,u64),ValueError>{
 let(mut quote,fuel)=original_construction_settled_quote::<DslValue>(demand,1)?;
 quote.copy_bytes=quote.copy_bytes.checked_add(4096).ok_or_else(||invalid("name.stage-quote"))?;
 quote.items=quote.items.checked_add(1).ok_or_else(||invalid("name.stage-quote"))?;
 Ok((quote,fuel.checked_add(1).ok_or_else(||invalid("name.stage-quote"))?))
}

impl NameStageOwner{
 pub(in super::super) fn admitted_turn_demand(&self)->Result<Option<(OriginalConstructionDemand,u64)>,ValueError>{
  if self.phase!=2||(self.seed.is_some()&&self.construction.as_ref().is_none_or(OriginalConstructionAdmission::terminal_is_empty)){return Ok(None)}
  let Some(source)=self.loan.source()else{return Ok(None)};
  let request=self.request.as_ref().ok_or_else(||invalid("name.stage-original"))?;
  let DslValue::Object(fields)=&request.args else{return Err(invalid("name.stage-fields"))};
  if fields.len()>2{return Ok(None)}
  let id=fields.iter().find(|(key,_)|key=="entityId").and_then(|(_,value)|value.as_str()).ok_or_else(||invalid("name.stage-id"))?;
  let authority=source.try_authority()?;let entity=authority.get()?.entities.get(self.found.ok_or_else(||invalid("name.stage-missing"))?).ok_or_else(||invalid("name.stage-source"))?;
  let (base,draft)=seed_values(entity,self.id,fields)?;
  seed_quote(seed_demand(id,base,draft,&request.token.revision)?).map(Some)
 }
 pub(in super::super) fn demand(&self)->Result<RetirementDemand,ValueError>{
  if self.binding.is_none(){return Ok(fixed(size_of::<Binding>()))}
  if self.loan.source().is_none(){return self.loan.demands()}
  if let Some((quote,_))=self.admitted_turn_demand()?{return Ok(RetirementDemand{copy_bytes:quote.copy_bytes,capacity_bytes:quote.capacity_bytes,release_bytes:quote.release_bytes,depth:quote.depth})}
  if self.phase==2{return Ok(fixed(if self.seed.is_some(){2*size_of::<DslValue>()}else{4096}))}
  Ok(fixed(128))
 }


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
 pub(in super::super) fn receive(&mut self,donor:&mut Option<StagedFormRequest>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.stage-cancelled").into())}
  if self.request.is_some()||self.binding.is_some()||donor.is_none(){return Err(invalid("name.stage-original").into())}
  let demand=fixed(2*size_of::<StagedFormRequest>()+size_of::<Binding>());if !fits(cx,demand){return Ok(false)}
  pay(cx,demand)?;self.request=donor.take();Ok(true)
 }
 pub(in super::super) fn advance(&mut self,owner:&Arc<IfcSnapshot>,snapshot:&IfcSnapshot,revision:[u8;32],instance:u32,view:&semio_plugin::ViewModel,interaction:&InteractionView<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.stage-cancelled").into())}
  let request=self.request.as_ref().ok_or_else(||invalid("name.stage-original"))?;
  if request.token.window.len()>512{return Err(invalid("name.stage-context").into())}
  let selected=name_stage_context(request,view,interaction)?;
  if self.phase>0&&self.id!=selected{return Err(invalid("name.stage-selection").into())}
  if self.binding.is_some_and(|binding|!binding.original.matches(cx)||binding.revision!=revision||binding.instance!=instance){return Err(invalid("name.stage-source").into())}
  if self.binding.is_none(){let demand=fixed(size_of::<Binding>());if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;self.binding=Some(Binding{original:OriginalSourceBinding::borrow(cx),revision,instance});return Ok(false)}
  let loan_ready=self.loan.source().is_some();if !self.loan.advance(owner,snapshot,revision,cx)?{return Ok(false)}
  if !loan_ready{return Ok(false)}
  if self.phase==3{return Ok(true)}
  if self.phase==2{
   let authority=self.loan.source().ok_or_else(||invalid("name.stage-source"))?.try_authority()?;
   let entity=authority.get()?.entities.get(self.found.ok_or_else(||invalid("name.stage-missing"))?).ok_or_else(||invalid("name.stage-source"))?;
   if matches!(&request.args,DslValue::Object(fields) if fields.len()<=2){
    if self.seed.is_none()||self.construction.as_ref().is_some_and(|value|!value.terminal_is_empty()){
     let DslValue::Object(fields)=&request.args else{unreachable!()};
     let id=fields.iter().find(|(key,_)|key=="entityId").and_then(|(_,value)|value.as_str()).ok_or_else(||invalid("name.stage-id"))?;
     let (base,draft)=seed_values(entity,self.id,fields)?;
     let demand=seed_demand(id,base,draft,&request.token.revision)?;let (quote,fuel)=seed_quote(demand)?;
     if cx.should_yield()||cx.fuel_remaining()<fuel||!quote.fits(cx.retained_grant()){return Ok(false)}
     let validation=fixed(4096);if !fits(cx,validation){return Ok(false)}pay(cx,validation)?;
     if base.is_some_and(|value|value.chars().count()>255)||draft.is_some_and(|value|value.chars().count()>255)||request.page.is_some(){return Err(invalid("name.stage-base").into())}
     let digits=b"0123456789abcdef";let text=request.token.revision.as_bytes();
     if revision.iter().enumerate().any(|(i,byte)|text[2*i]!=digits[(byte>>4)as usize]||text[2*i+1]!=digits[(byte&15)as usize]){return Err(invalid("name.stage-revision").into())}
     admit_original_construction_settled(cx,self.construction.get_or_insert_with(Default::default),&mut self.seed,demand,1,|_,_|crate::details::costed((||{
      let copy=|value:&str|->Result<String,ValueError>{let mut text=String::new();text.try_reserve_exact(value.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.stage-seed"))?;text.push_str(value);Ok(text)};
      let mut output=Vec::new();output.try_reserve_exact(5).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.stage-seed"))?;
      let mut retained=output.capacity()*size_of::<(String,DslValue)>();
      for(key,value)in [("entityId",Some(id)),("baseName",base),("name",draft),("expectedRevision",Some(request.token.revision.as_str())),("instanceId",None)]{
       let key=copy(key)?;retained+=key.capacity();let value=match value{Some(value)=>{let value=copy(value)?;retained+=value.capacity();DslValue::String(value)},None if key=="instanceId"=>DslValue::uint(u64::from(instance)),None=>DslValue::Null};output.push((key,value));
      }
      let progress=RetainedCloneProgress{copied_items:demand.items,copied_bytes:demand.copy_bytes,retained_capacity_bytes:retained,..Default::default()};Ok((DslValue::Object(output),progress))
     })()))?;return Ok(false)
    }
    let demand=fixed(2*size_of::<DslValue>());if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;
    if self.discarded.is_some(){return Err(invalid("name.stage-seed").into())}
    let seed=self.seed.take().ok_or_else(||invalid("name.stage-seed"))?;
    self.discarded=Some(std::mem::replace(&mut self.request.as_mut().ok_or_else(||invalid("name.stage-original"))?.args,seed));return Ok(false)
   }
   if let Some(selected)=stage_selection(request,entity,revision,instance,view.window_id.as_deref(),view.locale,cx)?{self.selection=Some(selected);self.phase=3;return Ok(true)}return Ok(false)
  }
  let demand=fixed(128);if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;
  if self.phase==0{
   let DslValue::Object(fields)=&request.args else{return Err(invalid("name.stage-fields").into())};if fields.len()!=1&&fields.len()!=2{return Err(invalid("name.stage-fields").into())}
   let(mut id,mut draft)=(None,false);for(key,value)in fields{match key.as_str(){"entityId" if id.is_none()=>{let text=value.as_str().ok_or_else(||invalid("name.stage-id"))?;if text.is_empty()||text.len()>20||text.starts_with('0')||!text.bytes().all(|byte|byte.is_ascii_digit()){return Err(invalid("name.stage-id").into())}id=Some(text.parse::<u64>().map_err(|_|invalid("name.stage-id"))?);},"name" if !draft=>{if !matches!(value,DslValue::Null|DslValue::String(_)){return Err(invalid("name.stage-value").into())}draft=true;},_=>return Err(invalid("name.stage-fields").into())}}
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
   let mut wall=snapshot.entities.iter().find(|entity|entity.id==16).unwrap().clone();
   if row["unset"]==true{wall.args[2]=semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue::Unset;}
   snapshot.entities=row["records"].as_array().unwrap().iter().map(|value|{let mut entity=wall.clone();entity.id=value.as_u64().unwrap();entity}).collect();
   let snapshot=Arc::new(snapshot);let revision=[0xab;32];
   let args=if row["ingress"]=="forged"{serde_json::json!({"entityId":"16","name":"Edited","instanceId":9})}else if row["seed"]==true{serde_json::json!({"entityId":"16"})}else if row["nullDraft"]==true{serde_json::json!({"entityId":"16","name":null})}else{serde_json::json!({"entityId":"16","name":row["draft"].as_str().unwrap_or("Edited")})};
   let mut donor=Some(StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:"ifc-inspector-1".into(),generation:"1".into(),revision:row["token"].as_str().unwrap_or("ab").repeat(32)},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale:semio_ui_locale::Locale::En,page:None});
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
     Ok(true)=>{result="ready";break},Ok(false)=>{},Err(error)=>{let text=format!("{error:?}");result=if text.contains("name.stage-duplicate"){"duplicate"}else if text.contains("name.stage-missing"){"missing"}else if text.contains("name.stage-cancelled"){"cancelled"}else if text.contains("staging.original-source-loan"){"foreign-source"}else if text.contains("name.stage-source"){"foreign-revision"}else if text.contains("name.stage-fields"){"fields"}else if text.contains("name.stage-revision"){"revision"}else{"unexpected"};break},
    }
   }
   assert_eq!(result,expected,"{}",row["id"]);if expected=="ready"{assert!(checked_change);}
   if expected=="ready"{
    let prepared=caller.work_turn(grant(),1_000_000,|cx|work.prepared(revision,7,&view,&interaction,cx).map(|value|value.map(|(request,entity,selection)|(request.token.action==ACTION,entity.id,selection.id)))).unwrap();
    assert_eq!(prepared,Some((true,16,16)));
    if row["seed"]==true||row["unset"]==true||row["nullDraft"]==true{let fields=match &work.request.as_ref().unwrap().args{DslValue::Object(fields)=>fields,_=>panic!("seed fields")};let field=|key:&str|fields.iter().find(|(name,_)|name==key).map(|(_,value)|value);assert_eq!(fields.len(),5);let base=if row["unset"]==true{None}else{Some("Demo Wall")};let name=if row["nullDraft"]==true{None}else{row["draft"].as_str().or(base)};assert_eq!(field("baseName").and_then(DslValue::as_str),base);assert_eq!(field("name").and_then(DslValue::as_str),name);if base.is_none(){assert!(matches!(field("baseName"),Some(DslValue::Null)))}if name.is_none(){assert!(matches!(field("name"),Some(DslValue::Null)))}assert_eq!(field("expectedRevision").and_then(DslValue::as_str),Some("ab".repeat(32).as_str()));assert_eq!(field("instanceId").and_then(DslValue::as_u64),Some(7));}
    assert!(caller.work_turn(grant(),1_000_000,|cx|work.prepared(revision,8,&view,&interaction,cx).map(|value|value.is_some())).is_err());
   }
   caller.retire_owned(work,grant());caller.finish();
  }
 }
}
