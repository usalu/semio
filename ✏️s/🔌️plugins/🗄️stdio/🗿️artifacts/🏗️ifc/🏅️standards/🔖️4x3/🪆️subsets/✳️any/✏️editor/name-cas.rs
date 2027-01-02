//! 🔒️ Draft: original-only selected Name compare-and-set worker.
use super::*;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneClose,RetainedCloneProgress};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
use semio_plugin::EditorApp;
use std::mem::size_of;

pub const ACTION:&str="editSelectedName";
#[path="name-stage-owner.rs"]
mod name_stage_owner;
#[path="name-stage-body.rs"]
mod name_stage_body;
#[path="name-parts.rs"]
mod name_parts;
#[path="name-presence.rs"]
mod name_presence;
pub(super) use name_stage_body::NameBodyWork;
pub(super) use name_stage_owner::NameStageOwner;
type Inner=semio_s_artifact_stdio_ifc_details::IfcDetailsWork<Ifc4x3AnyEditor,crate::details::Ifc4x3DetailsProfile>;
fn invalid(text:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,text)}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn fits(cx:&StepContext<'_>,d:RetirementDemand)->bool{!cx.should_yield()&&cx.fuel_remaining()>0&&semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(),d)}
fn pay(cx:&mut StepContext<'_>,d:RetirementDemand)->Result<(),OriginalTurnFailure>{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(())}


pub(super) type Entity=semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcEntity;
pub(super) fn selected_name_state(entity:&Entity,id:u64)->Option<Option<&str>>{
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
 if entity.id!=id||!entity.complex.is_empty(){return None}let index=crate::validation::metadata::root_name_role(&entity.name)?;
 match entity.args.get(index){Some(IfcValue::String(name)) if name.len()<=1020&&name.chars().count()<=255=>Some(Some(name)),Some(IfcValue::Unset)=>Some(None),_=>None}
}
pub(super) fn selected_name(entity:&Entity,id:u64)->Option<&str>{selected_name_state(entity,id).map(|name|name.unwrap_or(""))}

fn name_stage_context(request:&semio_plugin::action_staging::StagedFormRequest,view:&semio_plugin::ViewModel,interaction:&InteractionView<'_>)->Result<u64,ValueError>{
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics;
 let window=view.window_id.as_deref().ok_or_else(||invalid("name.stage-window"))?;
 if !view.is_bound_to(window,inspector::BODY_KEY)||!request.context_matches(Some(window),view.locale){return Err(invalid("name.stage-window"))}
 let DslValue::Object(fields)=&request.args else{return Err(invalid("name.stage-fields"))};
 let mut ids=fields.iter().filter(|(key,_)|key=="entityId");
 let text=ids.next().and_then(|(_,value)|value.as_str()).ok_or_else(||invalid("name.stage-id"))?;
 if ids.next().is_some()||text.is_empty()||text.len()>20||text.starts_with('0')||!text.bytes().all(|byte|byte.is_ascii_digit()){return Err(invalid("name.stage-id"))}
 let id=text.parse::<u64>().map_err(|_|invalid("name.stage-id"))?;
 if interaction.selection(semantics::DOMAIN).ids.first().and_then(|value|semantics::parse_semantic_identity(value))!=Some(id){return Err(invalid("name.stage-selection"))}
 Ok(id)
}

fn name_command_context(view:&semio_plugin::ViewModel,interaction:&protocol::InteractionState,window:&str,id:u64)->Result<(),ValueError>{
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics;
 if !view.is_bound_to(window,inspector::BODY_KEY){return Err(invalid("name.command-window"))}
 if interaction.selection.get(semantics::DOMAIN).and_then(|selection|selection.ids.first()).and_then(|value|semantics::parse_semantic_identity(value))!=Some(id){return Err(invalid("name.command-selection"))}
 Ok(())
}

#[cfg(test)]
fn name_stage_test_view(locale:semio_ui_locale::Locale)->semio_plugin::ViewModel{
 let mut view=semio_plugin::ViewModel::new(locale,semio_ui_locale::Terminology::Native);
 view.window_instances.push(serde_json::from_value(serde_json::json!({"id":"ifc-inspector-1","windowKindId":inspector::BODY_KEY})).unwrap());
 view.for_window_instance("ifc-inspector-1").unwrap()
}
#[cfg(test)]
fn name_stage_test_selection()->protocol::InteractionState{
 let mut state=protocol::InteractionState::default();
 state.selection.insert(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::DOMAIN.into(),protocol::DomainSelection{ids:vec!["ifc-16".into()],..Default::default()});state
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
#[allow(dead_code)]
struct NameStageSelection{id:u64,name_index:usize}
#[allow(dead_code)]
fn stage_selection(
 request:&semio_plugin::action_staging::StagedFormRequest,entity:&Entity,revision:[u8;32],instance:u32,
 window:Option<&str>,locale:semio_ui_locale::Locale,cx:&mut StepContext<'_>,
)->Result<Option<NameStageSelection>,OriginalTurnFailure>{
 let demand=fixed(4096);if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.stage-cancelled").into())}
 if !fits(cx,demand){return Ok(None)}
 pay(cx,demand)?;
 let token=&request.token;
 if token.action.len()>32||token.window.len()>512||window.is_none_or(|value|value.len()>512)||token.revision.len()!=64||!request.context_matches(window,locale)||token.action!=ACTION{return Err(invalid("name.stage-context").into())}
 let DslValue::Object(fields)=&request.args else{return Err(invalid("name.stage-fields").into())};
 if fields.len()!=5{return Err(invalid("name.stage-fields").into())}
 let(mut id,mut base,mut name,mut expected,mut actor)=(None,None,None,None,None);
 for(index,(key,value))in fields.iter().enumerate(){match key.as_str(){
  "entityId" if id.is_none()=>{let text=value.as_str().ok_or_else(||invalid("name.stage-id"))?;if text.is_empty()||text.len()>20||text.starts_with('0')||!text.bytes().all(|byte|byte.is_ascii_digit()){return Err(invalid("name.stage-id").into())}id=Some(text.parse::<u64>().map_err(|_|invalid("name.stage-id"))?);},
  "baseName" if base.is_none()=>{base=Some(match value{DslValue::Null=>None,DslValue::String(value) if value.len()<=1020=>Some(value.as_str()),_=>return Err(invalid("name.stage-base").into())});},
  "name" if name.is_none()=>{match value{DslValue::Null=>{},DslValue::String(value) if value.len()<=1020&&value.chars().count()<=255=>{},_=>return Err(invalid("name.stage-value").into())}name=Some(index);},
  "expectedRevision" if expected.is_none()=>{let text=value.as_str().ok_or_else(||invalid("name.stage-revision"))?;if text.len()!=64{return Err(invalid("name.stage-revision").into())}let mut bytes=[0u8;32];for(i,pair)in text.as_bytes().chunks_exact(2).enumerate(){let digit=|b:u8|match b{b'0'..=b'9'=>Some(b-b'0'),b'a'..=b'f'=>Some(b-b'a'+10),_=>None};bytes[i]=digit(pair[0]).ok_or_else(||invalid("name.stage-revision"))?*16+digit(pair[1]).ok_or_else(||invalid("name.stage-revision"))?;}expected=Some((text,bytes));},
  "instanceId" if actor.is_none()=>actor=Some(u32::try_from(value.as_u64().ok_or_else(||invalid("name.stage-instance"))?).map_err(|_|invalid("name.stage-instance"))?),
  _=>return Err(invalid("name.stage-fields").into()),
 }}
 let id=id.ok_or_else(||invalid("name.stage-id"))?;let (text,expected)=expected.ok_or_else(||invalid("name.stage-revision"))?;
 if token.revision!=text||expected!=revision||actor!=Some(instance)||selected_name_state(entity,id)!=Some(base.ok_or_else(||invalid("name.stage-base"))?){return Err(invalid("name.stage-stale").into())}
 Ok(Some(NameStageSelection{id,name_index:name.ok_or_else(||invalid("name.stage-value"))?}))
}

pub struct NameWork{original:Option<DslValue>,pending:Option<Ifc4x3EditCommand>,joined:Option<String>,tagged:Option<DslValue>,construction:Option<semio_framework_job::OriginalConstructionAdmission>,parts_source:Option<usize>,parts_binding:Option<semio_framework_job::OriginalSourceBinding>,inner:Inner,retirement:RetainedCloneClose,stage:u8,index:usize,found:Option<usize>,attribute:usize,id:u64,name_index:usize,unset:bool,revision:[u8;32],instance:u32,source:Option<usize>,closing:bool}
impl Default for NameWork{fn default()->Self{Self{original:None,pending:None,joined:None,tagged:None,construction:None,parts_source:None,parts_binding:None,inner:Inner::new(editing::SET_SNAPSHOT_VALUE_ACTION_ID),retirement:Default::default(),stage:0,index:0,found:None,attribute:0,id:0,name_index:0,unset:false,revision:[0;32],instance:0,source:None,closing:false}}}
impl NameWork{
 fn parse(&mut self)->Result<(),ValueError>{
  let Some(DslValue::Object(fields))=self.original.as_ref() else{return Err(invalid("name.authority-object"))};if fields.len()!=5{return Err(invalid("name.authority-fields"))}
  let(mut id,mut name,mut revision,mut instance,mut window,mut unset)=(None,None,None,None,false,false);
  for (index,(key,value)) in fields.iter().enumerate(){match key.as_str(){
   "entityId" if id.is_none()=>{let text=value.as_str().ok_or_else(||invalid("name.entity-id"))?;if text.is_empty()||text.len()>20||text.starts_with('0')||!text.bytes().all(|b|b.is_ascii_digit()){return Err(invalid("name.entity-id"))}id=Some(text.parse::<u64>().map_err(|_|invalid("name.entity-id"))?);},
   "nameParts" if name.is_none()=>{let DslValue::Array(parts)=value else{return Err(invalid("name.parts-array"))};if parts.is_empty(){unset=true}else{name_parts::join_quote(value)?;}name=Some(index);},
   "expectedRevision" if revision.is_none()=>{let text=value.as_str().ok_or_else(||invalid("name.revision"))?;if text.len()!=64{return Err(invalid("name.revision"))}let mut bytes=[0;32];for (i,pair) in text.as_bytes().chunks_exact(2).enumerate(){let digit=|b:u8|match b{b'0'..=b'9'=>Some(b-b'0'),b'a'..=b'f'=>Some(b-b'a'+10),_=>None};bytes[i]=digit(pair[0]).ok_or_else(||invalid("name.revision"))?*16+digit(pair[1]).ok_or_else(||invalid("name.revision"))?;}revision=Some(bytes);},
   "instanceId" if instance.is_none()=>instance=Some(u32::try_from(value.as_u64().ok_or_else(||invalid("name.instance"))?).map_err(|_|invalid("name.instance"))?),
   "windowId" if !window=>{if value.as_str().is_none_or(str::is_empty){return Err(invalid("name.window"))}window=true;},
   _=>return Err(invalid("name.authority-fields")),
  }}
  if !window{return Err(invalid("name.window"))}self.id=id.ok_or_else(||invalid("name.entity-id"))?;self.name_index=name.ok_or_else(||invalid("name.value"))?;self.unset=unset;self.revision=revision.ok_or_else(||invalid("name.revision"))?;self.instance=instance.ok_or_else(||invalid("name.instance"))?;Ok(())
 }
 fn check_context(&self,input:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>)->Result<(),ValueError>{
  let context=input.context.ok_or_else(||invalid("name.command-context"))?;
  if context.app_instance_id!=input.operation.app_instance_id||context.canonical_base_revision!=input.operation.canonical_base_revision{return Err(invalid("name.command-context"))}
  let view=context.view_state.as_deref().ok_or_else(||invalid("name.command-window"))?;
  let Some(DslValue::Object(fields))=self.original.as_ref()else{return Err(invalid("name.authority-object"))};
  let window=fields.iter().find(|(key,_)|key=="windowId").and_then(|(_,value)|value.as_str()).ok_or_else(||invalid("name.window"))?;
  name_command_context(view,input.interaction,window,self.id)
 }
 #[allow(dead_code)]
 fn join_parts(&mut self,index:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.parts-cancelled").into())}if self.closing{return Err(invalid("name.closing").into())}
  let Some(DslValue::Object(fields))=self.original.as_ref()else{return Err(invalid("name.authority-object").into())};
  let (key,value)=fields.get(index).ok_or_else(||invalid("name.parts-index"))?;if key!="nameParts"{return Err(invalid("name.parts-index").into())}
  let source=value as *const DslValue as usize;
  if self.parts_source.is_some_and(|held|held!=source)||self.parts_binding.is_some_and(|binding|!binding.matches(cx)){return Err(invalid("name.parts-source").into())}
  if self.joined.is_some()&&self.construction.as_ref().is_some_and(|admission|admission.terminal_is_empty()){return Ok(true)}
  if self.construction.is_none(){let demand=fixed(size_of::<semio_framework_job::OriginalConstructionAdmission>()+size_of::<semio_framework_job::OriginalSourceBinding>()+size_of::<usize>());if !fits(cx,demand){return Ok(false)}pay(cx,demand)?;self.parts_source=Some(source);self.parts_binding=Some(semio_framework_job::OriginalSourceBinding::borrow(cx));self.construction=Some(Default::default());return Ok(false)}
  name_parts::join(value,&mut self.joined,self.construction.as_mut().ok_or_else(||invalid("name.parts-owner"))?,cx)
 }
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<DslValue>(false,&None,body)}if self.pending.is_some(){return self.retirement.next_owner_demands::<Ifc4x3EditCommand>(true,&None,body)}if self.construction.is_some(){return self.retirement.next_owner_demands::<semio_framework_job::OriginalConstructionAdmission>(true,&None,body)}if self.tagged.is_some(){return self.retirement.next_owner_demands::<DslValue>(true,&None,body)}if self.joined.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body)}if self.original.is_some(){return self.retirement.next_owner_demands::<DslValue>(true,&None,body)}Ok(RetirementDemand{depth:1,..Default::default()})}
}
impl ArtifactCommandWork<EditorApp<Ifc4x3AnyEditor>> for NameWork{
 fn tool_id(&self)->&'static str{ACTION}
 fn original_wire_demands(&self,_:&[u8],_:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(fixed(0)))}
 fn receive_original_wire(&mut self,_:&[u8],_:&mut StepContext<'_>)->Result<Option<Ifc4x3EditCommand>,OriginalTurnFailure>{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"name.original-command-required").into())}
 fn receive_original_command(&mut self,command:&mut Ifc4x3EditCommand,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.original.is_some(){return Ok(true)}let demand=fixed(2*size_of::<DslValue>());if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.cancelled").into())}if !fits(cx,demand){return Ok(false)}let Ifc4x3EditCommand::EditSelectedName{application}=command else{return Err(invalid("name.command").into())};pay(cx,demand)?;self.original=Some(std::mem::replace(application,DslValue::Null));Ok(true)}
 fn extent(&self,command:&Ifc4x3EditCommand,_:&IfcSnapshot,_:&protocol::InteractionState,_:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Ifc4x3AnyEditor>>>)->Option<usize>{matches!(command,Ifc4x3EditCommand::EditSelectedName{..}).then_some(crate::details::details_work_capacity().work_items())}
 fn admitted_work_turn_demand(&self,input:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>,cx:&StepContext<'_>)->Result<Option<(semio_framework_job::OriginalConstructionDemand,u64)>,ValueError>{
  if self.stage>=6{return self.inner.admitted_work_turn_demand(input,cx)}
  if self.stage==2&&!self.unset&&(self.joined.is_none()||self.construction.as_ref().is_some_and(|admission|!admission.terminal_is_empty())){
   let Some(DslValue::Object(fields))=self.original.as_ref()else{return Err(invalid("name.authority-object"))};
   return name_parts::join_quote(&fields.get(self.name_index).ok_or_else(||invalid("name.parts-index"))?.1).map(Some)
  }if self.stage==3&&self.construction.is_some()&&(self.tagged.is_none()||self.construction.as_ref().is_some_and(|admission|!admission.terminal_is_empty())){return name_parts::tagged_quote(self.unset).map(Some)}Ok(None)
 }
 fn work_demands(&self,input:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>,body:usize)->Result<RetirementDemand,ValueError>{if self.stage>=6{return self.inner.work_demands(input,body)}if self.stage<=1{return Ok(fixed(4096))}if self.stage==2{if !self.unset&&(self.joined.is_none()||self.construction.as_ref().is_some_and(|admission|!admission.terminal_is_empty())){let Some(DslValue::Object(fields))=self.original.as_ref()else{return Err(invalid("name.authority-object"))};let (quote,_)=name_parts::join_quote(&fields.get(self.name_index).ok_or_else(||invalid("name.parts-index"))?.1)?;return Ok(quote.physical())}return Ok(fixed(size_of::<u8>()))}if self.stage==3{if self.construction.is_none(){return Ok(fixed(size_of::<semio_framework_job::OriginalConstructionAdmission>()))}if self.tagged.is_none()||self.construction.as_ref().is_some_and(|admission|!admission.terminal_is_empty()){return Ok(name_parts::tagged_quote(self.unset)?.0.physical())}return Ok(fixed(size_of::<u8>()))}if self.stage==4{return Ok(RetirementDemand{copy_bytes:2*size_of::<Ifc4x3EditCommand>()+2*size_of::<DslValue>()+64,capacity_bytes:64,depth:1,..Default::default()})}if self.stage==5{return Ok(if self.inner.original_event.is_some(){fixed(2*size_of::<Ifc4x3EditCommand>())}else{fixed(2*size_of::<editing::SnapshotEditEvent>())})}Ok(fixed(128))}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<EditorApp<Ifc4x3AnyEditor>>,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.cancelled").into())}if self.closing{return Err(invalid("name.closing").into())}
  let owner=input.snapshot_owner.ok_or_else(||invalid("name.source-owner"))?;if !std::ptr::eq(owner.as_ref(),input.snapshot){return Err(invalid("name.source-owner").into())}
  let pointer=input.snapshot as *const _ as usize;if self.source.is_some_and(|p|p!=pointer)||self.stage>0&&(self.revision!=input.operation.canonical_base_revision||self.instance!=input.operation.app_instance_id){return Err(invalid("name.authority-changed").into())}
  if self.stage>0{self.check_context(input)?;}if self.stage>=6{return self.inner.step(input,cx)}let demand=self.work_demands(input,4096)?;if !fits(cx,demand){return Ok(ArtifactCommandWorkStep::Pending{stage:"ifc-name-grant",preview:b""})}
  if self.stage<2{pay(cx,demand)?;}
  match self.stage{
   0=>{self.parse()?;if self.revision!=input.operation.canonical_base_revision||self.instance!=input.operation.app_instance_id{return Err(invalid("name.stale").into())}self.check_context(input)?;self.source=Some(pointer);self.stage=1;},
   1=>{if let Some(entity)=input.snapshot.entities.get(self.index){if entity.id==self.id{if self.found.replace(self.index).is_some(){return Err(invalid("name.duplicate-entity").into())}}self.index+=1;}else{let index=self.found.ok_or_else(||invalid("name.missing-entity"))?;let entity=&input.snapshot.entities[index];if selected_name(entity,self.id).is_none(){return Err(invalid("name.unsupported-field").into())}self.attribute=crate::validation::metadata::root_name_role(&entity.name).ok_or_else(||invalid("name.unsupported-field"))?;self.stage=2;}},
   2=>{if !self.unset&&(self.joined.is_none()||self.construction.as_ref().is_some_and(|admission|!admission.terminal_is_empty())){let fuel=cx.fuel_remaining();let ready=self.join_parts(self.name_index,cx)?;return Ok(if ready||cx.fuel_remaining()<fuel{ArtifactCommandWorkStep::Progress{stage:"ifc-name-parts",preview:b""}}else{ArtifactCommandWorkStep::Pending{stage:"ifc-name-parts",preview:b""}})}pay(cx,demand)?;self.stage=3;},
   3=>{if self.construction.is_none(){pay(cx,demand)?;self.construction=Some(Default::default());return Ok(ArtifactCommandWorkStep::Progress{stage:"ifc-name-tagged",preview:b""})}if self.tagged.is_none()||self.construction.as_ref().is_some_and(|admission|!admission.terminal_is_empty()){let fuel=cx.fuel_remaining();let ready=name_parts::wrap_tagged(self.unset,&mut self.joined,&mut self.tagged,self.construction.as_mut().ok_or_else(||invalid("name.parts-owner"))?,cx)?;return Ok(if ready||cx.fuel_remaining()<fuel{ArtifactCommandWorkStep::Progress{stage:"ifc-name-tagged",preview:b""}}else{ArtifactCommandWorkStep::Pending{stage:"ifc-name-tagged",preview:b""}})}pay(cx,demand)?;self.stage=4;},
   4=>{use std::fmt::Write;let mut path=String::new();let allocated=path.try_reserve_exact(64);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:path.capacity(),..Default::default()};if allocated.is_err(){return Err(OriginalTurnFailure::debit_original(ValueError::literal(ValueRefusalKind::AllocationFailed,"name.path-allocation").with_retained_progress(progress),cx))}cx.consume_retained(progress)?;cx.consume_fuel(1);write!(&mut path,"/entities/{}/args/{}",self.found.unwrap(),self.attribute).expect("bounded String formatting");let value=self.tagged.take().ok_or_else(||invalid("name.tagged-source"))?;self.pending=Some(Ifc4x3EditCommand::EditSnapshot{event:editing::SnapshotEditEvent::SetValue{path,value}});self.stage=5;},
   5=>{if self.inner.original_event.is_some(){pay(cx,demand)?;self.pending=None;self.stage=6;}else{self.inner.receive_original_command(self.pending.as_mut().ok_or_else(||invalid("name.pending"))?,cx)?;}},
   _=>unreachable!(),
  }
  Ok(ArtifactCommandWorkStep::Progress{stage:"ifc-name",preview:b""})
 }
 fn begin_close(&mut self){self.closing=true;self.inner.begin_close();}
 fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()&&self.original.is_none()&&self.pending.is_none()&&self.joined.is_none()&&self.tagged.is_none()&&self.construction.is_none()&&self.retirement.is_empty()}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{if !self.inner.terminal_is_empty(){self.inner.next_close_copy_byte_demand()}else{Ok(self.close_demand(4096)?.copy_bytes)}}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{if !self.inner.terminal_is_empty(){self.inner.next_close_capacity_byte_demand(body)}else{Ok(self.close_demand(body)?.capacity_bytes)}}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{if !self.inner.terminal_is_empty(){self.inner.next_close_release_byte_demand()}else{Ok(self.close_demand(4096)?.release_bytes)}}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{if !self.inner.terminal_is_empty(){self.inner.next_close_depth_demand()}else{Ok(self.close_demand(4096)?.depth)}}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{if !self.closing{return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked)}if !self.inner.terminal_is_empty(){return self.inner.close_step(cx)}if self.terminal_is_empty(){return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}let demand=self.close_demand(cx.retained_grant().maximum_copy_bytes.min(4096))?;crate::details::closed_in_source(cx,demand,|effect|{if !self.retirement.is_empty(){return crate::details::settled(self.retirement.step_granted(4096,effect))}if self.pending.is_some(){return crate::details::owned_step(self.retirement.begin_granted(&mut self.pending,effect),"name.pending-close")}if self.construction.is_some(){return crate::details::owned_step(self.retirement.begin_granted(&mut self.construction,effect),"name.construction-close")}if self.tagged.is_some(){return crate::details::owned_step(self.retirement.begin_granted(&mut self.tagged,effect),"name.tagged-close")}if self.joined.is_some(){return crate::details::owned_step(self.retirement.begin_granted(&mut self.joined,effect),"name.joined-close")}crate::details::owned_step(self.retirement.begin_granted(&mut self.original,effect),"name.original-close")})}
}


pub mod factory {
 use super::*;
 use semio_plugin::retained_command::{ArtifactRetainedCommandJob,ArtifactRetainedCommandPayload};
 use semio_plugin::{ArtifactBoundedFirstStepProof,ArtifactEditor,ArtifactOwnedToolJobFactory,ArtifactOwnedToolJobRequest,ArtifactToolFactoryRegistry,ArtifactToolPublicationContract,ArtifactToolPublicationLane,InteractiveJobClassification,ToolExecutionContract,ToolFactoryKey,ToolJobFactory};
 const RAW:usize=4096;
 const SCHEMA:&str="https://semio.tech/ifc4x3/selected-name-authority.schema.json";
 pub struct NameFactory{keys:Vec<ToolFactoryKey>}
 impl NameFactory{fn new(controller:&str)->Self{Self{keys:vec![ToolFactoryKey::new(controller,ACTION)]}}}
 pub fn contract()->ToolExecutionContract{ToolExecutionContract::bounded_first_step(RAW,4096,crate::details::details_work_capacity().work_items() as u64,RAW,7500)}
 impl ToolJobFactory for NameFactory{
  type Payload=ArtifactRetainedCommandPayload<EditorApp<Ifc4x3AnyEditor>>;
  type Job=ArtifactRetainedCommandJob<EditorApp<Ifc4x3AnyEditor>>;
  fn keys(&self)->&[ToolFactoryKey]{&self.keys}
  fn payload_schema_id(&self)->&str{SCHEMA}
  fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}
  fn execution_contract(&self)->ToolExecutionContract{contract()}
  semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:RAW,checkpoint_resume:false);
 }
 impl ArtifactOwnedToolJobFactory for NameFactory{
  type Owner=EditorApp<Ifc4x3AnyEditor>;
  const TOOL_IDS:&'static[&'static str]=&[ACTION];
  const DOCUMENT_SCHEMA:&'static str=IFC4X3_DOCUMENT_SCHEMA;
  const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[ArtifactToolPublicationContract{tool_id:ACTION,lanes:&[ArtifactToolPublicationLane::Artifact]}];
 }
 pub fn command()->semio_plugin::CommandDefinition {
  use semio_plugin::{ActionArgDef,ActionKind,CommandDefinition};
  let mut part=ActionArgDef::text("part",LocalizedLabel::native("Name part","Namensteil"));
  if let semio_plugin::ArgSchema::String{min_len,max_len,..}=&mut part.schema{*min_len=Some(0);*max_len=Some(512);}
  let part_schema=std::mem::replace(&mut part.schema,semio_plugin::ArgSchema::Any);
  let mut name=ActionArgDef::text("nameParts",LocalizedLabel::native("Name","Name")).required();name.schema=semio_plugin::ArgSchema::Array{items:Box::new(part_schema),min_items:Some(0),max_items:Some(3)};
  let mut command=CommandDefinition::bounded_catalog(ACTION,LocalizedLabel::native("Edit Selected Name","Name der Auswahl bearbeiten"),"document",ActionKind::Mutation).with_args(vec![ActionArgDef::text("entityId",LocalizedLabel::native("Entity","Entität")).required(),name,ActionArgDef::text("expectedRevision",LocalizedLabel::native("Revision","Revision")).required(),ActionArgDef::index("instanceId",LocalizedLabel::native("Instance","Instanz")).required(),ActionArgDef::text("windowId",LocalizedLabel::native("Window","Fenster")).required()]);
  command.in_palette=false;command
 }
 pub fn register(registry:&mut ArtifactToolFactoryRegistry<'_,EditorApp<Ifc4x3AnyEditor>>)->Result<(),Fault>{let controller=registry.controller_id().to_string();registry.register(NameFactory::new(&controller))}
 pub fn proof()->ArtifactBoundedFirstStepProof{ArtifactBoundedFirstStepProof::new::<EditorApp<Ifc4x3AnyEditor>>("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-cas.rs",IFC4X3_CONTROLLER,"NameFactory",ACTION,IFC4X3_DOCUMENT_SCHEMA,contract()).with_factory_type::<EditorApp<Ifc4x3AnyEditor>,NameFactory>()}
 pub fn build(request:&mut Option<ArtifactOwnedToolJobRequest<EditorApp<Ifc4x3AnyEditor>>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let original=request.as_ref().ok_or_else(||invalid("name.original-request"))?;if original.tool_id!=ACTION||!matches!(*original.command,Ifc4x3EditCommand::EditSelectedName{..}){return Err(invalid("name.factory-command").into())}
  semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,Ifc4x3AnyEditor::command_id,RAW,crate::details::details_work_capacity().work_items(),false,|_|NameWork::default())
 }
}


#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::{ArtifactEditor,AppOperationContext,HistoryView,NoConfig,artifact_app_laws::OriginalWorkFixture};
 use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 use std::sync::Arc;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
 fn revision(value:&str)->[u8;32]{let mut result=[0;32];for(i,pair)in value.as_bytes().chunks_exact(2).enumerate(){result[i]=u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap();}result}
 #[test]
 fn name_parts_owner_retires_after_join_and_cancellation(){
  for cancel in [false,true]{
   let value=DslValue::Array(vec![DslValue::String("😀".repeat(128)),DslValue::String("😀".repeat(127))]);
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(926),semio_framework_job::Generation(1));let mut work=NameWork::default();work.original=Some(DslValue::Object(vec![("nameParts".into(),value)]));
   let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};assert!(!caller.work_turn(denied,1,|cx|work.join_parts(0,cx)).unwrap());assert!(work.construction.is_none());
   let mut complete=false;let mut cancelled=false;let mut checked_source=false;for _ in 0..100_000{
    if cancel&&work.construction.is_some(){caller.cancel().cancel_now();}
    if !cancel&&work.construction.is_some()&&!checked_source{let mut foreign=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(927),semio_framework_job::Generation(1));assert!(foreign.work_turn(grant(),1_000_000,|cx|work.join_parts(0,cx)).is_err());foreign.finish();checked_source=true;}
    match caller.work_turn(grant(),1_000_000,|cx|work.join_parts(0,cx)){Ok(true)=>{complete=true;break},Ok(false)=>{},Err(error)=>{assert!(format!("{error:?}").contains("name.parts-cancelled"));cancelled=true;break}}
   }
   if cancel{assert!(cancelled);assert!(work.joined.is_none());}else{assert!(checked_source);assert!(complete);assert_eq!(work.joined.as_deref(),Some("😀".repeat(255).as_str()));}
   work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.finish();
  }
 }
 fn captured_context(instance:u32,revision:[u8;32])->semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Ifc4x3AnyEditor>>{
  semio_plugin::app::ArtifactOwnedToolJobContext::new(instance,Some(Arc::new(name_stage_test_view(semio_ui_locale::Locale::En))),revision,0,0,semio_plugin::app::ArtifactOwnedToolJobSnapshots{children:Arc::new(Default::default()),draft:Arc::new(Default::default()),transient:Arc::new(Default::default()),window_config:None,window_transient:None})
 }
 #[test]
 fn original_controller_cas_vectors_require_exact_owner_and_unique_entity(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-authority-cases.json")).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   if row["route"]=="raw-replacement"{continue;}
   let mut source=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
   let wall=source.entities.iter().find(|entity|entity.id==16).unwrap().clone();
   if row["id"]=="missing-entity"{source.entities.retain(|entity|entity.id!=16);}
   if row["id"]=="duplicate-entity"{source.entities.push(wall);}
   if row["id"]=="name-unset"{source.entities.iter_mut().find(|entity|entity.id==16).unwrap().args[2]=semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue::Unset;}
   let source=Arc::new(source);let before=source.as_ref().clone();
   let mut payload=row["command"].clone();if payload["entityId"]=="17"{payload["entityId"]=serde_json::json!("16");}
   let mut args=Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&payload.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()));let mut fault=None;
   let mut command=Ifc4x3AnyEditor::command_from_action(ACTION,&mut args,&mut fault).unwrap();
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=NameWork::default();
   let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};assert!(!caller.work_turn(denied,1,|cx|work.receive_original_command(&mut command,cx)).unwrap());
   assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
   let config=NoConfig{};let history=HistoryView::empty();let interaction=name_stage_test_selection();let hover=Default::default();
   let operation=AppOperationContext{app_instance_id:row["live"].as_u64().unwrap() as u32,parent_document_id:"name-cas-test".into(),operation_id:918,generation:1,canonical_base_revision:revision(row["current"].as_str().unwrap()),retained:grant(),authoring_seed:"name-cas".into()};
   let context=captured_context(operation.app_instance_id,operation.canonical_base_revision);
   let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:Some(&context),operation:&operation};
   let mut accepted=false;for _ in 0..100_000{if work.stage>=2{accepted=true;break}if caller.work_turn(grant(),1,|cx|work.step(&input,cx)).is_err(){break}}
   assert_eq!(accepted,row["accepted"].as_bool().unwrap(),"{}",row["id"]);assert_eq!(source.as_ref(),&before);
   work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(command,grant());caller.finish();
  }
 }
 #[test]
 fn raw_replacement_requires_an_original_receiver(){let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=NameWork::default();assert!(work.original_wire_demands(b"{}",4096).unwrap().is_some());assert!(caller.work_turn(grant(),1,|cx|work.receive_original_wire(b"{}",cx)).is_err());work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.finish();}
 #[test]
 fn original_name_worker_delegates_the_typed_edit_and_inverse(){
  use protocol::ColdMutation;
  use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
  for (class,unset,parts) in [("IFCWALL",false,vec!["Selected Wall".to_string()]),("IFCWALL",false,vec![]),("IFCWALL",true,vec!["".to_string()]),("IFCWALL",true,vec!["Restored".to_string()]),("IFCSLAB",false,vec!["Selected Slab".to_string()]),("IFCSLAB",true,vec!["😀".repeat(128),"😀".repeat(127)])]{
  let expected=if parts.is_empty(){IfcValue::Unset}else{IfcValue::String(parts.concat())};
  let mut initial=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();let selected=initial.entities.iter_mut().find(|entity|entity.id==16).unwrap();selected.name=class.into();if unset{selected.args[2]=IfcValue::Unset;}let source=Arc::new(initial);let before=source.as_ref().clone();
  let payload=serde_json::json!({"entityId":"16","nameParts":parts,"expectedRevision":"aa".repeat(32),"instanceId":7,"windowId":"ifc-inspector-1"});
  let mut args=Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&payload.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()));let mut fault=None;let mut command=Ifc4x3AnyEditor::command_from_action(ACTION,&mut args,&mut fault).unwrap();
  let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=NameWork::default();assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
  let config=NoConfig{};let history=HistoryView::empty();let interaction=name_stage_test_selection();let hover=Default::default();
  let operation=AppOperationContext{app_instance_id:7,parent_document_id:"name-cas-test".into(),operation_id:918,generation:1,canonical_base_revision:[0xaa;32],retained:grant(),authoring_seed:"name-cas".into()};
  let context=captured_context(operation.app_instance_id,operation.canonical_base_revision);
  let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:Some(&context),operation:&operation};
  let no_context=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
  assert!(caller.work_turn(grant(),1_000_000,|cx|work.step(&no_context,cx)).is_err());
  let mut wrong_selection=interaction.clone();wrong_selection.selection.values_mut().next().unwrap().ids=vec!["ifc-17".into()];
  let wrong_input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&wrong_selection,hover:&hover,context:Some(&context),operation:&operation};
  assert!(caller.work_turn(grant(),1_000_000,|cx|work.step(&wrong_input,cx)).is_err());
  let mut emit=None;for _ in 0..1_000_000{if let ArtifactCommandWorkStep::Complete(value)=caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)).unwrap(){emit=Some(value);break}}
  let emit=emit.expect("Name worker completed");assert_eq!(emit.artifact_mutations.len(),1);let mut actual=before.clone();let mut inverses=Vec::new();for mutation in &emit.artifact_mutations{inverses.push(mutation.inverse(&actual).unwrap());actual=protocol::apply_diff_cold(mutation.diff(&actual).diff(),&actual).unwrap();}
  let wall=actual.entities.iter().find(|entity|entity.id==16).unwrap();assert_eq!(wall.args[2],expected);for inverse in inverses.into_iter().rev(){for mutation in inverse{actual=protocol::apply_diff_cold(mutation.diff(&actual).diff(),&actual).unwrap();}}assert_eq!(actual,before);
  work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(command,grant());caller.finish();
  }
 }

 #[test]
 fn cancelled_name_retains_source_until_paid_close(){
  let source=Arc::new(crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap());let before=source.as_ref().clone();
  let payload=serde_json::json!({"entityId":"16","nameParts":["Cancelled"],"expectedRevision":"aa".repeat(32),"instanceId":7,"windowId":"ifc-inspector-1"});let mut args=Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&payload.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()));let mut fault=None;let mut command=Ifc4x3AnyEditor::command_from_action(ACTION,&mut args,&mut fault).unwrap();
  let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=NameWork::default();assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
  let config=NoConfig{};let history=HistoryView::empty();let interaction=Default::default();let hover=Default::default();let operation=AppOperationContext{app_instance_id:7,parent_document_id:"name-cas-test".into(),operation_id:918,generation:1,canonical_base_revision:[0xaa;32],retained:grant(),authoring_seed:"name-cas".into()};
  let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
  caller.cancel().cancel_now();assert!(caller.work_turn(grant(),1,|cx|work.step(&input,cx)).is_err());assert_eq!(source.as_ref(),&before);work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(command,grant());caller.finish();
 }

 #[test]
 fn name_command_is_hidden_and_registered_for_only_its_factory(){
  use semio_plugin::ArtifactOwnedToolJobFactory;
  let definition=super::super::create_ifc4x3_any_editor();
  let command=definition.commands.iter().find(|command|command.id==ACTION).expect("name command declaration");assert!(!command.in_palette);
  assert_eq!(<factory::NameFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS,&[ACTION]);
  assert_eq!(<factory::NameFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS[0].tool_id,ACTION);
 }

 #[semio_framework_async_macros::async_test]
 async fn registered_name_dispatch_refuses_unmounted_context(){
  use semio_plugin::{artifact_app_laws as laws, EditorApp, PluginApp};
  let source=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
  for case in ["stale", "foreign", "unmounted"] {
   let policy=semio_s_artifact_stdio_contract::testing::mounted_policy();
   let mut scope=laws::OriginalFixtureScope::admit();
   let mut app=semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Ifc4x3AnyEditor>,_>(
    async {semio_plugin::App{definition:super::super::create_ifc4x3_any_editor(),examples:Vec::new()}},
    protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),policy,&mut identity
   ).await);
   let effect=semio_s_artifact_stdio_contract::load_example_effect(&source,IFC4X3_DOCUMENT_SCHEMA);
   assert_eq!(semio_plugin::with_authoring_identity!(|identity| laws::load_published_documents(&mut app,&[effect],&mut identity,scope.cx()).await).unwrap(),1);
   let before=app.snapshot().unwrap().clone();
   let frontier=app.test_document_revision();
   let mut displayed=frontier;if case=="stale"{displayed[31]^=1;}
   let displayed=displayed.iter().map(|byte|format!("{byte:02x}")).collect::<String>();
   let mut meta=laws::meta("local");meta.expected_document_revision=Some(frontier);
   let payload=serde_json::json!({"entityId":"16","nameParts":["Selected Wall"],"expectedRevision":displayed,"instanceId":if case=="foreign"{meta.instance_id+1}else{meta.instance_id},"windowId":"ifc-inspector-1"});
   let address=semio_plugin::manifest::CommandAddress{owner:semio_plugin::manifest::CommandOwnerAddress::App{plugin_id:"stdio".into(),app_id:IFC4X3_CONTROLLER.into()},command_id:ACTION.into()};
   let dispatch=semio_plugin::with_authoring_identity!(|identity| laws::dispatch_fixture_command(&mut app,&address,Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&payload.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap())),None,&meta,&mut identity,scope.cx(),policy.close).await);
   let accepted=if dispatch.is_ok(){semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(&mut app,meta.instance_id,policy,&mut identity,scope.cx()).await).is_ok()}else{false};
   assert!(!accepted,"{case}");assert_eq!(app.snapshot().unwrap(),before);
   laws::close_registered_fixture_app(&mut app,policy,scope.cx()).expect("original caller paid app close");
  }
 }

 #[test]
 fn selected_name_stage_requires_mounted_inspector_and_live_selection(){
  use semio_plugin::action_staging::{StagedFormRequest,StagedFormToken};
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-stage-context-cases.json")).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   let mut view=semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
   view.window_instances.push(serde_json::from_value(serde_json::json!({"id":"ifc-inspector-1","windowKindId":row["kind"]})).unwrap());
   let view=view.for_window_instance("ifc-inspector-1").unwrap();
   let mut state=protocol::InteractionState::default();
   let ids=row["selection"].as_array().unwrap().iter().map(|value|value.as_str().unwrap().to_string()).collect();
   state.selection.insert(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::DOMAIN.into(),protocol::DomainSelection{ids,..Default::default()});
   let hover=Default::default();let peers=Default::default();let drafts=Default::default();
   let interaction=InteractionView::new(&state,&hover,&peers,&drafts);
   let args=serde_json::json!({"entityId":"16"});
   let request=StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:row["tokenWindow"].as_str().unwrap_or("ifc-inspector-1").into(),generation:"1".into(),revision:"ab".repeat(32)},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale:semio_ui_locale::Locale::En,page:None};
   assert_eq!(name_stage_context(&request,&view,&interaction).is_ok(),row["accepted"].as_bool().unwrap(),"{}",row["id"]);
  }
 }

 #[test]
 fn captured_name_command_requires_the_same_inspector_and_selection(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-stage-context-cases.json")).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   let mut view=semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
   view.window_instances.push(serde_json::from_value(serde_json::json!({"id":"ifc-inspector-1","windowKindId":row["kind"]})).unwrap());
   let view=view.for_window_instance("ifc-inspector-1").unwrap();
   let mut state=protocol::InteractionState::default();let ids=row["selection"].as_array().unwrap().iter().map(|value|value.as_str().unwrap().to_string()).collect();
   state.selection.insert(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::DOMAIN.into(),protocol::DomainSelection{ids,..Default::default()});
   let window=row["tokenWindow"].as_str().unwrap_or("ifc-inspector-1");
   assert_eq!(name_command_context(&view,&state,window,16).is_ok(),row["accepted"].as_bool().unwrap(),"{}",row["id"]);
  }
 }

 #[test]
 fn selected_name_uses_concrete_root_role_and_preserves_unset(){
  use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-root-cases.json")).unwrap();
  let snapshot=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();let wall=snapshot.entities.iter().find(|entity|entity.id==16).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   let mut entity=wall.clone();entity.name=row["entity"].as_str().unwrap().into();entity.args[2]=match row["valueKind"].as_str().unwrap(){"String"=>IfcValue::String("Catalog Name".into()),"Unset"=>IfcValue::Unset,"Derived"=>IfcValue::Derived,_=>IfcValue::Integer(1)};if row["complex"]==true{entity.complex.push(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcComplexType{name:"IFCWALL".into(),args:Vec::new()});}
   let result=selected_name_state(&entity,16);if row["index"].is_null(){assert!(result.is_none(),"{}",row["entity"])}else{assert_eq!(result,Some(if row["valueKind"]=="Unset"{None}else{Some("Catalog Name")}),"{}",row["entity"])}
  }
 }

 #[test]
 fn selected_name_stage_mapping_matches_original_source_vectors(){
  use semio_plugin::action_staging::{StagedFormRequest,StagedFormToken};
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-stage-cases.json")).unwrap();
  let snapshot=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
  let entity=snapshot.entities.iter().find(|entity|entity.id==16).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   let args=serde_json::json!({"entityId":row["entityId"],"baseName":row["baseName"],"name":row["name"],"expectedRevision":row["expectedRevision"],"instanceId":row["instanceId"]});
   let request=StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:row["window"].as_str().unwrap().into(),generation:"1".into(),revision:row["tokenRevision"].as_str().unwrap().into()},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale:semio_ui_locale::Locale::En,page:None};
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(919),semio_framework_job::Generation(1));
   let render=revision(row["renderRevision"].as_str().unwrap());let instance=row["renderInstanceId"].as_u64().unwrap() as u32;let window=row["renderWindow"].as_str();
   let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
   assert!(caller.work_turn(denied,1,|cx|stage_selection(&request,entity,render,instance,window,semio_ui_locale::Locale::En,cx)).unwrap().is_none());
   let result=caller.work_turn(grant(),1_000_000,|cx|stage_selection(&request,entity,render,instance,window,semio_ui_locale::Locale::En,cx));
   assert_eq!(result.is_ok(),row["accepted"].as_bool().unwrap(),"{}",row["id"]);
   if let Ok(Some(mapping))=result{assert_eq!(mapping.id,16);}
   caller.retire_owned(request,grant());caller.finish();
  }
 }

 #[test]
 fn selected_name_stage_preserves_optional_baseline_identity(){
  use semio_plugin::action_staging::{StagedFormRequest,StagedFormToken};
  use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
  let snapshot=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();let original=snapshot.entities.iter().find(|entity|entity.id==16).unwrap();
  for (value,base,name,accepted) in [(IfcValue::String("Demo Wall".into()),serde_json::json!("Demo Wall"),serde_json::Value::Null,true),(IfcValue::Unset,serde_json::Value::Null,serde_json::json!(""),true),(IfcValue::Unset,serde_json::json!(""),serde_json::json!(""),false)]{
   let mut entity=original.clone();entity.args[2]=value;let args=serde_json::json!({"entityId":"16","baseName":base,"name":name,"expectedRevision":"ab".repeat(32),"instanceId":7});
   let request=StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:"ifc-inspector-1".into(),generation:"1".into(),revision:"ab".repeat(32)},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale:semio_ui_locale::Locale::En,page:None};
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(933),semio_framework_job::Generation(1));let result=caller.work_turn(grant(),1_000_000,|cx|stage_selection(&request,&entity,[0xab;32],7,Some("ifc-inspector-1"),semio_ui_locale::Locale::En,cx));assert_eq!(result.is_ok(),accepted);caller.retire_owned(request,grant());caller.finish();
  }
 }

}

