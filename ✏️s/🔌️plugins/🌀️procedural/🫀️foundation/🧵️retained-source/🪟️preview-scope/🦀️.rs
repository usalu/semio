//! 🪟️ Funded original publication scope shared by procedural editors.
use semio_framework_job::{InteractiveJobCloseStep,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};

#[derive(semio_framework_value::RetireOwned)]
struct ScopeFields{windows:Vec<String>,panels:Vec<String>,text:Option<String>}
/// 🪟️ Builds an addressed dirty scope under the initiating original turn.
pub struct PreviewScopeCopy{keys:[Option<&'static str>;4],fields:std::mem::ManuallyDrop<Option<ScopeFields>>,close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<ScopeFields>>,origin:Option<(u64,u64)>,phase:u8,slot:usize,offset:usize,closing:bool}
impl PreviewScopeCopy{
 /// 🧭️ Chooses the static window and panel bodies for this publication.
 pub fn configure(&mut self,windows:[Option<&'static str>;2],panels:[Option<&'static str>;2]){self.keys=[windows[0],windows[1],panels[0],panels[1]];}
 /// 🪪️ Binds the scope to the donated reply's initiating turn.
 pub fn bind_origin(&mut self,cx:&StepContext<'_>){self.origin=Some((cx.operation().0,cx.generation().0));}
 /// 🌱️ Starts an empty retained scope.
 pub fn new()->Self{Self{keys:[None;4],fields:std::mem::ManuallyDrop::new(None),close:None,origin:None,phase:0,slot:0,offset:0,closing:false}}
 /// 📏️ Quotes the next funded source turn.
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let d=match self.phase{0=>RetirementDemand{depth:1,..Default::default()},1|2=>RetirementDemand{capacity_bytes:self.keys[if self.phase==1{0..2}else{2..4}].iter().filter(|key|key.is_some()).count()*std::mem::size_of::<String>(),depth:1,..Default::default()},3=>RetirementDemand{capacity_bytes:self.keys.get(self.slot).and_then(|key|*key).map_or(0,str::len),depth:1,..Default::default()},4=>RetirementDemand{copy_bytes:self.keys[self.slot].unwrap().len().saturating_sub(self.offset).min(body),depth:1,..Default::default()},5=>RetirementDemand{copy_bytes:std::mem::size_of::<String>(),depth:1,..Default::default()},6=>RetirementDemand{copy_bytes:std::mem::size_of::<semio_framework::kernel::UiDirtyScope>(),depth:1,..Default::default()},_=>Default::default()};Ok(d)
 }
 /// ▶️ Advances one original turn.
 pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<Option<semio_framework::kernel::UiDirtyScope>,OriginalTurnFailure>{
  if self.phase==7{return Ok(None)}let g=cx.retained_grant();let d=self.demands(g.maximum_copy_bytes)?;
  if cx.is_cancelled()||cx.should_yield()||g.maximum_items==0||g.maximum_copy_bytes<d.copy_bytes||g.maximum_capacity_bytes<d.capacity_bytes||g.maximum_release_bytes<d.release_bytes||g.maximum_depth<d.depth||(self.phase==4&&d.copy_bytes==0){return Ok(None)}
  if self.origin.is_some_and(|origin|origin!=(cx.operation().0,cx.generation().0)){cx.consume_fuel(1);return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original preview publication initiating source changed").into())}self.origin=Some((cx.operation().0,cx.generation().0));cx.consume_fuel(1);
  let mut p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};let mut output=None;
  match self.phase{
   0=>{*self.fields=Some(ScopeFields{windows:Vec::new(),panels:Vec::new(),text:None});self.phase=1;},
   1|2=>{let fields=self.fields.as_mut().unwrap();let target=if self.phase==1{&mut fields.windows}else{&mut fields.panels};let count=self.keys[if self.phase==1{0..2}else{2..4}].iter().filter(|key|key.is_some()).count();target.reserve_exact(count);p.retained_capacity_bytes=target.capacity()*std::mem::size_of::<String>();self.phase+=1;},
   3=>{if self.slot==4{self.phase=6;}else if let Some(key)=self.keys[self.slot]{let value=String::with_capacity(key.len());p.retained_capacity_bytes=value.capacity();self.fields.as_mut().unwrap().text=Some(value);self.phase=4;}else{self.slot+=1;}},
   4=>{let source=self.keys[self.slot].unwrap();let mut end=self.offset+d.copy_bytes;while !source.is_char_boundary(end){end-=1;}if end==self.offset{return Err(OriginalTurnFailure::debit_original(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original preview publication text unit exceeds copy body").with_retained_progress(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}),cx))}self.fields.as_mut().unwrap().text.as_mut().unwrap().push_str(&source[self.offset..end]);p.copied_bytes=end-self.offset;self.offset=end;if end==source.len(){self.phase=5;}},
   5=>{let fields=self.fields.as_mut().unwrap();let value=fields.text.take().unwrap();if self.slot<2{fields.windows.push(value);}else{fields.panels.push(value);}self.offset=0;self.slot+=1;self.phase=3;},
   6=>{let fields=self.fields.take().unwrap();output=Some(semio_framework::kernel::UiDirtyScope::Partial{window_bodies:fields.windows,panel_bodies:fields.panels,utilities:false,tools:false,engagements:false,measures:false,labels:false});self.phase=7;},_=>unreachable!(),
  }if let Err(error)=cx.consume_retained(p){if let Some(semio_framework::kernel::UiDirtyScope::Partial{window_bodies,panel_bodies,..})=output.take(){*self.fields=Some(ScopeFields{windows:window_bodies,panels:panel_bodies,text:None});self.phase=6;}return Err(error.into())}Ok(output)
 }
 /// ♻️ Starts paid closure.
 pub fn begin_close(&mut self){self.closing=true;}
 /// 📐️ Quotes the next close turn.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close.as_ref().map_or(Ok(RetirementDemand{depth:usize::from(self.fields.is_some()),..Default::default()}),|close|close.selected_demand(body))}
 /// 🧹️ Retires one owned close turn.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.begin_close();if self.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}if self.origin.is_some_and(|origin|origin!=(cx.operation().0,cx.generation().0)){if cx.should_yield(){return Ok(InteractiveJobCloseStep::Blocked)}cx.consume_fuel(1);return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original preview publication close source changed").into())}
  let d=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;let body=cx.retained_grant().maximum_copy_bytes;let step=semio_framework_job::close_original_effect_step(cx,d,|effect|{let result:Result<semio_framework_value::RetainedCloneStep,semio_framework_value::RetirementPollExit>=(||{if let Some(close)=self.close.as_mut(){semio_framework_value::RetirementPollExit::resume(close.step(body,effect))}else{let fields=self.fields.take().ok_or_else(||ValueError::invariant("fields absent"))?;self.close=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(fields).map_err(|(error,_)|error)?);Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}))}})();semio_framework_value::RetirementPollExit::settle(effect,result)})?;
  if self.close.as_ref().is_some_and(|close|close.terminal_is_empty()){self.close=None;}Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{InteractiveJobCloseStep::Pending{progress:step.progress()}})
 }
 /// ✅️ Reports whether all owned allocations are closed.
 pub fn terminal_is_empty(&self)->bool{self.fields.is_none()&&self.close.is_none()}
}
impl Drop for PreviewScopeCopy{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"original preview publication requires paid full close");}}


#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
