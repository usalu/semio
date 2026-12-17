//! 📦️ Bounded per-round document original receipts.

/// 🖼️ A content-addressed image resolved only inside its mounted document.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
pub struct DocumentOriginalImageSelector {pub link_id:String,pub hash:String}
impl DocumentOriginalImageSelector {
    /// 🔒️ Admits a bounded UTF-8 link and canonical BLAKE3 address.
    pub fn new(link_id:&str,hash:&str)->Option<Self>{
        let digits=hash.strip_prefix("blake3:")?;
        (!link_id.is_empty() && link_id.len()<=256 && digits.len()==64 && digits.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte))).then(||Self{link_id:link_id.into(),hash:hash.into()})
    }
}

pub const DOCUMENT_ORIGINAL_PAGE_BYTES:usize=16*1024;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum DocumentOriginalFailure { InvalidRequest=0, StaleFrontier=1, Unavailable=2, Corrupt=3, Canceled=4, OwnerMismatch=5, Busy=6, HashMismatch=7, Protocol=8 }

/// 📑️ Header and borrowed payload of one exact document original page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentOriginalPageHeader {
    pub owner: u64,
    pub offset: u64,
    pub length: usize,
}

impl DocumentOriginalPageHeader {
    /// 📥️ Validates the complete page frame without taking ownership of its payload.
    pub fn decode(frame: &[u8]) -> Option<(Self, &[u8])> {
        let (header, bytes) = frame.split_at_checked(19)?;
        if header[0] != 2 { return None; }
        let length = usize::from(u16::from_le_bytes(header[17..19].try_into().ok()?));
        if length == 0 || length > DOCUMENT_ORIGINAL_PAGE_BYTES || length != bytes.len() {
            return None;
        }
        let owner = u64::from_le_bytes(header[1..9].try_into().ok()?);
        let offset = u64::from_le_bytes(header[9..17].try_into().ok()?);
        Some((Self { owner, offset, length }, bytes))
    }
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum DocumentOriginalReceipt {
    Pending { owner:u64, verified:u64, total:u64 },
    Opened { owner:u64, length:u64, hash:[u8;32] },
    Page { owner:u64, offset:u64, bytes:Vec<u8> },
    Missing { link_known:bool },
    Closed { owner:u64 },
    Failure { code:DocumentOriginalFailure },
    Reconciled { open_req:u64 },
}

impl DocumentOriginalReceipt {
    /// 📤️ Encodes one bounded, strictly framed receipt.
    pub fn encode(&self)->Option<Vec<u8>> {
        let mut out=Vec::new();
        match self {
            Self::Pending {owner,verified,total} if verified<=total=>{out.push(0);out.extend_from_slice(&owner.to_le_bytes());out.extend_from_slice(&verified.to_le_bytes());out.extend_from_slice(&total.to_le_bytes());}
            Self::Opened {owner,length,hash}=>{out.push(1);out.extend_from_slice(&owner.to_le_bytes());out.extend_from_slice(&length.to_le_bytes());out.extend_from_slice(hash);}
            Self::Page {owner,offset,bytes} if !bytes.is_empty() && bytes.len()<=DOCUMENT_ORIGINAL_PAGE_BYTES=>{out.push(2);out.extend_from_slice(&owner.to_le_bytes());out.extend_from_slice(&offset.to_le_bytes());out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());out.extend_from_slice(bytes);}
            Self::Missing {link_known}=>{out.extend_from_slice(&[3,u8::from(*link_known)]);}
            Self::Closed {owner}=>{out.push(4);out.extend_from_slice(&owner.to_le_bytes());}
            Self::Failure {code}=>{out.extend_from_slice(&[5,*code as u8]);}
            Self::Reconciled {open_req} if *open_req!=0=>{out.push(6);out.extend_from_slice(&open_req.to_le_bytes());}
            _=>return None,
        }
        Some(out)
    }

    /// 📥️ Decodes a single page only after its complete bounded extent is checked.
    pub fn decode(bytes:&[u8])->Option<Self> {
        fn word(bytes:&[u8],start:usize)->Option<u64>{Some(u64::from_le_bytes(bytes.get(start..start+8)?.try_into().ok()?))}
        match *bytes.first()? {
            0 if bytes.len()==25=>{let owner=word(bytes,1)?;let verified=word(bytes,9)?;let total=word(bytes,17)?;(verified<=total).then_some(Self::Pending {owner,verified,total})}
            1 if bytes.len()==49=>Some(Self::Opened {owner:word(bytes,1)?,length:word(bytes,9)?,hash:bytes[17..49].try_into().ok()?}),
            2 => {
                let (header, body) = DocumentOriginalPageHeader::decode(bytes)?;
                Some(Self::Page { owner: header.owner, offset: header.offset, bytes: body.to_vec() })
            }
            3 if bytes.len()==2=>Some(Self::Missing {link_known:match bytes[1]{0=>false,1=>true,_=>return None}}),
            4 if bytes.len()==9=>Some(Self::Closed {owner:word(bytes,1)?}),
            5 if bytes.len()==2=>Some(Self::Failure {code:match bytes[1]{0=>DocumentOriginalFailure::InvalidRequest,1=>DocumentOriginalFailure::StaleFrontier,2=>DocumentOriginalFailure::Unavailable,3=>DocumentOriginalFailure::Corrupt,4=>DocumentOriginalFailure::Canceled,5=>DocumentOriginalFailure::OwnerMismatch,6=>DocumentOriginalFailure::Busy,7=>DocumentOriginalFailure::HashMismatch,8=>DocumentOriginalFailure::Protocol,_=>return None}}),
            6 if bytes.len()==9=>{let open_req=word(bytes,1)?;(open_req!=0).then_some(Self::Reconciled {open_req})}
            _=>None,
        }
    }
}

#[cfg(test)]
mod selector_tests {
    use super::{DocumentOriginalImageSelector, DocumentOriginalReceipt};

    #[test]
    fn reconciliation_receipt_preserves_exact_open_request() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("reconcile.json")).unwrap();
        for row in fixture["valid"].as_array().unwrap() {
            let open_req = row["openReq"].as_str().unwrap().parse().unwrap();
            let wire: Vec<u8> = serde_json::from_value(row["wire"].clone()).unwrap();
            let receipt = DocumentOriginalReceipt::Reconciled { open_req };
            assert_eq!(receipt.encode(), Some(wire.clone()));
            assert_eq!(DocumentOriginalReceipt::decode(&wire), Some(receipt));
        }
        for row in fixture["invalid"].as_array().unwrap() {
            let wire: Vec<u8> = serde_json::from_value(row.clone()).unwrap();
            assert!(DocumentOriginalReceipt::decode(&wire).is_none());
        }
    }

    #[test]
    fn selector_matches_neutral_fixture() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🖼️selector.json")).unwrap();
        for (key,expected) in [("valid",true),("invalid",false)] {
            for row in fixture[key].as_array().unwrap() {
                assert_eq!(DocumentOriginalImageSelector::new(row["linkId"].as_str().unwrap(),row["hash"].as_str().unwrap()).is_some(),expected);
            }
        }
    }
}
