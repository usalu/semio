//! 📨️ Exact host document outcomes on the authenticated shell-message channel.
use crate::typed_operation_page::TypedOperationResultToken;
const MAGIC:&[u8]=b"semio.operation-document-outcome.v1\0";
const PROGRESS_MAGIC:&[u8]=b"semio.operation-document-progress.v1\0";
/// 📏️ The complete exact progress payload.
pub const HOST_PROGRESS_BYTES:usize=PROGRESS_MAGIC.len()+33;
const CANCEL_MAGIC:&[u8]=b"semio.operation-document-cancel.v1\0";
/// 📏️ The complete exact cancellation payload.
pub const HOST_CANCEL_BYTES:usize=CANCEL_MAGIC.len()+25;
const ACK_MAGIC:&[u8]=b"semio.operation-document-outcome-ack.v1\0";
/// 📏️ The complete fixed-size acknowledgement payload.
pub const HOST_RECEIPT_ACK_BYTES:usize=ACK_MAGIC.len()+26;
/// 🏁️ An authoritative document-load result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostReceiptOutcome { Ready, Cancelled, Fault, Superseded }
/// 🪪️ A result bound to the exact effect minted by the guest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HostReceipt { pub token:TypedOperationResultToken, pub outcome:HostReceiptOutcome }
impl HostReceipt {
    /// 📤️ Encode the bounded canonical shell-message payload.
    fn encode_with(self,magic:&[u8])->Vec<u8>{let mut bytes=Vec::with_capacity(magic.len()+26);bytes.extend_from_slice(magic);bytes.extend_from_slice(&self.token.receiver.to_le_bytes());bytes.extend_from_slice(&self.token.operation.to_le_bytes());bytes.extend_from_slice(&self.token.generation.to_le_bytes());bytes.extend_from_slice(&self.token.sequence.to_le_bytes());bytes.push(self.token.attempt);bytes.push(match self.outcome{HostReceiptOutcome::Ready=>0,HostReceiptOutcome::Cancelled=>1,HostReceiptOutcome::Fault=>2,HostReceiptOutcome::Superseded=>3});bytes}
    /// 📥️ Decode only an exact canonical payload.
    fn decode_with(bytes:&[u8],magic:&[u8])->Option<Self>{let body=bytes.strip_prefix(magic)?;if body.len()!=26{return None}let token=TypedOperationResultToken{receiver:u32::from_le_bytes(body[0..4].try_into().ok()?),operation:u64::from_le_bytes(body[4..12].try_into().ok()?),generation:u64::from_le_bytes(body[12..20].try_into().ok()?),sequence:u32::from_le_bytes(body[20..24].try_into().ok()?),attempt:body[24]};let outcome=match body[25]{0=>HostReceiptOutcome::Ready,1=>HostReceiptOutcome::Cancelled,2=>HostReceiptOutcome::Fault,3=>HostReceiptOutcome::Superseded,_=>return None};Some(Self{token,outcome})}
    /// 📨️ Send one host outcome to its guest.
    pub fn encode(self)->Vec<u8>{self.encode_with(MAGIC)}
    /// 📥️ Admit one host outcome.
    pub fn decode(bytes:&[u8])->Option<Self>{Self::decode_with(bytes,MAGIC)}
    /// 🧾️ Render the acknowledgement into fixed caller-owned storage.
    pub fn ack_array(self)->[u8;HOST_RECEIPT_ACK_BYTES]{let mut bytes=[0;HOST_RECEIPT_ACK_BYTES];let (prefix,body)=bytes.split_at_mut(ACK_MAGIC.len());prefix.copy_from_slice(ACK_MAGIC);body[0..4].copy_from_slice(&self.token.receiver.to_le_bytes());body[4..12].copy_from_slice(&self.token.operation.to_le_bytes());body[12..20].copy_from_slice(&self.token.generation.to_le_bytes());body[20..24].copy_from_slice(&self.token.sequence.to_le_bytes());body[24]=self.token.attempt;body[25]=match self.outcome{HostReceiptOutcome::Ready=>0,HostReceiptOutcome::Cancelled=>1,HostReceiptOutcome::Fault=>2,HostReceiptOutcome::Superseded=>3};bytes}
    /// 🤝️ Acknowledge the exact host outcome after guest admission.
    pub fn encode_ack(self)->Vec<u8>{self.encode_with(ACK_MAGIC)}
    /// 🧾️ Admit the guest acknowledgement of one host outcome.
    pub fn decode_ack(bytes:&[u8])->Option<Self>{Self::decode_with(bytes,ACK_MAGIC)}
}
/// 🛑️ Encode a request to cancel one exact host effect.
pub fn encode_host_cancel(token:TypedOperationResultToken)->[u8;HOST_CANCEL_BYTES]{let mut bytes=[0;HOST_CANCEL_BYTES];let (prefix,body)=bytes.split_at_mut(CANCEL_MAGIC.len());prefix.copy_from_slice(CANCEL_MAGIC);body[0..4].copy_from_slice(&token.receiver.to_le_bytes());body[4..12].copy_from_slice(&token.operation.to_le_bytes());body[12..20].copy_from_slice(&token.generation.to_le_bytes());body[20..24].copy_from_slice(&token.sequence.to_le_bytes());body[24]=token.attempt;bytes}
/// 🎯️ Decode only the complete exact host effect token.
pub fn decode_host_cancel(bytes:&[u8])->Option<TypedOperationResultToken>{let body=bytes.strip_prefix(CANCEL_MAGIC)?;if body.len()!=25{return None}Some(TypedOperationResultToken{receiver:u32::from_le_bytes(body[0..4].try_into().ok()?),operation:u64::from_le_bytes(body[4..12].try_into().ok()?),generation:u64::from_le_bytes(body[12..20].try_into().ok()?),sequence:u32::from_le_bytes(body[20..24].try_into().ok()?),attempt:body[24]})}
/// 📈️ Monotone work completed by the exact host effect.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct HostProgress{pub token:TypedOperationResultToken,pub completed:u64}
impl HostProgress{
 /// 📤️ Encode the bounded shell progress message.
 pub fn encode(self)->[u8;HOST_PROGRESS_BYTES]{let mut bytes=[0;HOST_PROGRESS_BYTES];bytes[..PROGRESS_MAGIC.len()].copy_from_slice(PROGRESS_MAGIC);let token=encode_host_cancel(self.token);bytes[PROGRESS_MAGIC.len()..PROGRESS_MAGIC.len()+25].copy_from_slice(&token[CANCEL_MAGIC.len()..]);bytes[PROGRESS_MAGIC.len()+25..].copy_from_slice(&self.completed.to_le_bytes());bytes}
 /// 📥️ Decode the complete exact progress message.
 pub fn decode(bytes:&[u8])->Option<Self>{let body=bytes.strip_prefix(PROGRESS_MAGIC)?;if body.len()!=33{return None}let mut cancel=[0;HOST_CANCEL_BYTES];cancel[..CANCEL_MAGIC.len()].copy_from_slice(CANCEL_MAGIC);cancel[CANCEL_MAGIC.len()..].copy_from_slice(&body[..25]);Some(Self{token:decode_host_cancel(&cancel)?,completed:u64::from_le_bytes(body[25..33].try_into().ok()?)})}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipt_matches_neutral_cases_and_exact_bytes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["valid"] == true) {
            let value = &row["value"];
            let outcome = match value["outcome"].as_str().unwrap() { "ready" => HostReceiptOutcome::Ready, "cancelled" => HostReceiptOutcome::Cancelled, "fault" => HostReceiptOutcome::Fault, "superseded" => HostReceiptOutcome::Superseded, _ => unreachable!() };
            let receipt = HostReceipt { token: crate::typed_operation_page::TypedOperationResultToken { receiver: value["receiver"].as_u64().unwrap() as u32, operation: u64::from_str_radix(value["operation"].as_str().unwrap(), 16).unwrap(), generation: u64::from_str_radix(value["generation"].as_str().unwrap(), 16).unwrap(), sequence: value["sequence"].as_u64().unwrap() as u32, attempt: value["attempt"].as_u64().unwrap() as u8 }, outcome };
            let bytes=receipt.encode();
            assert_eq!(HostReceipt::decode(&bytes), Some(receipt));
            let progress=HostProgress{token:receipt.token,completed:u64::MAX};assert_eq!(HostProgress::decode(&progress.encode()),Some(progress));
            let cancel=encode_host_cancel(receipt.token);assert_eq!(decode_host_cancel(&cancel),Some(receipt.token));
            let ack=receipt.encode_ack();assert_eq!(ack.as_slice(),receipt.ack_array().as_slice());assert_eq!(HostReceipt::decode_ack(&ack),Some(receipt));assert_eq!(HostReceipt::decode(&ack),None);
            let mut extended=bytes.clone();extended.push(0);assert_eq!(HostReceipt::decode(&extended), None);
            let mut invalid=bytes;*invalid.last_mut().unwrap()=255;assert_eq!(HostReceipt::decode(&invalid), None);
        }
    }
}
