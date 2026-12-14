//! 🛑️ Fixed witness-abandon request and terminal-empty receipt framing.
/// 🪪️ Original receiver, immutable operation birth and unique exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessAbandonKey { pub receiver:u32, pub operation:u64, pub admission_generation:u64, pub request_id:u64 }
/// 🎛️ A one-shot request, status poll, or terminal-empty acknowledgement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessAbandonAction { Request, Poll, Ack }
/// 🧾️ Refusal, backpressure, pending close, terminal-empty, or retired receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessAbandonStatus { Rejected, Retry, Pending, Ready, Acknowledged }
pub const REQUEST_MAGIC:&[u8]=b"semio.witness-abandon.v1\0";
pub const RESPONSE_MAGIC:&[u8]=b"semio.witness-abandon-result.v1\0";
pub const ACCEPTED_MAGIC:&[u8]=b"semio.witness-abandon-accepted.v1\0";
pub const SETTLED_MAGIC:&[u8]=b"semio.witness-abandon-settle.v1\0";
pub const RELEASE_MAGIC:&[u8]=b"semio.witness-abandon-release.v1\0";
pub const REQUEST_BYTES:usize=REQUEST_MAGIC.len()+30;
pub const RESPONSE_BYTES:usize=RESPONSE_MAGIC.len()+30;
pub const ACCEPTED_BYTES:usize=ACCEPTED_MAGIC.len()+30;
pub const SETTLED_BYTES:usize=SETTLED_MAGIC.len()+30;
pub const RELEASE_BYTES:usize=RELEASE_MAGIC.len()+30;
fn action(code:u8)->Option<WitnessAbandonAction>{Some(match code{0=>WitnessAbandonAction::Request,1=>WitnessAbandonAction::Poll,2=>WitnessAbandonAction::Ack,_=>return None})}
fn action_code(value:WitnessAbandonAction)->u8{match value{WitnessAbandonAction::Request=>0,WitnessAbandonAction::Poll=>1,WitnessAbandonAction::Ack=>2}}
fn body(bytes:&[u8],magic:&[u8])->Option<(u8,WitnessAbandonAction,WitnessAbandonKey)>{let b=bytes.strip_prefix(magic)?;if b.len()!=30{return None}Some((b[0],action(b[1])?,WitnessAbandonKey{receiver:u32::from_le_bytes(b[2..6].try_into().ok()?),operation:u64::from_le_bytes(b[6..14].try_into().ok()?),admission_generation:u64::from_le_bytes(b[14..22].try_into().ok()?),request_id:u64::from_le_bytes(b[22..30].try_into().ok()?)}))}
fn fill(target:&mut[u8],magic:&[u8],code:u8,requested:WitnessAbandonAction,key:WitnessAbandonKey){target[..magic.len()].copy_from_slice(magic);let b=&mut target[magic.len()..];b[0]=code;b[1]=action_code(requested);b[2..6].copy_from_slice(&key.receiver.to_le_bytes());b[6..14].copy_from_slice(&key.operation.to_le_bytes());b[14..22].copy_from_slice(&key.admission_generation.to_le_bytes());b[22..30].copy_from_slice(&key.request_id.to_le_bytes());}
/// 📥️ Decodes a closed fixed-size request without allocation.
pub fn decode_request(bytes:&[u8])->Option<(WitnessAbandonAction,WitnessAbandonKey)>{let(code,requested,key)=body(bytes,REQUEST_MAGIC)?;if action(code)?!=requested{return None}Some((requested,key))}
/// 📤️ Encodes a request in a caller-owned fixed frame.
pub fn encode_request(requested:WitnessAbandonAction,key:WitnessAbandonKey)->[u8;REQUEST_BYTES]{let mut out=[0;REQUEST_BYTES];fill(&mut out,REQUEST_MAGIC,action_code(requested),requested,key);out}
/// 📤️ Encodes the exact retained receipt state and originating request.
pub fn encode_response(status:WitnessAbandonStatus,requested:WitnessAbandonAction,key:WitnessAbandonKey)->[u8;RESPONSE_BYTES]{let mut out=[0;RESPONSE_BYTES];fill(&mut out,RESPONSE_MAGIC,match status{WitnessAbandonStatus::Rejected=>0,WitnessAbandonStatus::Retry=>1,WitnessAbandonStatus::Pending=>2,WitnessAbandonStatus::Ready=>3,WitnessAbandonStatus::Acknowledged=>4},requested,key);out}
/// 📥️ Decodes a closed response without coercing identity.
pub fn decode_response(bytes:&[u8])->Option<(WitnessAbandonStatus,WitnessAbandonAction,WitnessAbandonKey)>{let(code,requested,key)=body(bytes,RESPONSE_MAGIC)?;Some((match code{0=>WitnessAbandonStatus::Rejected,1=>WitnessAbandonStatus::Retry,2=>WitnessAbandonStatus::Pending,3=>WitnessAbandonStatus::Ready,4=>WitnessAbandonStatus::Acknowledged,_=>return None},requested,key))}
/// ✅️ Confirms the exact action, outcome and request only after host acceptance.
pub fn encode_accepted(status:WitnessAbandonStatus,requested:WitnessAbandonAction,key:WitnessAbandonKey)->[u8;ACCEPTED_BYTES]{let mut out=[0;ACCEPTED_BYTES];let code=match status{WitnessAbandonStatus::Rejected=>0,WitnessAbandonStatus::Retry=>1,WitnessAbandonStatus::Pending=>2,WitnessAbandonStatus::Ready=>3,WitnessAbandonStatus::Acknowledged=>4};fill(&mut out,ACCEPTED_MAGIC,code,requested,key);out}
/// 📥️ Decodes the exact accepted outcome without allocation.
pub fn decode_accepted(bytes:&[u8])->Option<(WitnessAbandonStatus,WitnessAbandonAction,WitnessAbandonKey)>{let(code,requested,key)=body(bytes,ACCEPTED_MAGIC)?;Some((match code{0=>WitnessAbandonStatus::Rejected,1=>WitnessAbandonStatus::Retry,2=>WitnessAbandonStatus::Pending,3=>WitnessAbandonStatus::Ready,4=>WitnessAbandonStatus::Acknowledged,_=>return None},requested,key))}
/// 🏁️ Emits the exact outcome after the guest admitted its acceptance.
pub fn encode_settled(status:WitnessAbandonStatus,requested:WitnessAbandonAction,key:WitnessAbandonKey)->[u8;SETTLED_BYTES]{let mut out=[0;SETTLED_BYTES];let code=match status{WitnessAbandonStatus::Rejected=>0,WitnessAbandonStatus::Retry=>1,WitnessAbandonStatus::Pending=>2,WitnessAbandonStatus::Ready=>3,WitnessAbandonStatus::Acknowledged=>4};fill(&mut out,SETTLED_MAGIC,code,requested,key);out}
/// 📥️ Decodes the exact guest-settled outcome.
pub fn decode_settled(bytes:&[u8])->Option<(WitnessAbandonStatus,WitnessAbandonAction,WitnessAbandonKey)>{let(code,requested,key)=body(bytes,SETTLED_MAGIC)?;Some((match code{0=>WitnessAbandonStatus::Rejected,1=>WitnessAbandonStatus::Retry,2=>WitnessAbandonStatus::Pending,3=>WitnessAbandonStatus::Ready,4=>WitnessAbandonStatus::Acknowledged,_=>return None},requested,key))}
/// ♻️ Requests paid release of the exact settled scalar exchange.
pub fn encode_release(status:WitnessAbandonStatus,requested:WitnessAbandonAction,key:WitnessAbandonKey)->[u8;RELEASE_BYTES]{let mut out=[0;RELEASE_BYTES];let code=match status{WitnessAbandonStatus::Rejected=>0,WitnessAbandonStatus::Retry=>1,WitnessAbandonStatus::Pending=>2,WitnessAbandonStatus::Ready=>3,WitnessAbandonStatus::Acknowledged=>4};fill(&mut out,RELEASE_MAGIC,code,requested,key);out}
/// 📥️ Decodes the exact paid release request.
pub fn decode_release(bytes:&[u8])->Option<(WitnessAbandonStatus,WitnessAbandonAction,WitnessAbandonKey)>{let(code,requested,key)=body(bytes,RELEASE_MAGIC)?;Some((match code{0=>WitnessAbandonStatus::Rejected,1=>WitnessAbandonStatus::Retry,2=>WitnessAbandonStatus::Pending,3=>WitnessAbandonStatus::Ready,4=>WitnessAbandonStatus::Acknowledged,_=>return None},requested,key))}
#[cfg(test)]
mod tests{
 use super::*;
 fn hex(bytes:&[u8])->String{bytes.iter().map(|byte|format!("{byte:02x}")).collect()}
 #[test]
 fn fixed_frames_match_independent_fixture_and_reject_foreign_shapes(){
  let f:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();let key=WitnessAbandonKey{receiver:7,operation:42,admission_generation:9,request_id:11};
  let request=encode_request(WitnessAbandonAction::Request,key);assert_eq!(hex(&request),f["requestHex"].as_str().unwrap());assert_eq!(decode_request(&request),Some((WitnessAbandonAction::Request,key)));
  let response=encode_response(WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key);assert_eq!(hex(&response),f["readyHex"].as_str().unwrap());assert_eq!(decode_response(&response),Some((WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key)));
  let accepted=encode_accepted(WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key);assert_eq!(hex(&accepted),f["acceptedHex"].as_str().unwrap());assert_eq!(decode_accepted(&accepted),Some((WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key)));assert!(decode_response(&accepted).is_none());
  let settled=encode_settled(WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key);assert_eq!(hex(&settled),f["settledHex"].as_str().unwrap());assert_eq!(decode_settled(&settled),Some((WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key)));let release=encode_release(WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key);assert_eq!(hex(&release),f["releaseHex"].as_str().unwrap());assert_eq!(decode_release(&release),Some((WitnessAbandonStatus::Ready,WitnessAbandonAction::Poll,key)));
  assert!(decode_request(&request[..request.len()-1]).is_none());let mut bad=request;bad[REQUEST_MAGIC.len()]=255;assert!(decode_request(&bad).is_none());
 }
}
