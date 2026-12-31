//! 🧭️ Native ordinal canonical traversal retains real root-backed projections and paged frontier ownership.
use crate::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText, ArtifactCanonicalJsonScalarBytes as ScalarBytes, canonical_escaped_byte};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind, paged::{PagedMap, PagedUtf8}, retained_clone::{OriginalEffectReply, RetainedCloneBinding, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep, RetainedOwnedProjection, RetainedOwnedProjectionAdmission}};
use semio_framework_value_persistent::list::{PagedList,PagedListReleaseFailure,PagedListReleaseOutcome,PagedListReservationFailure,PagedListReservationOutcome};
use std::mem::size_of;

/// 📏️ Quotes one owning alias of a projected immutable reference: the defining alias placement plus its caller-slot publication.
pub fn retained_alias_demand<T:?Sized+Sync>(child:RetainedCloneRef<'_,T>)->Result<RetirementDemand,ValueError>{
    let mut demand=RetainedOwnedProjectionAdmission::<T>::default().demand(child)?;
    demand.copy_bytes+=size_of::<Option<RetainedCloneBinding>>()+size_of::<Option<std::ptr::NonNull<T>>>()+size_of::<RetainedOwnedProjection<T>>()+size_of::<Option<RetainedOwnedProjection<T>>>();
    demand.depth=demand.depth.max(1);Ok(demand)
}
/// ⛽️ Quotes the Work of binding and publishing one owning alias.
pub fn retained_alias_work_demand<T:?Sized+Sync>(child:RetainedCloneRef<'_,T>)->Result<u64,ValueError>{RetainedOwnedProjectionAdmission::<T>::default().work_demand(child)?.checked_add(1).ok_or_else(||refusal("canonical alias work overflow"))}
/// 🪪️ Binds and publishes one owning alias of a projected reference with both hops charged to its original turn.
pub fn retained_alias<T:?Sized+Sync>(child:RetainedCloneRef<'_,T>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<(RetainedOwnedProjection<T>,RetainedCloneProgress)>,ValueError>{
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),retained_alias_demand(child)?)||effect.remaining_work_units()?<retained_alias_work_demand(child)?{return Ok(None)}
    let mut admission=RetainedOwnedProjectionAdmission::<T>::default();
    let mut slot=None;admission.admit(child,effect,OriginalEffectReply::borrow(&mut slot)?)?;
    let bound=match slot.take(){Some(Ok(RetainedCloneStep::Complete(progress)))=>progress,Some(Err(error))=>return Err(error),_=>return Err(refusal("canonical alias admission was denied after its quote"))};
    let mut output=None;admission.take(&mut output,effect,OriginalEffectReply::borrow(&mut slot)?)?;
    let published=match slot.take(){Some(Ok(RetainedCloneStep::Complete(progress)))=>progress,Some(Err(error))=>return Err(error),_=>return Err(refusal("canonical alias publication was denied after its quote"))};
    let progress=RetainedCloneProgress{copied_items:1,..bound.checked_add(published)?};
    Ok(Some((output.ok_or_else(||refusal("canonical alias publication left no projection"))?,progress)))
}

fn refusal(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, reason) }
fn pay_traversal(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "canonical traversal unit exceeded its original work")) }
}
pub(super) fn work_u64(work:u128)->Result<u64,ValueError>{u64::try_from(work).map_err(|_|refusal("canonical native traversal work exceeds its u64 receipt"))}
pub(super) fn settled<V>(poll:semio_framework_value::OriginalRetirementPoll<V>)->Result<(V,u128),ValueError>{match poll{
 semio_framework_value::RetainedWorkPoll::Pending{..}=>Err(refusal("canonical child close left its producer reply pending inside the step")),
 semio_framework_value::RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(step)=>Ok((step,turn.work)),Err(failure)=>{let progress=failure.retained_progress();let(primary,work,receipt,..)=failure.into_parts();Err(primary.or(work).or(receipt).unwrap_or_else(||refusal("canonical child close refused")).with_retained_progress(progress))}}}}
#[cfg(test)]
#[path="📋️persistent/🧪️tests/🦀️.rs"]
mod persistent_tests;
#[cfg(test)]
#[path = "🧪️tests/🏷️tagged-payload/🦀️.rs"]
mod tagged_payload_tests;

pub trait ArtifactCanonicalJsonTree: Sync + 'static {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError>;
    /// 📥️ Borrows an explicitly authored binary value whose JSON projection is an array of octets.
    fn canonical_tree_octets(&self) -> Option<&[u8]> { None }
    /// 📥️ Borrows an explicitly authored binary value held in separately backed pages, readable only through its source contract.
    fn canonical_tree_octet_source(&self) -> Option<&dyn semio_framework_value::ByteReadSource> { None }
    fn canonical_tree_child(&self, _ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { Err(refusal("canonical tree scalar has no child")) }
    fn canonical_tree_key(&self, _ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { Err(refusal("canonical tree node has no key")) }
}

impl<T:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for semio_framework_value::RetainedPublicationRoot<T>{
 fn canonical_tree_octets(&self)->Option<&[u8]>{(**self).canonical_tree_octets()}
 fn canonical_tree_octet_source(&self)->Option<&dyn semio_framework_value::ByteReadSource>{(**self).canonical_tree_octet_source()}
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{(**self).canonical_tree_node()}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{(**self).canonical_tree_child(ordinal)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{(**self).canonical_tree_key(ordinal)}
}
impl<T: ArtifactCanonicalJsonTree + Send> ArtifactCanonicalJsonTree for semio_framework_value::shared_issuance::SealedShared<T> {
 fn canonical_tree_octets(&self)->Option<&[u8]>{self.get().canonical_tree_octets()}
 fn canonical_tree_octet_source(&self)->Option<&dyn semio_framework_value::ByteReadSource>{self.get().canonical_tree_octet_source()}
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{self.get().canonical_tree_node()}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.get().canonical_tree_child(ordinal)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.get().canonical_tree_key(ordinal)}
}
impl<T: ArtifactCanonicalJsonTree + semio_framework_value::retirement::RetireOwned + Send> ArtifactCanonicalJsonTree for semio_framework_value_persistent::list::persistent::PersistentList<T> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Array(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.get(ordinal).map(|row|row as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical immutable row ordinal is absent"))}
}

impl<const N: usize> ArtifactCanonicalJsonTree for PagedUtf8<N> {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Text(ArtifactCanonicalJsonText::Native(self))) }
}
impl<T: ArtifactCanonicalJsonTree, const N: usize> ArtifactCanonicalJsonTree for PagedList<T, N> {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Array(self.len())) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { self.get(ordinal).map(|value| value as &dyn ArtifactCanonicalJsonTree).ok_or_else(|| refusal("canonical native array ordinal is absent")) }
}
impl<T: ArtifactCanonicalJsonTree, const N: usize> ArtifactCanonicalJsonTree for PagedMap<T, N> {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Object(self.len())) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { self.entry_at(ordinal).map(|(_, value)| value as &dyn ArtifactCanonicalJsonTree).ok_or_else(|| refusal("canonical native object ordinal is absent")) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { self.entry_at(ordinal).map(|(key, _)| ArtifactCanonicalJsonText::Native(key)).ok_or_else(|| refusal("canonical native object key is absent")) }
}
impl ArtifactCanonicalJsonTree for bool { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Bool(*self)) } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ArtifactCanonicalDecimalU64(pub u64);
impl ArtifactCanonicalDecimalU64 {
    pub const fn from_ref(value: &u64) -> &Self {
        unsafe { &*(value as *const u64).cast::<Self>() }
    }
}
impl From<u64> for ArtifactCanonicalDecimalU64 { fn from(value: u64) -> Self { Self(value) } }
impl From<ArtifactCanonicalDecimalU64> for u64 { fn from(value: ArtifactCanonicalDecimalU64) -> u64 { value.0 } }
impl ArtifactCanonicalJsonTree for ArtifactCanonicalDecimalU64 { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::U64Text(self.0)) } }
semio_framework_value::artifact_retire_leaf!(ArtifactCanonicalDecimalU64);
impl semio_framework_value::retained_clone::RetainedClone for ArtifactCanonicalDecimalU64 {
    type Cursor = semio_framework_value::retained_clone::ScalarCursor<Self>;
    fn retained_clone_cursor() -> Self::Cursor { Default::default() }
}
impl semio_framework_value::ToValue for ArtifactCanonicalDecimalU64 { fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.0.to_string()) } }
impl semio_framework_value::FromValue for ArtifactCanonicalDecimalU64 {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, ValueError> {
        match value {
            semio_framework_value::DslValue::String(text) if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) && (text.len() == 1 || !text.starts_with('0')) => text.parse().map(Self).map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "canonical decimal u64 exceeds 64 bits")),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "canonical decimal u64 requires a canonical decimal string")),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ArtifactCanonicalDecimalI64(pub i64);
impl ArtifactCanonicalDecimalI64 {
    pub const fn from_ref(value: &i64) -> &Self {
        unsafe { &*(value as *const i64).cast::<Self>() }
    }
}
impl From<i64> for ArtifactCanonicalDecimalI64 { fn from(value: i64) -> Self { Self(value) } }
impl From<ArtifactCanonicalDecimalI64> for i64 { fn from(value: ArtifactCanonicalDecimalI64) -> i64 { value.0 } }
impl ArtifactCanonicalJsonTree for ArtifactCanonicalDecimalI64 { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::I64Text(self.0)) } }
semio_framework_value::artifact_retire_leaf!(ArtifactCanonicalDecimalI64);
impl semio_framework_value::retained_clone::RetainedClone for ArtifactCanonicalDecimalI64 {
    type Cursor = semio_framework_value::retained_clone::ScalarCursor<Self>;
    fn retained_clone_cursor() -> Self::Cursor { Default::default() }
}
impl semio_framework_value::ToValue for ArtifactCanonicalDecimalI64 { fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.0.to_string()) } }
impl semio_framework_value::FromValue for ArtifactCanonicalDecimalI64 {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, ValueError> {
        match value {
            semio_framework_value::DslValue::String(text) if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) && (text.len() == 1 || !text.starts_with('0')) => text.parse().map(Self).map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "canonical decimal i64 is outside signed 64 bits")),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "canonical decimal i64 requires a canonical decimal string")),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(transparent)]
pub struct ArtifactCanonicalHexWordF32(pub f32);
impl ArtifactCanonicalHexWordF32 {
    pub const fn from_ref(value: &f32) -> &Self {
        unsafe { &*(value as *const f32).cast::<Self>() }
    }
}
impl From<f32> for ArtifactCanonicalHexWordF32 { fn from(value: f32) -> Self { Self(value) } }
impl From<ArtifactCanonicalHexWordF32> for f32 { fn from(value: ArtifactCanonicalHexWordF32) -> f32 { value.0 } }
impl ArtifactCanonicalJsonTree for ArtifactCanonicalHexWordF32 { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::F32HexWord(self.0)) } }
semio_framework_value::artifact_retire_leaf!(ArtifactCanonicalHexWordF32);
impl semio_framework_value::retained_clone::RetainedClone for ArtifactCanonicalHexWordF32 {
    type Cursor = semio_framework_value::retained_clone::ScalarCursor<Self>;
    fn retained_clone_cursor() -> Self::Cursor { Default::default() }
}
impl semio_framework_value::ToValue for ArtifactCanonicalHexWordF32 { fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(format!("{:08x}", self.0.to_bits())) } }
impl semio_framework_value::FromValue for ArtifactCanonicalHexWordF32 {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, ValueError> {
        match value {
            semio_framework_value::DslValue::String(text) if text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) => u32::from_str_radix(&text, 16).map(|bits| Self(f32::from_bits(bits))).map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "canonical hex word exceeds 32 bits")),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "canonical hex word requires eight lowercase hexadecimal digits")),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(transparent)]
pub struct ArtifactCanonicalHexWordArray<const N: usize>(pub [f32; N]);
impl<const N: usize> ArtifactCanonicalHexWordArray<N> {
    pub const fn from_ref(value: &[f32; N]) -> &Self {
        unsafe { &*(value as *const [f32; N]).cast::<Self>() }
    }
}
impl<const N: usize> ArtifactCanonicalJsonTree for ArtifactCanonicalHexWordArray<N> {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Array(N)) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { self.0.get(ordinal).map(|value| ArtifactCanonicalHexWordF32::from_ref(value) as &dyn ArtifactCanonicalJsonTree).ok_or_else(|| refusal("canonical hex word array ordinal is absent")) }
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(transparent)]
pub struct ArtifactCanonicalHexWordList(pub Vec<f32>);
impl ArtifactCanonicalHexWordList {
    pub const fn from_ref(value: &Vec<f32>) -> &Self {
        unsafe { &*(value as *const Vec<f32>).cast::<Self>() }
    }
}
impl ArtifactCanonicalJsonTree for ArtifactCanonicalHexWordList {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Array(self.0.len())) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { self.0.get(ordinal).map(|value| ArtifactCanonicalHexWordF32::from_ref(value) as &dyn ArtifactCanonicalJsonTree).ok_or_else(|| refusal("canonical hex word list ordinal is absent")) }
}
fn canonical_i64_text(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) && (digits.len() == 1 || !digits.starts_with('0')) && text != "-0"
}
impl ArtifactCanonicalJsonTree for u64 { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::U64(*self)) } }
impl ArtifactCanonicalJsonTree for i64 { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::I64(*self)) } }

impl ArtifactCanonicalJsonTree for String { fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::String(self))} }
impl ArtifactCanonicalJsonTree for std::borrow::Cow<'static,str> { fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::String(self))} }
impl ArtifactCanonicalJsonTree for semio_framework_value::SharedUtf8 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::String(&**self))}}
impl ArtifactCanonicalJsonTree for &'static str { fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::String(self))} }
/// 🧬️ Preserves a declared intrinsic byte role while presenting its ordinary JSON array.
#[repr(transparent)]
pub struct ArtifactCanonicalOctets<T>(T);

impl<T> ArtifactCanonicalOctets<T> {
    /// 🫳️ Borrows the original backing through its transparent octet role.
    pub const fn from_ref(value: &T) -> &Self {
        unsafe { &*(value as *const T).cast::<Self>() }
    }
}

impl<T: AsRef<[u8]> + Sync + 'static> ArtifactCanonicalJsonTree for ArtifactCanonicalOctets<T> {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> {
        Ok(Node::Text(ArtifactCanonicalJsonText::Octets(crate::ArtifactCanonicalOctetSource::Slice(self.0.as_ref()))))
    }
    fn canonical_tree_octets(&self) -> Option<&[u8]> {
        Some(self.0.as_ref())
    }
}

/// 🧬️ Preserves a declared intrinsic byte role for octets retained in separately admitted pages.
#[repr(transparent)]
pub struct ArtifactCanonicalPagedOctets<const N: usize>(semio_framework_value::paged::PagedBytes<N>);

impl<const N: usize> ArtifactCanonicalPagedOctets<N> {
    /// 🫳️ Borrows the original pages through their transparent octet role.
    pub const fn from_ref(value: &semio_framework_value::paged::PagedBytes<N>) -> &Self {
        unsafe { &*(value as *const semio_framework_value::paged::PagedBytes<N>).cast::<Self>() }
    }
}

impl<const N: usize> ArtifactCanonicalJsonTree for ArtifactCanonicalPagedOctets<N> {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Text(ArtifactCanonicalJsonText::Octets(crate::ArtifactCanonicalOctetSource::Source(&self.0)))) }
    fn canonical_tree_octet_source(&self) -> Option<&dyn semio_framework_value::ByteReadSource> { Some(&self.0) }
}

impl<T:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for Vec<T> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Array(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.get(ordinal).map(|value|value as &dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical original vector ordinal is absent"))}
}
impl<T:ArtifactCanonicalJsonTree,const N:usize> ArtifactCanonicalJsonTree for [T;N] {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Array(N))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.get(ordinal).map(|value|value as &dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical original fixed array ordinal is absent"))}
}
impl<T:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for Option<T> {
 fn canonical_tree_octets(&self)->Option<&[u8]>{self.as_ref()?.canonical_tree_octets()}
 fn canonical_tree_octet_source(&self)->Option<&dyn semio_framework_value::ByteReadSource>{self.as_ref()?.canonical_tree_octet_source()}
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{self.as_ref().map_or(Ok(Node::Null),|value|value.canonical_tree_node())}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.as_ref().ok_or_else(||refusal("canonical absent optional field has no child"))?.canonical_tree_child(ordinal)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.as_ref().ok_or_else(||refusal("canonical absent optional field has no key"))?.canonical_tree_key(ordinal)}
}
impl<T:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for Box<T> {
 fn canonical_tree_octets(&self)->Option<&[u8]>{self.as_ref().canonical_tree_octets()}
 fn canonical_tree_octet_source(&self)->Option<&dyn semio_framework_value::ByteReadSource>{self.as_ref().canonical_tree_octet_source()}
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{self.as_ref().canonical_tree_node()}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.as_ref().canonical_tree_child(ordinal)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.as_ref().canonical_tree_key(ordinal)}
}
impl ArtifactCanonicalJsonTree for f64 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::F64(*self))}}
impl ArtifactCanonicalJsonTree for i32 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::I64(i64::from(*self)))}}
impl ArtifactCanonicalJsonTree for usize {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::U64(u64::try_from(*self).map_err(|_|refusal("canonical native ordinal exceeds unsigned64"))?))}}
impl ArtifactCanonicalJsonTree for u8 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::U64(u64::from(*self)))}}
impl ArtifactCanonicalJsonTree for u16 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::U64(u64::from(*self)))}}
impl ArtifactCanonicalJsonTree for u32 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::U64(u64::from(*self)))}}
impl ArtifactCanonicalJsonTree for u128 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::U128(*self))}}
impl ArtifactCanonicalJsonTree for i8 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::I64(i64::from(*self)))}}
impl ArtifactCanonicalJsonTree for i16 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::I64(i64::from(*self)))}}
impl ArtifactCanonicalJsonTree for i128 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::I128(*self))}}
impl ArtifactCanonicalJsonTree for isize {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::I64(i64::try_from(*self).map_err(|_|refusal("canonical native ordinal exceeds signed64"))?))}}
impl ArtifactCanonicalJsonTree for f32 {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::F32(*self))}}
static KIND_BOOLEAN:&str="boolean";static KIND_INTEGER:&str="integer";static KIND_DECIMAL:&str="decimal";static KIND_TEXT:&str="text";static KIND_LIST:&str="list";static KIND_SCHEMA:&str="schema";static KIND_ANY:&str="any";
impl ArtifactCanonicalJsonTree for semio_framework_value::ValueType {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{use semio_framework_value::ValueType;Ok(Node::Object(match self{ValueType::List(_)|ValueType::Schema(_)=>2,_=>1}))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{
  use semio_framework_value::ValueType;
  match(ordinal,self){
   (0,ValueType::Boolean)=>Ok(&KIND_BOOLEAN),(0,ValueType::Integer)=>Ok(&KIND_INTEGER),(0,ValueType::Decimal)=>Ok(&KIND_DECIMAL),(0,ValueType::Text)=>Ok(&KIND_TEXT),(0,ValueType::List(_))=>Ok(&KIND_LIST),(0,ValueType::Schema(_))=>Ok(&KIND_SCHEMA),(0,ValueType::Any)=>Ok(&KIND_ANY),
   (1,ValueType::List(inner))=>Ok(inner.as_ref()),(1,ValueType::Schema(identity))=>Ok(identity),
   _=>Err(refusal("canonical value type ordinal is absent")),
  }
 }
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{match(ordinal,self){(0,_)=>Ok("kind".into()),(1,semio_framework_value::ValueType::List(_)|semio_framework_value::ValueType::Schema(_))=>Ok("of".into()),_=>Err(refusal("canonical value type key is absent"))}}
}
impl<K:AsRef<str>+Ord+Sync+'static,V:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for std::collections::BTreeMap<K,V> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.values().nth(ordinal).map(|value|value as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical ordered map ordinal is absent"))}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.keys().nth(ordinal).map(|key|ArtifactCanonicalJsonText::from(key.as_ref())).ok_or_else(||refusal("canonical ordered map key is absent"))}
}
impl<K:AsRef<str>+Ord+Sync+'static,V:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap<K,V>{
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.get_index(ordinal).map(|(_,value)|value as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical retained map ordinal is absent"))}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.get_index(ordinal).map(|(key,_)|ArtifactCanonicalJsonText::from(key.as_ref())).ok_or_else(||refusal("canonical retained map key is absent"))}
}
impl<V:ArtifactCanonicalJsonTree+Send> ArtifactCanonicalJsonTree for semio_framework_value_ordered::ordered::OrderedMap<V> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.entry_at_rank(ordinal).map(|(_,value)|value as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical ordered root ordinal is absent"))}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.entry_at_rank(ordinal).map(|(key,_)|ArtifactCanonicalJsonText::from(key.as_str())).ok_or_else(||refusal("canonical ordered root key is absent"))}
}
impl ArtifactCanonicalJsonTree for semio_framework_value_ordered::ordered::OrderedSet {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Array(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.key_at_rank(ordinal).map(|key|key as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical ordered set ordinal is absent"))}
}
fn hashed_entry<K:AsRef<str>+Ord,V,S>(map:&std::collections::HashMap<K,V,S>,ordinal:usize)->Option<(&K,&V)>{
 if ordinal>=map.len(){return None;}
 map.iter().find(|(candidate,_)|map.keys().filter(|other|other.as_ref()<candidate.as_ref()).count()==ordinal)
}
impl<K:AsRef<str>+Ord+std::hash::Hash+Eq+Sync+'static,V:ArtifactCanonicalJsonTree,S:Sync+'static> ArtifactCanonicalJsonTree for std::collections::HashMap<K,V,S> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{hashed_entry(self,ordinal).map(|(_,value)|value as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical hashed map ordinal is absent"))}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{hashed_entry(self,ordinal).map(|(key,_)|ArtifactCanonicalJsonText::from(key.as_ref())).ok_or_else(||refusal("canonical hashed map key is absent"))}
}
macro_rules! canonical_tuple {
 ($length:literal;$($type:ident:$index:tt),+) => {
  impl<$($type:ArtifactCanonicalJsonTree),+> ArtifactCanonicalJsonTree for ($($type,)+) {
   fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Array($length))}
   fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{match ordinal{$($index=>Ok(&self.$index as&dyn ArtifactCanonicalJsonTree),)+_=>Err(refusal("canonical original tuple ordinal is absent"))}}
  }
 };
}
canonical_tuple!(2;A:0,B:1);
canonical_tuple!(3;A:0,B:1,C:2);
canonical_tuple!(4;A:0,B:1,C:2,D:3);
impl ArtifactCanonicalJsonTree for () {fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Null)}}
impl ArtifactCanonicalJsonTree for semio_framework_value::Number {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(match self{semio_framework_value::Number::UInt(value)=>Node::U64(*value),semio_framework_value::Number::Int(value)=>Node::I64(*value),semio_framework_value::Number::Float(value)=>Node::F64(*value)})}
}
impl ArtifactCanonicalJsonTree for semio_framework_value::DslValue {
 fn canonical_tree_octets(&self)->Option<&[u8]>{match self{Self::Bytes(bytes)=>Some(bytes),_=>None}}
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{
  use semio_framework_value::DslValue;
  Ok(match self{DslValue::Null=>Node::Null,DslValue::Bool(value)=>Node::Bool(*value),DslValue::Number(number)=>return number.canonical_tree_node(),DslValue::String(text)=>Node::String(text),DslValue::Bytes(bytes)=>Node::Text(ArtifactCanonicalJsonText::Octets(crate::ArtifactCanonicalOctetSource::Slice(bytes))),DslValue::Array(items)=>Node::Array(items.len()),DslValue::Object(entries)=>Node::Object(entries.len())})
 }
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{
  use semio_framework_value::DslValue;
  match self{
   DslValue::Array(items)=>items.get(ordinal).map(|item|item as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical dynamic array ordinal is absent")),
   DslValue::Object(entries)=>entries.get(ordinal).map(|(_,item)|item as&dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical dynamic object ordinal is absent")),
   _=>Err(refusal("canonical dynamic scalar has no child")),
  }
 }
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{
  match self{
   semio_framework_value::DslValue::Object(entries)=>entries.get(ordinal).map(|(key,_)|ArtifactCanonicalJsonText::from(key.as_str())).ok_or_else(||refusal("canonical dynamic object key is absent")),
   _=>Err(refusal("canonical dynamic node has no key")),
  }
 }
}

const FLAT_MINIMUM_BYTES: usize = 32;
const FLAT_MAXIMUM_BYTES: usize = 1024;
const FLAT_BYTES_PER_WORK_UNIT: usize = 64;
const FLAT_DEPTH: usize = 16;
const FLAT_WINDOW_BYTES: usize = 256;
const OCTET_PAGE_BYTES: usize = 4096;

fn octet_total(source: crate::ArtifactCanonicalOctetSource<'_>) -> usize { source.byte_len().div_ceil(3) * 4 }

/// 🧮️ Quotes the bytes one bulk octet text run may copy, or none when the frame is not octet text.
fn octet_window(frame: &NativeFrame, page: usize) -> Result<Option<usize>, ValueError> {
    let reference = frame.owner.borrow()?;
    let text = match reference.get().canonical_tree_node()? { Node::Text(text) => text, _ => return Ok(None) };
    let (prefix, source) = match text { ArtifactCanonicalJsonText::Octets(source) => ("", source), ArtifactCanonicalJsonText::PrefixedOctets { prefix, source } => (prefix, source), _ => return Ok(None) };
    let prefix_left = prefix.len().saturating_sub(frame.text.offset).saturating_mul(6);
    let octets_left = octet_total(source).saturating_sub(frame.text.offset.saturating_sub(prefix.len()));
    let pending = if frame.text.phase == 2 { 6 } else { 0 };
    Ok(Some(prefix_left.saturating_add(octets_left).saturating_add(pending).saturating_add(2).min(page)))
}

/// 🔤️ Emits one run of the padded base64 literal of the octets, quotes included, and advances the text state.
fn octet_text_run(state: &mut TextState, source: crate::ArtifactCanonicalOctetSource<'_>, output: &mut [u8]) -> usize {
    let total = octet_total(source);
    let mut at = 0;
    if state.phase == 0 && at < output.len() { output[at] = b'"'; at += 1; state.phase = 1; }
    while state.phase == 1 && at < output.len() {
        if state.offset >= total { output[at] = b'"'; at += 1; state.phase = 3; break; }
        let mut raw = [0u8; 3];
        let count = source.read_bytes(state.offset / 4 * 3, &mut raw);
        let word = semio_framework_value::bytes::base64_word(&raw[..count]);
        for position in state.offset % 4..4 {
            if at >= output.len() { break; }
            output[at] = word[position]; at += 1; state.offset += 1;
        }
    }
    at
}

fn put(output: &mut [u8], at: &mut usize, byte: u8) -> bool {
    match output.get_mut(*at) { Some(slot) => { *slot = byte; *at += 1; true } None => false }
}

fn flat_text(text: ArtifactCanonicalJsonText<'_>, output: &mut [u8]) -> Result<Option<usize>, ValueError> {
    let (mut at, mut chunk, mut offset) = (0, 0, 0);
    if !put(output, &mut at, b'"') { return Ok(None); }
    while let Some(byte) = text.next_byte(&mut chunk, &mut offset).map_err(refusal)? {
        let mut index = 0;
        while let Some(escaped) = canonical_escaped_byte(byte, index) { if !put(output, &mut at, escaped) { return Ok(None); } index += 1; }
    }
    Ok(put(output, &mut at, b'"').then_some(at))
}

fn flat_encode(tree: &dyn ArtifactCanonicalJsonTree, output: &mut [u8], depth: usize) -> Result<Option<usize>, ValueError> {
    let mut at = 0;
    match tree.canonical_tree_node()? {
        Node::Array(length) => {
            if depth == 0 && length != 0 { return Ok(None); }
            if !put(output, &mut at, b'[') { return Ok(None); }
            for ordinal in 0..length {
                if ordinal != 0 && !put(output, &mut at, b',') { return Ok(None); }
                match flat_encode(tree.canonical_tree_child(ordinal)?, &mut output[at..], depth - 1)? { Some(written) => at += written, None => return Ok(None) }
            }
            Ok(put(output, &mut at, b']').then_some(at))
        }
        Node::Object(length) => {
            if depth == 0 && length != 0 { return Ok(None); }
            if !put(output, &mut at, b'{') { return Ok(None); }
            for ordinal in 0..length {
                if ordinal != 0 && !put(output, &mut at, b',') { return Ok(None); }
                match flat_text(tree.canonical_tree_key(ordinal)?, &mut output[at..])? { Some(written) => at += written, None => return Ok(None) }
                if !put(output, &mut at, b':') { return Ok(None); }
                match flat_encode(tree.canonical_tree_child(ordinal)?, &mut output[at..], depth - 1)? { Some(written) => at += written, None => return Ok(None) }
            }
            Ok(put(output, &mut at, b'}').then_some(at))
        }
        Node::String(text) => flat_text(text.into(), output),
        Node::Text(text) => flat_text(text, output),
        scalar => {
            let mut bytes = ScalarBytes { bytes: [0; 64], length: 0 };
            bytes.write_node(scalar)?;
            match output.get_mut(..bytes.length) { Some(window) => { window.copy_from_slice(&bytes.bytes[..bytes.length]); Ok(Some(bytes.length)) } None => Ok(None) }
        }
    }
}

fn flat_run(frame: &mut NativeFrame, output: &mut [u8], fallback_work: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<usize>, ValueError> {
    let limit = effect.grant();
    let work = effect.remaining_work_units()?.saturating_sub(fallback_work);
    let work_bytes = usize::try_from(work).unwrap_or(usize::MAX).saturating_mul(FLAT_BYTES_PER_WORK_UNIT);
    let window = output.len().min(limit.maximum_copy_bytes).min(FLAT_MAXIMUM_BYTES).min(work_bytes);
    if window < FLAT_MINIMUM_BYTES { return Ok(None); }
    let depth = limit.maximum_depth.saturating_sub(1).min(FLAT_DEPTH);
    let mut scratch = [0; FLAT_MAXIMUM_BYTES];
    let bytes = &mut scratch[..window];
    let pay = |effect: &mut RetainedAllocationEffect<'_>| {
        if effect.performed(window.div_ceil(FLAT_BYTES_PER_WORK_UNIT) as u64)? { return Ok(()); }
        Err(ValueError::literal(ValueRefusalKind::WorkLimit, "canonical flat traversal exceeded its original Work"))
    };
    let written: Result<Option<usize>, ValueError> = match frame.phase {
        Phase::Inspect => {
            pay(effect)?;
            let written = { let reference = frame.owner.borrow()?; flat_encode(reference.get(), bytes, depth)? };
            if written.is_some() { frame.phase = Phase::Complete; }
            Ok(written)
        }
        Phase::ArrayNext if frame.ordinal < frame.length && depth != 0 => {
            pay(effect)?;
            let (mut at, mut count) = (0, 0);
            {
                let reference = frame.owner.borrow()?;
                let array = reference.get();
                while frame.ordinal + count < frame.length {
                    let ordinal = frame.ordinal + count;
                    let start = at;
                    if ordinal != 0 && !put(bytes, &mut at, b',') { break; }
                    match flat_encode(array.canonical_tree_child(ordinal)?, &mut bytes[at..], depth - 1)? { Some(written) => { at += written; count += 1; } None => { at = start; break; } }
                }
            }
            frame.ordinal += count;
            Ok((count != 0).then_some(at))
        }
        Phase::ObjectNext if frame.ordinal < frame.length && depth != 0 => {
            pay(effect)?;
            let (mut at, mut count, mut prefixed) = (0, 0, false);
            {
                let reference = frame.owner.borrow()?;
                let object = reference.get();
                while frame.ordinal + count < frame.length {
                    let ordinal = frame.ordinal + count;
                    let start = at;
                    if ordinal != 0 && !put(bytes, &mut at, b',') { break; }
                    match flat_text(object.canonical_tree_key(ordinal)?, &mut bytes[at..])? { Some(written) => at += written, None => { at = start; break; } }
                    if !put(bytes, &mut at, b':') { at = start; break; }
                    match flat_encode(object.canonical_tree_child(ordinal)?, &mut bytes[at..], depth - 1)? {
                        Some(written) => { at += written; count += 1; }
                        None if start == 0 => { prefixed = true; break; }
                        None => { at = start; break; }
                    }
                }
            }
            frame.ordinal += count;
            if prefixed { frame.phase = Phase::ObjectChild; }
            Ok((at != 0).then_some(at))
        }
        Phase::Text => {
            pay(effect)?;
            let reference = frame.owner.borrow()?;
            let text = match reference.get().canonical_tree_node()? { Node::String(text) => text.into(), Node::Text(text) => text, _ => return Err(refusal("canonical native text role changed")) };
            let mut at = 0;
            while at < bytes.len() && frame.text.phase != 3 { if let Some(byte) = frame.text.step(text)? { bytes[at] = byte; at += 1; } }
            if frame.text.phase == 3 { frame.phase = Phase::Complete; }
            Ok((at != 0).then_some(at))
        }
        _ => Ok(None),
    };
    let written = written?;
    if let Some(length) = written {
        output[..length].copy_from_slice(&bytes[..length]);
    }
    Ok(written)
}

/// 📦️ Emits an escaped UTF-8 prefix before the bounded base64 run.
fn prefixed_octet_text_run(state: &mut TextState, prefix: &str, source: crate::ArtifactCanonicalOctetSource<'_>, output: &mut [u8]) -> Result<usize, ValueError> {
    let mut at = 0;
    let text = ArtifactCanonicalJsonText::PrefixedOctets { prefix, source };
    while at < output.len() && (state.phase == 0 || state.phase == 2 || state.offset < prefix.len()) {
        if let Some(byte) = state.step(text)? { output[at] = byte; at += 1; }
    }
    if at < output.len() && state.phase == 1 {
        state.offset -= prefix.len();
        at += octet_text_run(state, source, &mut output[at..]);
        state.offset += prefix.len();
    }
    Ok(at)
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[doc(hidden)]
pub enum Phase { Inspect, Scalar, Text, ArrayStart, ArrayNext, ArrayChild, ArrayEnd, ObjectStart, ObjectNext, ObjectKey, ObjectColon, ObjectColonSpace, ObjectChild, ObjectEnd, PrettyLine, PrettyIndent, WordStart, WordKey, WordValue, Complete }

#[derive(Default)]
struct TextState { chunk: usize, offset: usize, pub phase: u8, original: u8, escaped: usize }
impl TextState {
    fn step(&mut self, text: ArtifactCanonicalJsonText<'_>) -> Result<Option<u8>, ValueError> {
        match self.phase {
            0 => { self.phase = 1; Ok(Some(b'"')) }
            1 => match text.next_byte(&mut self.chunk, &mut self.offset).map_err(refusal)? {
                Some(byte) => { self.original = byte; self.escaped = 0; self.phase = 2; Ok(None) }
                None => { self.phase = 3; Ok(Some(b'"')) }
            },
            2 => { let byte = canonical_escaped_byte(self.original, self.escaped).ok_or_else(|| refusal("canonical native escape offset is absent"))?; self.escaped += 1; if canonical_escaped_byte(self.original, self.escaped).is_none() { self.phase = 1; } Ok(Some(byte)) }
            _ => Err(refusal("canonical native text advanced after terminal quote")),
        }
    }
}

#[doc(hidden)]
pub struct NativeFrame {
    pub owner: RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>,
    pub phase: Phase,
    ordinal: usize,
    pub length: usize,
    scalar: ScalarBytes,
    offset: usize,
    pub text: TextState,
    indent: usize,
    indent_target: Phase,
}
impl NativeFrame {
    fn child_pending(&self, pretty: bool) -> bool {
        matches!(self.phase, Phase::ArrayChild | Phase::ObjectChild)
            || !pretty && self.phase == Phase::ArrayNext && self.ordinal == 0 && self.ordinal < self.length
    }
    fn new(owner: RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>) -> Self { Self { owner, phase: Phase::Inspect, ordinal: 0, length: 0, scalar: ScalarBytes { bytes: [0; 64], length: 0 }, offset: 0, text: TextState::default(), indent: 0, indent_target: Phase::Complete } }
    fn pretty_line(&mut self, depth: usize, target: Phase) -> Result<(), ValueError> {
        self.indent = depth.checked_mul(2).ok_or_else(|| refusal("pretty JSON indentation exceeds addressable size"))?;
        self.indent_target = target;
        self.phase = Phase::PrettyLine;
        Ok(())
    }
    fn closure_demand(&self) -> Result<RetirementDemand, ValueError> {
        let copy_bytes = self.owner.next_close_copy_byte_demand()?;
        Ok(RetirementDemand { copy_bytes, capacity_bytes: self.owner.next_close_capacity_byte_demand(copy_bytes)?, release_bytes: self.owner.next_close_release_byte_demand()?, depth: self.owner.next_close_depth_demand()? })
    }
}

fn pretty_scalar(tree:&dyn ArtifactCanonicalJsonTree,depth:usize,words:bool,output:&mut[u8])->Result<Option<(usize,usize)>,ValueError>{
    match tree.canonical_tree_node()?{
        Node::Array(0)|Node::Object(0)=>Ok(flat_encode(tree,output,0)?.map(|length|(length,0))),
        Node::Array(_)|Node::Object(_)=>Ok(None),
        Node::F64(value) if words=>{
            let indent=depth.checked_mul(2).ok_or_else(||refusal("pretty JSON indentation exceeds addressable size"))?;
            let size=indent.checked_mul(2).and_then(|n|n.checked_add(32)).ok_or_else(||refusal("pretty JSON indentation exceeds addressable size"))?;
            if output.len()<size{return Ok(None)}
            let mut at=0;
            output[at..at+2].copy_from_slice(b"{\n");at+=2;
            output[at..at+indent+2].fill(b' ');at+=indent+2;
            output[at..at+9].copy_from_slice(b"\"bits\": \"");at+=9;
            let bits=value.to_bits();let hex=b"0123456789abcdef";
            for index in 0..16{output[at+index]=hex[((bits>>((15-index)*4))&15)as usize]}
            at+=16;output[at..at+2].copy_from_slice(b"\"\n");at+=2;
            output[at..at+indent].fill(b' ');at+=indent;output[at]=b'}';at+=1;
            Ok(Some((at,0)))
        }
        Node::String(text)=>Ok(flat_text(text.into(),output)?.map(|length|(length,0))),
        Node::Text(text)=>Ok(flat_text(text,output)?.map(|length|(length,0))),
        scalar=>{
            let mut bytes=ScalarBytes{bytes:[0;64],length:0};bytes.write_node(scalar)?;
            match output.get_mut(..bytes.length){Some(window)=>{window.copy_from_slice(&bytes.bytes[..bytes.length]);Ok(Some((bytes.length,bytes.length)))},None=>Ok(None)}
        }
    }
}

fn pretty_run(frame:&mut NativeFrame,depth:usize,words:bool,output:&mut[u8],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(usize,usize)>,ValueError>{
    if matches!(frame.phase,Phase::Inspect|Phase::ArrayChild|Phase::ObjectChild|Phase::Complete){return Ok(None)}
    let work=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX).saturating_mul(FLAT_BYTES_PER_WORK_UNIT);
    let window=output.len().min(effect.grant().maximum_copy_bytes/2).min(FLAT_MAXIMUM_BYTES).min(work);
    if window<2{return Ok(None)}
    if !effect.performed(window.div_ceil(FLAT_BYTES_PER_WORK_UNIT) as u64)?{return Ok(None)}
    let mut scratch=[0;FLAT_MAXIMUM_BYTES];
    let mut length=0;let mut scalar_copies=0;
    while length<window{
    let available=window-length;
    match frame.phase{
        Phase::Scalar|Phase::WordValue=>{
            let count=available.min(frame.scalar.length-frame.offset);
            scratch[length..length+count].copy_from_slice(&frame.scalar.bytes[frame.offset..frame.offset+count]);
            frame.offset+=count;length+=count;
            if frame.offset==frame.scalar.length{if frame.phase==Phase::WordValue{frame.pretty_line(depth-1,Phase::ObjectEnd)?}else{frame.phase=Phase::Complete}}
        }
        Phase::WordKey=>{
            let key=b"\"bits\": ";let count=available.min(key.len()-frame.offset);
            scratch[length..length+count].copy_from_slice(&key[frame.offset..frame.offset+count]);frame.offset+=count;length+=count;
            if frame.offset==key.len(){frame.offset=0;frame.phase=Phase::WordValue}
        }
        Phase::PrettyIndent=>{
            let count=available.min(frame.indent);scratch[length..length+count].fill(b' ');frame.indent-=count;length+=count;
            if frame.indent==0{frame.phase=frame.indent_target}
        }
        Phase::Text|Phase::ObjectKey=>{
            let reference=frame.owner.borrow()?;
            let text=if frame.phase==Phase::ObjectKey{reference.get().canonical_tree_key(frame.ordinal)?}else{match reference.get().canonical_tree_node()?{Node::String(text)=>text.into(),Node::Text(text)=>text,_=>return Err(refusal("pretty JSON text role changed"))}};
            while length<window&&frame.text.phase!=3{if let Some(byte)=frame.text.step(text)?{scratch[length]=byte;length+=1}}
            if frame.text.phase==3{frame.phase=if frame.phase==Phase::ObjectKey{Phase::ObjectColon}else{Phase::Complete}}
        }
        Phase::ArrayStart=>{scratch[length]=b'[';length+=1;if frame.length!=0{frame.pretty_line(depth,Phase::ArrayChild)?}else{frame.phase=Phase::ArrayNext}}
        Phase::ArrayNext=>{if frame.ordinal==frame.length{if frame.length!=0{frame.pretty_line(depth-1,Phase::ArrayEnd)?}else{frame.phase=Phase::ArrayEnd}}else{scratch[length]=b',';length+=1;frame.pretty_line(depth,Phase::ArrayChild)?}}
        Phase::ArrayEnd=>{scratch[length]=b']';length+=1;frame.phase=Phase::Complete}
        Phase::ObjectStart=>{scratch[length]=b'{';length+=1;frame.phase=Phase::ObjectNext}
        Phase::ObjectNext=>{if frame.ordinal==frame.length{if frame.length!=0{frame.pretty_line(depth-1,Phase::ObjectEnd)?}else{frame.phase=Phase::ObjectEnd}}else{frame.text=TextState::default();if frame.ordinal!=0{scratch[length]=b',';length+=1}frame.pretty_line(depth,Phase::ObjectKey)?}}
        Phase::ObjectColon=>{scratch[length]=b':';length+=1;frame.phase=Phase::ObjectColonSpace}
        Phase::ObjectColonSpace=>{scratch[length]=b' ';length+=1;frame.phase=Phase::ObjectChild}
        Phase::ObjectEnd=>{scratch[length]=b'}';length+=1;frame.phase=Phase::Complete}
        Phase::PrettyLine=>{scratch[length]=b'\n';length+=1;frame.phase=if frame.indent==0{frame.indent_target}else{Phase::PrettyIndent}}
        Phase::WordStart=>{scratch[length]=b'{';length+=1;frame.pretty_line(depth,Phase::WordKey)?}
        Phase::ArrayChild|Phase::ObjectChild=>{
            if effect.grant().maximum_depth<2||effect.remaining_work_units()?==0{break}
            if !effect.performed(1)?{break}
            let reference=frame.owner.borrow()?;
            let child=reference.get().canonical_tree_child(frame.ordinal)?;
            let Some((written,copies))=pretty_scalar(child,depth,words,&mut scratch[length..window])? else{break};
            length+=written;scalar_copies+=copies;frame.ordinal+=1;
            frame.phase=if frame.phase==Phase::ObjectChild{Phase::ObjectNext}else{Phase::ArrayNext};
        }
        Phase::Inspect|Phase::Complete=>break,
    }}
    output[..length].copy_from_slice(&scratch[..length]);Ok(Some((length,length+scalar_copies)))
}

pub struct ArtifactCanonicalJsonTreeStep { pub ownership: RetainedCloneStep, pub written_bytes: usize }

pub struct ArtifactCanonicalJsonTreeCursor {
    #[doc(hidden)] pub frames: PagedList<NativeFrame, {usize::MAX}>,
    #[doc(hidden)] pub pending: Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>,
    #[doc(hidden)] pub closing: bool,
    pretty: bool,
    f64_words: bool,
    last_turn_work:u64,
}

impl ArtifactCanonicalJsonTreeCursor {
    pub fn constructor_demand() -> RetirementDemand { RetirementDemand { depth: 1, ..Default::default() } }
    pub fn admit(owner: RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>, grant: RetainedCloneGrant) -> Result<(Self, RetainedCloneProgress), (ValueError, RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>)> {
        Self::admit_format(owner, grant, false, false)
    }
    /// 🎀️ Admits a two-space pretty cursor over the original tree.
    pub fn admit_pretty(owner: RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>, grant: RetainedCloneGrant) -> Result<(Self, RetainedCloneProgress), (ValueError, RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>)> {
        Self::admit_format(owner, grant, true, false)
    }
    /// 🧬️ Admits a pretty cursor that presents each declared f64 as its exact binary64 word object.
    pub fn admit_pretty_f64_words(owner: RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>, grant: RetainedCloneGrant) -> Result<(Self, RetainedCloneProgress), (ValueError, RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>)> {
        Self::admit_format(owner, grant, true, true)
    }
    fn admit_format(owner: RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>, grant: RetainedCloneGrant, pretty: bool, f64_words: bool) -> Result<(Self, RetainedCloneProgress), (ValueError, RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>)> {
        let demand = Self::constructor_demand();
        if !Self::admitted(demand, grant) { return Err((ValueError::literal(ValueRefusalKind::WorkLimit, "canonical tree constructor requires original alias transfer admission"), owner)); }
        Ok((Self { frames: PagedList::empty(), pending: Some(owner), closing: false, pretty, f64_words, last_turn_work:0 }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn admitted(demand: RetirementDemand, grant: RetainedCloneGrant) -> bool { grant.maximum_items != 0 && demand.copy_bytes <= grant.maximum_copy_bytes && demand.capacity_bytes <= grant.maximum_capacity_bytes && demand.release_bytes <= grant.maximum_release_bytes && demand.depth <= grant.maximum_depth }
    fn pending_closure_demand(&self) -> Result<RetirementDemand, ValueError> {
        let owner = self.pending.as_ref().ok_or_else(|| refusal("canonical pending alias is absent"))?;
        if owner.terminal_is_empty() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        let copy_bytes = owner.next_close_copy_byte_demand()?;
        Ok(RetirementDemand { copy_bytes, capacity_bytes: owner.next_close_capacity_byte_demand(copy_bytes)?, release_bytes: owner.next_close_release_byte_demand()?, depth: owner.next_close_depth_demand()? })
    }

    /// 📐️ Quotes the next turn with the default octet page.
    pub fn next_demand(&self) -> Result<RetirementDemand, ValueError> { self.next_demand_within(OCTET_PAGE_BYTES) }

    /// 📐️ Quotes the next turn when a bulk octet text run may copy at most `page` bytes.
    pub fn next_demand_within(&self, page: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if self.pending.is_some() {
            if self.closing { return self.pending_closure_demand(); }
            if !self.frames.has_reserved_slot() { return Ok(RetirementDemand { copy_bytes: self.frames.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: self.frames.next_allocation_bytes().map_err(ValueError::from)?, depth: self.frames.next_reserve_depth_demand().map_err(ValueError::from)?.max(1), ..Default::default() }); }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if let Some(frame) = self.frames.last() {
            if self.closing || frame.phase == Phase::Complete {
                if frame.owner.terminal_is_empty() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
                return frame.closure_demand();
            }
            if frame.child_pending(self.pretty) { return retained_alias_demand(frame.owner.borrow()?); }
            let copy_bytes = match frame.phase {
                Phase::Inspect => frame.scalar.bytes.len(),
                Phase::ObjectNext if !self.pretty && frame.ordinal < frame.length && frame.ordinal == 0 => 0,
                Phase::ArrayNext if !self.pretty && frame.ordinal != 0 && frame.ordinal < frame.length => FLAT_WINDOW_BYTES,
                Phase::Text => octet_window(frame, page)?.unwrap_or(1),
                _ => 1,
            };
            return Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: self.frames.next_release_copy_byte_demand().map_err(ValueError::from)?, release_bytes: self.frames.next_release_allocation_bytes().map_err(ValueError::from)?, depth: self.frames.next_release_depth_demand().map_err(ValueError::from)?, ..Default::default() })
    }

    pub fn last_turn_work(&self)->u64{self.last_turn_work}
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn terminal_is_empty(&self) -> bool { self.pending.is_none() && self.frames.is_empty() && self.frames.allocated_bytes() == 0 }
    pub fn is_complete(&self) -> bool { !self.closing && self.terminal_is_empty() }

    pub fn advance(&mut self, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<ArtifactCanonicalJsonTreeStep, ValueError> {
        let started = effect.performed_work();
        let result = self.advance_one(output, effect);
        self.last_turn_work = work_u64(effect.performed_work() - started)?;
        result
    }

    fn advance_one(&mut self, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<ArtifactCanonicalJsonTreeStep, ValueError> {
        let grant = effect.grant();
        let pending = || ArtifactCanonicalJsonTreeStep { ownership: RetainedCloneStep::Progress(Default::default()), written_bytes: 0 };
        if self.terminal_is_empty() { return Ok(ArtifactCanonicalJsonTreeStep { ownership: RetainedCloneStep::Complete(Default::default()), written_bytes: 0 }); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0 { return Ok(pending()); }
        let demand = self.next_demand()?;
        if !Self::admitted(demand, grant) { return Ok(pending()); }
        let mut progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        let mut written_bytes = 0;
        if self.pending.is_some() {
            if self.closing {
                if let Some(pending)=self.pending.as_mut().filter(|pending|!pending.terminal_is_empty()) { progress=settled(pending.close_step(demand.copy_bytes,effect))?.0.progress(); }
                else { pay_traversal(effect)?; self.pending = None; progress.copied_bytes = demand.copy_bytes; }
            } else if !self.frames.has_reserved_slot() {
                let turn=self.frames.reserve_one(effect);
                progress=match turn.result{Ok(PagedListReservationOutcome::Denied)=>Default::default(),Ok(PagedListReservationOutcome::Ready(step))=>RetainedCloneProgress{copied_items:usize::from(step.progressed),copied_bytes:step.placed_bytes,retained_capacity_bytes:step.allocated_bytes,..Default::default()},Err(PagedListReservationFailure::Work(error))=>return Err(error),Err(PagedListReservationFailure::Allocation{error,..})=>{let progress=RetainedCloneProgress{retained_capacity_bytes:error.allocated_bytes,..Default::default()};return Err(ValueError::from(error.refusal()).with_retained_progress(progress))}};
            } else {
                pay_traversal(effect)?;
                let frame = NativeFrame::new(self.pending.take().unwrap());
                self.frames.push_reserved(frame).unwrap_or_else(|_| unreachable!("canonical frontier reserved its exact native slot"));
                progress.copied_bytes = demand.copy_bytes;
            }
        } else if !self.frames.is_empty() {
            let depth = self.frames.len();
            let frame = self.frames.last_mut().unwrap();
            if self.closing || frame.phase == Phase::Complete {
                if frame.owner.terminal_is_empty() { pay_traversal(effect)?; drop(self.frames.pop().unwrap()); progress.copied_bytes = demand.copy_bytes; }
                else { progress=settled(frame.owner.close_step(demand.copy_bytes,effect))?.0.progress(); }
            } else {
                let child_pending = frame.child_pending(self.pretty);
                let work = if child_pending {
                    retained_alias_work_demand(frame.owner.borrow()?)?.checked_add(1).ok_or_else(|| refusal("canonical child traversal work overflow"))?
                } else { 1 };
                if effect.remaining_work_units()? < work { return Ok(pending()); }
                if frame.phase == Phase::Text {
                    let window = output.len().min(grant.maximum_copy_bytes).min(semio_framework_value::retained_clone::RETAINED_CLONE_BULK_PAGE_BYTES);
                    let units = window.div_ceil(FLAT_BYTES_PER_WORK_UNIT) as u64;
                    let source = { let reference = frame.owner.borrow()?; match reference.get().canonical_tree_node()? { Node::Text(ArtifactCanonicalJsonText::Octets(source)) => Some(("", source)), Node::Text(ArtifactCanonicalJsonText::PrefixedOctets { prefix, source }) => Some((prefix, source)), _ => None } };
                    if let Some((prefix, source)) = source { if window != 0 && effect.remaining_work_units()? >= units {
                        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "canonical octet text exceeded its original Work")); }
                        let written_bytes = prefixed_octet_text_run(&mut frame.text, prefix, source, &mut output[..window])?;
                        if frame.text.phase == 3 { frame.phase = Phase::Complete; }
                        progress.copied_bytes = written_bytes;
                        return Ok(ArtifactCanonicalJsonTreeStep { ownership: RetainedCloneStep::Progress(progress), written_bytes });
                    }}
                }
                if self.pretty { if let Some((written_bytes,copied_bytes))=pretty_run(frame,depth,self.f64_words,output,effect)? {
                    progress.copied_bytes=copied_bytes;
                    return Ok(ArtifactCanonicalJsonTreeStep{ownership:RetainedCloneStep::Progress(progress),written_bytes});
                }}
                if !self.pretty { if let Some(written_bytes) = flat_run(frame, output, work, effect)? {
                    progress.copied_bytes = written_bytes;
                    return Ok(ArtifactCanonicalJsonTreeStep { ownership: RetainedCloneStep::Progress(progress), written_bytes });
                }}
                if output.is_empty() && frame.phase != Phase::Inspect && !child_pending { return Ok(pending()); }
                pay_traversal(effect)?;
                let byte = match frame.phase {
                    Phase::Inspect => {
                        let reference = frame.owner.borrow()?;
                        let node = reference.get().canonical_tree_node()?;
                        match node {
                            Node::Array(length) => { frame.length = length; frame.phase = Phase::ArrayStart; }
                            Node::Object(length) => { frame.length = length; frame.phase = Phase::ObjectStart; }
                            Node::String(_) | Node::Text(_) => frame.phase = Phase::Text,
                            Node::F64(value) if self.f64_words => {
                                let hex = b"0123456789abcdef";
                                let bits = value.to_bits();
                                frame.scalar.bytes[0] = b'"';
                                for index in 0..16 { frame.scalar.bytes[index + 1] = hex[((bits >> ((15 - index) * 4)) & 15) as usize]; }
                                frame.scalar.bytes[17] = b'"';
                                frame.scalar.length = 18;
                                progress.copied_bytes = 18;
                                frame.phase = Phase::WordStart;
                            }
                            scalar => { progress = frame.scalar.write_node(scalar)?; frame.phase = Phase::Scalar; }
                        }
                        None
                    }
                    _ if child_pending => {
                        let ordinal = frame.ordinal;
                        let projected = frame.owner.borrow()?.try_project(ordinal, |node| node.canonical_tree_child(ordinal))?;
                        let Some((child, alias_progress)) = retained_alias(projected, effect)? else { return Err(refusal("canonical child alias was denied after admission")); };
                        self.pending = Some(child);
                        progress = alias_progress;
                        frame.ordinal += 1;
                        frame.phase = if frame.phase == Phase::ObjectChild { Phase::ObjectNext } else { Phase::ArrayNext };
                        progress.copied_bytes = demand.copy_bytes;
                        None
                    }
                    Phase::Scalar => {
                        let byte = frame.scalar.bytes[frame.offset]; frame.offset += 1;
                        if frame.offset == frame.scalar.length { frame.phase = Phase::Complete; }
                        Some(byte)
                    }
                    Phase::Text => {
                        let reference = frame.owner.borrow()?;
                        let text = match reference.get().canonical_tree_node()? { Node::String(text) => text.into(), Node::Text(text) => text, _ => return Err(refusal("canonical native text role changed")) };
                        let byte = frame.text.step(text)?;
                        if frame.text.phase == 3 { frame.phase = Phase::Complete; }
                        byte
                    }
                    Phase::ArrayStart => { if self.pretty && frame.length != 0 { frame.pretty_line(depth, Phase::ArrayChild)?; } else { frame.phase = Phase::ArrayNext; } Some(b'[') }
                    Phase::ArrayNext => { if frame.ordinal == frame.length { if self.pretty && frame.length != 0 { frame.pretty_line(depth - 1, Phase::ArrayEnd)?; None } else { frame.phase = Phase::Complete; Some(b']') } } else { if self.pretty { frame.pretty_line(depth, Phase::ArrayChild)?; } else { frame.phase = Phase::ArrayChild; } Some(b',') } }
                    Phase::ArrayEnd => { frame.phase = Phase::Complete; Some(b']') }
                    Phase::ObjectStart => { frame.phase = Phase::ObjectNext; Some(b'{') }
                    Phase::ObjectNext => {
                        if frame.ordinal == frame.length { if self.pretty && frame.length != 0 { frame.pretty_line(depth - 1, Phase::ObjectEnd)?; None } else { frame.phase = Phase::Complete; Some(b'}') } }
                        else { frame.text = TextState::default(); if self.pretty { frame.pretty_line(depth, Phase::ObjectKey)?; } else { frame.phase = Phase::ObjectKey; } if frame.ordinal != 0 { Some(b',') } else { None } }
                    }
                    Phase::ObjectKey => {
                        let reference = frame.owner.borrow()?;
                        let text = reference.get().canonical_tree_key(frame.ordinal)?;
                        let byte = frame.text.step(text)?;
                        if frame.text.phase == 3 { frame.phase = Phase::ObjectColon; }
                        byte
                    }
                    Phase::ObjectColon => { frame.phase = if self.pretty { Phase::ObjectColonSpace } else { Phase::ObjectChild }; Some(b':') }
                    Phase::ObjectColonSpace => { frame.phase = Phase::ObjectChild; Some(b' ') }
                    Phase::ObjectEnd => { frame.phase = Phase::Complete; Some(b'}') }
                    Phase::PrettyLine => { frame.phase = if frame.indent == 0 { frame.indent_target } else { Phase::PrettyIndent }; Some(b'\n') }
                    Phase::PrettyIndent => { frame.indent -= 1; if frame.indent == 0 { frame.phase = frame.indent_target; } Some(b' ') }
                    Phase::WordStart => { frame.pretty_line(depth, Phase::WordKey)?; Some(b'{') }
                    Phase::WordKey => { let byte = b"\"bits\": "[frame.offset]; frame.offset += 1; if frame.offset == 8 { frame.offset = 0; frame.phase = Phase::WordValue; } Some(byte) }
                    Phase::WordValue => { let byte = frame.scalar.bytes[frame.offset]; frame.offset += 1; if frame.offset == frame.scalar.length { frame.pretty_line(depth - 1, Phase::ObjectEnd)?; } Some(byte) }
                    _ => return Err(refusal("canonical native traversal phase is invalid")),
                };
                if demand.copy_bytes == 1 && progress.copied_bytes == 0 { progress.copied_bytes = 1; }
                if let Some(byte) = byte { output[0] = byte; written_bytes = 1; }
            }
        } else {
            let turn=self.frames.release_empty_page(effect);
            match turn.result{Ok(PagedListReleaseOutcome::Denied)=>progress=Default::default(),Ok(PagedListReleaseOutcome::Ready(step))=>progress.released_bytes=step.released_allocation_bytes,Err(PagedListReleaseFailure::Work(error))=>return Err(error),Err(PagedListReleaseFailure::Release(error))=>return Err(ValueError::from(error))}
        }
        Ok(ArtifactCanonicalJsonTreeStep { ownership: if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }, written_bytes })
    }

    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.begin_close(); Ok(self.advance(&mut [], effect)?.ownership) }
}
impl Drop for ArtifactCanonicalJsonTreeCursor { fn drop(&mut self) { assert!(self.terminal_is_empty() || std::thread::panicking(), "canonical native traversal requires exact frontier closure"); } }


#[path="📨️wire/🦀️.rs"]
mod original_wire;
pub use original_wire::{ArtifactCanonicalJsonTreeWireCursor,ArtifactCanonicalJsonTreeWireStep};

#[cfg(feature = "testkit")]
#[doc(hidden)]
pub mod testkit {
    use super::*;
    pub use super::original_wire::testkit as wire;
    pub type Phase = super::Phase;
    pub const FLAT_DEPTH: usize = super::FLAT_DEPTH;
    pub const FLAT_MINIMUM_BYTES: usize = super::FLAT_MINIMUM_BYTES;
    pub fn refusal(reason: &'static str) -> ValueError {
        super::refusal(reason)
    }
}
