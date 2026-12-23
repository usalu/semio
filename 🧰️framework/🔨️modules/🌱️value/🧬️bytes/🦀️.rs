//! 🧬️ Intrinsic octets have one owned value node and a canonical padded base64 literal.
use super::{DslValue,FromValue,ValueError};
/// ⛓️ Explicit field mapping for an intrinsic octet sequence.
pub fn to_value(bytes:&[u8])->DslValue{DslValue::Bytes(bytes.to_vec())}
/// 🛫️ Copies octets only after cumulative native output admission.
pub fn to_value_controlled(bytes:&[u8],control:&mut super::NativeEncodeControl<'_>)->Result<DslValue,ValueError>{control.copy_bytes(bytes).map(DslValue::Bytes)}
/// 🧲️ Accepts owned native octets, their canonical base64 literal or their JSON array projection.
pub fn from_value(value:DslValue)->Result<Vec<u8>,ValueError>{match value{DslValue::Bytes(bytes)=>Ok(bytes),DslValue::String(text)=>decode_base64(&text).map_err(|error|ValueError::new(crate::ValueRefusalKind::InvalidValue,error)),value@DslValue::Array(_)=>Vec::<u8>::from_value(value),_=>Err(ValueError::new(crate::ValueRefusalKind::InvalidValue, "expected intrinsic octets, their base64 literal or their JSON array projection"))}}
/// 🛬️ Owns intrinsic octets under the same physical and typed construction budget.
pub fn from_value_controlled(value:&DslValue,control:&mut super::NativeDecodeControl<'_>)->Result<Vec<u8>,ValueError>{match value{DslValue::Bytes(bytes)=>control.copy_bytes(bytes),DslValue::String(text)=>{let decoded=decode_base64(text).map_err(|error|ValueError::new(crate::ValueRefusalKind::InvalidValue,error))?;control.copy_bytes(&decoded)},DslValue::Array(_)=>Vec::<u8>::from_value_controlled(value,control),_=>Err(ValueError::new(crate::ValueRefusalKind::InvalidValue, "expected intrinsic octets, their base64 literal or their JSON array projection"))}}
/// 🔤️ Uses the single framework-owned standard base64 codec.
pub fn encode_base64(bytes:&(impl crate::ByteReadSource+?Sized))->String{let mut output=String::with_capacity(bytes.byte_len().div_ceil(3)*4);let mut fragment=[0;3];let mut offset=0;while offset<bytes.byte_len(){let count=bytes.read_bytes(offset,&mut fragment);assert!(count!=0,"base64 source changed");let word=semio_framework_io_base64::base64_standard_word(&fragment[..count]);for byte in word{output.push(byte as char);}offset+=count;}output}
/// 🔤️ Uses the canonical decoder's strict padding and unused-bit checks.
pub fn decode_base64(text:&str)->Result<Vec<u8>,String>{crate::base64_standard_decode(text).map_err(|error|error.to_string())}

/// ❓️ Optional intrinsic octets preserve absence independently from an empty sequence.
pub mod optional{
    use super::*;
    pub fn to_value(value:&Option<Vec<u8>>)->DslValue{value.as_deref().map_or(DslValue::Null,super::to_value)}
    /// 🎤️ Admits a present sequence while preserving absent and present-empty states.
    pub fn to_value_controlled(value:&Option<Vec<u8>>,control:&mut super::super::NativeEncodeControl<'_>)->Result<DslValue,ValueError>{match value{Some(bytes)=>super::to_value_controlled(bytes,control),None=><() as super::super::ToValue>::to_value_controlled(&(),control)}}
    /// 🎁️ Preserves explicit absence while admitting each present octet copy.
    pub fn from_value_controlled(value:&DslValue,control:&mut super::super::NativeDecodeControl<'_>)->Result<Option<Vec<u8>>,ValueError>{if value.is_null(){control.step()?;Ok(None)}else{super::from_value_controlled(value,control).map(Some)}}
    pub fn from_value(value:DslValue)->Result<Option<Vec<u8>>,ValueError>{if value.is_null(){Ok(None)}else{super::from_value(value).map(Some)}}
}

/// 🔠️ The one-form field mapping: octets or their base64 text, never an array of numbers. A field that left the array
/// form behind names this module, so a writer still producing the old form is refused instead of read.
pub mod text{
    use super::*;
    pub use super::{to_value,to_value_controlled};
    fn refused()->ValueError{ValueError::new(crate::ValueRefusalKind::InvalidValue,"expected one base64 text of intrinsic octets; an array of numbers is refused")}
    pub fn from_value(value:DslValue)->Result<Vec<u8>,ValueError>{if matches!(value,DslValue::Array(_)){return Err(refused())}super::from_value(value)}
    /// 🛬️ Reads the text form under the caller's construction budget.
    pub fn from_value_controlled(value:&DslValue,control:&mut super::super::NativeDecodeControl<'_>)->Result<Vec<u8>,ValueError>{if matches!(value,DslValue::Array(_)){return Err(refused())}super::from_value_controlled(value,control)}
}

/// 🧩️ Borrows the framework codec’s allocation-free padded octet fragment.
pub fn base64_word(bytes:&[u8])->[u8;4]{semio_framework_io_base64::base64_standard_word(bytes)}

/// 🔠️ Decodes one original word without allocating an octet sequence.
pub use semio_framework_io_base64::decode_standard_quad;
