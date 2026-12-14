//! ⚠️ Original localized widget faults reserve and copy their real UTF8 payload before evaluation donation.
use super::{WidgetFault,Localized};
use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,retirement::RetireOwned};
use std::mem::ManuallyDrop;
const CYCLE:&str="generation3d.geometry.cycle";
const SEGMENTS:usize=8;
const READY:u8=8;
const DONE:u8=9;

/// 🧾️ The borrowed UTF8 segments of one localized fault: code, English, German and port are each the concatenation of their segments.
#[derive(Clone,Copy)]
pub struct FaultText<'a>{parts:[[&'a str;SEGMENTS];4],port:bool}
impl<'a> FaultText<'a>{
 /// 🧩️ Joins up to eight segments per field; a fault without a port names none.
 pub fn new(code:&'a str,en:&[&'a str],de:&[&'a str],port:Option<&'a str>)->Self{let mut parts=[[""; SEGMENTS];4];parts[0][0]=code;for(slot,segment)in parts[1].iter_mut().zip(en){*slot=*segment}for(slot,segment)in parts[2].iter_mut().zip(de){*slot=*segment}if let Some(port)=port{parts[3][0]=port}Self{parts,port:port.is_some()}}
 /// 🔁️ The wiring cycle fault of one widget.
 pub fn cycle(subject:&'a str)->Self{Self::new(CYCLE,&["Widget “",subject,"” is part of a wiring cycle or depends on one."],&["Widget “",subject,"” ist Teil eines Verbindungszyklus oder hängt von einem ab."],None)}
 fn identity(&self)->(usize,usize){(self.parts[1][1].as_ptr()as usize,self.parts[1][1].len())}
 fn total(&self,field:usize)->Result<usize,ValueError>{self.parts[field].iter().try_fold(0usize,|sum,part|sum.checked_add(part.len())).ok_or_else(overflow)}
 fn next(&self,field:usize,mut segment:usize,mut byte:usize)->Option<(usize,usize,char)>{while segment<SEGMENTS{if let Some(character)=self.parts[field][segment].get(byte..).and_then(|tail|tail.chars().next()){return Some((segment,byte,character))}segment+=1;byte=0}None}
}
#[doc(hidden)]
#[derive(semio_framework_value::RetireOwned)]
pub struct State{code:String,en:String,de:String,port:String,phase:u8,segment:usize,byte:usize,subject:Option<(usize,usize)>}

/// 🧵️ Partial fault text remains protected until donated once or explicitly retired by the original caller.
pub struct OriginalWidgetFaultProduction{state:ManuallyDrop<State>,transferred:bool}
impl Default for OriginalWidgetFaultProduction{fn default()->Self{Self{state:ManuallyDrop::new(State{code:String::new(),en:String::new(),de:String::new(),port:String::new(),phase:0,segment:0,byte:0,subject:None}),transferred:false}}}
impl OriginalWidgetFaultProduction{
 pub fn progress(&self)->f32{self.state.phase.min(DONE)as f32/DONE as f32}
 pub fn terminal_is_empty(&self)->bool{self.transferred||self.state.phase==DONE&&self.state.code.capacity()==0&&self.state.en.capacity()==0&&self.state.de.capacity()==0&&self.state.port.capacity()==0}
 pub fn demand(&self,text:&FaultText<'_>)->Result<RetirementDemand,ValueError>{let phase=self.state.phase;let capacity=if phase<4{text.total(usize::from(phase))?}else{0};let copy=if(4..READY).contains(&phase){text.next(usize::from(phase-4),self.state.segment,self.state.byte).map_or(0,|(_,_,character)|character.len_utf8())}else{0};Ok(RetirementDemand{capacity_bytes:capacity,copy_bytes:copy,depth:1,..Default::default()})}
 fn target(&mut self,field:u8)->&mut String{match field{0=>&mut self.state.code,1=>&mut self.state.en,2=>&mut self.state.de,_=>&mut self.state.port}}
 pub fn step(&mut self,text:&FaultText<'_>,grant:RetainedCloneGrant)->Result<(Option<WidgetFault>,RetainedCloneProgress),ValueError>{
  let identity=text.identity();if self.state.subject.is_some_and(|original|original!=identity){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original widget fault subject changed"))}if self.state.phase==DONE||grant.maximum_items==0{return Ok((None,Default::default()))}let demand=self.demand(text)?;if grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_depth<demand.depth{return Ok((None,Default::default()))}
  self.state.subject=Some(identity);let mut receipt=RetainedCloneProgress{copied_items:1,..Default::default()};let phase=self.state.phase;
  if phase<4{let target=self.target(phase);target.try_reserve_exact(demand.capacity_bytes).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original localized widget fault backing reserve failed"))?;receipt.retained_capacity_bytes=target.capacity();self.state.phase+=1;return Ok((None,receipt))}
  if phase<READY{match text.next(usize::from(phase-4),self.state.segment,self.state.byte){Some((segment,byte,character))=>{self.target(phase-4).push(character);self.state.segment=segment;self.state.byte=byte+character.len_utf8();receipt.copied_bytes=character.len_utf8();}None=>{self.state.segment=0;self.state.byte=0;self.state.phase+=1;}}return Ok((None,receipt))}
  self.state.phase=DONE;let port=std::mem::take(&mut self.state.port);let fault=WidgetFault{code:std::mem::take(&mut self.state.code),message:Localized{en:std::mem::take(&mut self.state.en),de:std::mem::take(&mut self.state.de)},port:text.port.then_some(port)};Ok((Some(fault),receipt))
 }
}
fn overflow()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"original localized widget fault UTF8 extent overflow")}
impl RetireOwned for OriginalWidgetFaultProduction{type RetirementCursor=<State as RetireOwned>::RetirementCursor;fn retirement_seed(mut self)->Self::RetirementCursor{self.transferred=true;unsafe{ManuallyDrop::take(&mut self.state)}.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.state.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
impl Drop for OriginalWidgetFaultProduction{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original widget fault requires paid partial text closure");if self.terminal_is_empty()&&!self.transferred{unsafe{ManuallyDrop::drop(&mut self.state)}}}}
