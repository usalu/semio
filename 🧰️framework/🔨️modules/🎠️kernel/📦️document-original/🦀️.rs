//! 📦️ Bounded per-round document original receipts.

pub const DOCUMENT_ORIGINAL_PAGE_BYTES:usize=16*1024;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum DocumentOriginalFailure { InvalidRequest=0, StaleFrontier=1, Unavailable=2, Corrupt=3, Canceled=4, OwnerMismatch=5, Busy=6, HashMismatch=7, Protocol=8 }

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum DocumentOriginalReceipt {
    Pending { owner:u64, verified:u64, total:u64 },
    Opened { owner:u64, length:u64, hash:[u8;32] },
    Page { owner:u64, offset:u64, bytes:Vec<u8> },
    Missing { link_known:bool },
    Closed { owner:u64 },
    Failure { code:DocumentOriginalFailure },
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
            2 if bytes.len()>=19=>{let owner=word(bytes,1)?;let offset=word(bytes,9)?;let length=u16::from_le_bytes(bytes[17..19].try_into().ok()?) as usize;if length==0 || length>DOCUMENT_ORIGINAL_PAGE_BYTES || bytes.len()!=19+length{return None;}Some(Self::Page {owner,offset,bytes:bytes[19..].to_vec()})}
            3 if bytes.len()==2=>Some(Self::Missing {link_known:match bytes[1]{0=>false,1=>true,_=>return None}}),
            4 if bytes.len()==9=>Some(Self::Closed {owner:word(bytes,1)?}),
            5 if bytes.len()==2=>Some(Self::Failure {code:match bytes[1]{0=>DocumentOriginalFailure::InvalidRequest,1=>DocumentOriginalFailure::StaleFrontier,2=>DocumentOriginalFailure::Unavailable,3=>DocumentOriginalFailure::Corrupt,4=>DocumentOriginalFailure::Canceled,5=>DocumentOriginalFailure::OwnerMismatch,6=>DocumentOriginalFailure::Busy,7=>DocumentOriginalFailure::HashMismatch,8=>DocumentOriginalFailure::Protocol,_=>return None}}),
            _=>None,
        }
    }
}
