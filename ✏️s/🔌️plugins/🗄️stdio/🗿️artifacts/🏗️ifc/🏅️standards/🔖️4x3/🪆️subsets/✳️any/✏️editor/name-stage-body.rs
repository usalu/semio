//! 📝️ Original-funded selected Name staged form.
use super::*;
use super::name_stage_owner::NameStageOwner;
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand};
use semio_plugin::action_staging::{StagedFormBinding,StagedFormStatus,StagedFormToken,StagedFormLayout,StagedTextParts};
use semio_plugin_decl_staged_form::{StagedBodyBinding,StagedBodyControl,StagedBodyCursor,StagedBodyOutput,StagedBodySource,StagedScalarControl,StagedScalarKind,StagedFormBindingSource,StagedBindingEditView};
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
use std::sync::Arc;

#[derive(Default,semio_framework_value::RetireOwned)]
struct Parts{action:Option<String>,generation:Option<String>,revision:Option<String>,window:Option<String>,offset:Option<String>,total:Option<String>}
#[derive(semio_framework_value::RetireOwned)]
struct NameBodySource{status:StagedFormStatus,locale:semio_ui_locale::Locale,draft:Option<(String,DslValue)>,toggle:Option<StagedFormBinding>,retained:Option<DslValue>,discarded:Option<(String,DslValue)>}
static NAME_PATH:[&str;1]=["name"];
fn optional_name(value:&DslValue)->Result<Option<&str>,ValueError>{match value{DslValue::Null=>Ok(None),DslValue::String(value)=>Ok(Some(value)),_=>Err(invalid("name.body-value"))}}
impl NameBodySource{
 fn value(&self)->Result<&str,ValueError>{
  self.draft.as_ref().and_then(|(_,value)|value.as_str()).ok_or_else(||invalid("name.body-value"))
 }
}
impl StagedFormBindingSource for NameBodySource{
 fn token(&self)->&StagedFormToken{&self.status.token}
 fn layout(&self)->StagedFormLayout{StagedFormLayout::Preserve}
 fn edits(&self)->usize{1}
 fn edit(&self,index:usize)->Result<StagedBindingEditView<'_>,ValueError>{if index!=0{return Err(invalid("name.body-index"))}Ok(StagedBindingEditView::Text{path:&NAME_PATH})}
 fn text_prefill(&self)->Result<Option<StagedTextParts<'_>>,ValueError>{Ok(Some(StagedTextParts::from_text(self.value()?).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"name.body-prefill"))?))}
}
impl StagedBodySource for NameBodySource{
 fn identity(&self)->usize{self as *const _ as usize}
 fn title(&self)->&str{match self.locale{semio_ui_locale::Locale::En=>"Edit selected Name",semio_ui_locale::Locale::De=>"Name der Auswahl bearbeiten"}}
 fn status(&self)->&StagedFormStatus{&self.status}
 fn controls(&self)->usize{if self.draft.as_ref().is_some_and(|(_,value)|matches!(value,DslValue::Null)){1}else{2}}
 fn control(&self,index:usize)->Result<StagedBodyControl<'_>,ValueError>{
  let present=optional_name(&self.draft.as_ref().ok_or_else(||invalid("name.body-value"))?.1)?.is_some();
  if present&&index==0{return Ok(StagedBodyControl{scalar:StagedScalarControl{owner:self.identity(),address:0,controller:IFC4X3_CONTROLLER,label:"Name",description:None,disabled:false,kind:StagedScalarKind::Text{value:""}},required:false,error:None,binding:Some(StagedBodyBinding::Source(self))})}
  if index!=(if present{1}else{0}){return Err(invalid("name.body-index"))}
  let label=match(self.locale,present){(semio_ui_locale::Locale::En,true)=>"Unset Name",(semio_ui_locale::Locale::De,true)=>"Name entfernen",(semio_ui_locale::Locale::En,false)=>"Set Name",(semio_ui_locale::Locale::De,false)=>"Name setzen"};
  Ok(StagedBodyControl{scalar:StagedScalarControl{owner:self.identity(),address:1,controller:IFC4X3_CONTROLLER,label,description:None,disabled:false,kind:StagedScalarKind::Button{page:false}},required:false,error:None,binding:Some(StagedBodyBinding::Action(self.toggle.as_ref().ok_or_else(||invalid("name.body-toggle"))?))})
 }
}
#[derive(Default,semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(in super::super) struct NameBodyWork{
 owner:Option<NameStageOwner>,copy:semio_s_artifact_stdio_ifc_details::type_guidance_request::RequestCopy,args:Option<DslValue>,
 parts:Parts,construction:OriginalConstructionAdmission,name_parts:Option<(String,DslValue)>,presence_construction:OriginalConstructionAdmission,toggle:Option<StagedFormBinding>,source:Option<NameBodySource>,
 body:StagedBodyCursor,output:StagedBodyOutput,phase:u8,
}
fn copy_text(target:&mut Option<String>,text:&str,admission:&mut OriginalConstructionAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 let demand=OriginalConstructionDemand{items:1,copy_bytes:text.len()+size_of::<String>(),capacity_bytes:text.len(),release_bytes:0,depth:1};
 admit_original_construction_settled(cx,admission,target,demand,1,|_,_|crate::details::costed((||{
  let mut output=String::new();output.try_reserve_exact(text.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.body-text"))?;output.push_str(text);
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:output.capacity(),..Default::default()};Ok((output,progress))
 })()))
}
impl NameBodyWork{
 pub(in super::super) fn demand(&self,maximum:usize)->Result<RetirementDemand,ValueError>{
  let mut demand=RetirementDemand{copy_bytes:4096.max(2*size_of::<NameStageOwner>()),depth:4,..Default::default()};
  let child=match self.phase{
   0=>self.copy.demands(maximum)?,
   2..=7=>self.admitted_turn_demand()?.map(|(quote,_)|quote.physical()).unwrap_or_default(),
   8=>self.admitted_turn_demand()?.map(|(quote,_)|quote.physical()).unwrap_or_default(),
   9=>self.body.demand(self.source.as_ref().ok_or_else(||invalid("name.body-source"))?)?,
   10=>self.output.take_tree_demand(),
   _=>Default::default(),
  };
  demand.copy_bytes=demand.copy_bytes.max(child.copy_bytes);demand.capacity_bytes=demand.capacity_bytes.max(child.capacity_bytes);demand.release_bytes=demand.release_bytes.max(child.release_bytes);demand.depth=demand.depth.max(child.depth);Ok(demand)
 }
 pub(in super::super) fn admitted_turn_demand(&self)->Result<Option<(OriginalConstructionDemand,u64)>,ValueError>{
  if (2..=7).contains(&self.phase){
   let owner=self.owner.as_ref().ok_or_else(||invalid("name.body-owner"))?;
   let request=owner.request.as_ref().or_else(||self.copy.request()).ok_or_else(||invalid("name.body-request"))?;
   let text=match self.phase{2=>request.token.action.as_str(),3=>request.token.generation.as_str(),4=>request.token.revision.as_str(),5=>request.token.window.as_str(),_=>"0"};
   let target=match self.phase{2=>&self.parts.action,3=>&self.parts.generation,4=>&self.parts.revision,5=>&self.parts.window,6=>&self.parts.offset,_=>&self.parts.total};
   if target.is_some()&&self.construction.terminal_is_empty(){return Ok(None)}
   let raw=OriginalConstructionDemand{items:1,copy_bytes:text.len()+size_of::<String>(),capacity_bytes:text.len(),release_bytes:0,depth:1};
   return semio_framework_job::original_construction_settled_quote::<String>(raw,1).map(Some)
  }
  if self.phase!=8{return Ok(None)}
  if self.name_parts.is_none()||!self.construction.terminal_is_empty(){let Some(DslValue::Object(fields))=self.args.as_ref()else{return Err(invalid("name.body-args"))};let value=optional_name(&fields.iter().find(|(key,_)|key=="name").ok_or_else(||invalid("name.body-value"))?.1)?;return super::name_parts::build_quote(value).map(Some)}
  if self.toggle.is_none()||!self.presence_construction.terminal_is_empty(){let owner=self.owner.as_ref().ok_or_else(||invalid("name.body-owner"))?;let request=owner.request.as_ref().or_else(||self.copy.request()).ok_or_else(||invalid("name.body-request"))?;return super::name_presence::quote(&request.token).map(Some)}Ok(None)
 }
 pub(in super::super) fn receive(&mut self,donor:&mut Option<NameStageOwner>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.body-cancelled").into())}
  let owner=donor.as_ref().ok_or_else(||invalid("name.body-owner"))?;
  if self.owner.is_some()||owner.phase!=3||owner.binding.is_none_or(|binding|!binding.original.matches(cx)){return Err(invalid("name.body-owner").into())}
  let demand=fixed(2*size_of::<NameStageOwner>());if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;self.owner=donor.take();Ok(true)
 }
 pub(in super::super) fn render(&mut self,owner:&Arc<IfcSnapshot>,snapshot:&IfcSnapshot,revision:[u8;32],instance:u32,view:&semio_plugin::ViewModel,interaction:&InteractionView<'_>,cx:&mut StepContext<'_>)->Result<Option<semio_plugin::ComponentTree>,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.body-cancelled").into())}
  let original=self.owner.as_mut().ok_or_else(||invalid("name.body-owner"))?;
  if original.phase!=3||original.binding.is_none_or(|binding|!binding.original.matches(cx)||binding.revision!=revision||binding.instance!=instance){return Err(invalid("name.body-owner").into())}
  let request=original.request.as_ref().or_else(||self.copy.request()).ok_or_else(||invalid("name.body-request"))?;
  if request.page.is_some()||request.token.generation.len()>512||request.token.window.len()>512||name_stage_context(request,view,interaction)?!=original.selection.ok_or_else(||invalid("name.body-selection"))?.id{return Err(invalid("name.body-context").into())}
  if !original.loan.advance(owner,snapshot,revision,cx)?{return Ok(None)}
  let locale=view.locale;
  match self.phase{
   0=>{if self.copy.advance(&mut original.request,cx)?{let demand=fixed(size_of::<u8>());if fits(cx,demand){pay(cx,demand)?;self.phase=1;}}return Ok(None)},
   1=>{if self.args.is_none(){self.copy.take_args(&mut self.args,cx)?;return Ok(None)}let demand=fixed(size_of::<u8>());if fits(cx,demand){pay(cx,demand)?;self.phase=2;}return Ok(None)},
   2..=7=>{
    let text=match self.phase{2=>request.token.action.as_str(),3=>request.token.generation.as_str(),4=>request.token.revision.as_str(),5=>request.token.window.as_str(),_=>"0"};
    let target=match self.phase{2=>&mut self.parts.action,3=>&mut self.parts.generation,4=>&mut self.parts.revision,5=>&mut self.parts.window,6=>&mut self.parts.offset,_=>&mut self.parts.total};
    if (target.is_some()&&self.construction.terminal_is_empty())||copy_text(target,text,&mut self.construction,cx)?{let demand=fixed(size_of::<u8>());if fits(cx,demand){pay(cx,demand)?;self.phase+=1;}}return Ok(None)
   },
   8=>{
    if self.name_parts.is_none()||!self.construction.terminal_is_empty(){
     let Some(DslValue::Object(fields))=self.args.as_ref()else{return Err(invalid("name.body-args").into())};
     let name=optional_name(&fields.iter().find(|(key,_)|key=="name").ok_or_else(||invalid("name.body-value"))?.1)?;
     super::name_parts::build(name,&mut self.name_parts,&mut self.construction,cx)?;return Ok(None)
    }
    if self.toggle.is_none()||!self.presence_construction.terminal_is_empty(){
     let Some(DslValue::Object(fields))=self.args.as_ref()else{return Err(invalid("name.body-args").into())};let present=optional_name(&fields.iter().find(|(key,_)|key=="name").ok_or_else(||invalid("name.body-value"))?.1)?.is_some();
     super::name_presence::build(&request.token,!present,&mut self.toggle,&mut self.presence_construction,cx)?;return Ok(None)
    }
    let demand=fixed(4096);if !fits(cx,demand){return Ok(None)}pay(cx,demand)?;
    let Some(DslValue::Object(fields))=self.args.as_mut()else{return Err(invalid("name.body-args").into())};
    if fields.len()!=5||self.parts.action.is_none()||self.parts.generation.is_none()||self.parts.revision.is_none()||self.parts.window.is_none()||self.parts.offset.is_none()||self.parts.total.is_none(){return Err(invalid("name.body-args").into())}
    let index=fields.iter().position(|(key,_)|key=="baseName").ok_or_else(||invalid("name.body-base"))?;let discarded=fields.remove(index);
    let index=fields.iter().position(|(key,_)|key=="name").ok_or_else(||invalid("name.body-value"))?;let draft=fields.remove(index);
    let base=optional_name(&discarded.1)?;let name=optional_name(&draft.1)?;
    let ready=name!=base;fields.push(self.name_parts.take().ok_or_else(||invalid("name.body-parts"))?);let args=self.args.take();let (commit_args,retained)=if ready{(args,None)}else{(None,args)};
    let status=StagedFormStatus{token:StagedFormToken{action:self.parts.action.take().unwrap(),generation:self.parts.generation.take().unwrap(),revision:self.parts.revision.take().unwrap(),window:self.parts.window.take().unwrap()},ready,commit_args,diagnostics:Vec::new(),diagnostic_offset:self.parts.offset.take().unwrap(),diagnostic_total:self.parts.total.take().unwrap()};
    self.source=Some(NameBodySource{status,locale,draft:Some(draft),toggle:self.toggle.take(),retained,discarded:Some(discarded)});self.phase=9;return Ok(None)
   },
   9=>{
    let source=self.source.as_ref().ok_or_else(||invalid("name.body-source"))?;
    let output=self.output.donor()?;let demand=self.body.demand(source)?;let mut complete=false;
    crate::details::receive_effect(cx,demand,|native,effect|{let grant=effect.grant();let result=self.body.step(source,native,output,grant);if let Ok(step)=&result{let capacity=step.progress().retained_capacity_bytes;if capacity!=0{*effect.actual()=Some(capacity)}}complete=matches!(result,Ok(RetainedCloneStep::Complete(_)));RetainedWorkOutcome{result,work:effect.performed_work()}})?;
    if complete{let demand=fixed(size_of::<u8>());if fits(cx,demand){pay(cx,demand)?;self.phase=10;}}return Ok(None)
   },
   10=>return self.output.take_tree(cx),
   _=>return Err(invalid("name.body-phase").into()),
  }
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::action_staging::StagedFormRequest;
 use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
 #[test]
 fn initial_long_name_is_prefilled_without_a_long_inline_value(){
  let name="😀".repeat(255);
  let source=NameBodySource{status:StagedFormStatus{token:StagedFormToken{action:ACTION.into(),generation:"1".into(),revision:"ab".repeat(32),window:"ifc-inspector-1".into()},ready:false,commit_args:None,diagnostics:Vec::new(),diagnostic_offset:"0".into(),diagnostic_total:"0".into()},locale:semio_ui_locale::Locale::En,draft:Some(("name".into(),DslValue::String(name.clone()))),toggle:None,retained:None,discarded:None};
  let parts=source.text_prefill().unwrap().unwrap();assert_eq!(parts.as_slice().iter().map(|part|part.len()).collect::<Vec<_>>(),vec![512,508]);assert_eq!(parts.as_slice().concat(),name);
  let control=source.control(0).unwrap();assert!(matches!(control.scalar.kind,StagedScalarKind::Text{value:""}));assert!(!control.required);assert!(!source.status.ready);assert!(source.status.commit_args.is_none());
 }
 #[test]
 fn original_selected_name_body_matches_locale_vectors_and_retires_on_cancel(){
  let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();super::super::super::tree_probe::warm_ui();
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-stage-body-cases.json")).unwrap();
  let presence:serde_json::Value=serde_json::from_str(include_str!("name-presence-cases.json")).unwrap();
  for row in fixture["cases"].as_array().unwrap(){for readiness in fixture["readiness"].as_array().unwrap(){for cancel in [false,true]{
   let locale=if row["locale"]=="en"{semio_ui_locale::Locale::En}else{semio_ui_locale::Locale::De};
   let mut snapshot=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();if readiness["baseline"]=="Unset"{snapshot.entities.iter_mut().find(|entity|entity.id==16).unwrap().args[2]=semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue::Unset;}let source=Arc::new(snapshot);let revision=[0xab;32];
   let view=name_stage_test_view(locale);let state=name_stage_test_selection();let hover=Default::default();let peers=Default::default();let drafts=Default::default();let interaction=InteractionView::new(&state,&hover,&peers,&drafts);
   let name=readiness["name"].as_str();let expected_ready=readiness["ready"].as_bool().unwrap();
   let args=if readiness["seed"]==true{serde_json::json!({"entityId":"16"})}else{serde_json::json!({"entityId":"16","name":name})};
   let mut request=Some(StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:"ifc-inspector-1".into(),generation:"1".into(),revision:"ab".repeat(32)},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale,page:None});
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(921),semio_framework_job::Generation(1));
   let mut owner=NameStageOwner::default();assert!(caller.work_turn(grant(),1_000_000,|cx|owner.receive(&mut request,cx)).unwrap());
   let mut ready=false;for _ in 0..100_000{if caller.work_turn(grant(),1_000_000,|cx|owner.advance(&source,source.as_ref(),revision,7,&view,&interaction,cx)).unwrap(){ready=true;break}}assert!(ready);
   let mut original=Some(owner);let mut work=NameBodyWork::default();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};assert!(!caller.work_turn(denied,1,|cx|work.receive(&mut original,cx)).unwrap());assert!(original.is_some());assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive(&mut original,cx)).unwrap());
   let mut wrong_view=view.clone();wrong_view.active_window_kind_id=Some("s.stdio.window.snapshot-details".into());
   assert!(caller.work_turn(grant(),1_000_000,|cx|work.render(&source,source.as_ref(),revision,7,&wrong_view,&interaction,cx)).is_err());
   let mut wrong_state=state.clone();wrong_state.selection.values_mut().next().unwrap().ids=vec!["ifc-17".into()];let wrong=InteractionView::new(&wrong_state,&hover,&peers,&drafts);
   assert!(caller.work_turn(grant(),1_000_000,|cx|work.render(&source,source.as_ref(),revision,7,&view,&wrong,cx)).is_err());
   let mut tree=None;let mut cancelled=false;let mut checked_change=false;
   for _ in 0..100_000{
    if work.phase==9&&!checked_change{
     let mut changed=state.clone();changed.selection.values_mut().next().unwrap().ids=vec!["ifc-17".into()];let changed=InteractionView::new(&changed,&hover,&peers,&drafts);
     assert!(caller.work_turn(grant(),1_000_000,|cx|work.render(&source,source.as_ref(),revision,7,&view,&changed,cx)).is_err());checked_change=true;
    }
    if cancel&&work.phase==9&&!work.body.terminal_is_empty(){caller.cancel().cancel_now();}
    match caller.work_turn(grant(),1_000_000,|cx|work.render(&source,source.as_ref(),revision,7,&view,&interaction,cx)){
     Ok(Some(value))=>{tree=Some(value);break},Ok(None)=>{},Err(error)=>{if format!("{error:?}").contains("name.body-cancelled"){cancelled=true;break}panic!("{error:?}")},
    }
   }
   assert!(checked_change);if cancel{assert!(cancelled);assert!(tree.is_none());}else{
    let prepared=work.source.as_ref().expect("prepared source");assert_eq!(prepared.title(),row["title"].as_str().unwrap());assert!(prepared.status.admitted());
    assert_eq!(prepared.status.ready,expected_ready);
    if expected_ready{let Some(DslValue::Object(fields))=prepared.status.commit_args.as_ref()else{panic!("commit args")};let mut keys=fields.iter().map(|(key,_)|key.as_str()).collect::<Vec<_>>();keys.sort();assert_eq!(keys,vec!["entityId","expectedRevision","instanceId","nameParts"]);assert_eq!(fixture["instanceId"]["kind"],"uint");assert!(matches!(fields.iter().find(|(key,_)|key=="instanceId").map(|(_,value)|value),Some(DslValue::Number(semio_framework_value::Number::UInt(value))) if Some(*value)==fixture["instanceId"]["value"].as_u64()));let Some(DslValue::Array(parts))=fields.iter().find(|(key,_)|key=="nameParts").map(|(_,value)|value)else{panic!("name parts")};if let Some(name)=name{assert!(!parts.is_empty());assert_eq!(parts.iter().map(|value|value.as_str().unwrap()).collect::<String>(),name);}else{assert!(parts.is_empty());}}else{assert!(prepared.status.commit_args.is_none());}
    let binding=prepared.toggle.as_ref().expect("presence binding");assert_eq!(binding.token,prepared.status.token);assert_eq!(binding.layout,StagedFormLayout::Replace);assert_eq!(binding.edits.len(),1);
    let semio_plugin::action_staging::StagedFormBindingEdit::Fixed{edit:semio_plugin::action_staging::StagedFormEdit::Set{path,value}}=&binding.edits[0]else{panic!("presence intent")};assert_eq!(path.len(),1);assert_eq!(path[0],"name");if name.is_some(){assert!(matches!(value,DslValue::Null));}else{assert_eq!(value.as_str(),Some(""));}
    let rendered=semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree.expect("localized body")).unwrap();assert!(rendered.contains(row["title"].as_str().unwrap()));if let Some(name)=name{assert!(rendered.contains(name));}let id=if name.is_some(){"unset"}else{"set-empty"};let label=&presence["cases"].as_array().unwrap().iter().find(|case|case["id"]==id).unwrap()[row["locale"].as_str().unwrap()];assert!(rendered.contains(label.as_str().unwrap()));
   }
   caller.retire_owned(work,grant());caller.finish();
  }}}
 }
}
