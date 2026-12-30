//! 📦️ Bounded data-URL or UTF-8 file payload decoding.
use super::{Base64Control,Base64ControlError,Base64DecodeCursor,Base64Input,base64_standard_decode_controlled};

/// 🚫️ Payload format, size, allocation, or cancellation refusal.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PayloadDecodeError { Invalid, FileLimit, AggregateLimit, Allocation, Cancelled }

/// 🛑️ Checks cancellation while finding a data-URL header and decoding or copying at most 4096 bytes per checkpoint.
pub fn decode_data_url_or_text_controlled(payload:&str,maximum_file:usize,remaining:usize,keep_going:&mut dyn FnMut()->bool)->Result<Vec<u8>,PayloadDecodeError>{
 let admit=|length|if length>maximum_file{Err(PayloadDecodeError::FileLimit)}else if length>remaining{Err(PayloadDecodeError::AggregateLimit)}else{Ok(())};
 if let Some(rest)=payload.strip_prefix("data:"){
  if !keep_going(){return Err(PayloadDecodeError::Cancelled)}
  let mut offset=None;
  for(index,window)in rest.as_bytes().windows(8).enumerate(){if index!=0&&index%4096==0&&!keep_going(){return Err(PayloadDecodeError::Cancelled)}if window==b";base64,"{offset=Some(index+8);break}}
  let data=rest.get(offset.ok_or(PayloadDecodeError::Invalid)?..).ok_or(PayloadDecodeError::Invalid)?;
  if maximum_file.div_ceil(3).checked_mul(4).is_some_and(|max|data.len()>max){return Err(PayloadDecodeError::FileLimit)}
  let extent=Base64DecodeCursor::new(Base64Input::Borrowed(data.as_bytes()));if extent.refusal().is_some(){return Err(PayloadDecodeError::Invalid)}admit(extent.expected_output_bytes())?;
  let mut progress=|_|keep_going();let mut control=Base64Control{maximum_output_bytes:remaining.min(maximum_file),progress:&mut progress};
  base64_standard_decode_controlled(data.as_bytes(),&mut control).map_err(|error|match error{Base64ControlError::Cancelled=>PayloadDecodeError::Cancelled,Base64ControlError::OutputLimit=>PayloadDecodeError::Allocation,_=>PayloadDecodeError::Invalid})
 }else{
  admit(payload.len())?;if !keep_going(){return Err(PayloadDecodeError::Cancelled)}let mut bytes=Vec::new();bytes.try_reserve_exact(payload.len()).map_err(|_|PayloadDecodeError::Allocation)?;
  for chunk in payload.as_bytes().chunks(4096){bytes.extend_from_slice(chunk);if !keep_going(){return Err(PayloadDecodeError::Cancelled)}}Ok(bytes)
 }
}
