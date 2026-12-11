//! 🧮 Paid one-row cache construction for an authenticated scalar answer.
use super::{DirectReferenceWork,NumericEvaluationStatus,NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_framework_value::ValueRefusalKind;
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_calculation::NumericScalarFailure;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::parser::NumericValue;

/// 📦 Exact cache field carried by the existing UpdateArrayFormula mutation.
pub type ArrayCacheRows=Option<Vec<XlsxCellValue>>;
/// 🧮 Builds one scalar cache element; a caller must separately prove the destination has one cell.
pub struct ScalarCacheRows {
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,answer:NumericEvaluationStatus,
    rows:Option<Vec<XlsxCellValue>>,error:Option<String>,published:bool,settled:bool,closing:bool,
}
impl Drop for ScalarCacheRows{fn drop(&mut self){assert!(std::thread::panicking()||self.closing&&self.rows.is_none()&&self.error.is_none(),"scalar cache needs paid retirement")}}
impl ScalarCacheRows {
    /// 📏 Quotes the fixed source-bound cache owner.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds only a completed direct evaluation on its exact original source.
    pub fn receive(work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("scalar cache owner slot occupied").into())}
        let answer=work.authenticated_answer(read,generation,revision,owner,preview,cx)?;
        if answer==NumericEvaluationStatus::Progress{return Ok(false)}
        let lease=read.lease().ok_or_else(||ValueError::invariant("scalar cache lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work_units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if work.authenticated_answer(read,generation,revision,owner,preview,cx)?!=answer{return Err(ValueError::invariant("scalar cache answer changed"))}
            *output=Some(Self{binding,lease,snapshot,answer,rows:None,error:None,published:false,settled:false,closing:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:work_units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||self.closing||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||work.authenticated_answer(read,generation,revision,owner,preview,cx)?!=self.answer{return Err(ValueError::invariant("scalar cache source changed"))}Ok(())
    }
    fn literal(&self)->Option<&'static str>{if let NumericEvaluationStatus::Failure(NumericScalarFailure::Excel(error))=self.answer{Some(error)}else{None}}
    fn incomplete(&self)->bool{matches!(self.answer,NumericEvaluationStatus::Failure(NumericScalarFailure::Unsupported|NumericScalarFailure::Unresolved))}
    /// ✅ Reports a completed cache handoff.
    pub fn is_published(&self) -> bool { self.settled && self.published }
    /// 🔎 Reports an unpublished owned cache allocation for cancellation accounting.
    pub fn has_unpublished_storage(&self) -> bool { !self.published && (self.rows.is_some() || self.error.is_some()) }
    /// 📏 Quotes one actual allocation, byte transfer, row insertion or cache handoff.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if !self.settled||self.closing{return Err(ValueError::invariant("scalar cache requires retirement"))}
        if self.published{return Ok(Default::default())}
        if self.incomplete(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<ArrayCacheRows>>()+2*size_of::<bool>(),depth:1,..Default::default()})}
        if self.rows.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<XlsxCellValue>>>()+size_of::<bool>(),capacity_bytes:size_of::<XlsxCellValue>(),depth:1,..Default::default()})}
        if self.rows.as_ref().is_some_and(|rows|!rows.is_empty()){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<XlsxCellValue>>>()+size_of::<Option<ArrayCacheRows>>()+2*size_of::<bool>(),depth:1,..Default::default()})}
        if let Some(text)=self.literal(){
            if self.error.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<String>>()+size_of::<bool>(),capacity_bytes:text.len(),depth:1,..Default::default()})}
            if self.error.as_ref().expect("error checked").len()<text.len(){return Ok(RetirementDemand{copy_bytes:size_of::<String>()+1+size_of::<bool>(),depth:1,..Default::default()})}
        }
        if self.rows.as_ref().expect("rows checked").is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Vec<XlsxCellValue>>()+size_of::<XlsxCellValue>()+size_of::<Option<String>>()+size_of::<bool>(),depth:1,..Default::default()})}
        Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<XlsxCellValue>>>()+size_of::<Option<ArrayCacheRows>>()+2*size_of::<bool>(),depth:1,..Default::default()})
    }
    /// ⏭️ Constructs or returns one part of the actual mutation cache field.
    pub fn advance(&mut self,work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(work,read,generation,revision,owner,preview,cx)?;
        if self.published{return Ok(true)}if output.is_some(){return Err(ValueError::invariant("scalar cache output occupied").into())}
        let demand=self.demand()?;if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work_units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if work.authenticated_answer(read,generation,revision,owner,preview,cx)?!=self.answer{return Err(ValueError::invariant("scalar cache answer changed"))}
            self.settled=false;let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            if self.incomplete(){*output=Some(None);self.published=true}
            else if self.rows.is_none(){
                if effect.actual().is_some(){return Err(ValueError::invariant("scalar cache allocation marker occupied").with_retained_progress(progress))}
                *effect.actual()=Some(0);let mut rows=Vec::<XlsxCellValue>::new();let allocation=rows.try_reserve_exact(1);let actual=rows.capacity().checked_mul(size_of::<XlsxCellValue>()).ok_or_else(||ValueError::invariant("scalar cache allocation overflow").with_retained_progress(progress))?;
                *effect.actual()=Some(actual);progress.retained_capacity_bytes=actual;let failed=allocation.is_err()||actual>demand.capacity_bytes||rows.capacity()<1;if actual>0{self.rows=Some(rows)}
                if failed{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"scalar cache allocation refused").with_retained_progress(progress))}
            } else if self.rows.as_ref().is_some_and(|rows|!rows.is_empty()){*output=Some(self.rows.take());self.published=true}
            else if let Some(text)=self.literal().filter(|_|self.error.is_none()){
                if effect.actual().is_some(){return Err(ValueError::invariant("scalar error allocation marker occupied").with_retained_progress(progress))}
                *effect.actual()=Some(0);let mut error=String::new();let allocation=error.try_reserve_exact(text.len());let actual=error.capacity();*effect.actual()=Some(actual);progress.retained_capacity_bytes=actual;let failed=allocation.is_err()||actual>demand.capacity_bytes||actual<text.len();if actual>0{self.error=Some(error)}
                if failed{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"scalar error allocation refused").with_retained_progress(progress))}
            } else if let Some(text)=self.literal().filter(|text|self.error.as_ref().is_some_and(|error|error.len()<text.len())){
                let error=self.error.as_mut().expect("error checked");let byte=*text.as_bytes().get(error.len()).ok_or_else(||ValueError::invariant("scalar error text changed").with_retained_progress(progress))?;if !byte.is_ascii()||error.len()==error.capacity(){return Err(ValueError::invariant("scalar error storage changed").with_retained_progress(progress))}error.push(char::from(byte));
            } else if self.rows.as_ref().expect("rows checked").is_empty(){
                if self.rows.as_ref().expect("rows checked").capacity()==0{return Err(ValueError::invariant("scalar cache storage changed").with_retained_progress(progress))}
                let cell=match self.answer{
                    NumericEvaluationStatus::Value(NumericValue::Number(n))=>XlsxCellValue::Number(if n==0.0{0.0}else{n}),
                    NumericEvaluationStatus::Value(NumericValue::Boolean(b))=>XlsxCellValue::Boolean(b),
                    NumericEvaluationStatus::Value(NumericValue::Empty)=>XlsxCellValue::Number(0.0),
                    NumericEvaluationStatus::Failure(NumericScalarFailure::Excel(_))=>XlsxCellValue::Error(self.error.take().expect("error checked")),
                    _=>return Err(ValueError::invariant("scalar cache answer invalid").with_retained_progress(progress)),
                };self.rows.as_mut().expect("rows checked").push(cell)
            } else {return Err(ValueError::invariant("scalar cache state changed").with_retained_progress(progress))}
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:work_units})?;self.settled=true;Ok(self.published)
    }
    /// 📏 Quotes one cell, string, allocation or the empty owner return.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if !self.closing{return Ok(RetirementDemand{copy_bytes:2*size_of::<bool>(),depth:1,..Default::default()})}
        if self.error.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<String>>()+size_of::<bool>(),release_bytes:self.error.as_ref().expect("error checked").capacity(),depth:1,..Default::default()})}
        if let Some(rows)=self.rows.as_ref(){
            if !rows.is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Vec<XlsxCellValue>>()+size_of::<XlsxCellValue>()+size_of::<Option<String>>()+size_of::<bool>(),depth:1,..Default::default()})}
            return Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<XlsxCellValue>>>()+size_of::<bool>(),release_bytes:rows.capacity().checked_mul(size_of::<XlsxCellValue>()).ok_or_else(||ValueError::invariant("scalar cache release overflow"))?,depth:1,..Default::default()})
        }
        Ok(RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()})
    }
    /// ♻️ Returns one owned cell, string or backing under the original stale-safe source.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("scalar cache retirement source changed").into())}
        let demand=value.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work_units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let value=output.as_mut().expect("cache checked");value.settled=false;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()};
            if !value.closing{value.closing=true}
            else if value.error.is_some(){drop(value.error.take())}
            else if value.rows.as_ref().is_some_and(|rows|!rows.is_empty()){
                if let Some(XlsxCellValue::Error(error))=value.rows.as_mut().expect("rows checked").pop(){value.error=Some(error)}
            }else if value.rows.is_some(){drop(value.rows.take())}
            else{*output=None}
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:work_units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_none())
    }
}
