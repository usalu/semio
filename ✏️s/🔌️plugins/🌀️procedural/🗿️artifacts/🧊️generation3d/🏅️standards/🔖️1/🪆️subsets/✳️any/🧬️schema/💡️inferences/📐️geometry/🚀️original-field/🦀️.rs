//! 🚀️ The actual original inference retains source resolution, actual input/job construction, output and dynamic pending custody.
use super::*;
use semio_s_artifact_procedural_3d_geometry_inputs::WidgetInputs;
use semio_s_artifact_procedural_3d_geometry_inputs::WidgetInputsConstruction;
use semio_s_artifact_procedural_3d_geometry_inputs::construction::{insert_advance,insert_close,insert_take};
use semio_s_artifact_procedural_3d_geometry_compute::original::OriginalFixedOutputJob;
use semio_s_artifact_procedural_3d_geometry_value::Outputs;
use semio_s_artifact_procedural_3d_geometry_value::SharedEvaluation;
use semio_s_artifact_procedural_3d_geometry_value::SelectionValue;
use semio_s_artifact_procedural_3d_geometry_value::SelectionKind;
use semio_s_artifact_procedural_3d_geometry_value::PlaneValue;
use semio_s_artifact_procedural_3d_geometry_value::{FaultText,OriginalWidgetFaultProduction};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{ValueError, ValueRefusalKind, RetainedCloneProgress, retained_clone::ordered_map::RetainedOrderedMapInsertCursor, retirement::controlled::ControlledRetirement};
use semio_framework_value_persistent::list::PagedList;
use std::mem::{ManuallyDrop,size_of};

#[path="👁️preview/🦀️.rs"]
mod preview;
#[path="🔑️dependency/🦀️.rs"]
pub(super) mod dependency;

type Insert=RetainedOrderedMapInsertCursor<String,GeometryValue>;
#[derive(Clone,Copy)]
struct Source{operation:u64,generation:u64,parent:usize,snapshot:usize,catalogue:usize,key:usize,key_bytes:usize,recipient:usize,clock:fn()->Option<u64>,clock_binding:Option<u64>,deadline:u64}
impl PartialEq for Source{fn eq(&self,other:&Self)->bool{self.operation==other.operation&&self.generation==other.generation&&self.parent==other.parent&&self.snapshot==other.snapshot&&self.catalogue==other.catalogue&&self.key==other.key&&self.key_bytes==other.key_bytes&&self.recipient==other.recipient&&std::ptr::fn_addr_eq(self.clock,other.clock)&&self.clock_binding==other.clock_binding&&self.deadline==other.deadline}}
impl Eq for Source{}
semio_framework_value::artifact_retire_leaf!(Source);
#[derive(Default,semio_framework_value::RetireOwned)]
struct Equality{byte:usize,binding:Option<(usize,usize,usize,usize)>}
impl Equality{
 fn step(&mut self,left:&str,right:&str,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{
  let binding=(left.as_ptr()as usize,left.len(),right.as_ptr()as usize,right.len());if self.binding.is_some_and(|source|source!=binding){return Err(invalid("original geometry source comparison changed").into())}if !open(cx){return Ok(None)}self.binding=Some(binding);post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;
  if left.len()!=right.len(){self.binding=None;self.byte=0;return Ok(Some(false))}if self.byte==left.len(){self.binding=None;self.byte=0;return Ok(Some(true))}if left.as_bytes()[self.byte]!=right.as_bytes()[self.byte]{self.binding=None;self.byte=0;return Ok(Some(false))}self.byte+=1;Ok(None)
 }
}
#[derive(Default,semio_framework_value::RetireOwned)]
#[value(send_only)]
struct State{range_fault:RangeFault,preview_copy:preview::ValueCopy,preview_replaced:Option<ControlledRetirement<GeometryValue>>,completed:usize,phase:u8,widget:usize,category:usize,kind:usize,link:usize,probe:usize,duplicate:usize,port:usize,wire:usize,selected_wire:Option<usize>,parent:usize,output:usize,parent_identity:Option<usize>,fault_kind:u8,parents:PagedList<usize,{usize::MAX}>,equality:Equality,values:Option<Outputs>,value:Option<GeometryValue>,key:String,byte:usize,reserved:bool,text_source:Option<(usize,usize)>,insertion:Option<Insert>,construction:WidgetInputsConstruction,inputs:Option<WidgetInputs>,job:Option<OriginalFixedOutputJob>,fault:Option<OriginalWidgetFaultProduction>}

/// 🧳️ One actual erased pending frame; every retained output stays outside ordinary Drop until donated or paid closed.
pub struct OriginalGeometryPending{source:Source,cyclic:bool,owner:ControlledRetirement<State>,evaluation:ManuallyDrop<Option<WidgetEvaluation>>,output:ManuallyDrop<Option<SharedEvaluation>>,output_close:Option<ControlledRetirement<(Option<WidgetEvaluation>,Option<SharedEvaluation>)>>,cancelled:bool}
impl OriginalGeometryPending{
 fn new(source:Source,cyclic:bool)->Self{let mut state=State::default();state.values=Some(Outputs::default());Self{source,cyclic,owner:ControlledRetirement::new(state).ok().unwrap(),evaluation:ManuallyDrop::new(None),output:ManuallyDrop::new(None),output_close:None,cancelled:false}}
 fn terminal_is_empty(&self)->bool{self.owner.terminal_is_empty()&&self.evaluation.is_none()&&self.output.is_none()&&self.output_close.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
 fn check(&self,snapshot:&GeometryInput<'_>,key:&str,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.source!=source(snapshot,key,cx)?{return Err(invalid("original geometry pending requires its initiating caller snapshot catalogue and key").into())}Ok(())}
 fn step(&mut self,snapshot:&GeometryInput<'_>,key:&str,parents:&[SharedEvaluation],cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  self.check(snapshot,key,cx)?;if self.cancelled||!open(cx){return Ok(())}
  if self.owner.original().is_none_or(|state|state.phase==20){
   if !self.owner.terminal_is_empty(){close_owner(&mut self.owner,cx)?;return Ok(())}
   if self.output.is_none(){let bytes=semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<WidgetEvaluation>();if cx.retained_grant().maximum_capacity_bytes<bytes{return Ok(())}let evaluation=self.evaluation.take().ok_or_else(||invalid("original geometry pending has no produced evaluation donor"))?;*self.output=Some(SharedEvaluation::new(evaluation));post(cx,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:bytes,..Default::default()})?}return Ok(())
  }
  let state=self.owner.original_mut().unwrap();let host=&snapshot.snapshot.host_snapshot;
  if state.phase==0{
   let widget=host.widgets.get(state.widget).ok_or_else(||invalid("original geometry widget does not exist"))?;
   if let Some(equal)=state.equality.step(widget_id(widget),key,cx)?{if equal{state.phase=if matches!(widget,Widget::Neuron{..}){24}else if self.cyclic{22}else{21};state.link=0;}else{state.widget+=1;}}return Ok(())
  }
  let widget=host.widgets.get(state.widget).ok_or_else(||invalid("original geometry source widget ordinal changed"))?;
  if state.phase==22{
   if state.fault.is_none(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.fault=Some(OriginalWidgetFaultProduction::default());return Ok(())}
   let producer=state.fault.as_mut().unwrap();let(fault,receipt)=producer.step(&FaultText::cycle(key),cx.retained_grant()).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;if receipt!=RetainedCloneProgress::default(){post(cx,receipt)?}
   if let Some(fault)=fault{let quality=match widget{Widget::Neuron{..}=>snapshot.catalogue.categories().get(state.category).and_then(|category|category.kinds.get(state.kind)).map_or(Quality::ExactAnalytic,|kind|kind.quality),_=>Quality::ExactAnalytic};*self.evaluation=Some(WidgetEvaluation::faulted(fault,quality));state.phase=20;}
   return Ok(())
  }
  if state.phase == 21 && matches!(widget, Widget::OutputPreview { .. }) {
      state.phase = 25;
      post(cx, RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
      return Ok(());
  }
  if state.phase == 25 {
      if let Some(wire) = host.synapses.get(state.wire) {
          if let Some(incoming) = state.equality.step(&wire.to, key, cx)? {
              if incoming {
                  state.port += 1;
                  state.selected_wire = Some(state.wire);
              }
              state.wire += 1;
          }
          return Ok(());
      }
      if state.port == 0 {
          *self.evaluation = Some(WidgetEvaluation::ok(Outputs::default(), Quality::ExactAnalytic));
          state.phase = 20;
      } else {
          state.phase = 26;
      }
      post(cx, RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
      return Ok(());
  }
  if state.phase == 26 {
      let wire = state.selected_wire.and_then(|index| host.synapses.get(index)).ok_or_else(|| invalid("preview lost its selected connection"))?;
      if let [parent] = parents {
          if state.port == 1 && (parent.fault.is_some() || parent.quality == Quality::ExactAnalytic) {
              let whole = if parent.fault.is_some() || wire.from_port.is_empty() { Some(true) }
                  else if parent.outputs.len() == 1 {
                      let (port, _) = parent.outputs.get_index(0).ok_or_else(|| invalid("preview source lost its output"))?;
                      state.equality.step(port, &wire.from_port, cx)?
                  } else { Some(false) };
              let Some(whole) = whole else { return Ok(()) };
              if whole {
                  state.phase = 27;
                  return Ok(());
              }
          }
      }
      state.phase=1; state.link=0; state.selected_wire=None;
      post(cx, RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
      return Ok(());
  }
  if state.phase == 27 {
      let [parent] = parents else { return Err(invalid("preview source changed during publication").into()) };
      let bytes = size_of::<SharedEvaluation>();
      if cx.retained_grant().maximum_copy_bytes < bytes { return Ok(()); }
      post(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
      *self.output = Some(parent.clone());
      state.phase = 20;
      return Ok(());
  }
  if matches!(widget, Widget::OutputPreview { .. }) {
      if (1..=6).contains(&state.phase) { return roster_step(state, snapshot, key, parents, None, cx); }
      return preview::project(state, &mut self.evaluation, &mut self.output, snapshot, key, parents, cx);
  }
  if state.phase==21{if let Some(job)=snapshot.computes.start_original_widget(widget,cx)?{state.job=Some(job);state.phase=19;}return Ok(())}
  let Widget::Neuron{neuron_kind,params,..}=widget else{if state.phase==19{return step_job(state,&mut self.evaluation,cx)}return Err(invalid("original geometry pending source changed its widget variant").into())};
  if state.phase==24{
   let Some(category)=snapshot.catalogue.categories().get(state.category)else{post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.phase=if self.cyclic{22}else{42};return Ok(())};let Some(kind)=category.kinds.get(state.kind)else{post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.category+=1;state.kind=0;return Ok(())};
   if let Some(equal)=state.equality.step(neuron_kind,&kind.id,cx)?{if equal{state.phase=if self.cyclic{22}else{1};}else{state.kind+=1;}}return Ok(())
  }
  if state.phase==42{
   if state.fault.is_none(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.fault=Some(OriginalWidgetFaultProduction::default());return Ok(())}
   let text=FaultText::new("generation3d.geometry.kind-unknown",&["The widget kind “",neuron_kind.as_str(),"” is not in the catalogue."],&["Der Widget-Typ “",neuron_kind.as_str(),"” ist nicht im Katalog."],None);
   let(fault,receipt)=state.fault.as_mut().unwrap().step(&text,cx.retained_grant()).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;if receipt!=RetainedCloneProgress::default(){post(cx,receipt)?}
   if let Some(fault)=fault{*self.evaluation=Some(WidgetEvaluation::faulted(fault,Quality::ExactAnalytic));state.phase=20;}
   return Ok(())
  }
  let kind=snapshot.catalogue.categories().get(state.category).and_then(|category|category.kinds.get(state.kind)).ok_or_else(||invalid("original geometry admitted catalogue ordinal changed"))?;
  if (1..=6).contains(&state.phase) { return roster_step(state, snapshot, key, parents, Some(kind), cx); }
  match state.phase{
   7=>{
    if state.port==kind.inputs.len(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.phase=17;return Ok(())}
    if state.wire==host.synapses.len(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.phase=if state.selected_wire.is_some(){9}else{11};state.parent=0;return Ok(())}
    let wire=&host.synapses[state.wire];if let Some(equal)=state.equality.step(&wire.to,key,cx)?{if equal{state.phase=8;}else{state.wire+=1;}}
   }
   8=>{
    let wire=&host.synapses[state.wire];let port=&kind.inputs[state.port];if let Some(equal)=state.equality.step(&wire.to_port,&port.name,cx)?{if equal{if state.selected_wire.is_some(){return Err(invalid("original geometry input accepts only one connection").into())}state.selected_wire=Some(state.wire);}state.wire+=1;state.phase=7;}
   }
   9=>{
    if cx.retained_grant().maximum_depth<state.parents.next_get_depth_demand(state.parent).map_err(ValueError::from)?{return Ok(())}
    let wire=&host.synapses[state.selected_wire.unwrap()];let Some(&ordinal)=state.parents.get(state.parent)else{state.fault_kind=3;state.phase=41;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(())};let parent=host.widgets.get(ordinal).ok_or_else(||invalid("original geometry source parent widget changed"))?;
    if let Some(equal)=state.equality.step(widget_id(parent),&wire.from,cx)?{if equal{let evaluation=parents.get(state.parent).ok_or_else(||invalid("original geometry source parent evaluation is absent"))?;if evaluation.fault.is_some(){state.fault_kind=4;state.phase=41;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(())}state.parent_identity=Some(Arc::as_ptr(evaluation)as usize);state.output=0;state.phase=10;}else{state.parent+=1;}}
   }
   10=>{
    let evaluation=parents.get(state.parent).ok_or_else(||invalid("original geometry source parent evaluation changed"))?;if state.parent_identity!=Some(Arc::as_ptr(evaluation)as usize){return Err(invalid("original geometry source parent owner identity changed").into())}let wire=&host.synapses[state.selected_wire.unwrap()];
    let(port,_)=evaluation.outputs.get_index(state.output).ok_or_else(||invalid("original geometry source parent has no named output"))?;
    if wire.from_port.is_empty(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;if evaluation.outputs.len()!=1{return Err(invalid("original geometry implicit source requires exactly one output").into())}state.phase=12;}
    else if let Some(equal)=state.equality.step(port,&wire.from_port,cx)?{if equal{state.phase=12;}else{state.output+=1;}}
   }
   11=>{
    let port=&kind.inputs[state.port];match literal(port,params,cx)?{Literal::Blocked=>return Ok(()),Literal::OutOfRange=>{state.phase=40;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;},Literal::Mistyped=>{state.fault_kind=2;state.phase=41;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;},Literal::Missing=>{if port.optional{post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;next_port(state);return Ok(())}return Err(invalid("original geometry required input has no literal or default").into())},Literal::Value(value,receipt)=>{state.value=Some(value);post(cx,receipt)?;state.phase=13;}}
   }
   12=>{
    let evaluation=parents.get(state.parent).ok_or_else(||invalid("original geometry source parent evaluation disappeared"))?;if state.parent_identity!=Some(Arc::as_ptr(evaluation)as usize){return Err(invalid("original geometry source parent owner identity changed").into())}let value=evaluation.outputs.get_index(state.output).ok_or_else(||invalid("original geometry source output ordinal changed"))?.1;let port=&kind.inputs[state.port];if !accepts(port,value){state.fault_kind=1;state.phase=41;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(())}if outside_range(port,value){state.phase=40;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(())}if let Some((value,receipt))=copy_value(port,value,cx)?{state.value=Some(value);post(cx,receipt)?;state.phase=13;}
   }
   13=>{let port=&kind.inputs[state.port];if semio_s_artifact_procedural_3d_geometry_inputs::construction::text_event(&mut state.key,&port.name,&mut state.byte,&mut state.reserved,&mut state.text_source,cx)?{state.phase=14;}}
   14=>{
    let bytes=size_of::<Insert>();if cx.retained_grant().maximum_copy_bytes<bytes{return Ok(())}let map=state.values.take().ok_or_else(||invalid("original geometry input dictionary workspace disappeared"))?;let key=std::mem::take(&mut state.key);let value=state.value.take().ok_or_else(||invalid("original geometry resolved input donor disappeared"))?;
    state.insertion=Some(Insert::new(map,key,value));state.phase=15;post(cx,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
   }
   15=>{
    let insertion=state.insertion.as_mut().ok_or_else(||invalid("original geometry input insertion disappeared"))?;if insertion.output_ready(){insert_take(insertion,&mut state.values,cx)?;if state.values.is_some(){state.phase=16;}}else{insert_advance(insertion,cx)?;}
   }
   16=>{let insertion=state.insertion.as_mut().ok_or_else(||invalid("original geometry input insertion closure disappeared"))?;insert_close(insertion,cx)?;if insertion.terminal_is_empty(){state.insertion.take();next_port(state);}}
   17=>{if let Some(inputs)=WidgetInputs::new(key,kind,&mut state.values,&mut state.construction,cx)?{state.inputs=Some(inputs);state.phase=18;}}
   18=>{if let Some(job)=snapshot.computes.start_original(kind,&mut state.inputs,cx)?{state.job=Some(job);state.phase=19;}}
   40 => {
       let port = kind.inputs.get(state.port).ok_or_else(|| invalid("faulted geometry input disappeared"))?;
       if let Some(fault) = state.range_fault.step(&port.name, cx)? {
           *self.evaluation = Some(WidgetEvaluation::faulted(fault, kind.quality));
           state.phase = 20;
       }
   }
   41=>{
    if state.fault.is_none(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.fault=Some(OriginalWidgetFaultProduction::default());return Ok(())}
    let port=kind.inputs.get(state.port).ok_or_else(||invalid("original geometry faulted input disappeared"))?;
    let wire=state.selected_wire.and_then(|index|host.synapses.get(index));let parent=parents.get(state.parent);
    let found=parent.and_then(|parent|parent.outputs.get_index(state.output)).map_or("value",|(_,value)|value.kind_name());
    let text=input_fault(state.fault_kind,port,wire,parent,found)?;
    let(fault,receipt)=state.fault.as_mut().unwrap().step(&text,cx.retained_grant()).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;if receipt!=RetainedCloneProgress::default(){post(cx,receipt)?}
    if let Some(fault)=fault{*self.evaluation=Some(WidgetEvaluation::faulted(fault,kind.quality));state.phase=20;}
   }
   19=>return step_job(state,&mut self.evaluation,cx),
   _=>return Err(invalid("original geometry pending phase is invalid").into()),
  }
  Ok(())
 }
}
fn roster_step(state: &mut State, snapshot: &GeometryInput<'_>, key: &str, parents: &[SharedEvaluation], kind: Option<&Kind>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
 let host = &snapshot.snapshot.host_snapshot;
 match state.phase {
   1=>{
    if state.link==host.synapses.len(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;if state.parents.len()!=parents.len(){return Err(invalid("original geometry plan parent values do not match its distinct source order").into())}state.phase=if kind.is_some(){7}else{28};state.wire=0;return Ok(())}
    let wire=&host.synapses[state.link];if let Some(equal)=state.equality.step(&wire.to,key,cx)?{if equal{state.probe=0;state.phase=if kind.is_some(){2}else{3};}else{state.link+=1;}}
   }
   2=>{
    let wire=&host.synapses[state.link];let port=kind.ok_or_else(||invalid("operator declaration disappeared"))?.inputs.get(state.probe).ok_or_else(||invalid("original geometry wire names an unknown input port"))?;
    if let Some(equal)=state.equality.step(&wire.to_port,&port.name,cx)?{if equal{state.probe=0;state.phase=3;}else{state.probe+=1;}}
   }
   3=>{
    let wire=&host.synapses[state.link];if let Some(widget)=host.widgets.get(state.probe){if let Some(equal)=state.equality.step(widget_id(widget),&wire.from,cx)?{if equal{state.duplicate=0;state.phase=4;}else{state.probe+=1;}}}else{post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.link+=1;state.phase=1;}
   }
   4=>{
    if state.duplicate<state.parents.len()&&cx.retained_grant().maximum_depth<state.parents.next_get_depth_demand(state.duplicate).map_err(ValueError::from)?{return Ok(())}
    post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;
    if state.duplicate==state.parents.len(){state.phase=5;}
    else if *state.parents.get(state.duplicate).ok_or_else(||invalid("original parent roster ordinal changed"))?==state.probe{state.link+=1;state.phase=1;}
    else{state.duplicate+=1;}
   }
   5=>{
    let grant=cx.retained_grant();if state.parents.has_reserved_slot(){post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.phase=6;}
    else{let bytes=state.parents.next_allocation_bytes().map_err(ValueError::from)?;let depth=state.parents.next_reserve_depth_demand().map_err(ValueError::from)?;let copy=state.parents.next_reserve_copy_byte_demand().map_err(ValueError::from)?;if grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<bytes||grant.maximum_depth<depth{return Ok(())}let Some((turn,performed))=cx.with_original_effect(grant,|_,effect|state.parents.reserve_one_funded(effect))?else{return Ok(())};cx.consume_work(performed);
     match turn.result{
      Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(receipt))=>cx.consume_retained(receipt).map_err(|error|error.with_retained_progress(receipt))?,
      Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Denied)=>return Ok(()),
      Err(semio_framework_value_persistent::list::PagedListReservationFailure::Allocation{error,..})=>return Err(OriginalTurnFailure::debit_original(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0),retained_capacity_bytes:error.allocated_bytes,..Default::default()}),cx)),
      Err(semio_framework_value_persistent::list::PagedListReservationFailure::Work(error))=>return Err(OriginalTurnFailure::debit_original(error,cx)),
     }}
   }
   6=>{
    if cx.retained_grant().maximum_depth<state.parents.next_push_depth_demand().map_err(ValueError::from)?{return Ok(())}state.parents.push_reserved(state.probe).map_err(|_|invalid("original parent roster reserved slot changed"))?;post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;state.link+=1;state.phase=1;
   }
   _ => return Err(invalid("geometry parent roster phase changed").into()),
 }
 Ok(())
}
fn step_job(state:&mut State,evaluation:&mut Option<WidgetEvaluation>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{if let Some(WidgetStep::Done(value))=state.job.as_mut().ok_or_else(||invalid("original geometry pending has no admitted job"))?.step_original(cx)?{*evaluation=Some(value);state.phase=20;}Ok(())}
fn next_port(state:&mut State){state.port+=1;state.wire=0;state.selected_wire=None;state.parent_identity=None;state.parent=0;state.output=0;state.phase=7;}
fn source(snapshot:&GeometryInput<'_>,key:&str,cx:&mut StepContext<'_>)->Result<Source,OriginalTurnFailure>{Ok(Source{operation:cx.operation().0,generation:cx.generation().0,parent:cx.original_source_parent()?.source_identity()?,snapshot:snapshot.snapshot as*const Generation3dSnapshot as usize,catalogue:Arc::as_ptr(snapshot.catalogue)as usize,key:key.as_ptr()as usize,key_bytes:key.len(),recipient:cx.original_recipient_identity(),clock:cx.clock_source(),clock_binding:cx.original_clock_binding(),deadline:cx.original_absolute_deadline_us()})}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn open(cx:&StepContext<'_>)->bool{let grant=cx.retained_grant();!cx.should_yield()&&!cx.is_cancelled()&&grant.maximum_items>0&&grant.maximum_depth>0}
fn post(cx:&mut StepContext<'_>,receipt:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{let result=cx.consume_retained(receipt);cx.consume_fuel(1);result.map_err(|error|error.with_retained_progress(receipt).into())}
fn close_owner<T:semio_framework_value::retirement::RetireOwned>(owner:&mut ControlledRetirement<T>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.selected_demand(body)?;semio_framework_job::close_original_source_effect_step(cx,demand,|effect|owner.step(body,effect))?;Ok(())}

fn outside_range(port: &Port, value: &GeometryValue) -> bool {
 let number = match value { GeometryValue::Number(number) => *number, GeometryValue::Integer(number) => *number as f64, _ => return false };
 !number.is_finite() || port.min.is_some_and(|minimum| if port.exclusive_min { number <= minimum } else { number < minimum })
     || port.max.is_some_and(|maximum| number > maximum)
}

#[derive(Default, semio_framework_value::RetireOwned)]
struct RangeFault { fields: [String; 4], field: usize, byte: usize, reserved: bool, binding: Option<(usize, usize)> }

impl RangeFault {
 fn step(&mut self, port: &str, cx: &mut StepContext<'_>) -> Result<Option<WidgetFault>, OriginalTurnFailure> {
     let sources = [semio_s_artifact_procedural_3d_geometry_inputs::INPUT_RANGE, "The value is outside the permitted range.", "Der Wert liegt außerhalb des zulässigen Bereichs.", port];
     if self.field == sources.len() {
         let [code, en, de, name] = std::mem::take(&mut self.fields);
         post(cx, RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
         return Ok(Some(WidgetFault::new(code, en, de).at(name)));
     }
     if semio_s_artifact_procedural_3d_geometry_inputs::construction::text_event(&mut self.fields[self.field], sources[self.field], &mut self.byte, &mut self.reserved, &mut self.binding, cx)? { self.field += 1; }
     Ok(None)
 }
}
fn accepts(port:&Port,value:&GeometryValue)->bool{
 if port.list{return true}
 match(port.port_type,value){
  (PortType::Number|PortType::Length|PortType::Angle,GeometryValue::Number(_)|GeometryValue::Integer(_))|(PortType::Integer,GeometryValue::Integer(_))|(PortType::Boolean,GeometryValue::Boolean(_))|(PortType::Mesh,GeometryValue::Mesh(_))|(PortType::Selection,GeometryValue::Selection(_))|(PortType::Text|PortType::Enum,GeometryValue::Text(_))|(PortType::Any,_)=>true,
  (PortType::Vector,GeometryValue::Vector(value))|(PortType::Point,GeometryValue::Point(value))=>value.iter().all(|v|v.is_finite()),
  (PortType::Plane,GeometryValue::Plane(value))=>value.origin.iter().chain(value.normal.iter()).all(|v|v.is_finite()),
  (PortType::Shape,GeometryValue::Shape(value))=>port.shape_kinds.as_ref().is_none_or(|kinds|kinds.contains(&semio_s_artifact_procedural_3d_geometry_value::shape_kind(value.kind()))),
  _=>false,
 }
}
fn input_fault<'a>(kind:u8,port:&'a Port,wire:Option<&'a SynapseSpec>,parent:Option<&'a SharedEvaluation>,found:&'static str)->Result<FaultText<'a>,ValueError>{
 use semio_s_artifact_procedural_3d_geometry_inputs::{INPUT_LITERAL,INPUT_MISSING,INPUT_TYPE,UPSTREAM,type_names};
 let(expected_en,expected_de)=type_names(port.port_type);let from=wire.map_or("",|wire|wire.from.as_str());let(label_en,label_de,name)=(port.label.en.as_str(),port.label.de.as_str(),Some(port.name.as_str()));
 Ok(match kind{
  1=>FaultText::new(INPUT_TYPE,&["Input “",label_en,"” needs a ",expected_en,", not a ",found,"."],&["Eingang “",label_de,"” braucht ein(e) ",expected_de,", kein(e) ",found,"."],name),
  2=>FaultText::new(INPUT_LITERAL,&["The value stored for input “",label_en,"” is not a ",expected_en,"."],&["Der für Eingang “",label_de,"” gespeicherte Wert ist kein(e) ",expected_de,"."],name),
  3=>FaultText::new(INPUT_MISSING,&["Input “",label_en,"” is wired to widget “",from,"”, which does not exist."],&["Eingang “",label_de,"” ist mit dem Widget “",from,"” verbunden, das nicht existiert."],name),
  4=>{let source=parent.and_then(|parent|parent.fault.as_ref()).ok_or_else(||invalid("original geometry upstream fault disappeared"))?;FaultText::new(UPSTREAM,&["Input “",label_en,"” is unavailable because widget “",from,"” failed: ",source.message.en.as_str()],&["Eingang “",label_de,"” ist nicht verfügbar, weil Widget “",from,"” fehlgeschlagen ist: ",source.message.de.as_str()],name)}
  _=>return Err(invalid("original geometry input fault kind is invalid")),
 })
}
fn component(port:&Port)->Result<SelectionKind,ValueError>{use semio_s_artifact_procedural_3d_model::catalogue::SelectionComponent;match port.selection.as_ref().map(|selection|selection.component){Some(SelectionComponent::Vertex)=>Ok(SelectionKind::Vertex),Some(SelectionComponent::Edge)=>Ok(SelectionKind::Edge),Some(SelectionComponent::Face)=>Ok(SelectionKind::Face),_=>Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original input selection has no fixed component producer"))}}
fn selection_value(port:&Port,id:u64,cx:&StepContext<'_>)->Result<Option<(GeometryValue,RetainedCloneProgress)>,ValueError>{let grant=cx.retained_grant();if grant.maximum_copy_bytes<8||grant.maximum_capacity_bytes<8{return Ok(None)}let component=component(port)?;let mut ids=Vec::new();ids.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original selection id backing reserve failed"))?;ids.push(id);let capacity=ids.capacity()*size_of::<u64>();Ok(Some((GeometryValue::Selection(SelectionValue{component,ids}),RetainedCloneProgress{copied_items:1,copied_bytes:8,retained_capacity_bytes:capacity,..Default::default()})))}
fn copy_value(port:&Port,value:&GeometryValue,cx:&StepContext<'_>)->Result<Option<(GeometryValue,RetainedCloneProgress)>,ValueError>{
 let bytes=match value{GeometryValue::Number(_)|GeometryValue::Integer(_)=>8,GeometryValue::Boolean(_)=>1,GeometryValue::Vector(_)|GeometryValue::Point(_)=>24,GeometryValue::Plane(_)=>48,GeometryValue::Shape(_)=>size_of::<Arc<semio_framework_3d_brep_engine::ShapeValue>>(),GeometryValue::Mesh(_)=>size_of::<Arc<semio_framework_3d::mesh::HalfedgeMesh>>(),GeometryValue::Selection(selection)=>{if port.port_type!=PortType::Selection||selection.component!=component(port)?||selection.ids.len()!=1{return Err(invalid("original selected input requires one matching selection id"))}return selection_value(port,selection.ids[0],cx)},_=>return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original input payload has no funded fixed-output resolution producer"))};
 if port.list||cx.retained_grant().maximum_copy_bytes<bytes{return if port.list{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original input list payload has no funded resolution producer"))}else{Ok(None)}}
 let value=match(port.port_type,value){
  (PortType::Number|PortType::Length|PortType::Angle,GeometryValue::Number(value))=>{GeometryValue::Number(*value)},
  (PortType::Number|PortType::Length|PortType::Angle,GeometryValue::Integer(value))=>{GeometryValue::Number(*value as f64)},
  (PortType::Integer,GeometryValue::Integer(value))=>{GeometryValue::Integer(*value)},
  (PortType::Boolean,GeometryValue::Boolean(value))=>GeometryValue::Boolean(*value),
  (PortType::Vector,GeometryValue::Vector(value))if value.iter().all(|v|v.is_finite())=>GeometryValue::Vector(*value),
  (PortType::Point,GeometryValue::Point(value))if value.iter().all(|v|v.is_finite())=>GeometryValue::Point(*value),
  (PortType::Plane,GeometryValue::Plane(value))if value.origin.iter().chain(value.normal.iter()).all(|v|v.is_finite())=>GeometryValue::Plane(*value),
  (PortType::Shape,GeometryValue::Shape(value))=>{if port.shape_kinds.as_ref().is_some_and(|kinds|!kinds.contains(&semio_s_artifact_procedural_3d_geometry_value::shape_kind(value.kind()))){return Err(invalid("original geometry input shape kind is not admitted"))}GeometryValue::Shape(Arc::clone(value))},
  (PortType::Mesh,GeometryValue::Mesh(value))=>GeometryValue::Mesh(Arc::clone(value)),
  _=>return Err(invalid("original geometry connected input has the wrong declared type")),
 };
 Ok(Some((value,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
}
enum Literal{Blocked,Missing,OutOfRange,Mistyped,Value(GeometryValue,RetainedCloneProgress)}
fn literal(port:&Port,params:&semio_framework_artifact_flow_flow::neural::Dictionary,cx:&StepContext<'_>)->Result<Literal,ValueError>{
 let copy=match port.port_type{PortType::Number|PortType::Length|PortType::Angle|PortType::Integer|PortType::Selection=>8,PortType::Boolean=>1,PortType::Point|PortType::Vector=>24,PortType::Plane=>48,_=>0};let grant=cx.retained_grant();if grant.maximum_copy_bytes<copy||port.port_type==PortType::Selection&&grant.maximum_capacity_bytes<8{return Ok(Literal::Blocked)}
 if port.port_type==PortType::Selection{
  let id=if let Some(stored)=params.get(&port.name){let list=stored.as_dictionary().filter(|list|list.schema()==Some("list")).ok_or_else(||invalid("original selection literal is not a native list"))?;if list.get("1").is_some(){return Err(invalid("original selected input literal requires one id"))}let number=list.get("0").and_then(|item|item.as_dictionary()).filter(|item|item.schema()==Some("number")).and_then(|number|number.get("value")).ok_or_else(||invalid("original selection literal has no numeric id"))?;match number.as_atom().and_then(|atom|atom.as_str()){Some(text)if text.len()<=20=>text.parse().map_err(|_|invalid("original selection literal id is outside its range"))?,Some(_)=>return Err(invalid("original selection literal id exceeds its native extent")),None=>{let number=semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::neural_number(number).ok_or_else(||invalid("original selection literal id is not numeric"))?;if !number.is_finite()||number<0.0||number.fract()!=0.0||number>u64::MAX as f64{return Err(invalid("original selection literal id is outside its range"))}number as u64}}}
  else if let Some(default)=port.default.as_ref(){let ids=default.as_array().filter(|ids|ids.len()==1).ok_or_else(||invalid("original selection default requires one id"))?;let number=ids[0].as_f64().ok_or_else(||invalid("original selection default id is not numeric"))?;if !number.is_finite()||number<0.0||number.fract()!=0.0||number>u64::MAX as f64{return Err(invalid("original selection default id is outside its range"))}number as u64}
  else{return Ok(Literal::Missing)};
  return Ok(selection_value(port,id,cx)?.map_or(Literal::Blocked,|(value,receipt)|Literal::Value(value,receipt)))
 }
 if port.list||!matches!(port.port_type,PortType::Number|PortType::Length|PortType::Angle|PortType::Integer|PortType::Boolean|PortType::Vector|PortType::Point|PortType::Plane){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original input literal type has no allocation-free scalar decoder"))}
 let value=if let Some(stored)=params.get(&port.name){match semio_s_artifact_procedural_3d_geometry_inputs::element_literal(port.port_type,stored){Some(value)=>value,None=>return Ok(Literal::Mistyped)}}else if let Some(default)=port.default.as_ref(){semio_s_artifact_procedural_3d_geometry_inputs::element_default(port.port_type,default).ok_or_else(||invalid("original geometry input default has the wrong declared type"))?}else{return Ok(Literal::Missing)};
 if outside_range(port, &value) { return Ok(Literal::OutOfRange); }
 Ok(copy_value(port,&value,cx)?.map_or(Literal::Blocked,|(value,receipt)|Literal::Value(value,receipt)))
}
impl InferencePending for OriginalGeometryPending{
 fn cancel(&mut self){self.cancelled=true;if let Some(state)=self.owner.original_mut(){if let Some(job)=state.job.as_mut(){job.cancel();}}}
 fn as_any_mut(&mut self)->&mut dyn Any{self}
 fn close_original(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.source.operation!=cx.operation().0||self.source.generation!=cx.generation().0||self.source.parent!=cx.original_source_parent()?.source_identity()?||self.source.recipient!=cx.original_recipient_identity()||!std::ptr::fn_addr_eq(self.source.clock,cx.clock_source())||self.source.clock_binding!=cx.original_clock_binding()||self.source.deadline!=cx.original_absolute_deadline_us(){return Err(invalid("original geometry pending closure requires its initiating caller").into())}
  if !self.owner.terminal_is_empty(){close_owner(&mut self.owner,cx)?;return Ok(false)}
  if self.output_close.is_none()&&(self.evaluation.is_some()||self.output.is_some()){if cx.retirement_should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(false)}post(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.output_close=Some(ControlledRetirement::new((self.evaluation.take(),self.output.take())).ok().unwrap());return Ok(false)}
  if let Some(owner)=self.output_close.as_mut(){if !owner.terminal_is_empty(){close_owner(owner,cx)?;return Ok(false)}self.output_close.take();}
  Ok(self.terminal_is_empty())
 }
 fn original_retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand,ValueError> {
  if !self.owner.terminal_is_empty() { return self.owner.selected_demand(body); }
  if let Some(owner) = &self.output_close {
   if !owner.terminal_is_empty() { return owner.selected_demand(body); }
  }
  Ok(semio_framework_value::RetirementDemand { release_bytes: self.original_box_release_bytes().unwrap_or_default(), depth: 1, ..Default::default() })
 }
 fn original_box_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl Drop for OriginalGeometryPending{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original geometry pending reached Drop before original payload and output closure");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.evaluation);ManuallyDrop::drop(&mut self.output)}}}}

/// 🪜️ The actual InferredField entry creates, advances and closes one original dynamic widget owner.
pub fn compute_step(snapshot:&GeometryInput<'_>,key:&String,parents:&[SharedEvaluation],pending:&mut Option<Box<dyn InferencePending>>,cx:&mut StepContext<'_>)->Result<ComputeStep<SharedEvaluation>,InferenceWorkFailure>{
 compute_entry(snapshot,key,parents,pending,cx,false)
}

/// 🔄️ An actual cyclic plan row creates a localized fault under its original caller.
pub fn compute_cyclic_step(snapshot:&GeometryInput<'_>,key:&String,pending:&mut Option<Box<dyn InferencePending>>,cx:&mut StepContext<'_>)->Result<ComputeStep<SharedEvaluation>,InferenceWorkFailure>{compute_entry(snapshot,key,&[],pending,cx,true)}
fn compute_entry(snapshot:&GeometryInput<'_>,key:&String,parents:&[SharedEvaluation],pending:&mut Option<Box<dyn InferencePending>>,cx:&mut StepContext<'_>,cyclic:bool)->Result<ComputeStep<SharedEvaluation>,InferenceWorkFailure>{
 let binding=source(snapshot,key,cx)?;if pending.is_none(){if !open(cx)||cx.retained_grant().maximum_capacity_bytes<size_of::<OriginalGeometryPending>(){return Ok(ComputeStep::Working{fuel_used:0,progress:0.0})}*pending=Some(Box::new(OriginalGeometryPending::new(binding,cyclic)));post(cx,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:size_of::<OriginalGeometryPending>(),..Default::default()})?;return Ok(ComputeStep::Working{fuel_used:1,progress:0.0})}
 let owner=pending.as_mut().and_then(|owner|owner.as_any_mut().downcast_mut::<OriginalGeometryPending>()).ok_or_else(||invalid("original geometry pending slot has a different owner type"))?;owner.check(snapshot,key,cx)?;if owner.cyclic!=cyclic{return Err(invalid("original geometry pending cyclic plan classification changed").into())}let before=cx.fuel_remaining();owner.step(snapshot,key,parents,cx)?;let used=usize::try_from(before.saturating_sub(cx.fuel_remaining())).unwrap_or(usize::MAX);
 if let Some(state)=owner.owner.original_mut(){state.completed=state.completed.checked_add(used).ok_or_else(||invalid("original geometry pending work progress overflow"))?}
 let progress=owner.owner.original().map_or(0.99,|state|state.job.as_ref().map_or(0.8*(1.0-1.0/(state.completed as f32+1.0)),|job|0.9+0.09*job.progress()));
 if owner.owner.terminal_is_empty()&&owner.output.is_some(){let grant=cx.retained_grant();if open(cx)&&grant.maximum_release_bytes>=size_of::<OriginalGeometryPending>(){post(cx,RetainedCloneProgress{copied_items:1,released_bytes:size_of::<OriginalGeometryPending>(),..Default::default()})?;let output=owner.output.take().unwrap();assert!(owner.terminal_is_empty());pending.take();return Ok(ComputeStep::Done{value:output,fuel_used:used+1})}}
 Ok(ComputeStep::Working{fuel_used:used,progress})
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
