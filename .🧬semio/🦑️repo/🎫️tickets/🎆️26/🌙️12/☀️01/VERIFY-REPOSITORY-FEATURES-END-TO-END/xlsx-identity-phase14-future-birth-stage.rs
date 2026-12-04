//! 🏗️ Storage-first paid construction of the owned worksheet revision.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use super::owned_driver::{WorksheetRevisionFuture,WorksheetRevisionOutput};
use std::{alloc::{alloc,dealloc,Layout},future::Future,mem::size_of,pin::Pin,ptr::NonNull};

/// 🚦 Keeps empty storage or a boxed candidate and its outstanding physical receipt.
pub struct FutureBirth<F> {
    vacant:Option<NonNull<F>>,
    output:Option<WorksheetRevisionFuture>,
    unsettled:Option<RetainedCloneProgress>,
}
impl<F> Drop for FutureBirth<F>{
    fn drop(&mut self){assert!(std::thread::panicking()||self.vacant.is_none()&&self.output.is_none()&&self.unsettled.is_none(),"worksheet future birth requires controlled retirement");}
}
impl<F> FutureBirth<F> where F:Future<Output=WorksheetRevisionOutput>+Send+'static {
    /// 🌱 Infers the concrete future type without calling the owner-consuming factory.
    pub fn for_factory<M:FnOnce()->F>(_:&M)->Self{Self{vacant:None,output:None,unsettled:None}}
    /// 📏 Quotes the empty allocation and its retained pointer slot.
    pub fn allocation_demand(&self)->Result<RetirementDemand,ValueError>{
        let size=size_of::<F>();
        if size==0{return Err(ValueError::invariant("zero-sized worksheet future is unsupported"));}
        Ok(RetirementDemand{copy_bytes:size_of::<Option<NonNull<F>>>()+2*size_of::<Option<usize>>(),capacity_bytes:size,depth:1,..Default::default()})
    }
    /// 📏 Quotes construction only after the stable allocation already exists.
    pub fn publication_demand(&self)->Result<RetirementDemand,ValueError>{
        let copy=2usize.checked_mul(size_of::<F>()).and_then(|n|n.checked_add(size_of::<Option<NonNull<F>>>())).and_then(|n|n.checked_add(size_of::<Option<WorksheetRevisionFuture>>())).ok_or_else(||ValueError::invariant("worksheet future copy quote overflow"))?;
        Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})
    }
    fn settle(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if let Some(receipt)=self.unsettled{cx.consume_retained(receipt)?;self.unsettled=None;return Ok(false);}Ok(true)
    }
    /// 🎟️ Allocates empty storage without touching the source, cursor or control owners.
    pub fn allocate(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.settle(cx)?{return Ok(self.vacant.is_some());}
        if self.vacant.is_some(){return Ok(true);}
        if self.output.is_some(){return Err(ValueError::invariant("worksheet future already published").into());}
        let demand=self.allocation_demand()?;
        if cx.is_cancelled()||cx.should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            if effect.actual().is_some(){return Err(ValueError::invariant("future allocation marker occupied"));}
            let layout=Layout::new::<F>();*effect.actual()=Some(0);
            let pointer=NonNull::new(unsafe{alloc(layout)}.cast::<F>()).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"worksheet future allocation failed"))?;
            *effect.actual()=Some(layout.size());self.vacant=Some(pointer);
            self.unsettled=Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()});
            Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        if !result?{return Ok(false);}self.settle(cx)?;Ok(true)
    }
    /// 📤 Calls the sealed owner-consuming factory only after publication is fully funded.
    pub fn publish<M:FnOnce()->F>(&mut self,cx:&mut StepContext<'_>,factory:M)->Result<bool,OriginalTurnFailure>{
        if !self.settle(cx)?{return Ok(self.output.is_some());}
        if self.output.is_some(){return Ok(true);}
        if self.vacant.is_none(){return Err(ValueError::invariant("worksheet future allocation missing").into());}
        let demand=self.publication_demand()?;
        if cx.is_cancelled()||cx.should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            let pointer=self.vacant.take().expect("funded vacant future");
            unsafe{pointer.as_ptr().write(factory());}
            let concrete=unsafe{Box::from_raw(pointer.as_ptr())};
            let erased:Box<dyn Future<Output=WorksheetRevisionOutput>+Send>=concrete;
            self.output=Some(unsafe{Pin::new_unchecked(erased)});
            self.unsettled=Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()});
            Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        if !result?{return Ok(false);}self.settle(cx)?;Ok(true)
    }
    /// ♻️ Returns only still-empty storage; original owners remain in their caller slots.
    pub fn close_vacant(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.settle(cx)?{return Ok(false);}
        if self.output.is_some(){return Err(ValueError::invariant("published worksheet future must run to close").into());}
        if self.vacant.is_none(){return Ok(true);}
        if !cx.original_retirement_active(){return Err(ValueError::invariant("vacant future close needs original retirement").into());}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<NonNull<F>>>(),release_bytes:size_of::<F>(),depth:1,..Default::default()};
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})?;
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            let pointer=self.vacant.take().expect("quoted vacant future");
            unsafe{dealloc(pointer.as_ptr().cast::<u8>(),Layout::new::<F>());}
            Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }
    /// 📦 Transfers the settled candidate and its exact allocation layout under a paid source turn.
    pub fn take_output(&mut self,cx:&mut StepContext<'_>,output:&mut Option<(WorksheetRevisionFuture,Layout)>)->Result<bool,OriginalTurnFailure>{
        if self.unsettled.is_some(){return Ok(false);}
        if output.is_some(){return Err(ValueError::invariant("worksheet future output occupied").into());}
        if self.output.is_none(){return Ok(false);}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<WorksheetRevisionFuture>>()+size_of::<Option<(WorksheetRevisionFuture,Layout)>>(),depth:1,..Default::default()};
        if !super::phase14_handoff::admit(cx,demand,false)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            *output=Some((self.output.take().expect("funded future output"),Layout::new::<F>()));Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }
}
