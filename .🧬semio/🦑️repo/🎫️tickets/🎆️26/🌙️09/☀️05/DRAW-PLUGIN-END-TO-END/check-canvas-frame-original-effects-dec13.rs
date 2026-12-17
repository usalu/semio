use semio_framework_job::{RetainedCloneGrant,RetainedCloneProgress,OperationId,Generation,RetainedCloneStep,receive_original_retained_work};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedWorkOutcome,RetainedAllocationEffect,ValueError};
mod output {

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::any::Any;

pub trait SceneFrameEffects: Any + Send {
    /// 📏 Quotes private work needed before the frame can seal the effect payload.
    fn next_prepare_demand(&self) -> RetainedCloneGrant {
        RetainedCloneGrant::default()
    }

    /// 🛠️ Advances private preparation before sealing.
    fn prepare_step(&mut self, _grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        (Ok(true), RetainedCloneProgress::default())
    }

    /// 📏 Quotes the next retained retirement unit.
    fn next_close_demand(&self) -> RetainedCloneGrant;

    /// ♻️ Returns completion only after all owned effect payloads have retired.
    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress);
    fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>{
        let grant=effect.grant();let demand=self.next_close_demand();
        if !covers(grant,demand)||!effect.performed(1)?{return Ok((false,Default::default()))}
        Ok(self.close_step(demand))
    }
}

/// 🧺 Keeps scene output private through paint, preparation, append, and cancellation.
#[derive(Default)]
pub struct SceneFrameOutput {
    payload: Option<Box<dyn SceneFrameEffects>>,
    sealed: bool,
    retiring: bool,
    payload_empty: bool,
}

fn covers(grant: RetainedCloneGrant, demand: RetainedCloneGrant) -> bool {
    grant.maximum_items >= demand.maximum_items
        && grant.maximum_copy_bytes >= demand.maximum_copy_bytes
        && grant.maximum_capacity_bytes >= demand.maximum_capacity_bytes
        && grant.maximum_release_bytes >= demand.maximum_release_bytes
        && grant.maximum_depth >= demand.maximum_depth
}

impl SceneFrameOutput {
    pub fn is_empty(&self) -> bool {
        self.payload.is_none()
    }

    pub fn is_sealed(&self) -> bool {
        self.sealed
    }

    pub fn can_install(&self) -> bool {
        !self.sealed && !self.retiring && self.payload.is_none()
    }

    /// 📥 Transfers a paid paint payload into the frame.
    pub fn install(&mut self, payload: Box<dyn SceneFrameEffects>) -> Result<(), Box<dyn SceneFrameEffects>> {
        if !self.can_install() {
            return Err(payload);
        }
        self.payload = Some(payload);
        Ok(())
    }

    /// 🤲 Transfers an admitted typed owner from its original slot.
    pub fn install_from<T: SceneFrameEffects>(&mut self, payload: &mut Option<Box<T>>) -> bool {
        if !self.can_install() { return false; }
        let Some(payload) = payload.take() else { return false; };
        self.payload = Some(payload);
        true
    }

    pub fn get_mut<T: SceneFrameEffects>(&mut self) -> Option<&mut T> {
        if self.sealed || self.retiring {
            return None;
        }
        (self.payload.as_deref_mut()? as &mut dyn Any).downcast_mut()
    }

    /// 🔒 Makes the payload immutable during the retained append.
    pub fn seal(&mut self) -> bool {
        if self.retiring {
            return false;
        }
        self.sealed = true;
        true
    }

    /// 📤 Transfers prepared effects to the enclosing unpublished frame.
    pub fn take_prepared<T: SceneFrameEffects>(&mut self) -> Option<Box<T>> {
        if !self.sealed || self.retiring || !(self.payload.as_deref()? as &dyn Any).is::<T>() {
            return None;
        }
        let payload: Box<dyn Any + Send> = self.payload.take()?;
        payload.downcast().ok()
    }

    /// 🔍 Reborrows a sealed effect owner at its enclosing frame handoff.
    pub fn prepared_mut<T: SceneFrameEffects>(&mut self) -> Option<&mut T> {
        if !self.sealed || self.retiring {
            return None;
        }
        (self.payload.as_deref_mut()? as &mut dyn Any).downcast_mut()
    }

    /// 🧾 Quotes host preparation while the candidate is still private.
    pub fn next_prepare_demand(&self) -> RetainedCloneGrant {
        if self.sealed || self.retiring {
            return RetainedCloneGrant::default();
        }
        self.payload.as_deref().map_or_else(RetainedCloneGrant::default, SceneFrameEffects::next_prepare_demand)
    }

    pub fn prepare_admitted(&self, grant: RetainedCloneGrant) -> bool {
        !self.sealed && !self.retiring && covers(grant, self.next_prepare_demand())
    }

    /// 🛠️ Advances private preparation from a funded grant.
    pub fn prepare_step(&mut self, grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        if !self.prepare_admitted(grant) {
            return (Ok(false), RetainedCloneProgress::default());
        }
        self.payload.as_deref_mut().map_or_else(
            || (Ok(true), RetainedCloneProgress::default()),
            |payload| payload.prepare_step(grant),
        )
    }

    pub fn next_close_demand(&self) -> RetainedCloneGrant {
        let Some(payload) = self.payload.as_deref() else { return RetainedCloneGrant::default() };
        if !self.payload_empty {
            return payload.next_close_demand();
        }
        RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: std::mem::size_of_val(payload),
            maximum_depth: 1, ..RetainedCloneGrant::default() }
    }

    pub fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,semio_framework_value::ValueError>{
        self.retiring=true;
        let Some(payload)=self.payload.as_deref_mut() else{return Ok(Some(Default::default()))};
        if self.payload_empty {
            let demand=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:std::mem::size_of_val(payload),maximum_depth:1,..Default::default()};
            if !covers(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}
            self.payload=None;
            return Ok(Some(RetainedCloneProgress{copied_items:1,released_bytes:demand.maximum_release_bytes,..Default::default()}));
        }
        let (empty,progress)=payload.close_original(effect)?;self.payload_empty=empty;Ok(Some(progress))
    }

    /// 🚪 Disables handoff before advancing one paid retirement unit.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        self.retiring = true;
        let demand = self.next_close_demand();
        if !covers(grant, demand) {
            return None;
        }
        let Some(payload) = self.payload.as_deref_mut() else { return Some(RetainedCloneProgress::default()) };
        if self.payload_empty {
            self.payload = None;
            return Some(RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes,
                ..RetainedCloneProgress::default() });
        }
        let (empty, progress) = payload.close_step(grant);
        self.payload_empty = empty;
        Some(progress)
    }
}


/// 🧺 Carries prepared document outputs in their paint order through one shell frame.
#[derive(Default)]
pub struct SceneFrameOutputBatch {
    documents: [SceneFrameOutput; 16],
    len: usize,
    occupied: usize,
    failed: bool,
    retiring: bool,
}

impl SceneFrameOutputBatch {
    pub fn is_empty(&self) -> bool { self.occupied == 0 }

    pub fn failed(&self) -> bool { self.failed }

    pub fn reject_document(&mut self) { self.failed = true; }

    pub fn document_count(&self) -> usize { self.len }

    /// 🪪 Revalidates a nonempty handoff before the document advances its draw append.
    pub fn admit_document(&mut self) -> bool {
        if self.retiring || self.len == self.documents.len() {
            self.failed = true;
        }
        !self.failed
    }

    /// 📥 Transfers a sealed document in place without allocating.
    pub fn push_prepared(&mut self, output: &mut SceneFrameOutput) -> bool {
        if output.is_empty() {
            return true;
        }
        if !output.is_sealed() || output.retiring || !self.admit_document() {
            self.failed = true;
            return false;
        }
        self.documents[self.len] = std::mem::take(output);
        self.len += 1;
        self.occupied += 1;
        true
    }

    /// 🔍 Reborrows each sealed document in paint order for final acceptance.
    pub fn prepared_documents_mut<T: SceneFrameEffects>(
        &mut self,
    ) -> Option<impl Iterator<Item = Option<&mut T>>> {
        if self.failed || self.retiring {
            return None;
        }
        Some(self.documents[..self.len].iter_mut().map(SceneFrameOutput::prepared_mut::<T>))
    }

    /// 📤 Transfers a prepared document payload to the enclosing acceptance path.
    pub fn take_prepared<T: SceneFrameEffects>(&mut self, index: usize) -> Option<Box<T>> {
        if self.failed || self.retiring {
            return None;
        }
        let output = self.documents.get_mut(index)?.take_prepared::<T>()?;
        self.occupied -= 1;
        Some(output)
    }

    pub fn next_close_demand(&self) -> RetainedCloneGrant {
        self.documents[..self.len].iter().rfind(|output| !output.is_empty())
            .map_or_else(RetainedCloneGrant::default, SceneFrameOutput::next_close_demand)
    }

    pub fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,semio_framework_value::ValueError>{
        self.retiring=true;
        let Some(output)=self.documents[..self.len].iter_mut().rfind(|output|!output.is_empty()) else{return Ok(None)};
        let progress=output.close_original(effect)?;
        if output.is_empty(){self.occupied-=1;}
        Ok(progress)
    }

    /// ♻️ Releases at most one retirement unit and disables further transfers.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        self.retiring = true;
        let output = self.documents[..self.len].iter_mut().rfind(|output| !output.is_empty())?;
        let progress = output.close_step(grant)?;
        if output.is_empty() {
            self.occupied -= 1;
        }
        Some(progress)
    }
}

}
use output::SceneFrameEffects;
mod container {use super::*;
const CANVAS_FRAME_SLOTS:usize=16;
pub struct Update;impl Update {fn next_close_demand(&self)->Option<RetainedCloneGrant>{None} fn close_step(&mut self,_:RetainedCloneGrant)->Option<RetainedCloneProgress>{None}}
pub trait CanvasMountedPayload:Send {fn acceptance_update(&self)->Option<&Update>;fn acceptance_update_mut(&mut self)->Option<&mut Update>;fn next_close_demand(&self)->RetainedCloneGrant;fn close_step(&mut self,grant:RetainedCloneGrant)->(bool,RetainedCloneProgress);fn close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>;}
pub struct CanvasMountedFrameEffects {
    slots: [Option<Box<dyn CanvasMountedPayload>>; CANVAS_FRAME_SLOTS],
    len: usize,
    preparing: usize,
    prepared: bool,
    failed: bool,
    closing: bool,
    child_empty: bool,
}
fn covers(a:RetainedCloneGrant,b:RetainedCloneGrant)->bool{a.maximum_items>=b.maximum_items&&a.maximum_copy_bytes>=b.maximum_copy_bytes&&a.maximum_capacity_bytes>=b.maximum_capacity_bytes&&a.maximum_release_bytes>=b.maximum_release_bytes&&a.maximum_depth>=b.maximum_depth}
impl SceneFrameEffects for CanvasMountedFrameEffects {
    fn next_close_demand(&self) -> RetainedCloneGrant {
        let Some(payload) = self.slots.iter().rev().flatten().next() else { return RetainedCloneGrant::default() };
        if self.child_empty {
            RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: std::mem::size_of_val(payload.as_ref()), maximum_depth: 1, ..Default::default() }
        } else if let Some(demand) = payload.acceptance_update().and_then(|update| update.next_close_demand()) {
            demand
        } else {
            payload.next_close_demand()
        }
    }

    fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>{
        self.closing=true;
        let Some(index)=self.slots.iter().rposition(Option::is_some) else{return Ok((true,Default::default()))};
        let demand=self.next_close_demand();let grant=effect.grant();
        if !covers(grant,demand){return Ok((false,Default::default()))}
        if self.child_empty {
            if !effect.performed(1)?{return Ok((false,Default::default()))}
            self.slots[index]=None;self.child_empty=false;
            return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:demand.maximum_release_bytes,..Default::default()}));
        }
        let payload=self.slots[index].as_deref_mut().expect("occupied scene slot");
        if let Some(update)=payload.acceptance_update_mut().filter(|update|update.next_close_demand().is_some()) {
            if !effect.performed(1)?{return Ok((false,Default::default()))}
            return Ok((false,update.close_step(demand).unwrap_or_default()));
        }
        let (empty,progress)=payload.close_original(effect)?;self.child_empty=empty;Ok((false,progress))
    }

    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        self.closing = true;
        let Some(index) = self.slots.iter().rposition(Option::is_some) else { return (true, RetainedCloneProgress::default()) };
        let demand = self.next_close_demand();
        if !covers(grant, demand) { return (false, RetainedCloneProgress::default()); }
        if self.child_empty {
            self.slots[index] = None;
            self.child_empty = false;
            return (false, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() });
        }
        let payload = self.slots[index].as_deref_mut().expect("occupied scene slot");
        if let Some(update) = payload.acceptance_update_mut().filter(|update| update.next_close_demand().is_some()) {
            return (false, update.close_step(grant).unwrap_or_default());
        }
        let (empty, progress) = payload.close_step(grant);
        self.child_empty = empty;
        (false, progress)
    }
}
impl CanvasMountedFrameEffects {pub fn fixture(payload:Box<dyn CanvasMountedPayload>)->Self{let mut slots=std::array::from_fn(|_|None);slots[0]=Some(payload);Self{slots,len:1,preparing:0,prepared:true,failed:false,closing:false,child_empty:false}}}
}
use container::{CanvasMountedPayload,Update};
struct Owned {value:Vec<u8>}
impl CanvasMountedPayload for Owned {
fn acceptance_update(&self)->Option<&Update>{None} fn acceptance_update_mut(&mut self)->Option<&mut Update>{None}
fn next_close_demand(&self)->RetainedCloneGrant {if self.value.capacity()==0 {return Default::default()} RetainedCloneGrant{maximum_items:1,maximum_release_bytes:self.value.capacity(),maximum_depth:1,..Default::default()}}
fn close_step(&mut self,g:RetainedCloneGrant)->(bool,RetainedCloneProgress){if g.maximum_release_bytes<self.value.capacity(){return(false,Default::default())}let n=self.value.capacity();drop(std::mem::take(&mut self.value));(true,RetainedCloneProgress{copied_items:1,released_bytes:n,..Default::default()})}
fn close_original(&mut self,e:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{if e.grant().maximum_release_bytes<self.value.capacity()||!e.performed(1)?{return Ok((false,Default::default()))}Ok(self.close_step(e.grant()))}}
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
#[test] fn original_effect_flows_through_real_frame_owners_and_denial_keeps_payload(){
 let mut job=OriginalJobFixtureCaller::admit(OperationId(1019),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.renew_each_turn(1024,1<<22);
 let owned=Box::new(Owned{value:vec![1u8;32]});let container=container::CanvasMountedFrameEffects::fixture(owned);let mut output=output::SceneFrameOutput::default();assert!(output.install(Box::new(container)).is_ok());assert!(output.seal());let mut batch=output::SceneFrameOutputBatch::default();assert!(batch.push_prepared(&mut output));
 let denied=RetainedCloneGrant{maximum_release_bytes:0,..STOCK};job.turn(denied,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(denied,|_,effect|batch.close_original(effect))?.unwrap();assert_eq!(value?.unwrap().released_bytes,0);assert_eq!(work,0);Ok(())})).unwrap();assert!(!batch.is_empty());
 let mut release=0;let mut turns=0;while !batch.is_empty(){turns+=1;assert!(turns<32);let p=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(STOCK,|_,effect|batch.close_original(effect))?.unwrap();let p=value?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(p)})).unwrap();release+=p.released_bytes}assert!(release>=32);println!("frame close turns {turns}, release {release}");job.retire_exact();}
