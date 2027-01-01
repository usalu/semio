//! 📦️ Owned scalar wire values under the original allocation and work control.
use super::wire::{ScalarKind,ScalarWireCursor};
use super::wire_encode::{ScalarSource,ScalarWireEncoder};
use crate::PropertyValue;
use semio_framework_dsl_record::NativeSchemaControl;
use semio_framework_value::{DecodedValue,FromValue,NativeEncodeControl,ValueError,ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"invalid graph property scalar wire")}

/// 🧷️ Cursor completion preserves UTF-8 input at ASCII tag boundaries or emits ASCII base64.
fn completed_utf8(bytes:Vec<u8>)->String{unsafe{String::from_utf8_unchecked(bytes)}}

/// 🛬️ Converts one borrowed wire scalar using admitted storage and bounded checkpoints.
pub(crate) fn decode(text:&str,control:&mut NativeDecodeControl<'_>)->Result<PropertyValue,ValueError>{
 let mut cursor=ScalarWireCursor::new(text).map_err(|_|invalid())?;
 let mut output=DecodedValue::new(control.allocate_vec(cursor.output_len())?,Vec::<u8>::retire_decoded);
 for _ in 0..cursor.output_len(){control.step()?;output.get_mut().push(0);}
 loop{control.checkpoint()?;let(work,_,done)=cursor.advance(text,output.get_mut().as_mut_slice(),1).map_err(|_|invalid())?;for _ in 0..work{control.step()?;}if done{break;}}
 let kind=cursor.kind();let bytes=output.take();
 if kind==ScalarKind::Bytes{return Ok(PropertyValue::Bytes(bytes))}
 let text=completed_utf8(bytes);
 Ok(match kind{ScalarKind::String=>PropertyValue::String(text),ScalarKind::Integer=>PropertyValue::Integer(text),ScalarKind::Ref=>PropertyValue::Ref(text),ScalarKind::Bytes=>unreachable!()})
}

/// 🛫️ Encodes one borrowed scalar using admitted storage and bounded checkpoints.
pub(crate) fn encode(value:&PropertyValue,control:&mut NativeEncodeControl<'_>)->Result<Option<String>,ValueError>{
 let source=match value{PropertyValue::String(value)=>ScalarSource::String(value),PropertyValue::Integer(value)=>ScalarSource::Integer(value),PropertyValue::Ref(value)=>ScalarSource::Ref(value),PropertyValue::Bytes(value)=>ScalarSource::Bytes(value),_=>return Ok(None)};
 let mut cursor=ScalarWireEncoder::new(source).map_err(|_|invalid())?;
 let mut output=DecodedValue::new(control.allocate_vec(cursor.output_len())?,Vec::<u8>::retire_decoded);
 for _ in 0..cursor.output_len(){control.step()?;output.get_mut().push(0);}
 loop{control.checkpoint()?;let(work,_,done)=cursor.advance(output.get_mut().as_mut_slice(),1).map_err(|_|invalid())?;for _ in 0..work{control.step()?;}if done{break;}}
 Ok(Some(completed_utf8(output.take())))
}

/// 🛬️ Converts one owned scalar in ordinary, non-native conversion.
pub(crate) fn decode_owned(text:&str)->Result<PropertyValue,ValueError>{
 let mut cursor=ScalarWireCursor::new(text).map_err(|_|invalid())?;let mut output=vec![0;cursor.output_len()];
 loop{let(_,_,done)=cursor.advance(text,&mut output,4096).map_err(|_|invalid())?;if done{break;}}
 let kind=cursor.kind();if kind==ScalarKind::Bytes{return Ok(PropertyValue::Bytes(output))}
 let text=completed_utf8(output);Ok(match kind{ScalarKind::String=>PropertyValue::String(text),ScalarKind::Integer=>PropertyValue::Integer(text),ScalarKind::Ref=>PropertyValue::Ref(text),ScalarKind::Bytes=>unreachable!()})
}

/// 🛫️ Encodes one owned scalar in ordinary, non-native conversion.
pub(crate) fn encode_owned(value:&PropertyValue)->Result<Option<String>,ValueError>{
 let source=match value{PropertyValue::String(value)=>ScalarSource::String(value),PropertyValue::Integer(value)=>ScalarSource::Integer(value),PropertyValue::Ref(value)=>ScalarSource::Ref(value),PropertyValue::Bytes(value)=>ScalarSource::Bytes(value),_=>return Ok(None)};
 let mut cursor=ScalarWireEncoder::new(source).map_err(|_|invalid())?;let mut output=vec![0;cursor.output_len()];loop{match cursor.advance(&mut output,4096){Ok((_,_,true))=>break,Ok(_)=>{},Err(_)=>return match value{PropertyValue::Integer(value)=>Ok(Some(format!("~semio.property/v1~i:{value}"))),_=>Err(invalid())}}}Ok(Some(String::from_utf8(output).map_err(|_|invalid())?))
}

const MAX_EXACT:i64=9_007_199_254_740_991;

/// 🔢️ Converts ordinary framework numbers without narrowing unsafe integers.
pub(crate) fn number_owned(value:semio_framework_value::Number)->PropertyValue{
 use semio_framework_value::Number;match value{Number::UInt(n)if n>MAX_EXACT as u64=>PropertyValue::Integer(n.to_string()),Number::Int(n)if !(-MAX_EXACT..=MAX_EXACT).contains(&n)=>PropertyValue::Integer(n.to_string()),other=>PropertyValue::Number(other.as_f64())}
}

/// 🚫️ Refuses unsafe native scalar numbers until retained exact-number receiving is connected.
pub(super) fn number_native(value:semio_framework_value::Number)->Result<PropertyValue,ValueError>{
 use semio_framework_value::Number;match value{Number::UInt(n)if n>MAX_EXACT as u64=>Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact graph property number requires retained receiving")),Number::Int(n)if !(-MAX_EXACT..=MAX_EXACT).contains(&n)=>Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact graph property number requires retained receiving")),other=>Ok(PropertyValue::Number(other.as_f64()))}
}

struct StackNumber{bytes:[u8;32],len:usize}
impl std::fmt::Write for StackNumber{fn write_str(&mut self,text:&str)->std::fmt::Result{let end=self.len.checked_add(text.len()).ok_or(std::fmt::Error)?;let target=self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;target.copy_from_slice(text.as_bytes());self.len=end;Ok(())}}

/// 🎟️ Copies an unsafe framework integer only through the original decode allocation control.
pub(crate) fn number_controlled(value:semio_framework_value::Number,control:&mut NativeDecodeControl<'_>)->Result<PropertyValue,ValueError>{
 use semio_framework_value::Number;use std::fmt::Write;let mut text=StackNumber{bytes:[0;32],len:0};match value{Number::UInt(n)if n>MAX_EXACT as u64=>write!(&mut text,"{n}").map_err(|_|invalid())?,Number::Int(n)if !(-MAX_EXACT..=MAX_EXACT).contains(&n)=>write!(&mut text,"{n}").map_err(|_|invalid())?,other=>return Ok(PropertyValue::Number(other.as_f64()))};let raw=std::str::from_utf8(&text.bytes[..text.len]).map_err(|_|invalid())?;Ok(PropertyValue::Integer(control.copy_text(raw)?))
}
