//! 📦️ Two-pass original natural-file ingestion into a transactional host sink.
use super::{Input, NaturalPagedRead, NATURAL_READ_CHUNK, run, validate_source, paid, moved, copy_demand};
use semio_framework_hash::Hasher;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};

/// 🧾️ Host-confirmed address and exact original extent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NaturalBlobReceipt { pub blake3: [u8;32], pub length: u64 }

/// ⛽️ Identifies the host's next bounded action before any effect is submitted.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NaturalBlobAction { Begin, Append(usize), Commit, Close }

/// 🗄️ A host stages ordered bytes, verifies the same address, and publishes only on commit.
/// Every method must preserve the caller Source, charge its own effects and resume without replay.
pub trait NaturalBlobSink {
    fn demand(&self,action:NaturalBlobAction)->Result<(RetirementDemand,u64),ValueError>;
    fn begin(&mut self,expected:NaturalBlobReceipt,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;
    fn append(&mut self,offset:u64,bytes:&[u8],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;
    fn commit(&mut self,expected:NaturalBlobReceipt,cx:&mut StepContext<'_>)->Result<Option<NaturalBlobReceipt>,OriginalTurnFailure>;
    fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Stage { HashRead, HashBlock, HashFinish, Rewind, Begin, WriteRead, Write, Commit, Done }

/// 🪢️ Holds the authentic natural-file reader until its sink and source have closed.
pub struct NaturalBlobIngest<const N:usize> {
    binding:OriginalSourceBinding,
    reader:NaturalPagedRead<N>,
    hash:Hasher,
    expected:Option<NaturalBlobReceipt>,
    scratch:[u8;NATURAL_READ_CHUNK],
    used:usize,
    stage:Stage,
    sink_touched:bool,
    sink_closed:bool,
    failed:bool,
}

impl<const N:usize> NaturalBlobIngest<N> {
    const HASH_WORK:u64=32;
    /// 🌱️ Admits the already-owned source without copying its pages.
    pub fn admit(input:&mut Option<NaturalPagedRead<N>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("natural blob ingest output is occupied").into())}
        let reader=input.as_ref().ok_or_else(||ValueError::invariant("natural blob reader is absent"))?;reader.validate(cx)?;
        if reader.position()!=0{return Err(ValueError::invariant("natural blob reader is not at its beginning").into())}
        if reader.len()?>super::super::natural_source_gate::NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES as usize{return Err(ValueError::invariant("natural blob source exceeds its transport bound").into())}
        let binding=OriginalSourceBinding::borrow(cx);
        Ok(run(cx,|effect|{let demand=copy_demand::<(Option<NaturalPagedRead<N>>,Option<Self>)>();if !paid(effect,demand,1)?{return Ok((false,Default::default()))}*output=Some(Self{binding,reader:input.take().expect("funded original reader"),hash:Hasher::new(),expected:None,scratch:[0;NATURAL_READ_CHUNK],used:0,stage:Stage::HashRead,sink_touched:false,sink_closed:false,failed:false});Ok((true,moved(demand)))})?.unwrap_or(false))
    }
    fn state_demand() -> RetirementDemand {
        copy_demand::<(Stage, usize, Option<NaturalBlobReceipt>, bool, bool)>()
    }

    /// 📏️ Quotes the next funded source, hash or host action and its state transition.
    pub fn demand(&self,sink:&impl NaturalBlobSink)->Result<(RetirementDemand,u64),ValueError>{
        let(other,work)=match self.stage{
            Stage::HashBlock=>(copy_demand::<Hasher>(),Self::HASH_WORK),Stage::HashFinish=>(copy_demand::<NaturalBlobReceipt>(),Self::HASH_WORK),
            Stage::HashRead|Stage::WriteRead=>self.reader.demand(NATURAL_READ_CHUNK)?,Stage::Rewind=>(copy_demand::<usize>(),1),
            Stage::Begin=>sink.demand(NaturalBlobAction::Begin)?,Stage::Write=>sink.demand(NaturalBlobAction::Append(self.used))?,Stage::Commit=>sink.demand(NaturalBlobAction::Commit)?,Stage::Done=>(RetirementDemand::default(),0),
        };
        let header=Self::state_demand();
        Ok((RetirementDemand{copy_bytes:header.copy_bytes.checked_add(other.copy_bytes).ok_or_else(||ValueError::invariant("natural blob copy quote overflow"))?,capacity_bytes:other.capacity_bytes,release_bytes:other.release_bytes,depth:header.depth.max(other.depth)},work.checked_add(1).ok_or_else(||ValueError::invariant("natural blob work quote overflow"))?.max(2)))
    }
    fn pay_state(&self,sink:&impl NaturalBlobSink,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let(demand,work)=self.demand(sink)?;
        if cx.fuel_remaining()<work||cx.retained_grant().maximum_items<2||!cx.retained_work_can_enter(demand){return Ok(false)}
        Ok(run(cx,|effect|{let demand=Self::state_demand();if !paid(effect,demand,1)?{return Ok((false,Default::default()))}Ok((true,moved(demand)))})?.unwrap_or(false))
    }
    /// ⏩️ Scans the full source before requesting staged writes and a verified host commit.
    pub fn advance(&mut self,sink:&mut impl NaturalBlobSink,cx:&mut StepContext<'_>)->Result<Option<NaturalBlobReceipt>,OriginalTurnFailure>{
        validate_source(self.binding,cx)?;self.reader.validate(cx)?;
        if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
        if self.failed{return Err(ValueError::invariant("natural blob ingest is faulted").into())}
        if self.stage==Stage::Done{return Ok(self.expected)}
        if !self.pay_state(sink,cx)?{return Ok(None)}
        match self.stage {
            Stage::HashRead=>if let Some(count)=self.reader.advance(&mut self.scratch,cx)?{self.used=count;self.stage=if count==0{Stage::HashFinish}else{Stage::HashBlock}},
            Stage::HashBlock=>{let count=self.used;let advanced=run(cx,|effect|{let demand=copy_demand::<Hasher>();if !paid(effect,demand,Self::HASH_WORK)?{return Ok((false,Default::default()))}self.hash.update(&self.scratch[..count]);Ok((true,moved(demand)))})?.unwrap_or(false);if advanced{self.used=0;self.stage=Stage::HashRead}},
            Stage::HashFinish=>{let length=u64::try_from(self.reader.len()?).map_err(|_|ValueError::invariant("natural blob extent overflow"))?;let receipt=run(cx,|effect|{let demand=copy_demand::<NaturalBlobReceipt>();if !paid(effect,demand,Self::HASH_WORK)?{return Ok((None,Default::default()))}Ok((Some(NaturalBlobReceipt{blake3:*self.hash.finalize().as_bytes(),length}),moved(demand)))})?.flatten();if let Some(receipt)=receipt{self.expected=Some(receipt);self.stage=Stage::Rewind}},
            Stage::Rewind=>if self.reader.rewind(cx)?{self.stage=Stage::Begin},
            Stage::Begin=>{self.sink_touched=true;let expected=self.expected.ok_or_else(||ValueError::invariant("natural blob digest is absent"))?;if sink.begin(expected,cx)?{self.stage=Stage::WriteRead}},
            Stage::WriteRead=>if let Some(count)=self.reader.advance(&mut self.scratch,cx)?{self.used=count;self.stage=if count==0{Stage::Commit}else{Stage::Write}},
            Stage::Write=>{let offset=self.reader.position().checked_sub(self.used).ok_or_else(||ValueError::invariant("natural blob write cursor changed"))?;if sink.append(offset as u64,&self.scratch[..self.used],cx)?{self.used=0;self.stage=Stage::WriteRead}},
            Stage::Commit=>{let expected=self.expected.ok_or_else(||ValueError::invariant("natural blob digest is absent"))?;if let Some(receipt)=sink.commit(expected,cx)?{if receipt!=expected{self.failed=true;return Err(ValueError::invariant("natural blob host receipt changed address or extent").into())}self.stage=Stage::Done;return Ok(Some(receipt))}},
            Stage::Done=>unreachable!(),
        }
        Ok(None)
    }
    /// 🎁️ Closes any host staging and returns the same reader source even after cancellation.
    pub fn close(&mut self,sink:&mut impl NaturalBlobSink,output:&mut Option<Input<N>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        validate_source(self.binding,cx)?;
        if self.sink_touched&&!self.sink_closed{
            let(other,work)=sink.demand(NaturalBlobAction::Close)?;let header=copy_demand::<bool>();let demand=RetirementDemand{copy_bytes:header.copy_bytes.checked_add(other.copy_bytes).ok_or_else(||ValueError::invariant("natural blob close quote overflow"))?,capacity_bytes:other.capacity_bytes,release_bytes:other.release_bytes,depth:header.depth.max(other.depth)};
            if cx.retirement_should_yield()||cx.fuel_remaining()<work.saturating_add(1)||cx.retained_grant().maximum_items<2||!cx.retained_work_can_enter(demand){return Ok(false)}let grant=cx.retained_grant();
            let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{let demand=copy_demand::<bool>();if !paid(effect,demand,1)?{return Ok(false)}Ok(true)})?else{return Ok(false)};
            cx.consume_work(work);if !turn?{return Ok(false)}cx.consume_retained(moved(copy_demand::<bool>()))?;
            if !sink.close(cx)?{return Ok(false)}self.sink_closed=true;return Ok(false)
        }
        self.reader.return_source(output,cx)
    }
}

#[cfg(test)]
#[path="blob-ingest-test.rs"]
mod tests;
