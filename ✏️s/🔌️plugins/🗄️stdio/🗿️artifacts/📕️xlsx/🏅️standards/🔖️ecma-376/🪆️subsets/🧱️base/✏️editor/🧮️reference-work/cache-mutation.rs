//! 🧮 Bounded assembly of an authenticated array-cache mutation.
use super::{cache::ArrayCacheRows,cell_revision::CellRevisionOutput,NumericEvaluationStatus,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxCellValue,vocabulary::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor,revision::XmlNode}};
use semio_s_artifact_stdio_xlsx_base_calculation::NumericScalarFailure;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::parser::NumericValue;
use std::marker::PhantomData;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{XlsxMutation,cell_address::XlsxCellAddress,update_array_formula::UpdateArrayFormula};
use super::cell_owned_revision::{OwnedCellRevisionOutput,OwnedRevisionAuthority};

/// 📦 Retains the exact staged address and cache while their source proof is compared.
pub struct CacheMutationBuilder<'a>{
    source:usize,witness:usize,hash:u64,proof:PhantomData<&'a ()>,address:Option<XlsxCellAddress>,cache:Option<ArrayCacheRows>,
    name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,phase:u8,offset:usize,settled:bool,
}

/// 📦 Move-safe cache mutation custody bound to an owned post-insertion revision.
pub struct OwnedCacheMutationBuilder{authority:OwnedRevisionAuthority,inner:CacheMutationBuilder<'static>}
impl OwnedCacheMutationBuilder{
    /// 📏 Quotes movement of the authenticated fixed owner and cache inputs.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<XlsxCellAddress>>()+size_of::<Option<ArrayCacheRows>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Admits exact address and scalar cache from the owned revision.
    pub fn receive(proof:&OwnedCellRevisionOutput,address:&mut Option<XlsxCellAddress>,cache:&mut Option<ArrayCacheRows>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let (authority,witness,_,_,hash,_)=proof.mutation_details(cx)?;if witness.singleton_answer().is_none()||output.is_some()||address.is_none()||cache.is_none(){return Err(ValueError::invariant("owned scalar cache inputs absent").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mark=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let (current,witness,_,_,current_hash,_)=proof.mutation_details(cx).map_err(|e|e.with_retained_progress(mark))?;if !authority.same(&current)||hash!=current_hash||witness.singleton_answer().is_none(){return Err(ValueError::invariant("owned scalar cache source changed").with_retained_progress(mark))}*output=Some(Self{authority,inner:CacheMutationBuilder{source:0,witness:0,hash,proof:PhantomData,address:address.take(),cache:cache.take(),name:Default::default(),namespace:Default::default(),phase:0,offset:0,settled:false}});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.inner.settled=true}Ok(output.is_some())
    }
    /// 📏 Quotes one shared bounded comparison transition.
    pub fn demand()->RetirementDemand{CacheMutationBuilder::demand()}
    /// ✅ Reports completion of all authenticated comparisons.
    pub fn complete(&self)->bool{self.inner.complete()}
    /// 📤 Reports that both inputs have been transferred into a mutation.
    pub fn finished(&self)->bool{self.inner.settled&&self.inner.address.is_none()&&self.inner.cache.is_none()}
    fn check(&self,proof:&OwnedCellRevisionOutput,cx:&StepContext<'_>)->Result<(),ValueError>{let (authority,witness,_,_,hash,_)=proof.mutation_details(cx)?;if !self.authority.same(&authority)||hash!=self.inner.hash||witness.singleton_answer().is_none(){return Err(ValueError::invariant("owned scalar cache proof changed"))}Ok(())}
    /// ⏭️ Executes the same one-byte comparator used by the borrowed source.
    pub fn advance(&mut self,proof:&OwnedCellRevisionOutput,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.check(proof,cx)?;if !self.inner.settled{return Err(ValueError::invariant("owned cache receipt requires retirement").into())}if self.complete(){return Ok(true)}let demand=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.check(proof,cx).map_err(|e|e.with_retained_progress(progress))?;let (_,witness,worksheet,ancestors,hash,path)=proof.mutation_details(cx).map_err(|e|e.with_retained_progress(progress))?;let answer=witness.singleton_answer().ok_or_else(||ValueError::invariant("owned cache destination is not scalar").with_retained_progress(progress))?;self.inner.settled=false;self.inner.compare_step(answer,worksheet,ancestors,hash,path).map_err(|e|e.with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.inner.settled=true;Ok(self.complete())
    }
    /// 📏 Quotes transfer into the established typed cache mutation.
    pub fn finish_demand()->RetirementDemand{CacheMutationBuilder::finish_demand()}
    /// 📤 Transfers the exact proven address and values once.
    pub fn finish(&mut self,proof:&OwnedCellRevisionOutput,output:&mut Option<XlsxMutation>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.check(proof,cx)?;if !self.complete()||output.is_some(){return Err(ValueError::invariant("owned scalar cache is not ready").into())}let demand=Self::finish_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.check(proof,cx).map_err(|e|e.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))?;self.inner.settled=false;*output=Some(XlsxMutation::UpdateArrayFormula(UpdateArrayFormula{address:self.inner.address.take().expect("address checked"),formula:None,cache:self.inner.cache.take().expect("cache checked"),restore:None}));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.inner.settled=true;Ok(output.is_some())
    }
    /// 📉 Quotes stale-safe return of the original owned inputs.
    pub fn close_demand()->RetirementDemand{Self::birth_demand()}
    /// ♻️ Returns unconsumed inputs under the same original proof.
    pub fn close(output:&mut Option<Self>,proof:&OwnedCellRevisionOutput,address:&mut Option<XlsxCellAddress>,cache:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.authority.retirement(cx)?;if !value.authority.matches(proof.retirement_authority(cx)?)||address.is_some()||cache.is_some(){return Err(ValueError::invariant("owned scalar cache retirement changed").into())}let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mark=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let value=output.as_ref().expect("builder checked");value.authority.retirement(cx).map_err(|e|e.with_retained_progress(mark))?;if !value.authority.matches(proof.retirement_authority(cx).map_err(|e|e.with_retained_progress(mark))?){return Err(ValueError::invariant("owned scalar cache retirement changed").with_retained_progress(mark))}let mut value=output.take().expect("builder checked");*address=value.inner.address.take();*cache=value.inner.cache.take();drop(value);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}
impl Drop for CacheMutationBuilder<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.address.is_none()&&self.cache.is_none(),"array cache mutation needs paid handback")}}
impl<'a> CacheMutationBuilder<'a>{
    /// 📏 Quotes movement of the two owned original inputs into this builder.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<XlsxCellAddress>>()+size_of::<Option<ArrayCacheRows>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Takes the exact cache and staged successor address once the published staged cell proof authenticates.
    pub fn receive(proof:&CellRevisionOutput<'a>,address:&mut Option<XlsxCellAddress>,cache:&mut Option<ArrayCacheRows>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;identity(proof,cx)?;
        if output.is_some()||address.is_none()||cache.is_none(){return Err(ValueError::invariant("array cache mutation inputs absent").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let (source,witness,hash)=identity(proof,cx)?;
            *output=Some(Self{source,witness,hash,proof:PhantomData,address:address.take(),cache:cache.take(),name:Default::default(),namespace:Default::default(),phase:0,offset:0,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// 📏 Quotes one namespace, address, revision or cache comparison.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetQualifiedNameCursor>()+size_of::<WorksheetNamespaceCursor>()+size_of::<u8>()+size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ✅ Reports a fully compared, source-bound candidate.
    pub fn complete(&self)->bool{self.settled&&self.phase==9&&self.address.is_some()&&self.cache.is_some()}
    fn one(&mut self,proof:&CellRevisionOutput<'a>,cx:&StepContext<'_>)->Result<(),ValueError>{
        let (witness,worksheet,ancestors,hash,path)=proof.details(cx)?;
        if self.source!=std::ptr::from_ref(proof.input.proof) as usize||self.witness!=std::ptr::from_ref(witness) as usize{return Err(ValueError::invariant("array cache proof source changed"))}if hash!=self.hash{return Err(ValueError::invariant("array cache proof revision changed"))}
        self.compare_step(witness.answer,worksheet,ancestors,hash,path)
    }
    fn compare_step(&mut self,answer:NumericEvaluationStatus,worksheet:&semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxWorksheetAddress,ancestors:[&XmlNode;4],hash:u64,path:[usize;3])->Result<(),ValueError>{
        let address=self.address.as_ref().ok_or_else(||ValueError::invariant("array cache address moved"))?;
        let cache=self.cache.as_ref().ok_or_else(||ValueError::invariant("array cache rows moved"))?;
        let XmlNode::Element{name,..}=ancestors[3] else{return Err(ValueError::invariant("array cache cell changed"))};
        match self.phase{
            0=>{let (_,done)=self.name.advance(name,1);if done{self.phase=1}},
            1=>{let (prefix,local)=self.name.parts(name).ok_or_else(||ValueError::invariant("array cache name changed"))?;if local!="c"{return Err(ValueError::invariant("array cache target is not a cell"))}let (_,done)=self.namespace.advance(&ancestors,prefix,1);if done{self.phase=2}},
            2=>{let (prefix,_)=self.name.parts(name).ok_or_else(||ValueError::invariant("array cache name changed"))?;let actual=self.namespace.namespace(&ancestors).or_else(||prefix.is_empty().then_some("")).ok_or_else(||ValueError::invariant("array cache namespace is unbound"))?;compare_byte(actual.as_bytes(),address.namespace_uri.as_bytes(),&mut self.offset,&mut self.phase)?},
            3=>compare_byte(worksheet.namespace_uri.as_bytes(),address.namespace_uri.as_bytes(),&mut self.offset,&mut self.phase)?,
            4=>compare_byte(worksheet.part_path.as_bytes(),address.part_path.as_bytes(),&mut self.offset,&mut self.phase)?,
            5=>{if address.local_name!="c"{return Err(ValueError::invariant("array cache local name changed"))}self.phase=6},
            6=>{if address.node_path.len()!=3{return Err(ValueError::invariant("array cache path length changed"))}if self.offset==3{self.offset=0;self.phase=7}else{if address.node_path[self.offset]!=path[self.offset]{return Err(ValueError::invariant("array cache path changed"))}self.offset+=1}},
            7=>{if address.revision.len()!=16{return Err(ValueError::invariant("array cache revision length changed"))}if self.offset==16{self.offset=0;self.phase=8}else{let digit=((hash>>((15-self.offset)*4))&15) as usize;if address.revision.as_bytes()[self.offset]!=b"0123456789abcdef"[digit]{return Err(ValueError::invariant("array cache revision changed"))}self.offset+=1}},
            8=>match (answer,cache){
                (NumericEvaluationStatus::Failure(NumericScalarFailure::Unsupported|NumericScalarFailure::Unresolved),None)=>{self.phase=9},
                (NumericEvaluationStatus::Value(NumericValue::Number(n)),Some(rows)) if rows.len()==1&&matches!(&rows[0],XlsxCellValue::Number(value) if value.to_bits()==(if n==0.0{0.0}else{n}).to_bits())=>{self.phase=9},
                (NumericEvaluationStatus::Value(NumericValue::Boolean(b)),Some(rows)) if rows.len()==1&&matches!(&rows[0],XlsxCellValue::Boolean(value) if *value==b)=>{self.phase=9},
                (NumericEvaluationStatus::Value(NumericValue::Empty),Some(rows)) if rows.len()==1&&matches!(&rows[0],XlsxCellValue::Number(value) if value.to_bits()==0.0f64.to_bits())=>{self.phase=9},
                (NumericEvaluationStatus::Failure(NumericScalarFailure::Excel(expected)),Some(rows)) if rows.len()==1=>{let XlsxCellValue::Error(actual)=&rows[0] else{return Err(ValueError::invariant("array cache error type changed"))};compare_byte(expected.as_bytes(),actual.as_bytes(),&mut self.offset,&mut self.phase)?},
                _=>return Err(ValueError::invariant("array cache values changed")),
            },
            9=>{},
            _=>return Err(ValueError::invariant("array cache comparison state invalid")),
        }
        Ok(())
    }
    /// ⏭️ Compares at most one byte, index or fixed state transition.
    pub fn advance(&mut self,proof:&CellRevisionOutput<'a>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.settled{return Err(ValueError::invariant("array cache receipt requires retirement").into())}if identity(proof,cx)?!=(self.source,self.witness,self.hash){return Err(ValueError::invariant("array cache proof changed").into())};
        if self.complete(){return Ok(true)}let demand=Self::demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.one(proof,cx).map_err(|error|error.with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.settled=true;Ok(self.complete())
    }
    /// 📏 Quotes transfer into the existing update-array-formula mutation.
    pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<XlsxCellAddress>>()+size_of::<Option<ArrayCacheRows>>()+size_of::<Option<XlsxMutation>>()+size_of::<XlsxMutation>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 📤 Transfers the exact proven address and cache into the existing typed mutation.
    pub fn finish(&mut self,proof:&CellRevisionOutput<'a>,output:&mut Option<XlsxMutation>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if identity(proof,cx)?!=(self.source,self.witness,self.hash){return Err(ValueError::invariant("array cache proof changed").into())};
        if !self.complete()||self.address.is_none()||self.cache.is_none()||output.is_some(){return Err(ValueError::invariant("array cache mutation is not ready").into())}
        let demand=Self::finish_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}if identity(proof,cx)?!=(self.source,self.witness,self.hash){return Err(ValueError::invariant("array cache proof changed").into())};self.settled=false;
            *output=Some(XlsxMutation::UpdateArrayFormula(UpdateArrayFormula{address:self.address.take().expect("address checked"),formula:None,cache:self.cache.take().expect("cache checked"),restore:None}));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.settled=true;Ok(output.is_some())
    }
    /// 📏 Quotes original input handback and empty builder retirement.
    pub fn close_demand()->RetirementDemand{Self::birth_demand()}
    /// ♻️ Returns unchanged retained inputs on the exact original retirement source.
    pub fn close(output:&mut Option<Self>,proof:&CellRevisionOutput<'a>,address:&mut Option<XlsxCellAddress>,cache:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};proof.retirement_read(cx)?;if value.source!=std::ptr::from_ref(proof.input.proof) as usize{return Err(ValueError::invariant("array cache retirement source changed").into())}
        if address.is_some()||cache.is_some(){return Err(ValueError::invariant("array cache handback slots occupied").into())}
        let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let mut value=output.take().expect("builder checked");*address=value.address.take();*cache=value.cache.take();drop(value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}
fn identity(proof:&CellRevisionOutput<'_>,cx:&StepContext<'_>)->Result<(usize,usize,u64),ValueError>{
    let (witness,_,_,hash,_)=proof.details(cx)?;
    Ok((std::ptr::from_ref(proof.input.proof) as usize,std::ptr::from_ref(witness) as usize,hash))
}
fn compare_byte(left:&[u8],right:&[u8],offset:&mut usize,phase:&mut u8)->Result<(),ValueError>{
    if left.len()!=right.len(){return Err(ValueError::invariant("array cache field length changed"))}
    if *offset==left.len(){*offset=0;*phase+=1}else{if left[*offset]!=right[*offset]{return Err(ValueError::invariant("array cache field changed"))}*offset+=1}
    Ok(())
}
