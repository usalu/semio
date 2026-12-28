//! 🧮 Source-bound singleton reference evaluation and scalar cache custody.
use super::{DirectReferenceStep,DirectReferenceWork,NumericEvaluationStatus,NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,size_of};
use super::cache::{ArrayCacheRows,ScalarCacheRows};
use super::singleton::{SingletonCapture,SingletonDestination,SingletonStatus};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{workbook_source::WorkbookSource,workbook_epoch_owned::OwnedWorkbookEpoch};
enum EpochSource<'a,'b>{Borrowed(&'a WorkbookSource<'b>),Owned(&'a OwnedWorkbookEpoch)}

/// 🚦 Reports a bounded step, supported completion, or an unsupported shape.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SingletonCacheStep { Pending, Ready, NeedGeneral, Multiple }

/// 📦 Owns the exact source-bound evaluation, destination proof, and cache builder.
#[derive(Default)]
pub struct SingletonCacheWork {
    direct:DirectReferenceWork,
    answer:Option<NumericEvaluationStatus>,
    capture:Option<SingletonCapture>,
    destination:Option<SingletonDestination>,
    cache:Option<ScalarCacheRows>,
}
impl SingletonCacheWork {
    /// 📏 Quotes the next delegated source-bound operation.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.answer.is_none(){return self.direct.demand()}
        if self.capture.is_none(){return Ok(SingletonCapture::birth_demand())}
        if self.destination.is_none(){return match self.capture.as_ref().expect("capture checked").status(){SingletonStatus::Pending=>Ok(SingletonCapture::placement_demand()),SingletonStatus::Singleton=>Ok(SingletonCapture::issue_demand()),SingletonStatus::Multiple=>Ok(Default::default())}}
        match self.cache.as_ref(){None=>Ok(ScalarCacheRows::birth_demand()),Some(cache)=>cache.demand()}
    }
    /// ⏭️ Advances at most one existing paid child operation.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<SingletonCacheStep,OriginalTurnFailure>{
        self.advance_inner(read,generation,revision,owner,preview,None,output,cx)
    }
    /// 📆 Advances with a paid workbook epoch authenticated to the original read.
    pub fn advance_with_source(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,source:&WorkbookSource<'_>,output:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<SingletonCacheStep,OriginalTurnFailure>{
        self.advance_inner(read,generation,revision,owner,preview,Some(EpochSource::Borrowed(source)),output,cx)
    }
    /// 📆 Advances using movable workbook epoch custody from the same original read.
    pub fn advance_with_owned_epoch(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,source:&OwnedWorkbookEpoch,output:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<SingletonCacheStep,OriginalTurnFailure>{
        self.advance_inner(read,generation,revision,owner,preview,Some(EpochSource::Owned(source)),output,cx)
    }
    fn advance_inner(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,source:Option<EpochSource<'_,'_>>,output:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<SingletonCacheStep,OriginalTurnFailure>{
        match &source{Some(EpochSource::Borrowed(source)) if !source.matches_read(read,cx)?=>return Err(ValueError::invariant("singleton cache workbook source changed").into()),Some(EpochSource::Owned(source))=>{source.epoch(read,owner,cx)?;},_=>{}}
        if self.answer.is_none(){return Ok(match match source{Some(EpochSource::Borrowed(source))=>self.direct.advance_with_source(read,generation,revision,owner,preview,source,&mut self.answer,cx)?,Some(EpochSource::Owned(source))=>self.direct.advance_with_owned_epoch(read,generation,revision,owner,preview,source,&mut self.answer,cx)?,None=>self.direct.advance(read,generation,revision,owner,preview,&mut self.answer,cx)?}{DirectReferenceStep::NeedGeneral=>SingletonCacheStep::NeedGeneral,_=>SingletonCacheStep::Pending})}
        if self.capture.is_none(){SingletonCapture::receive(&self.direct,read,generation,revision,owner,preview,&mut self.capture,cx)?;return Ok(SingletonCacheStep::Pending)}
        if self.destination.is_none(){
            let capture=self.capture.as_mut().expect("capture checked");
            return match capture.status(){
                SingletonStatus::Pending=>{capture.capture(&self.direct,read,generation,revision,owner,preview,cx)?;Ok(SingletonCacheStep::Pending)},
                SingletonStatus::Singleton=>{capture.issue(&self.direct,read,generation,revision,owner,preview,&mut self.destination,cx)?;Ok(SingletonCacheStep::Pending)},
                SingletonStatus::Multiple=>Ok(SingletonCacheStep::Multiple),
            }
        }
        if !self.destination.as_ref().expect("destination checked").matches(read,generation,revision,owner,preview,cx){return Err(ValueError::invariant("singleton cache destination source changed").into())}
        if self.cache.is_none(){ScalarCacheRows::receive(&self.direct,read,generation,revision,owner,preview,&mut self.cache,cx)?;return Ok(SingletonCacheStep::Pending)}
        Ok(if self.cache.as_mut().expect("cache checked").advance(&self.direct,read,generation,revision,owner,preview,output,cx)?{SingletonCacheStep::Ready}else{SingletonCacheStep::Pending})
    }
    /// 📍 Returns the authenticated singleton destination.
    pub fn destination(&self)->Option<&SingletonDestination>{self.destination.as_ref()}
    /// 🔎 Borrows the evaluated reference for a source-authenticated destination selection.
    pub fn evaluated_reference(&self)->Option<&DirectReferenceWork>{self.answer.as_ref().map(|_|&self.direct)}
    /// 🔎 Reports an allocation retained by the unpublished cache builder.
    pub fn has_pending_cache_storage(&self)->bool{self.cache.as_ref().is_some_and(ScalarCacheRows::has_unpublished_storage)}
    /// 📏 Quotes the next reverse-order paid retirement.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if let Some(cache)=self.cache.as_ref(){return cache.close_demand()}
        if self.destination.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<SingletonDestination>>()+size_of::<bool>(),depth:1,..Default::default()})}
        if self.capture.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<SingletonCapture>>(),depth:1,..Default::default()})}
        self.direct.close_demand()
    }
    /// ♻️ Returns one owned child on its original retirement source.
    pub fn close(&mut self,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.cache.is_some(){ScalarCacheRows::close(&mut self.cache,read,cx)?;}
        else if self.destination.is_some(){SingletonDestination::close(&mut self.destination,read,cx)?;}
        else if self.capture.is_some(){SingletonCapture::close(&mut self.capture,read,cx)?;}
        else if !self.direct.is_empty(){self.direct.close_step(read,cx)?;}
        Ok(self.is_empty())
    }
    /// ✅ Reports that all source-bound children have retired.
    pub fn is_empty(&self)->bool{self.cache.is_none()&&self.destination.is_none()&&self.capture.is_none()&&self.direct.is_empty()}
}
