//! 🏗️ Paid staging of one original-authored OPC content-type row.
use super::{OpcContentTypeList,content_type_projection::AuthoredContentTypeText,retained_content_type::OpcContentTypeIndexEdit};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

type Identity=(u64,usize,usize,usize);
/// 🏗️ Holds partial copies until the exact authorized authored row is complete.
pub struct OpcContentTypeRowDraft{list:OpcContentTypeList,edit:OpcContentTypeIndexEdit,issuer:OriginalSourceTurnIssuerIdentity,source:[Identity;2],lengths:[usize;2],name:ManuallyDrop<Option<String>>,value:ManuallyDrop<Option<String>>,slot:u8,closing:bool}
impl OpcContentTypeRowDraft{
    /// 📏 Quotes fixed admission or return of the original row owner.
    pub fn custody_demand()->RetirementDemand{fixed(2*size_of::<Option<Self>>()+2*size_of::<Option<(String,String)>>())}
    /// 📥 Binds the exact projected source fields and physical authorization.
    pub fn receive(source:&AuthoredContentTypeText<'_>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if output.is_some()||!matches!(source.edit,OpcContentTypeIndexEdit::Insert(_)|OpcContentTypeIndexEdit::Modify(_)){return Err(fault())}let d=Self::custody_demand();if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}let receipt=progress(d,0);let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||fault().with_retained_progress(receipt))?;*output=Some(Self{list:source.list,edit:source.edit,issuer,source:[source.name.reference_identity(),source.value.reference_identity()],lengths:[source.name.get().len(),source.value.get().len()],name:ManuallyDrop::new(None),value:ManuallyDrop::new(None),slot:0,closing:false});Ok(RetainedCloneStep::Complete(receipt))}
    fn check(&self,source:&AuthoredContentTypeText<'_>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.list!=source.list||self.edit!=source.edit||self.source!=[source.name.reference_identity(),source.value.reference_identity()]||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){Err(fault())}else{Ok(())}}
    fn selected<'a>(&self,source:&AuthoredContentTypeText<'a>)->Result<RetainedCloneRef<'a,String>,ValueError>{match self.slot{0=>Ok(source.name),1=>Ok(source.value),_=>Err(fault())}}
    /// ✅ Reports both fully copied original fields.
    pub fn ready(&self)->bool{self.slot==2&&!self.closing}
    /// 📏 Quotes a single native allocation, Unicode scalar copy or field transition.
    pub fn quote(&self,source:&AuthoredContentTypeText<'_>)->Result<(RetirementDemand,u64),ValueError>{
        if self.source != [source.name.reference_identity(),source.value.reference_identity()] { return Err(fault()); }
        self.next_quote()
    }
    pub(crate) fn next_quote(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing { return Err(fault()); }
        if self.ready() { return Ok((RetirementDemand::default(),0)); }
        let length=self.lengths[self.slot as usize];
        let current=if self.slot==0 {self.name.as_ref()} else {self.value.as_ref()};
        Ok((match current {
            None=>RetirementDemand{capacity_bytes:length,..fixed(size_of::<Option<String>>())},
            Some(text) if text.len()<length=>fixed(size_of::<String>()+4),
            Some(_)=>fixed(size_of::<u8>()),
        },1))
    }
    /// ⏭ Pays for one source-bound allocation or one Unicode scalar copy.
    pub fn advance(&mut self,source:&AuthoredContentTypeText<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.check(source,effect)?;let(d,w)=self.quote(source)?;if w==0{return Ok(RetainedCloneStep::Complete(Default::default()))}if !funded(effect,d,w)?||!effect.performed(1)?{return Ok(pending())}let input=self.selected(source)?;let slot=if self.slot==0{&mut self.name}else{&mut self.value};let mut actual=0;let mut used=d;if slot.is_none(){**slot=Some(String::new());let text=slot.as_mut().ok_or_else(fault)?;actual=allocate(effect,d,||{let ok=text.try_reserve_exact(input.get().len()).is_ok();(ok,text.capacity())})?}else{let text=slot.as_mut().ok_or_else(fault)?;if text.len()==input.get().len(){self.slot+=1}else{let ch=input.get()[text.len()..].chars().next().ok_or_else(fault)?;if text.capacity()-text.len()<ch.len_utf8(){return Err(fault())}text.push(ch);used.copy_bytes=size_of::<String>()+ch.len_utf8();}}Ok(if self.ready(){RetainedCloneStep::Complete(progress(used,actual))}else{RetainedCloneStep::Progress(progress(used,actual))})}
    /// 📤 Transfers the staged tuple together with its original list and index proof.
    pub fn take(owner:&mut Option<Self>,source:&AuthoredContentTypeText<'_>,output:&mut Option<OpcStagedContentTypeRow>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let held=owner.as_ref().ok_or_else(fault)?;held.check(source,effect)?;if !held.ready()||output.is_some(){return Err(fault())}let d=Self::custody_demand();if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}let mut held=owner.take().expect("checked original row draft");let row=(held.name.take().expect("complete staged name"),held.value.take().expect("complete staged value"));*output=Some(OpcStagedContentTypeRow{list:held.list,edit:held.edit,issuer:held.issuer,source:held.source,row:ManuallyDrop::new(Some(row))});Ok(RetainedCloneStep::Complete(progress(d,0)))}
    /// 🛑 Begins cancellation under the issuing Source.
    pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(fault())}if self.closing{return Ok(RetainedCloneStep::Complete(Default::default()))}let d=fixed(size_of::<bool>());if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}self.closing=true;Ok(RetainedCloneStep::Complete(progress(d,0)))}
    pub(crate) fn is_closing(&self)->bool{self.closing}
    /// 📏 Quotes release of the original partial field or empty owner.
    pub fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.closing{return Err(fault())}let release=self.name.as_ref().map_or(0,String::capacity).checked_add(self.value.as_ref().map_or(0,String::capacity)).ok_or_else(fault)?;Ok((if self.name.is_some()||self.value.is_some(){RetirementDemand{release_bytes:release,..fixed(2*size_of::<Option<String>>())}}else{Self::custody_demand()},1))}
    /// ♻ Releases one original partial row owner without requiring a source borrow.
    pub fn close(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let held=owner.as_mut().ok_or_else(fault)?;if effect.work_source_turn().map(|t|t.issuer())!=Some(held.issuer){return Err(fault())}let(d,w)=held.close_quote()?;if !funded(effect,d,w)?||!effect.performed(1)?{return Ok(pending())}if held.name.is_some()||held.value.is_some(){drop(held.name.take());drop(held.value.take());Ok(RetainedCloneStep::Progress(progress(d,0)))}else{*owner=None;Ok(RetainedCloneStep::Complete(progress(d,0)))}}
}
impl Drop for OpcContentTypeRowDraft{fn drop(&mut self){assert!(std::thread::panicking()||self.name.is_none()&&self.value.is_none(),"content type row draft requires paid return");if self.name.is_none()&&self.value.is_none(){unsafe{ManuallyDrop::drop(&mut self.name);ManuallyDrop::drop(&mut self.value)}}}}
/// 📦 A completely funded authored tuple and the original authorized coordinates.
pub struct OpcStagedContentTypeRow{list:OpcContentTypeList,edit:OpcContentTypeIndexEdit,issuer:OriginalSourceTurnIssuerIdentity,source:[Identity;2],row:ManuallyDrop<Option<(String,String)>>}
impl OpcStagedContentTypeRow{
    pub(crate) fn matches(&self,source:&AuthoredContentTypeText<'_>,effect:&RetainedAllocationEffect<'_>)->bool{self.list==source.list&&self.edit==source.edit&&self.source==[source.name.reference_identity(),source.value.reference_identity()]&&effect.work_source_turn().map(|t|t.issuer())==Some(self.issuer)&&self.row.is_some()}
    pub(crate) fn take_prepaid(&mut self)->(String,String){self.row.take().expect("funded content type row")}
    /// 🧭 Returns the authorized list and physical edit.
    pub fn location(&self)->(OpcContentTypeList,OpcContentTypeIndexEdit){(self.list,self.edit)}
    /// 📏 Quotes returning the staged row to its original funded caller.
    pub fn take_demand()->RetirementDemand{fixed(2*size_of::<Option<Self>>()+2*size_of::<Option<(String,String)>>())}
    /// 📤 Transfers the original tuple only under its issuing Source.
    pub fn take(owner:&mut Option<Self>,output:&mut Option<(String,String)>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let held=owner.as_ref().ok_or_else(fault)?;if output.is_some()||effect.work_source_turn().map(|t|t.issuer())!=Some(held.issuer){return Err(fault())}let d=Self::take_demand();if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}let mut held=owner.take().expect("checked staged content type row");*output=held.row.take();Ok(RetainedCloneStep::Complete(progress(d,0)))}
    /// 📏 Quotes cancellation of the complete staged row.
    pub fn close_quote(&self)->Result<RetirementDemand,ValueError>{let row=self.row.as_ref().ok_or_else(fault)?;Ok(RetirementDemand{release_bytes:row.0.capacity().checked_add(row.1.capacity()).ok_or_else(fault)?,..Self::take_demand()})}
    /// ♻ Releases the unpublished tuple under its issuing Source.
    pub fn close(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let held=owner.as_ref().ok_or_else(fault)?;if effect.work_source_turn().map(|t|t.issuer())!=Some(held.issuer){return Err(fault())}let d=held.close_quote()?;if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}let mut held=owner.take().expect("checked staged content type row");drop(held.row.take());Ok(RetainedCloneStep::Complete(progress(d,0)))}
}
impl Drop for OpcStagedContentTypeRow{fn drop(&mut self){assert!(std::thread::panicking()||self.row.is_none(),"staged content type row requires paid return");if self.row.is_none(){unsafe{ManuallyDrop::drop(&mut self.row)}}}}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=w)}fn allocate(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,reserve:impl FnOnce()->(bool,usize))->Result<usize,ValueError>{if effect.actual().is_some(){return Err(fault())}*effect.actual()=Some(0);let(ok,actual)=reserve();*effect.actual()=Some(actual);if !ok||actual<d.capacity_bytes||actual>effect.grant().maximum_capacity_bytes{return Err(fault().with_retained_progress(progress(d,actual)))}Ok(actual)}fn progress(d:RetirementDemand,capacity:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:capacity,released_bytes:d.release_bytes}}fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}fn fault()->ValueError{ValueError::invariant("content type row staging changed its original source")}
