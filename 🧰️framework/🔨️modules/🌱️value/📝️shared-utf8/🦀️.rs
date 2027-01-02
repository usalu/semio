//! 📝️ Shared immutable UTF8 adopts the original byte allocation and exposes borrowed projections.
pub use semio_framework_value_retained_clone::*;
pub use semio_framework_value_retirement::{retirement,RetainedWorkOutcome};
pub use semio_framework_value_intrinsic::{ToValue,FromValue};
use crate::{retained_clone::{RetainedCloneGrant,RetainedCloneProgress},retirement::{RetireOwned,arc_custody::{ArcLeaseRetirement,shared_retirement_allocation_bytes}},ValueError,ValueRefusalKind};
use std::{mem::size_of, sync::{Arc, atomic::{AtomicU64, Ordering}}};

#[derive(Clone,Debug,Default)]
pub struct SharedUtf8(Option<Arc<String>>, u64);
impl semio_framework_value_control_contract::Utf8Text for SharedUtf8 {
    fn text_bytes(&self) -> usize { self.as_str().len() }
    fn text_chunk_count(&self) -> usize { usize::from(!self.as_str().is_empty()) }
    fn text_chunk(&self, index: usize) -> Option<&str> { (index == 0 && !self.as_str().is_empty()).then(|| self.as_str()) }
}
impl SharedUtf8 {
    /// ♻️ Releases one original lease under independent full authority and returns its final unchanged String.
    pub fn close_original_lease(mut self,grant:RetainedCloneGrant)->Result<(Option<String>,RetainedCloneProgress),(ValueError,Self)> {
        if self.0.is_none(){return Ok((None,RetainedCloneProgress::default()));}
        let copied=0usize;let released=shared_retirement_allocation_bytes::<String>();
        let refusal=if grant.maximum_items==0{Some((ValueRefusalKind::WorkLimit,"original UTF8 lease requires one admitted item"))}else if grant.maximum_depth==0{Some((ValueRefusalKind::DepthLimit,"original UTF8 lease requires admitted depth"))}else if copied>grant.maximum_copy_bytes{Some((ValueRefusalKind::WorkLimit,"original UTF8 lease transfer exceeds copy grant"))}else if released>grant.maximum_release_bytes{Some((ValueRefusalKind::OwnershipLimit,"original UTF8 lease backing exceeds release grant"))}else if Arc::weak_count(self.0.as_ref().unwrap())!=0{Some((ValueRefusalKind::OwnershipLimit,"original UTF8 lease retains weak backing"))}else{None};
        if let Some((kind,message))=refusal{return Err((ValueError::literal(kind,message),self));}
        let original=Arc::into_inner(self.0.take().unwrap());let final_lease=original.is_some();
        Ok((original,RetainedCloneProgress{copied_items:1,copied_bytes:if final_lease{copied}else{0},retained_capacity_bytes:0,released_bytes:if final_lease{released}else{0}}))
    }
    /// ↩️ Returns the original String only when the exact lease is exclusively owned and funded.
    pub fn try_take_original(mut self, grant: RetainedCloneGrant) -> Result<(String, RetainedCloneProgress), (ValueError, Self)> {
        let released = shared_retirement_allocation_bytes::<String>();
        let refusal = if self.0.is_none() {
            Some((ValueRefusalKind::OwnershipLimit, "shared UTF8 has no original owner"))
        } else if grant.maximum_items == 0 {
            Some((ValueRefusalKind::WorkLimit, "exclusive UTF8 transfer requires one admitted item"))
        } else if grant.maximum_depth == 0 {
            Some((ValueRefusalKind::DepthLimit, "exclusive UTF8 transfer requires admitted depth"))
        } else if grant.maximum_release_bytes < released {
            Some((ValueRefusalKind::OwnershipLimit, "exclusive UTF8 transfer exceeds release grant"))
        } else if Arc::weak_count(self.0.as_ref().unwrap()) != 0 || Arc::strong_count(self.0.as_ref().unwrap()) != 1 {
            Some((ValueRefusalKind::OwnershipLimit, "exclusive UTF8 transfer still has aliases"))
        } else { None };
        if let Some((kind, message)) = refusal { return Err((ValueError::literal(kind, message), self)); }
        match Arc::try_unwrap(self.0.take().unwrap()) {
            Ok(original) => Ok((original, RetainedCloneProgress { copied_items: 1, released_bytes: released, ..Default::default() })),
            Err(owner) => {
                self.0 = Some(owner);
                Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "exclusive UTF8 transfer still has aliases"), self))
            }
        }
    }
    /// 🧳️ Adopts a shared allocation whose birth an earlier funded turn already reported, so the transfer itself allocates nothing.
    pub fn from_funded_arc(original:Arc<String>)->Self {
        static NEXT_LEASE_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_LEASE_ID.try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).unwrap_or(0);
        Self(Some(original), id)
    }
    /// 🪪️ A process-local identity shared by clones of this lease. The identifier owns no backing bytes.
    pub fn lease_id(&self) -> Option<u64> {
        (self.1 != 0).then_some(self.1)
    }
    pub fn admission_demand()->crate::RetirementDemand{crate::RetirementDemand{copy_bytes:crate::retirement::arc_custody::shared_allocation_value_demand::<String>().map_or(usize::MAX,|demand|demand.copy_bytes),capacity_bytes:shared_retirement_allocation_bytes::<String>(),depth:1,..Default::default()}}
    /// ⏱️ Quotes the work needed to adopt a string without copying its payload.
    pub fn admission_work_demand() -> u64 { crate::retirement::arc_custody::shared_allocation_work_demand() }
    pub fn lease_demand()->crate::RetirementDemand{crate::RetirementDemand{copy_bytes:0,depth:1,..Default::default()}}
    pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedCloneProgress),(ValueError,String)> {
        let turn=crate::retirement::arc_custody::admit_shared_allocation(original,grant,actual);
        crate::RetainedWorkOutcome{result:turn.result.map(|(owner,progress)|(Self::from_funded_arc(owner),progress)),work:turn.work}
    }
    pub fn admit_clone(&self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<(Self,RetainedCloneProgress),ValueError> {let grant=effect.grant();
        if grant.maximum_items==0{return crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"shared UTF8 lease requires one admitted item")),work:0};}
        if grant.maximum_depth==0{return crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::DepthLimit,"shared UTF8 lease requires admitted original depth")),work:0};}
        let before=effect.performed_work();let performed=effect.performed(1);let work=effect.performed_work().saturating_sub(before);
        match performed{Ok(true)=>{},Ok(false)=>return crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"shared UTF8 lease exceeded its original work")),work},Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work}}
        crate::RetainedWorkOutcome{result:Ok((Self(self.0.as_ref().map(Arc::clone), self.1),RetainedCloneProgress{copied_items:1,copied_bytes:0,..Default::default()})),work}}
    pub fn as_str(&self)->&str {self.0.as_ref().map_or("",|source|source.as_str())}
    pub fn as_bytes(&self)->&[u8] {self.as_str().as_bytes()}
    pub fn as_ptr(&self)->*const u8 {self.as_str().as_ptr()}
    pub fn len(&self)->usize {self.as_str().len()}
    pub fn is_empty(&self)->bool {self.as_str().is_empty()}
    pub fn has_owner(&self)->bool {self.0.is_some()}
    /// 🔗️ Tests whether both aliases own the same original UTF-8 allocation.
    pub fn same_allocation(&self, other: &Self) -> bool {
        self.0.as_ref().zip(other.0.as_ref()).is_some_and(|(left, right)| Arc::ptr_eq(left, right))
    }
    pub fn original_allocation_bytes(&self)->usize {self.0.as_ref().map_or(0,|source|shared_retirement_allocation_bytes::<String>()+source.capacity())}
}
impl PartialEq for SharedUtf8 {fn eq(&self,other:&Self)->bool{self.as_str()==other.as_str()}}
impl Eq for SharedUtf8 {}
impl PartialOrd for SharedUtf8 {fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(other))}}
impl Ord for SharedUtf8 {fn cmp(&self,other:&Self)->std::cmp::Ordering{self.as_str().cmp(other.as_str())}}
impl std::hash::Hash for SharedUtf8 {fn hash<H:std::hash::Hasher>(&self,state:&mut H){std::hash::Hash::hash(self.as_str(),state)}}
impl std::ops::Deref for SharedUtf8 {type Target=str;fn deref(&self)->&str{self.as_str()}}
impl std::borrow::Borrow<str> for SharedUtf8 {fn borrow(&self)->&str{self.as_str()}}
impl AsRef<str> for SharedUtf8 {fn as_ref(&self)->&str{self.as_str()}}
impl std::fmt::Display for SharedUtf8 {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{self.as_str().fmt(f)}}
impl From<String> for SharedUtf8 {fn from(original:String)->Self{Self::from_funded_arc(Arc::new(original))}}
impl From<&str> for SharedUtf8 {fn from(original:&str)->Self{Self::from(original.to_owned())}}
impl serde::Serialize for SharedUtf8 {fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error>{serializer.serialize_str(self.as_str())}}
impl<'de> serde::Deserialize<'de> for SharedUtf8 {fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{<String as serde::Deserialize>::deserialize(deserializer).map(Self::from)}}
impl RetireOwned for SharedUtf8 {
    type RetirementCursor=ArcLeaseRetirement<String>;
    fn retirement_seed(self)->Self::RetirementCursor{ArcLeaseRetirement::from_source(self.0)}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
    fn retirement_cold_bytes(&self)->Option<usize>{let Some(source)=self.0.as_ref()else{return Some(0)};if Arc::weak_count(source)!=0{return None}Some(if Arc::strong_count(source)>1{0}else{self.original_allocation_bytes()})}
    fn retirement_cold_release(mut self)->Result<usize,Self>{let Some(quote)=self.retirement_cold_bytes()else{return Err(self)};let Some(source)=self.0.take()else{return Ok(quote)};Ok(match Arc::into_inner(source){None=>0,Some(text)=>{let bytes=shared_retirement_allocation_bytes::<String>()+text.capacity();drop(text);bytes}})}
    fn controlled_retirement_supported()->bool{true}
}

#[path="🧬️clone/🦀️.rs"]
mod original_clone;
pub use original_clone::SharedUtf8CloneCursor;


#[path="🎟️native/🦀️.rs"]mod native_receiving;
impl ToValue for SharedUtf8 {fn to_value(&self)->DslValue{DslValue::String(self.as_str().to_owned())}}
impl FromValue for SharedUtf8 {fn from_value(value:DslValue)->Result<Self,ValueError>{<String as FromValue>::from_value(value).map(Self::from)}}
