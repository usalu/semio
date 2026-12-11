//! 📤️ Strict, bounded receipts for staged document-original uploads.
use super::document_original::{DocumentOriginalFailure,DocumentOriginalReceipt};

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum DocumentOriginalUploadReceipt {
    Pending { owner:u64 },
    Opened { owner:u64 },
    Accepted { owner:u64, next_offset:u64 },
    Committed { owner:u64, length:u64, hash:[u8;32] },
    Closed { owner:u64 },
    Failure { code:DocumentOriginalFailure },
}
impl DocumentOriginalUploadReceipt {
    /// 📦️ Encodes a single fixed-size receipt.
    pub fn encode(&self)->Vec<u8> {
        let mut out=Vec::new();
        match self {
            Self::Pending{owner}|Self::Opened{owner}|Self::Closed{owner}=>{out.push(match self {Self::Pending{..}=>0,Self::Opened{..}=>1,_=>4});out.extend_from_slice(&owner.to_le_bytes());},
            Self::Accepted{owner,next_offset}=>{out.push(2);out.extend_from_slice(&owner.to_le_bytes());out.extend_from_slice(&next_offset.to_le_bytes());},
            Self::Committed{owner,length,hash}=>{out.push(3);out.extend_from_slice(&owner.to_le_bytes());out.extend_from_slice(&length.to_le_bytes());out.extend_from_slice(hash);},
            Self::Failure{code}=>out.extend_from_slice(&[5,*code as u8]),
        }
        out
    }
    /// 🔎️ Rejects incomplete, trailing, and unknown receipt bytes.
    pub fn decode(bytes:&[u8])->Option<Self> {
        fn word(bytes:&[u8],start:usize)->Option<u64>{Some(u64::from_le_bytes(bytes.get(start..start+8)?.try_into().ok()?))}
        match *bytes.first()? {
            0 if bytes.len()==9=>Some(Self::Pending{owner:word(bytes,1)?}),
            1 if bytes.len()==9=>Some(Self::Opened{owner:word(bytes,1)?}),
            2 if bytes.len()==17=>Some(Self::Accepted{owner:word(bytes,1)?,next_offset:word(bytes,9)?}),
            3 if bytes.len()==49=>Some(Self::Committed{owner:word(bytes,1)?,length:word(bytes,9)?,hash:bytes[17..49].try_into().ok()?}),
            4 if bytes.len()==9=>Some(Self::Closed{owner:word(bytes,1)?}),
            5 if bytes.len()==2=>match DocumentOriginalReceipt::decode(bytes)? {DocumentOriginalReceipt::Failure{code}=>Some(Self::Failure{code}),_=>None},
            _=>None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn hex(s:&str)->Vec<u8>{(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()}
    #[test]
    fn neutral_upload_receipts(){let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for s in law["valid"].as_array().unwrap(){let bytes=hex(s.as_str().unwrap());assert_eq!(DocumentOriginalUploadReceipt::decode(&bytes).unwrap().encode(),bytes)}for s in law["invalid"].as_array().unwrap(){assert!(DocumentOriginalUploadReceipt::decode(&hex(s.as_str().unwrap())).is_none())}}
}
