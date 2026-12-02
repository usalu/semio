//! 🏗️ Paid future allocation for an already prepared worksheet revision.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use super::owned_driver::{WorksheetRevisionFuture,WorksheetRevisionOutput};
use std::{alloc::{alloc,Layout},future::Future,mem::size_of,pin::Pin,ptr::NonNull};

/// 🚦 Keeps a concrete unboxed future or its boxed candidate and outstanding physical receipt.
pub struct FutureBirth<F> {
    input:Option<F>,
    output:Option<WorksheetRevisionFuture>,
    unsettled:Option<RetainedCloneProgress>,
}
impl<F> FutureBirth<F> where F:Future<Output=WorksheetRevisionOutput>+Send+'static {
    /// 🌱 Receives an already prepaid inline future; no allocation happens here.
    pub fn from_prepared(input:F)->Self{Self{input:Some(input),output:None,unsettled:None}}
    /// 📏 Quotes the concrete future allocation and all owner slot transfers.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        let size=size_of::<F>();
        if size==0{return Err(ValueError::invariant("zero-sized worksheet future is unsupported"));}
        let copy=size_of::<Option<F>>().checked_add(size).and_then(|n|n.checked_add(size_of::<Option<WorksheetRevisionFuture>>())).ok_or_else(||ValueError::invariant("worksheet future copy quote overflow"))?;
        Ok(RetirementDemand{copy_bytes:copy,capacity_bytes:size,depth:1,..Default::default()})
    }
    /// 🎟️ Allocates under the initiating original effect and retains the actual receipt until settled.
    pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if let Some(receipt)=self.unsettled{
            cx.consume_retained(receipt)?;
            self.unsettled=None;
            return Ok(true);
        }
        if self.output.is_some(){return Ok(true);}
        if self.input.is_none(){return Err(ValueError::invariant("worksheet future input absent").into());}
        let demand=self.demand()?;
        if cx.is_cancelled()||cx.should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            if effect.actual().is_some(){return Err(ValueError::invariant("future allocation marker occupied"));}
            let layout=Layout::new::<F>();
            *effect.actual()=Some(0);
            let pointer=NonNull::new(unsafe{alloc(layout)}.cast::<F>()).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"worksheet future allocation failed"))?;
            *effect.actual()=Some(layout.size());
            let value=self.input.take().expect("funded future input");
            unsafe{pointer.as_ptr().write(value);}
            let concrete=unsafe{Box::from_raw(pointer.as_ptr())};
            let erased:Box<dyn Future<Output=WorksheetRevisionOutput>+Send>=concrete;
            self.output=Some(unsafe{Pin::new_unchecked(erased)});
            self.unsettled=Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()});
            Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        if !result?{return Ok(false);}
        let receipt=self.unsettled.ok_or_else(||ValueError::invariant("worksheet future birth receipt missing"))?;
        cx.consume_retained(receipt)?;
        self.unsettled=None;
        Ok(true)
    }
    /// 📦 Returns the candidate only after its allocation receipt is settled.
    pub fn take_output(&mut self)->Option<(WorksheetRevisionFuture,Layout)>{
        if self.unsettled.is_none(){self.output.take().map(|future|(future,Layout::new::<F>()))}else{None}
    }
}
