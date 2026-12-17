use semio_framework_value::{retained_clone::RetainedCloneClose,retirement::{RetireOwned,RetirementCursor,RetirementStep},OriginalRetirementFailure};
use semio_framework_value_control_contract::{OriginalEffectReply,OriginalEffectReplyComplete};
struct ListRetirement {source: PagedList<u8,{usize::MAX}>, output:PagedList<u8,{usize::MAX}>}
impl RetireOwned for UriData {
 type RetirementCursor=ListRetirement;
 fn retirement_seed(self)->Self::RetirementCursor{ListRetirement{source:self.source.bytes,output:self.output.bytes}}
 fn controlled_retirement_supported()->bool{true}
}
impl RetireOwned for PagedPngDataUri {
 type RetirementCursor=ListRetirement;
 fn retirement_seed(self)->Self::RetirementCursor{ListRetirement{source:PagedList::default(),output:self.bytes.bytes}}
 fn controlled_retirement_supported()->bool{true}
}
impl ListRetirement{
 fn selected(&self)->Option<&PagedList<u8,{usize::MAX}>>{if !self.source.terminal_is_empty(){Some(&self.source)}else if !self.output.terminal_is_empty(){Some(&self.output)}else{None}}
 fn selected_mut(&mut self)->Option<&mut PagedList<u8,{usize::MAX}>>{if !self.source.terminal_is_empty(){Some(&mut self.source)}else if !self.output.terminal_is_empty(){Some(&mut self.output)}else{None}}
}
impl RetirementCursor for ListRetirement{
 fn terminal_is_empty(&self)->bool{self.selected().is_none()}
 fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
 fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{let Some(list)=self.selected() else{return Ok(Default::default())};if !list.is_empty(){return list.plain_tail_discard_demand(usize::MAX,body).map(|d|d.physical).map_err(Into::into)}list.next_release_demand().map_err(Into::into)}
 fn close_into<'a>(&mut self,_body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetirementStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetirementStep,OriginalRetirementFailure>,ValueError>{
  if effect.invocation().is_none(){return Err(ValueError::invariant("adapter needs original producer invocation"))}
  let Some(list)=self.selected_mut() else{return Ok(reply.complete(Ok(RetirementStep::Complete(0))))};
  let step=if !list.is_empty(){let t=list.discard_plain_tail_page(effect);match t.result{Ok(p)if p!=Default::default()=>RetirementStep::Progress(p,t.work),Ok(_)=>RetirementStep::BudgetExhausted,Err(e)=>RetirementStep::Failure(e.into(),t.work)}}else{let t=list.release_empty_page(effect);match t.result{Ok(owned_byte_list::list::PagedListReleaseOutcome::Denied)=>RetirementStep::BudgetExhausted,Ok(owned_byte_list::list::PagedListReleaseOutcome::Ready(p))=>RetirementStep::Progress(RetainedCloneProgress{copied_items:usize::from(p.progressed),copied_bytes:p.placed_bytes,released_bytes:p.released_allocation_bytes,..Default::default()},t.work),Err(owned_byte_list::list::PagedListReleaseFailure::Work(e))=>RetirementStep::Failure(e.into(),t.work),Err(owned_byte_list::list::PagedListReleaseFailure::Release(e))=>RetirementStep::Failure(ValueError::from(e).into(),t.work)}};
  Ok(match step{RetirementStep::Failure(e,_)=>reply.complete(Err(e)),other=>reply.complete(Ok(other))})
 }
}
