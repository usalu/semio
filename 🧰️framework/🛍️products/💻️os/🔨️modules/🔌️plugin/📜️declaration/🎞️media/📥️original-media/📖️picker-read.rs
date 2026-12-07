//! 📖️ A bounded read of the original picker source under its current document loan.
use super::{OriginalGuestMediaInput, OriginalMediaLoan, OriginalSourceBinding, OriginalTurnFailure, StepContext, ValueError, run, validate_source};
use super::super::{command_owner::{copy_demand, moved, paid}, natural_source::NATURAL_READ_CHUNK};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand};

fn work(first:usize,page:usize,document:usize)->Result<u64,ValueError>{if document>1024{return Err(ValueError::invariant("picker document identity exceeds its bound"))}first.checked_add(page).and_then(|v|v.checked_mul(2)).and_then(|v|v.checked_add(document)).and_then(|v|v.checked_add(40)).and_then(|v|u64::try_from(v).ok()).ok_or_else(||ValueError::invariant("picker source work overflow"))}

/// 🪢️ Remembers only a stable input identity and cursor; the original picker keeps its pages.
pub struct PickerPagedRead { binding:OriginalSourceBinding, owner:usize, first:Option<usize>, extent:usize, offset:usize, failed:bool }

impl PickerPagedRead {
    /// 🌱️ Binds a live picker and its exact original first page before any data is copied.
    pub fn admit<T,const N:usize>(input:&mut OriginalGuestMediaInput<T,N>,current:OriginalMediaLoan<'_>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if output.is_some(){return Err(ValueError::invariant("picker read output is occupied").into())}
        if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
        let binding=input.source;validate_source(binding,cx)?;let owner=input as *const _ as usize;
        let source=input.input.bytes.original().ok_or_else(||ValueError::invariant("picker original source is closing"))?;
        let extent=source.len();let depth=source.retained_bytes().next_get_depth_demand(0).map_err(ValueError::from)?;
        let work=work(depth,0,input.loan().document_id.len().max(current.document_id.len()))?;
        Ok(run(cx,|effect|{let demand=RetirementDemand{depth:depth.max(1),..copy_demand::<Option<Self>>()};if !paid(effect,demand,work)?{return Ok((false,Default::default()))}if input.cancelled||!input.input.admits_origin(current){return Err(ValueError::invariant("picker original document revision changed"))}let first=source.retained_bytes().contiguous_at(0).map(|part|part.as_ptr() as usize);*output=Some(Self{binding,owner,first,extent,offset:0,failed:false});Ok((true,moved(demand)))})?.unwrap_or(false))
    }
    /// 📍️ Returns the accepted source frontier.
    pub fn position(&self)->usize{self.offset}
    /// 📏️ Quotes both identity and data paths before an original page is read.
    pub fn demand<T,const N:usize>(&self,input:&mut OriginalGuestMediaInput<T,N>,current:OriginalMediaLoan<'_>,maximum:usize,cx:&StepContext<'_>)->Result<Option<(RetirementDemand,u64)>,OriginalTurnFailure>{
        if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
        if self.failed{return Err(ValueError::invariant("picker original read is faulted").into())}
        validate_source(self.binding,cx)?;if input as *const _ as usize!=self.owner||!input.source.matches(cx){return Err(ValueError::invariant("picker read owner changed").into())}
        let source=input.input.bytes.original().ok_or_else(||ValueError::invariant("picker original source is closing"))?;if source.len()!=self.extent{return Err(ValueError::invariant("picker source extent changed").into())}
        let count=self.extent.saturating_sub(self.offset).min(maximum).min(NATURAL_READ_CHUNK);
        let first=source.retained_bytes().next_get_depth_demand(0).map_err(ValueError::from)?;let page=source.retained_bytes().next_get_depth_demand(self.offset).map_err(ValueError::from)?;
        let work=work(first,page,input.loan().document_id.len().max(current.document_id.len()))?;
        Ok(Some((RetirementDemand{copy_bytes:2*size_of::<usize>()+2*size_of::<bool>()+count,depth:first.max(page).max(1),..Default::default()},work)))
    }
    /// ⏩️ Copies one bounded fragment only while the same picker revision is live.
    pub fn advance<T,const N:usize>(&mut self,input:&mut OriginalGuestMediaInput<T,N>,current:OriginalMediaLoan<'_>,output:&mut[u8],cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
        let Some((demand,work))=self.demand(input,current,output.len(),cx)? else{return Ok(None)};
        if self.offset!=self.extent&&output.is_empty(){return Err(ValueError::invariant("picker read output is empty").into())}
        let source=input.input.bytes.original().ok_or_else(||ValueError::invariant("picker original source is closing"))?;
        Ok(run(cx,|effect|{if !paid(effect,demand,work)?{return Ok((None,Default::default()))}if input.cancelled||!input.input.admits_origin(current){self.failed=true;return Err(ValueError::invariant("picker original document revision changed").with_retained_progress(moved(demand)))}let first=source.retained_bytes().contiguous_at(0).map(|part|part.as_ptr() as usize);if first!=self.first{self.failed=true;return Err(ValueError::invariant("picker original backing changed").with_retained_progress(moved(demand)))}if self.offset==self.extent{return Ok((Some(0),moved(demand)))}let leaf=source.retained_bytes().contiguous_at(self.offset).ok_or_else(||ValueError::invariant("picker original page is absent"))?;let count=leaf.len().min(output.len()).min(NATURAL_READ_CHUNK);if count==0{return Err(ValueError::invariant("picker original page is empty"))}output[..count].copy_from_slice(&leaf[..count]);self.offset+=count;Ok((Some(count),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?.flatten())
    }
    /// ⏪️ Restarts the same live original source for a second verified pass.
    pub fn rewind<T,const N:usize>(&mut self,input:&mut OriginalGuestMediaInput<T,N>,current:OriginalMediaLoan<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some((demand,work))=self.demand(input,current,0,cx)? else{return Ok(false)};
        let source=input.input.bytes.original().ok_or_else(||ValueError::invariant("picker original source is closing"))?;
        Ok(run(cx,|effect|{if !paid(effect,demand,work)?{return Ok((false,Default::default()))}if input.cancelled||!input.input.admits_origin(current){self.failed=true;return Err(ValueError::invariant("picker original document revision changed").with_retained_progress(moved(demand)))}if source.retained_bytes().contiguous_at(0).map(|part|part.as_ptr() as usize)!=self.first{self.failed=true;return Err(ValueError::invariant("picker original backing changed").with_retained_progress(moved(demand)))}self.offset=0;Ok((true,moved(demand)))})?.unwrap_or(false))
    }
}

#[cfg(test)]
#[path="picker-read-test.rs"]
mod tests;
