//! 📚️ Original-funded root deduplication in canonical visitor order.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError,ValueRefusalKind,PagedList,PagedListReservationFailure,PagedListReservationOutcome};
use std::mem::size_of;

/// 🪪️ A content root and its authenticated logical extent.
#[derive(Clone,Copy,Debug,Eq,PartialEq,semio_framework_value::RetireOwned)]
pub struct Root { pub digest:[u8;32],pub size:u64,pub pages:u32 }
/// 📚️ A bounded first-seen root list and its one-item comparison frontier.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct RootIndex { seen:PagedList<Root,{usize::MAX}>,pending:Option<Root>,scan:usize,sealed:bool }
impl RootIndex {
    pub fn len(&self)->usize{self.seen.len()}
    pub fn is_empty(&self)->bool{self.seen.is_empty()}
    pub fn is_pending(&self)->bool{self.pending.is_some()}
    pub fn is_sealed(&self)->bool{self.sealed}
    /// 🔒️ Freezes the exact first-seen roster before plan emission or page reads.
    pub fn seal(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if self.pending.is_some(){return Err(ValueError::invariant("archive root index has an unfinished source"))}if self.sealed{return Ok(Default::default())}let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<std::mem::size_of::<bool>()||!effect.performed(1)?{return Ok(Default::default())}self.sealed=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()})}
    /// 📖️ Borrows one first-seen root under the original bounded work authority.
    pub fn read(&self,index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Root,RetainedCloneProgress)>,ValueError>{
        if index>=self.seen.len(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"archive root rank is out of range"))}let bytes=size_of::<Root>();let grant=effect.grant();let work=self.seen.get_source_work_demand(index).map_err(ValueError::from)?.checked_add(1).ok_or_else(||ValueError::invariant("archive root lookup work overflow"))?;if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(work)?{return Ok(None)}let root=*self.seen.get_source_step(index,work).result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("archive root index lost its source"))?;Ok(Some((root,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    /// 📥️ Stages one validated root without allocating a new backing page.
    pub fn begin(&mut self,root:Root,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        if self.sealed||self.pending.is_some()||root.size>268435456||u64::from(root.pages)!=((root.size+65479)/65480).max(1){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid archive root frontier"))}
        let bytes=size_of::<Option<Root>>()+size_of::<usize>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(1)?{return Ok(Default::default())}
        self.pending=Some(root);self.scan=0;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})
    }
    /// 🔎️ Compares one retained root or admits one reserved source; true means first occurrence.
    pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,Option<bool>),ValueError>{
        let Some(root)=self.pending else{return Err(ValueError::invariant("archive root index has no pending source"))};let grant=effect.grant();
        if self.scan<self.seen.len(){
            let each=size_of::<Root>()+size_of::<usize>();let overhead=size_of::<Option<Root>>();let limit=(self.seen.len()-self.scan).min(128).min(grant.maximum_copy_bytes.saturating_sub(overhead)/each);if grant.maximum_items==0||grant.maximum_depth==0||limit==0{return Ok((Default::default(),None))}
            let available=effect.remaining_work_units()?;let mut count=0;let mut work=0u64;while count<limit{let next=self.seen.get_source_work_demand(self.scan+count).map_err(ValueError::from)?.checked_add(64).ok_or_else(||ValueError::invariant("archive root comparison work overflow"))?;let Some(total)=work.checked_add(next)else{return Err(ValueError::invariant("archive root comparison work overflow"))};if total>available{break}work=total;count+=1}if count==0||!effect.performed(work)?{return Ok((Default::default(),None))}
            for done in 1..=count{let previous=self.seen.get_source_step(self.scan,work).result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("archive root index lost its source"))?;self.scan+=1;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:each*done+overhead,..Default::default()};if previous.digest==root.digest{if *previous!=root{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"archive root extent changed").with_retained_progress(progress))}self.pending=None;return Ok((progress,Some(false)))}}
            return Ok((RetainedCloneProgress{copied_items:1,copied_bytes:each*count+overhead,..Default::default()},None))
        }
        if self.seen.len()>=1024{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"archive root count exceeds its bound"))}
        if !self.seen.has_reserved_slot(){return match self.seen.reserve_capacity_one_funded(1024,effect).result{Ok(PagedListReservationOutcome::Ready(progress))=>Ok((progress,None)),Ok(PagedListReservationOutcome::Denied)=>Ok((Default::default(),None)),Err(PagedListReservationFailure::Work(error))=>Err(error),Err(PagedListReservationFailure::Allocation{error,..})=>Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0),retained_capacity_bytes:error.allocated_bytes,..Default::default()}))}}
        let demand=self.seen.push_reserved_source_demand().map_err(ValueError::from)?;let work=self.seen.push_reserved_source_work_demand().map_err(ValueError::from)?;let bytes=demand.copy_bytes+size_of::<Option<Root>>();if grant.maximum_items==0||grant.maximum_depth<demand.depth||grant.maximum_copy_bytes<bytes||!effect.performed(work)?{return Ok((Default::default(),None))}self.seen.push_reserved(root).map_err(|_|ValueError::invariant("archive root reserved slot disappeared"))?;self.pending=None;Ok((RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},Some(true)))
    }
}
