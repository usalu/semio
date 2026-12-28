//! 📆 Movable, original-bound workbook discovery and date-system custody.
use crate::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot,vocabulary::iso_date::XlsxIsoEpoch};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::{workbook_discovery::{WorkbookDiscoveryCursor,WorkbookDiscoveryStep},workbook_epoch::{WorkbookEpochCursor,WorkbookEpochStep}};
use std::{mem::size_of,sync::Arc};

/// 🚦 One paid discovery or epoch transition.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OwnedWorkbookEpochStep { Waiting, Progress, Ready }

/// 🔐 Retains only source identity and owned path bytes; the exact read is reborrowed each turn.
pub struct OwnedWorkbookEpoch {
    binding:OriginalSourceBinding, lease:(usize,u16,u64), snapshot:usize, generation:u64, revision:[u8;32],
    discovery:WorkbookDiscoveryCursor, epoch:WorkbookEpochCursor, result:Option<XlsxIsoEpoch>, path:Vec<u8>,
    initialized:bool, settled:bool, failed:bool, retired:bool,
}
impl Drop for OwnedWorkbookEpoch { fn drop(&mut self){assert!(std::thread::panicking()||self.retired&&self.path.capacity()==0,"workbook epoch requires original retirement")} }
impl OwnedWorkbookEpoch {
    /// 📏 Quotes the admission of the fixed owner.
    pub fn birth_demand()->RetirementDemand{fixed(2*size_of::<Option<Self>>()+size_of::<bool>())}
    /// 🎟️ Admits the exact original lease without retaining a borrow of the read or snapshot owner.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some()||!read.matches_turn(cx)||!read.matches(generation,revision,owner){return Err(fault().into())}
        read.scratch_issuer(cx)?;let lease=read.lease().ok_or_else(fault)?;let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let binding=OriginalSourceBinding::borrow(cx);let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
        cx.admit_supply(demand)?;if !cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let mark=progress(demand,0,0);
            if !binding.matches(cx)||!read.matches_turn(cx)||!read.matches(generation,revision,owner)||read.lease()!=Some(lease)||std::ptr::from_ref(read.snapshot()) as usize!=snapshot{return Err(fault().with_retained_progress(mark))}
            read.scratch_issuer(cx).map_err(|e|e.with_retained_progress(mark))?;
            *output=Some(Self{binding,lease,snapshot,generation,revision,discovery:Default::default(),epoch:Default::default(),result:None,path:Vec::new(),initialized:false,settled:false,failed:false,retired:false});
            Ok(RetainedCloneStep::Complete(mark))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,read:&OriginalWorksheetRead,owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||self.failed||!self.binding.matches(cx)||!read.matches_turn(cx)||!read.matches(self.generation,self.revision,owner)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot{return Err(fault())}read.scratch_issuer(cx)?;Ok(())
    }
    /// 🔎 Reads the epoch only while the original lease and snapshot are current.
    pub fn epoch(&self,read:&OriginalWorksheetRead,owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<Option<XlsxIsoEpoch>,ValueError>{self.current(read,owner,cx)?;Ok(self.result)}
    /// 📏 Quotes the next allocation, bounded initialization, discovery or epoch transition.
    pub fn demand(&self,read:&OriginalWorksheetRead,owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(RetirementDemand,u64),ValueError>{
        self.current(read,owner,cx)?;if self.result.is_some(){return Ok((RetirementDemand::default(),0))}
        if self.discovery.workbook_root(read.snapshot()).map_err(ValueError::invariant)?.is_some(){return Ok((fixed(size_of::<WorkbookEpochCursor>()+size_of::<Option<XlsxIsoEpoch>>()+size_of::<bool>()),1))}
        if let WorkbookDiscoveryStep::NeedPathBytes(need)=self.discovery.status(read.snapshot(),&self.path).map_err(ValueError::invariant)?{
            if !self.initialized{return Ok((RetirementDemand{capacity_bytes:need,..fixed(2*size_of::<Vec<u8>>()+size_of::<bool>())},1))}
            let count=(need-self.path.len()).min(64).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX)).min(cx.retained_grant().maximum_copy_bytes.saturating_sub(size_of::<usize>())).max(1);
            return Ok((fixed(size_of::<usize>()+count),count as u64))
        }
        Ok((fixed(2*size_of::<WorkbookDiscoveryCursor>()+size_of::<bool>()+1),1))
    }
    /// ⏭️ Advances the shared pure cursors under the authenticated original effect.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<OwnedWorkbookEpochStep,OriginalTurnFailure>{
        use OwnedWorkbookEpochStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(read,owner,cx)?;if self.result.is_some(){return Ok(S::Ready)}
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(S::Waiting)}
        let (demand,units)=self.demand(read,owner,cx)?;cx.admit_supply(demand)?;if !cx.admit_work_step(demand)?||cx.fuel_remaining()<units{return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(units)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let mut mark=progress(demand,0,0);self.current(read,owner,cx).map_err(|e|e.with_retained_progress(mark))?;self.settled=false;
            let snapshot=read.snapshot();
            if let Some(root)=self.discovery.workbook_root(snapshot).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?{
                if let WorkbookEpochStep::Ready(epoch)=self.epoch.advance(root,1).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?.1{self.result=Some(epoch)}
            }else if let WorkbookDiscoveryStep::NeedPathBytes(need)=self.discovery.status(snapshot,&self.path).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?{
                if !self.initialized{
                    if effect.actual().is_some(){return Err(fault().with_retained_progress(mark))}*effect.actual()=Some(0);let ok=self.path.try_reserve_exact(need).is_ok();let actual=self.path.capacity();*effect.actual()=Some(actual);mark.retained_capacity_bytes=actual;
                    if !ok||actual<need||actual>effect.grant().maximum_capacity_bytes{self.failed=true;return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"workbook path allocation refused").with_retained_progress(mark))}self.initialized=true;
                }else{self.path.resize(self.path.len()+units as usize,0)}
            }else{self.discovery.advance(snapshot,&mut self.path).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?;}
            Ok(RetainedCloneStep::Complete(mark))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(if self.result.is_some(){S::Ready}else{S::Progress})
    }
    /// 📉 Quotes the original retirement of the path and frame.
    pub fn close_demand(&self)->RetirementDemand{RetirementDemand{release_bytes:self.path.capacity(),..Self::birth_demand()}}
    /// ♻️ Returns all custody under the same original retirement issuer.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(fault().into())}read.scratch_issuer(cx)?;let demand=value.close_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mark=progress(demand,0,0);let value=output.as_mut().expect("owner checked");if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(fault().with_retained_progress(mark))}read.scratch_issuer(cx).map_err(|e|e.with_retained_progress(mark))?;value.path=Vec::new();value.retired=true;*output=None;Ok(RetainedCloneStep::Complete(progress(demand,0,demand.release_bytes)))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(demand:RetirementDemand,capacity:usize,released:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,released_bytes:released,..Default::default()}}
fn fault()->ValueError{ValueError::invariant("workbook epoch original source or custody changed")}
