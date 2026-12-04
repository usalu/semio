//! 🔗 Paid birth and close for the revision turn-control owner.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,RetainedCloneStep,ValueError};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retirement::allocation_return::{
    shared_uninitialized_demand,shared_uninitialized_work_demand,try_uninitialized_arc_into,
    SharedArcPublication,shared_publication_start,shared_publication_start_demand,
    shared_allocation_bytes,uninitialized_arc_release_demand,release_uninitialized_arc_from,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::RevisionPollTurn;
use std::{mem::{size_of,MaybeUninit},sync::{Arc,Mutex}};
use super::phase14_handoff;

type Control=Mutex<RevisionPollTurn>;
/// 🏗️ Retains the exact framework-owned uninitialized Arc between construction turns.
pub struct ControlBirth {
    payload:Option<Control>,resident:Option<Arc<MaybeUninit<Control>>>,publication:Option<SharedArcPublication<Control>>,output:Option<Arc<Control>>,
    unsettled:Option<RetainedCloneProgress>,
}
impl Drop for ControlBirth{
    fn drop(&mut self){assert!(std::thread::panicking()||self.payload.is_none()&&self.resident.is_none()&&self.publication.is_none()&&self.output.is_none()&&self.unsettled.is_none(),"worksheet control birth requires controlled retirement");}
}
impl ControlBirth {
    pub fn empty()->Self{Self{payload:Some(Mutex::new(RevisionPollTurn::default())),resident:None,publication:None,output:None,unsettled:None}}
    /// 📏 Reports one real framework construction phase and its work requirement.
    pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.output.is_some(){return Ok((RetirementDemand::default(),0));}
        if let Some(publication)=self.publication.as_ref(){
            let mut demand=publication.next_demand()?;
            demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<SharedArcPublication<Control>>>()).ok_or_else(||ValueError::invariant("control publication quote overflow"))?;
            Ok((demand,1))
        }else if self.resident.is_none(){Ok((shared_uninitialized_demand::<Control>()?,shared_uninitialized_work_demand()))}
        else{Ok((shared_publication_start_demand::<Control>()?,1))}
    }
    /// 🎟️ Uses the original shared-allocation helper; preserves the actual receipt until settled.
    pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if let Some(receipt)=self.unsettled {cx.consume_retained(receipt)?;self.unsettled=None;return Ok(self.output.is_some());}
        if self.output.is_some(){return Ok(true);}
        let (demand,work)=self.demand()?;
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<work||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
            let turn=if let Some(publication)=self.publication.as_mut(){publication.advance(&mut self.output,effect)}
                else if self.resident.is_none(){try_uninitialized_arc_into(&mut self.resident,effect)}
                else{shared_publication_start(&mut self.resident,&mut self.payload,&mut self.publication,effect)};
            if let Ok(step)=&turn.result {
                let mut progress=(*step).progress();
                if self.publication.as_ref().is_some_and(SharedArcPublication::is_empty){
                    drop(self.publication.take());progress.copied_bytes+=size_of::<Option<SharedArcPublication<Control>>>();
                }
                self.unsettled=Some(progress);
            }
            turn.result
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        result?;
        if let Some(receipt)=self.unsettled{cx.consume_retained(receipt)?;self.unsettled=None;}
        Ok(self.output.is_some())
    }
    /// ♻️ Returns a partially initialized allocation and payload during original retirement.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.output.is_some(){return Err(ValueError::invariant("published control needs its own retirement").into());}
        if !cx.original_retirement_active(){return Err(ValueError::invariant("control birth close needs original retirement").into());}
        if let Some(receipt)=self.unsettled{cx.consume_retained(receipt)?;self.unsettled=None;return Ok(false);}
        if self.publication.is_some(){
            let mut demand=self.publication.as_ref().expect("publication").cancel_demand()?;
            demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<SharedArcPublication<Control>>>()).ok_or_else(||ValueError::invariant("control cancellation quote overflow"))?;
            if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
            let grant=cx.retained_grant();
            let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
                let turn=self.publication.as_mut().expect("publication").cancel(&mut self.resident,&mut self.payload,effect);
                if let Ok(step)=&turn.result{
                    let mut progress=(*step).progress();
                    if self.publication.as_ref().is_some_and(SharedArcPublication::is_empty){
                        drop(self.publication.take());progress.copied_bytes+=size_of::<Option<SharedArcPublication<Control>>>();
                    }
                    self.unsettled=Some(progress);
                }
                turn.result
            })? else{return Ok(false);};
            cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result?;
            if let Some(receipt)=self.unsettled{cx.consume_retained(receipt)?;self.unsettled=None;}
            return Ok(false);
        }
        if self.resident.is_some(){
            let demand=uninitialized_arc_release_demand(&self.resident);
            if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
            let grant=cx.retained_grant();
            let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
                let turn=release_uninitialized_arc_from(&mut self.resident,effect);
                if let Ok(step)=&turn.result{self.unsettled=Some((*step).progress());}
                turn.result
            })? else{return Ok(false);};
            cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result?;
            if let Some(receipt)=self.unsettled{cx.consume_retained(receipt)?;self.unsettled=None;}
            return Ok(false);
        }
        if self.payload.is_none(){return Ok(true);}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Control>>(),depth:1,..Default::default()};
        if !phase14_handoff::admit(cx,demand,true)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            drop(self.payload.take());Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }
    /// 📤 Transfers the published control owner only under an admitted source turn.
    pub fn take_output(&mut self,cx:&mut StepContext<'_>,output:&mut Option<Arc<Control>>)->Result<bool,OriginalTurnFailure>{
        if self.unsettled.is_some(){return Ok(false);}
        if output.is_some(){return Err(ValueError::invariant("control output occupied").into());}
        if self.output.is_none(){return Ok(false);}
        let demand=RetirementDemand{copy_bytes:2*size_of::<Option<Arc<Control>>>(),depth:1,..Default::default()};
        if !phase14_handoff::admit(cx,demand,false)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            *output=self.output.take();Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }
}

/// 🪢 Makes the one extra control alias only on a paid original-source turn.
pub fn clone_control(source:&Arc<Control>,output:&mut Option<Arc<Control>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
    if output.is_some(){return Err(ValueError::invariant("control alias slot occupied").into());}
    let demand=RetirementDemand{copy_bytes:size_of::<Arc<Control>>()+size_of::<Option<Arc<Control>>>(),depth:1,..Default::default()};
    if !phase14_handoff::admit(cx,demand,false)?{return Ok(false);}
    let grant=cx.retained_grant();
    let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
        if !effect.performed(1)?{return Ok(false);}
        *output=Some(Arc::clone(source));Ok(true)
    })? else{return Ok(false);};
    cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
}

/// ♻️ Returns both known aliases and then releases their one framework-sized shared allocation.
pub struct ControlClose{first:Option<Arc<Control>>,last:Option<Arc<Control>>}
impl Drop for ControlClose{
    fn drop(&mut self){assert!(std::thread::panicking()||self.first.is_none()&&self.last.is_none(),"worksheet control aliases require controlled retirement");}
}
impl ControlClose{
    pub fn new(first:Arc<Control>,last:Arc<Control>)->Result<Self,(Arc<Control>,Arc<Control>)>{
        if !Arc::ptr_eq(&first,&last)||Arc::strong_count(&first)!=2||Arc::weak_count(&first)!=0{return Err((first,last));}
        Ok(Self{first:Some(first),last:Some(last)})
    }
    /// 🧷 Accepts a sole published control owner after an interrupted birth.
    pub fn single(last:Arc<Control>)->Result<Self,Arc<Control>>{
        if Arc::strong_count(&last)!=1||Arc::weak_count(&last)!=0{return Err(last);}
        Ok(Self{first:None,last:Some(last)})
    }
    pub fn demand(&self)->RetirementDemand{
        let final_owner=self.first.is_none()&&self.last.is_some();
        RetirementDemand{copy_bytes:size_of::<Option<Arc<Control>>>(),release_bytes:if final_owner{shared_allocation_bytes::<Control>()}else{0},depth:1,..Default::default()}
    }
    pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.first.is_none()&&self.last.is_none(){return Ok(true);}
        let owner=self.first.as_ref().or(self.last.as_ref()).expect("control owner");
        let expected=if self.first.is_some(){2}else{1};
        if Arc::strong_count(owner)!=expected||Arc::weak_count(owner)!=0{return Err(ValueError::invariant("control alias count changed").into());}
        let demand=self.demand();if !phase14_handoff::admit(cx,demand,true)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            if self.first.is_some(){drop(self.first.take());}else{drop(self.last.take());}
            Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result?;
        Ok(self.first.is_none()&&self.last.is_none())
    }
}
