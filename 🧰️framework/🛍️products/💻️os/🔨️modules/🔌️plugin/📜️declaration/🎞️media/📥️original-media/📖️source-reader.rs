//! 📖️ Funded immutable reads of the actual retained natural-file page tree.
use super::{Input, run, validate_source, paid, moved, copy_demand};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};

/// 📏️ One source turn copies no more than this many original bytes.
pub const NATURAL_READ_CHUNK: usize = 256;

/// 🪢️ Holds the exact natural-file owner until it is returned for decoding or retirement.
pub struct NaturalPagedRead<const N: usize> {
    binding: OriginalSourceBinding,
    source: Option<Input<N>>,
    offset: usize,
}

impl<const N: usize> NaturalPagedRead<N> {
    /// 🌱️ Transfers the untouched owner only after its original Source pays the move.
    pub fn admit(input:&mut Option<Input<N>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("natural reader output is occupied").into())}
        if input.as_ref().and_then(|owner|owner.original()).is_none(){return Err(ValueError::invariant("natural reader original source is absent").into())}
        let binding=OriginalSourceBinding::borrow(cx);
        Ok(run(cx,|effect|{let demand=copy_demand::<(Option<Input<N>>,Option<Self>)>();if !paid(effect,demand,1)?{return Ok((false,Default::default()))}*output=Some(Self{binding,source:input.take(),offset:0});Ok((true,moved(demand)))})?.unwrap_or(false))
    }
    /// 📍️ Returns the accepted source frontier.
    pub fn position(&self)->usize{self.offset}
    /// 📏️ Returns the unchanged source extent.
    pub fn len(&self)->Result<usize,ValueError>{Ok(self.source.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("natural reader source is absent"))?.len())}
    /// 🫙️ Reports whether the original source has no bytes.
    pub fn is_empty(&self)->Result<bool,ValueError>{Ok(self.len()?==0)}
    /// 🛂️ Checks the original reader's authority before another owner receives it.
    pub fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{validate_source(self.binding,cx)}
    /// ⏪️ Restarts the same original source only after its cursor move is funded.
    pub fn rewind(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        validate_source(self.binding,cx)?;
        self.len()?;
        Ok(run(cx,|effect|{let demand=copy_demand::<usize>();if !paid(effect,demand,1)?{return Ok((false,Default::default()))}self.offset=0;Ok((true,moved(demand)))})?.unwrap_or(false))
    }
    /// 📏️ Quotes the tree depth, one bounded leaf copy, and its actual original Work units.
    pub fn demand(&self,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{
        let source=self.source.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("natural reader source is absent"))?;
        let count=source.len().saturating_sub(self.offset).min(maximum).min(NATURAL_READ_CHUNK);
        if count==0{return Ok((RetirementDemand::default(),0))}
        let depth=source.retained_bytes().next_get_depth_demand(self.offset).map_err(ValueError::from)?;
        let work=u64::try_from(depth).map_err(|_|ValueError::invariant("natural reader depth overflow"))?.checked_mul(2).and_then(|value|value.checked_add(3)).ok_or_else(||ValueError::invariant("natural reader work overflow"))?;
        Ok((RetirementDemand{copy_bytes:2*size_of::<usize>()+count,depth:depth.max(1),..Default::default()},work))
    }
    /// ⏩️ Copies one leaf fragment; insufficient Work, grant or cancellation changes nothing.
    pub fn advance(&mut self,output:&mut[u8],cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
        validate_source(self.binding,cx)?;
        if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
        let source=self.source.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("natural reader source is absent"))?;
        if self.offset==source.len(){return Ok(Some(0))}
        if output.is_empty(){return Err(ValueError::invariant("natural reader output is empty").into())}
        let(demand,work)=self.demand(output.len())?;
        Ok(run(cx,|effect|{
            if !paid(effect,demand,work)?{return Ok((None,Default::default()))}
            let source=self.source.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("natural reader source is absent"))?;
            let leaf=source.retained_bytes().contiguous_at(self.offset).ok_or_else(||ValueError::invariant("natural reader page is absent"))?;
            let count=leaf.len().min(output.len()).min(NATURAL_READ_CHUNK);
            if count==0{return Err(ValueError::invariant("natural reader page is empty"))}
            output[..count].copy_from_slice(&leaf[..count]);self.offset+=count;
            Ok((Some(count),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })?.flatten())
    }
    /// 🎁️ Returns the same source, including after cancellation, for its normal decoder or close.
    pub fn return_source(&mut self,output:&mut Option<Input<N>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        validate_source(self.binding,cx)?;
        if output.is_some(){return Err(ValueError::invariant("natural reader return is occupied").into())}
        if self.source.is_none(){return Ok(true)}
        if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(false)}
        let demand=copy_demand::<(Option<Input<N>>,Option<Input<N>>)>() ;let grant=cx.retained_grant();
        let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{if !paid(effect,demand,1)?{return Ok(false)}*output=self.source.take();Ok(true)})?else{return Ok(false)};
        cx.consume_work(work);if turn?{cx.consume_retained(moved(demand))?;return Ok(true)}Ok(false)
    }
}

#[cfg(test)]
#[path="source-reader-test.rs"]
mod tests;
