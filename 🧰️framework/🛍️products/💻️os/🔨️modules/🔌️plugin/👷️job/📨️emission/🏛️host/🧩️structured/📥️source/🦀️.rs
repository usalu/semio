//! 📥️ Original retained structured contribution source.
use super::{StructuredCatalogValidation,invalid};
use semio_plugin_decl_emission::OriginalContributionProjection;
use semio_framework_job::{OriginalConstructionAdmission,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_plugin_job_receiving::original_steps::{adopted,built,built_with,construction,fixed,receipt,retired,retired_poll,unbuilt};
use semio_framework_value::{DslValue,ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneProgress,RetainedCloneStep,retained_clone::{NativeAllocationIdentity,RetainedCloneClose}};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_pack_json::JsonBorrowedWriteCursor;
use semio_framework_value::{SharedUtf8,NativeEncodeControl,NativeEncodeContinuation};

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct CatalogOwners{
    path:Vec<usize>,
    writers:Vec<JsonBorrowedWriteCursor>,
    encoding:Option<NativeEncodeContinuation>,
    text:Option<String>,
    pending:Option<SharedUtf8>,
    entries:Option<Vec<SharedUtf8>>,
}


macro_rules! staged {
    ($owner:ident,$cx:ident,$admission:expr,$demand:expr,$construct:expr) => {{
        let mut marker=$owner.marker.take();
        let result=built($cx,$admission,&mut marker,construction($demand),$construct);
        if matches!(&result,Ok(true)) { marker=None; }
        $owner.marker_demand=if marker.is_some(){Some($demand)}else{None};
        $owner.marker=marker;
        result
    }};
}

/// 🧳️ Holds the accepted argument owner until its paid retirement.
pub struct StructuredContributionSource{
    binding:OriginalSourceBinding,decoder:(NativeAllocationIdentity,u64),args:ManuallyDrop<Option<DslValue>>,
    policy:OriginalContributionProjection,maximum_entry_bytes:usize,maximum_total_bytes:usize,maximum_output_bytes:usize,
    validation:StructuredCatalogValidation,construction:OriginalConstructionAdmission,retirement:RetainedCloneClose,
    catalog:ManuallyDrop<Option<CatalogOwners>>,catalog_retirement:RetainedCloneClose,
    cursor:usize,active:Option<usize>,output_bytes:usize,catalog_ready:bool,catalog_initialized:bool,writers_initialized:bool,marker:Option<()>,marker_demand:Option<RetirementDemand>,
    body:usize,ready:bool,closing:bool,
}
impl StructuredContributionSource{
    /// 🎟️ Moves the original arguments into the source under the caller and decoder identity.
    pub fn admit(policy:OriginalContributionProjection,maximum_entry_bytes:usize,maximum_total_bytes:usize,maximum_output_bytes:usize,args:&mut Option<DslValue>,cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{
        if maximum_entry_bytes==0||maximum_total_bytes==0||maximum_output_bytes<2||policy.deduplicate_modules||!policy.excluded_module_ids.is_empty(){return Err(invalid().into())}
        let demand=RetirementDemand{capacity_bytes:size_of::<Self>(),..fixed::<(Self,Option<DslValue>,Option<DslValue>)>()};
        let binding=OriginalSourceBinding::borrow(cx);let body=cx.retained_grant().maximum_copy_bytes;
        let settled=built_with(cx,admission,output,construction(demand),|control|Ok((Box::new(Self{
            binding,decoder:(control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(invalid)?),
            args:ManuallyDrop::new(args.take()),policy,maximum_entry_bytes,maximum_total_bytes,maximum_output_bytes,
            validation:Default::default(),construction:Default::default(),retirement:Default::default(),
            catalog:ManuallyDrop::new(Some(CatalogOwners{path:Vec::new(),writers:Vec::new(),encoding:None,text:None,pending:None,entries:None})),catalog_retirement:Default::default(),
            cursor:0,active:None,output_bytes:0,catalog_ready:false,catalog_initialized:false,writers_initialized:false,marker:None,marker_demand:None,body,ready:false,closing:false,
        }),receipt(demand))))?;
        Ok(adopted(settled,admission,output,|owner|&mut owner.construction))
    }
    fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
        if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid().into())}Ok(())
    }
    fn settle_marker(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(demand)=self.marker_demand else{return Ok(true)};
        let mut admission=std::mem::take(&mut self.construction);
        let mut marker=self.marker.take();
        let result=built(cx,&mut admission,&mut marker,construction(demand),||Err(invalid()));
        self.construction=admission;
        let settled=matches!(&result,Ok(true));
        self.marker=if settled{None}else{marker};
        if settled{self.marker_demand=None}
        result
    }
    /// 👁️ Lends the original argument while it remains under source custody.
    pub fn args(&self)->Option<&DslValue>{self.args.as_ref()}
    /// ⏳️ Validates one bounded source step; cancellation never produces an output.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;if self.closing{return Err(invalid().into())}if !self.settle_marker(cx)?{return Ok(false)}if self.ready{return Ok(true)}
        if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"structured contribution source was cancelled").into())}
        if cx.should_yield(){return Ok(false)}
        let path=&self.catalog.as_ref().ok_or_else(invalid)?.path;
        if self.validation.needs_path_capacity(path){
            let next=path.len().checked_add(1).ok_or_else(invalid)?;
            let capacity=next.checked_mul(size_of::<usize>()).ok_or_else(invalid)?;
            let released=path.capacity().checked_mul(size_of::<usize>()).ok_or_else(invalid)?;
            let demand=RetirementDemand{copy_bytes:capacity,capacity_bytes:capacity,release_bytes:released,depth:1,..Default::default()};
            let mut admission=std::mem::take(&mut self.construction);
            let result=staged!(self,cx,&mut admission,demand,||{
                let path=&mut self.catalog.as_mut().ok_or_else(invalid)?.path;
                let mut next=Vec::new();next.try_reserve_exact(path.len()+1).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"structured source path allocation refused"))?;
                next.extend_from_slice(path);*path=next;Ok(((),receipt(demand)))
            });
            self.construction=admission;result?;return Ok(false)
        }
        let demand=fixed::<Self>();let mut admission=std::mem::take(&mut self.construction);
        let result=staged!(self,cx,&mut admission,demand,||{
            let entries=self.args.as_ref().and_then(|args|args.get("entries")).ok_or_else(invalid)?;
            self.ready=self.validation.step(entries,self.policy,self.maximum_entry_bytes,self.maximum_total_bytes,&mut self.catalog.as_mut().ok_or_else(invalid)?.path)?;
            Ok(((),receipt(demand)))
        });
        self.construction=admission;if !result?{return Ok(false)}Ok(self.ready)
    }
    /// 👁️ Lends the validated original array while this owner remains live.
    pub fn entries(&self)->Option<&[DslValue]>{
        if !self.ready||self.closing{return None}
        match self.args.as_ref()?.get("entries")?{DslValue::Array(values)=>Some(values),_=>None}
    }
    /// ✅️ Lends only an addressed entry from the validated original array.
    pub fn selected_entry(&self,index:usize)->Option<&DslValue>{
        let entry=self.entries()?.get(index)?;
        super::addressed_structured(entry,self.policy).then_some(entry)
    }
    /// 📏️ The selected UTF-8 string bytes validated so far.
    pub fn selected_string_bytes(&self)->usize{self.validation.string_bytes()}
    fn initialize_catalog(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.catalog_initialized{return Ok(true)}
        let count=self.validation.selected();
        let writers=!self.writers_initialized;
        let item=if writers{size_of::<JsonBorrowedWriteCursor>()}else{size_of::<SharedUtf8>()};
        let capacity=count.checked_mul(item).ok_or_else(invalid)?;
        let d=RetirementDemand{capacity_bytes:capacity,..fixed::<CatalogOwners>()};let mut admission=std::mem::take(&mut self.construction);
        let result=staged!(self,cx,&mut admission,d,||{
            let owner=self.catalog.as_mut().ok_or_else(invalid)?;
            if writers{let mut items=Vec::new();items.try_reserve_exact(count).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"structured writer directory allocation refused"))?;owner.writers=items;self.writers_initialized=true}
            else{let mut items=Vec::new();items.try_reserve_exact(count).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"structured catalog allocation refused"))?;owner.entries=Some(items);self.catalog_initialized=true}
            Ok(((),receipt(d)))
        });
        self.construction=admission;if !result?{return Ok(false)}Ok(self.catalog_initialized)
    }
    /// 📤️ Advances the bounded JSON writer for one addressed original entry.
    pub fn advance_entry(&mut self,index:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;
        if self.closing||!self.ready||cx.is_cancelled(){return Err(invalid().into())}
        if !self.settle_marker(cx)?{return Ok(false)}
        if cx.should_yield(){return Ok(false)}
        if self.active!=Some(index)&&self.selected_entry(index).is_none(){return Err(invalid().into())}
        if !self.initialize_catalog(cx)?{return Ok(false)}
        if self.active.is_some_and(|active|active!=index){return Err(invalid().into())}
        if self.catalog.as_ref().and_then(|owner|owner.text.as_ref()).is_some(){return Ok(self.active==Some(index))}
        let mut admission=std::mem::take(&mut self.construction);
        let result=(||{
            if self.active.is_none(){
                let d=fixed::<JsonBorrowedWriteCursor>();
                staged!(self,cx,&mut admission,d,||{
                    let owner=self.catalog.as_mut().ok_or_else(invalid)?;
                    if owner.writers.len()==owner.writers.capacity(){return Err(invalid())}
                    let mut writer=JsonBorrowedWriteCursor::new();writer.set_output_ceiling(self.maximum_output_bytes);
                    owner.writers.push(writer);self.active=Some(index);Ok(((),receipt(d)))
                })?;
                return Ok(false)
            }
            let owner=self.catalog.as_ref().ok_or_else(invalid)?;
            let root=self.args.as_ref().and_then(|args|args.get("entries")).ok_or_else(invalid)?;
            let view=super::super::View{root,selected:&[],candidate:Some(index)};
            let d=owner.writers.last().ok_or_else(invalid)?.normal_step_demands(&view)?;
            if !super::super::funds(cx.retained_grant(),d){return Ok(false)}
            let grant=cx.retained_grant();let cancel=cx.borrowed_original_cancel_token()?;let clock=cx.clock_source();let deadline=cx.deadline_us();
            if !staged!(self,cx,&mut admission,d,||{
                let owner=self.catalog.as_mut().ok_or_else(invalid)?;
                let root=self.args.as_ref().and_then(|args|args.get("entries")).ok_or_else(invalid)?;
                let view=super::super::View{root,selected:&[],candidate:Some(index)};
                let mut accepted=|_|!cancel.is_cancelled_now()&&clock().is_some_and(|now|now<deadline);
                let mut control=match owner.encoding.take(){Some(saved)=>match NativeEncodeControl::resume(saved,&mut accepted){Ok(control)=>control,Err((error,saved))=>{owner.encoding=Some(saved);return Err(error)}},None=>NativeEncodeControl::new_retained(&mut accepted)};
                let writer=owner.writers.last_mut().ok_or_else(invalid)?;
                let result=writer.step(&view,1,&mut control,grant);let progress=writer.normal_step_progress();
                owner.encoding=Some(control.pause().map_err(|(error,_)|error)?);
                if let Some(text)=result.map_err(|error|error.with_retained_progress(progress))?{owner.text=Some(text)}
                Ok(((),progress))
            })?{return Ok(false)}
            Ok(self.catalog.as_ref().and_then(|owner|owner.text.as_ref()).is_some())
        })();
        self.construction=admission;result
    }
    /// 👁️ Lends the completed serialized entry without moving it.
    pub fn entry_text(&self)->Option<&str>{self.catalog.as_ref()?.text.as_deref()}
    /// 📊️ Counts the entries already retained in the output catalog.
    pub fn completed_entries(&self)->usize{self.catalog.as_ref().and_then(|owner|owner.entries.as_ref()).map_or(0,Vec::len)}
    /// 👁️ Lends the completed catalog.
    pub fn catalog_entries(&self)->Option<&[SharedUtf8]>{if !self.catalog_ready{return None}self.catalog.as_ref()?.entries.as_deref()}
    /// ⏳️ Builds one bounded piece of the original catalog per turn.
    pub fn advance_catalog(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;if self.closing||!self.ready||cx.is_cancelled(){return Err(invalid().into())}if !self.settle_marker(cx)?{return Ok(false)}if self.catalog_ready{return Ok(true)}if cx.should_yield(){return Ok(false)}
        if !self.initialize_catalog(cx)?{return Ok(false)}
        let length=self.entries().ok_or_else(invalid)?.len();
        if self.cursor==length||(self.active!=Some(self.cursor)&&self.selected_entry(self.cursor).is_none()){
            let d=fixed::<(usize,bool)>();let mut admission=std::mem::take(&mut self.construction);
            let result=staged!(self,cx,&mut admission,d,||{if self.cursor==length{self.catalog_ready=true}else{self.cursor+=1}Ok(((),receipt(d)))});
            self.construction=admission;if !result?{return Ok(false)}return Ok(self.catalog_ready)
        }
        if self.catalog.as_ref().and_then(|owner|owner.pending.as_ref()).is_none()&&!self.advance_entry(self.cursor,cx)?{return Ok(false)}
        let owner=self.catalog.as_ref().ok_or_else(invalid)?;
        if owner.pending.is_none(){
            let length=owner.text.as_ref().ok_or_else(invalid)?.len();
            if self.output_bytes.checked_add(length).is_none_or(|total|total>self.maximum_output_bytes){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"structured catalog exceeds its declared output extent").into())}
            let d=SharedUtf8::admission_demand();let grant=cx.retained_grant();let mut admission=std::mem::take(&mut self.construction);
            let owner=self.catalog.as_mut().ok_or_else(invalid)?;let mut output=owner.pending.take();
            let result=semio_framework_job::admit_original_construction_settled(cx,&mut admission,&mut output,construction(d),SharedUtf8::admission_work_demand(),|_,reported|{
                let Some(text)=owner.text.take()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}};
                let mut actual=None;let turn=SharedUtf8::admit(text,grant,&mut actual);*reported=actual;
                let result=match turn.result{Ok(result)=>Ok(result),Err((error,text))=>{owner.text=Some(text);Err(error)}};
                semio_framework_value::RetainedWorkOutcome{result,work:turn.work}
            });
            owner.pending=output;self.construction=admission;result?;return Ok(false)
        }
        if !self.construction.terminal_is_empty(){
            let mut admission=std::mem::take(&mut self.construction);
            let owner=self.catalog.as_mut().ok_or_else(invalid)?;let mut output=owner.pending.take();
            let result=semio_framework_job::admit_original_construction_settled(cx,&mut admission,&mut output,construction(SharedUtf8::admission_demand()),SharedUtf8::admission_work_demand(),|_,_|semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0});
            owner.pending=output;self.construction=admission;if !result?{return Ok(false)}
        }
        let d=fixed::<(SharedUtf8,Option<SharedUtf8>,usize)>();let mut admission=std::mem::take(&mut self.construction);
        let result=staged!(self,cx,&mut admission,d,||{let owner=self.catalog.as_mut().ok_or_else(invalid)?;let entry=owner.pending.take().ok_or_else(invalid)?;self.output_bytes=self.output_bytes.checked_add(entry.len()).ok_or_else(invalid)?;owner.entries.as_mut().ok_or_else(invalid)?.push(entry);self.cursor+=1;self.active=None;Ok(((),receipt(d)))});
        self.construction=admission;result?;Ok(false)
    }
    /// 📤️ Moves the completed original catalog into its caller-owned slot.
    pub fn take_catalog(&mut self,output:&mut Option<Vec<SharedUtf8>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;if !self.catalog_ready||self.closing{return Err(invalid().into())}if !self.settle_marker(cx)?{return Ok(false)}
        let d=fixed::<Option<Vec<SharedUtf8>>>();let mut admission=std::mem::take(&mut self.construction);
        let result=built(cx,&mut admission,output,construction(d),||{let entries=self.catalog.as_mut().and_then(|owner|owner.entries.take()).ok_or_else(invalid)?;Ok((entries,receipt(d)))});
        self.construction=admission;result
    }
    /// ♻️ Returns the next funded source-retirement demand.
    pub fn close_demands(&self)->Result<RetirementDemand,ValueError>{
        if !self.catalog_retirement.is_empty(){return self.catalog_retirement.demands(self.body)}
        if self.catalog.is_some(){return self.catalog_retirement.next_owner_demands::<CatalogOwners>(true,&None,self.body)}
        if !self.retirement.is_empty(){return self.retirement.demands(self.body)}
        if self.args.is_some(){return self.retirement.next_owner_demands::<DslValue>(true,&None,self.body)}
        if !self.construction.terminal_is_empty(){return Ok(self.construction.close_demand())}
        Ok(Default::default())
    }
    /// ♻️ Returns the original argument through paid retirement.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;self.closing=true;if self.terminal_is_empty(){return Ok(true)}
        if self.catalog.is_none()&&self.catalog_retirement.is_empty()&&self.args.is_none()&&self.retirement.is_empty(){return unbuilt(cx,&mut self.construction)}
        if !self.catalog_retirement.is_empty(){let demand=self.catalog_retirement.demands(self.body)?;retired_poll(cx,demand,|effect|self.catalog_retirement.step_granted(self.body,effect))?;return Ok(false)}
        if self.catalog.is_some(){let demand=self.catalog_retirement.next_owner_demands::<CatalogOwners>(true,&None,self.body)?;retired(cx,demand,|effect|Ok(self.catalog_retirement.begin_granted(&mut self.catalog,effect).result?.unwrap_or(RetainedCloneStep::Complete(RetainedCloneProgress::default()))))?;return Ok(false)}
        let demand=self.close_demands()?;
        if !self.retirement.is_empty(){retired_poll(cx,demand,|effect|self.retirement.step_granted(self.body,effect))?;return Ok(self.terminal_is_empty())}
        retired(cx,demand,|effect|Ok(self.retirement.begin_granted(&mut self.args,effect).result?.unwrap_or(RetainedCloneStep::Complete(RetainedCloneProgress::default()))))?;
        Ok(self.terminal_is_empty())
    }
    pub fn terminal_is_empty(&self)->bool{self.catalog.is_none()&&self.catalog_retirement.is_empty()&&self.args.is_none()&&self.retirement.is_empty()&&self.construction.terminal_is_empty()}
    pub fn release_demands()->RetirementDemand{RetirementDemand{release_bytes:size_of::<Self>(),..fixed::<Option<Box<Self>>>()}}
}
impl Drop for StructuredContributionSource{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"structured contribution source requires paid retirement")}}
