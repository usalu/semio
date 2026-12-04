//! 🔤 Source-bound staged text for retained content-type construction.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

/// 🪢 Holds one separately funded string until it matches its original Store projection.
pub struct ContentTypeStagedText{source:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity,text:ManuallyDrop<Option<String>>,offset:usize,ready:bool}
impl ContentTypeStagedText{
    /// 📏 Quotes movement of the funded string and its resident proof.
    pub fn custody_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Self>>()+2*size_of::<Option<String>>(),depth:1,..Default::default()}}
    /// 📥 Binds staged text to the exact original alias and Store issuer.
    pub fn receive(source:RetainedCloneRef<'_,String>,text:&mut Option<String>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some()||text.is_none(){return Err(fault())}let demand=Self::custody_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(pending())}let receipt=progress(demand);let issuer=effect.work_source_turn().map(|turn|turn.issuer()).ok_or_else(||fault().with_retained_progress(receipt))?;
        *output=Some(Self{source:source.reference_identity(),issuer,text:ManuallyDrop::new(text.take()),offset:0,ready:false});Ok(RetainedCloneStep::Complete(receipt))
    }
    /// 📏 Quotes one bounded comparison of the staged and source bytes.
    pub fn next_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭ Checks one byte and rejects a different source or staged value.
    pub fn advance(&mut self,source:RetainedCloneRef<'_,String>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        self.check(source,effect)?;if self.ready{return Ok(RetainedCloneStep::Complete(Default::default()))}let demand=Self::next_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(pending())}let receipt=progress(demand);let original=source.get().as_bytes();let staged=self.text.as_ref().ok_or_else(||fault().with_retained_progress(receipt))?.as_bytes();if staged.len()!=original.len()||self.offset<staged.len()&&staged[self.offset]!=original[self.offset]{return Err(fault().with_retained_progress(receipt))}if self.offset==staged.len(){self.ready=true;Ok(RetainedCloneStep::Complete(receipt))}else{self.offset+=1;Ok(RetainedCloneStep::Progress(receipt))}
    }
    /// 🔒 Requires a completed comparison against this exact original alias and issuer.
    pub fn validates(&self,source:RetainedCloneRef<'_,String>,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{self.check(source,effect)?;Ok(self.ready)}
    /// ✅ Reports whether the complete staged value has been checked.
    pub fn is_ready(&self)->bool{self.ready}
    pub(crate) fn take_prepaid(owner:&mut Option<Self>)->String{let mut held=owner.take().expect("verified staged content type text");assert!(held.ready);held.text.take().expect("verified staged content type value")}
    /// 📤 Returns the held text only after verification, or during cancellation.
    pub fn handback(owner:&mut Option<Self>,source:RetainedCloneRef<'_,String>,output:&mut Option<String>,cancel:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let current=owner.as_ref().ok_or_else(fault)?;current.check(source,effect)?;if output.is_some()||!cancel&&!current.ready{return Err(fault())}let demand=Self::custody_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(pending())}let mut held=owner.take().expect("checked staged content type text");*output=held.text.take();Ok(RetainedCloneStep::Complete(progress(demand)))
    }
    /// ♻ Returns a cancelled staged owner using only its stored original issuer.
    pub fn cancel(owner:&mut Option<Self>,output:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let current=owner.as_ref().ok_or_else(fault)?;if output.is_some()||effect.work_source_turn().map(|turn|turn.issuer())!=Some(current.issuer){return Err(fault())}let d=Self::custody_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(pending())}let mut held=owner.take().expect("checked staged content type text");*output=held.text.take();Ok(RetainedCloneStep::Complete(progress(d)))
    }
    fn check(&self,source:RetainedCloneRef<'_,String>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.source!=source.reference_identity()||effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){Err(fault())}else{Ok(())}}
}
impl Drop for ContentTypeStagedText{fn drop(&mut self){assert!(std::thread::panicking()||self.text.is_none(),"staged content type text requires paid handback");if self.text.is_none(){unsafe{ManuallyDrop::drop(&mut self.text)}}}}
fn fault()->ValueError{ValueError::invariant("content type staged text changed")}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn progress(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
