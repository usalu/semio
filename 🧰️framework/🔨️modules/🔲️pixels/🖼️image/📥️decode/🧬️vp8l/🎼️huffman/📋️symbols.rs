//! 📋️ Funded paged storage for one VP8L ordered-symbol extent.
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value::{OriginalRetirementPoll,PagedList,PagedListReservationSelection,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use semio_framework_value_persistent::list::PagedListSelectionHeader;
use super::VP8L_MAX_SYMBOLS;
#[path = "📍️resident.rs"]
pub mod resident;
use semio_framework_value::native_decoding::NativeOwnedStorage;

type Slots=PagedList<u16,VP8L_MAX_SYMBOLS>;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
/// 🌳️ Owns one bounded symbol table and requires explicit paid retirement.
pub struct PagedSymbolTable{slots:NativeOwnedStorage<Slots>,close_slots:ManuallyDrop<Option<Slots>>,close:RetainedCloneClose,alphabet:usize,header:Option<PagedListSelectionHeader>,selected:Option<PagedListReservationSelection>,closing:bool}
impl PagedSymbolTable{
    /// 🎟️ Admits an empty header; backing is acquired on later turns.
    pub fn admit(alphabet:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        if alphabet>VP8L_MAX_SYMBOLS{return Err(invalid("vp8l.symbol-alphabet"))}let bytes=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(None)}
        Ok(Some((Self{slots:NativeOwnedStorage::empty(),close_slots:ManuallyDrop::new(None),close:Default::default(),alphabet,header:None,selected:None,closing:false},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    pub fn initialized(&self)->usize{self.slots.get().map_or(0,Slots::len)}
    pub fn ready(&self)->bool{!self.closing&&self.slots.initialized()&&self.initialized()==self.alphabet}
    /// ⛽️ Quotes one paid header, frontier selection, allocation, or symbol initialization.
    pub fn initialization_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing{return Err(invalid("vp8l.symbol-closing"))}if !self.slots.reserved(){return Ok((NativeOwnedStorage::<Slots>::reserve_demand(),1))}if !self.slots.initialized(){return Ok((NativeOwnedStorage::<Slots>::seed_demand(),1))}let slots=self.slots.get().ok_or_else(||invalid("vp8l.symbol-missing"))?;if slots.len()==self.alphabet{return Ok((RetirementDemand::default(),0))}
        if slots.has_reserved_slot(){return Ok((slots.push_reserved_source_demand().map_err(ValueError::from)?,slots.push_reserved_source_work_demand().map_err(ValueError::from)?))}
        if let Some(selected)=self.selected.as_ref(){return Ok((selected.demand(),selected.reserve_work_demand()))}
        if let Some(header)=self.header.as_ref(){return Ok((RetirementDemand{copy_bytes:size_of::<Option<PagedListReservationSelection>>(),depth:1,..Default::default()},header.reservation_selection_work_demand(self.alphabet)))}
        Ok((RetirementDemand{copy_bytes:size_of::<Option<PagedListSelectionHeader>>(),depth:1,..Default::default()},1))
    }
    /// ▶️ Pays one bounded page-frontier phase or one initialized symbol.
    pub fn initialize_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let (demand,work)=self.initialization_demand()?;if work==0{return Ok(RetainedCloneStep::Complete(Default::default()))}let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_depth<demand.depth||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()))}
        if !self.slots.reserved(){return match self.slots.reserve_empty(effect){RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default()))}}if !self.slots.initialized(){return match self.slots.initialize_seed(effect,||Ok(Slots::empty())){RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default()))}}if self.slots.get().unwrap().has_reserved_slot(){let mut zero=Some(0u16);return self.slots.get_mut().unwrap().push_reserved_effect(&mut zero,effect).result}
        if !effect.performed(work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let slots=self.slots.get_mut().unwrap();
        if let Some(selected)=self.selected.take(){let result=slots.reserve_selected(&selected,grant,work,effect.actual());self.header=None;return match result{Ok(p)=>Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:usize::from(p.progressed),copied_bytes:p.placed_bytes,retained_capacity_bytes:p.allocated_bytes,released_bytes:p.released_allocation_bytes})),Err(error)=>{self.closing=true;Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0),copied_bytes:if error.allocated_bytes!=0{demand.copy_bytes}else{0},retained_capacity_bytes:error.allocated_bytes,..Default::default()}))}}}
        if let Some(header)=self.header.take(){let result=slots.select_reservation_from_header(&header,self.alphabet,work).result.map_err(ValueError::from)?;self.selected=Some(result.ok_or_else(||invalid("vp8l.symbol-selection"))?);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
        let result=slots.inspect_selection_header(work).result.map_err(ValueError::from)?;self.header=Some(result.ok_or_else(||invalid("vp8l.symbol-header"))?);Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
    /// ⛽️ Quotes the original indexed page path and one symbol copy.
    pub fn access_demand(&self,index:usize,write:bool)->Result<(RetirementDemand,u64),ValueError>{
        if !self.ready(){return Err(invalid("vp8l.symbol-not-ready"))}let slots=self.slots.get().unwrap();let work=slots.get_source_work_demand(index).map_err(ValueError::from)?.checked_add(u64::from(write)).ok_or_else(||invalid("vp8l.symbol-work"))?;let depth=slots.next_get_depth_demand(index).map_err(ValueError::from)?;Ok((RetirementDemand{copy_bytes:size_of::<u16>(),depth,..Default::default()},work))
    }
    /// 🔎️ Borrows one initialized symbol after its original page path is funded.
    pub fn read(&self,index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(u16,RetainedCloneProgress)>,ValueError>{
        let (demand,work)=self.access_demand(index,false)?;let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_depth<demand.depth||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(None)}
        let value=self.slots.get().unwrap().get_source_step(index,work).result.map_err(ValueError::from)?.copied().ok_or_else(||invalid("vp8l.symbol-read"))?;Ok(Some((value,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
    }
    /// ✏️ Pays the exact indexed path before changing one initialized symbol.
    pub fn write(&mut self,index:usize,value:u16,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        let (demand,work)=self.access_demand(index,true)?;let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_depth<demand.depth||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(None)}
        let slot=self.slots.get_mut().unwrap().get_mut_source_step(index,work-1).result.map_err(ValueError::from)?.ok_or_else(||invalid("vp8l.symbol-write"))?;*slot=value;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
    pub fn cancel(&mut self){self.header=None;self.selected=None;self.closing=true}
    pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.slots.initialized(){return Ok(NativeOwnedStorage::<Slots>::move_demand())}if self.close_slots.is_some()||!self.close.is_empty(){return self.close.next_owner_demands::<Slots>(self.close_slots.is_some(),&None,body)}Ok(self.slots.release_demand())}
    pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("vp8l.symbol-close-intent").into()),work:0})}
        if self.slots.initialized(){let turn=self.slots.take_into(&mut self.close_slots,effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})}
        if !self.close.is_empty(){return self.close.step_granted(body,effect)}if self.close_slots.is_some(){let turn=self.close.begin_granted(&mut self.close_slots,effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})}
        let turn=self.slots.release(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
    }
    pub fn terminal_is_empty(&self)->bool{self.slots.terminal_is_empty()&&self.close_slots.is_none()&&self.close.is_empty()}
}
impl Drop for PagedSymbolTable{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged VP8L symbols require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.close_slots)}}}}

#[cfg(test)]
mod tests{
    use super::*;
    use semio_framework_value::{RetainedCloneGrant,retained_clone::AuthoringWallet};
    #[test]
    fn paged_symbol_storage_retirement(){
        let law:serde_json::Value=serde_json::from_str(include_str!("📋️symbols.json")).unwrap();let alphabet=law["alphabet"].as_u64().unwrap() as usize;let budget=law["work"].as_u64().unwrap();
        let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1_000_000,maximum_capacity_bytes:1_000_000,maximum_release_bytes:8192,maximum_depth:64,..Default::default()};let mut wallet=AuthoringWallet::new(grant,10_000_000);let (mut owner,_)=wallet.run(grant,8192,|effect|PagedSymbolTable::admit(alphabet,effect)).unwrap().unwrap().output.unwrap().unwrap();
        assert!(owner.initialization_demand().unwrap().1<=budget);let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..grant};let step=wallet.run(denied,budget,|effect|owner.initialize_step(effect)).unwrap().unwrap();step.output.unwrap();assert_eq!(owner.initialized(),0);
        let mut first_boundary=0;let mut moved=false;for _ in 0..10000{if owner.ready(){break}let (_,work)=owner.initialization_demand().unwrap();assert!(work<=budget);if owner.initialized()==2048&&owner.selected.is_some(){first_boundary+=1}if !moved&&owner.selected.is_some(){let before=owner.slots.address();owner=std::hint::black_box(owner);assert_eq!(owner.slots.address(),before);moved=true}let step=wallet.run(grant,budget,|effect|owner.initialize_step(effect)).unwrap().unwrap();assert!(step.performed<=budget as u128);step.output.unwrap();}assert!(owner.ready());assert!(first_boundary>=3&&moved);
        for pair in law["updates"].as_array().unwrap(){let index=pair[0].as_u64().unwrap() as usize;let value=pair[1].as_u64().unwrap() as u16;let step=wallet.run(grant,budget,|effect|owner.write(index,value,effect)).unwrap().unwrap();assert!(step.performed<=budget as u128);assert!(step.output.unwrap().is_some());let step=wallet.run(grant,budget,|effect|owner.read(index,effect)).unwrap().unwrap();assert!(step.performed<=budget as u128);assert_eq!(step.output.unwrap().unwrap().0,value);}
        owner.cancel();for _ in 0..10000{if owner.terminal_is_empty(){break}let step=wallet.run(grant,budget,|effect|owner.close_step(8192,effect)).unwrap().unwrap();assert!(step.performed<=budget as u128);match step.output{RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending{..}=>{}}}assert!(owner.terminal_is_empty());
        for cut in 0..10{let (mut abandoned,_)=wallet.run(grant,8192,|effect|PagedSymbolTable::admit(alphabet,effect)).unwrap().unwrap().output.unwrap().unwrap();for _ in 0..cut{let step=wallet.run(grant,budget,|effect|abandoned.initialize_step(effect)).unwrap().unwrap();assert!(step.performed<=budget as u128);step.output.unwrap();}let before=abandoned.initialized();let had_header=abandoned.header.is_some();let had_selection=abandoned.selected.is_some();let denied=wallet.run(grant,0,|effect|abandoned.initialize_step(effect)).unwrap().unwrap();denied.output.unwrap();assert_eq!(abandoned.initialized(),before);assert_eq!(abandoned.header.is_some(),had_header);assert_eq!(abandoned.selected.is_some(),had_selection);abandoned.cancel();for _ in 0..10000{if abandoned.terminal_is_empty(){break}let step=wallet.run(grant,budget,|effect|abandoned.close_step(8192,effect)).unwrap().unwrap();assert!(step.performed<=budget as u128);match step.output{RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending{..}=>{}}}assert!(abandoned.terminal_is_empty());}
    }
}
