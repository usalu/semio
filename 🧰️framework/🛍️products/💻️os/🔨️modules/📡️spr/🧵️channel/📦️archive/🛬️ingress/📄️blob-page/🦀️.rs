//! 📄️ One authenticated page with original-effect work and borrowed payload custody.
use semio_framework_value::{ByteReadSource,RetainedAllocationEffect,RetainedCloneProgress,ValueError,ValueRefusalKind};
use semio_framework_hash::Hasher;
use std::mem::size_of;
const HEADER:usize=56;const MAX:usize=65536;const BODY:usize=MAX-HEADER;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"invalid authenticated blob page")}
/// 🪪️ The original page loan binds the document root and this exact chain frontier.
#[derive(Clone,Copy,Debug,Eq,PartialEq,semio_framework_value::RetireOwned)]
pub struct BlobPageLoan{pub root:[u8;32],pub digest:[u8;32],pub size:u64,pub pages:u32,pub index:u32}
/// 📄️ The payload remains borrowed from the exact authenticated page owner.
pub struct VerifiedBlobPage<'a>{loan:BlobPageLoan,source:&'a dyn ByteReadSource,payload_offset:usize,payload_len:usize,next:[u8;32]}
impl<'a> VerifiedBlobPage<'a>{pub fn loan(&self)->BlobPageLoan{self.loan}pub fn source(&self)->&'a dyn ByteReadSource{self.source}pub fn payload_offset(&self)->usize{self.payload_offset}pub fn payload_len(&self)->usize{self.payload_len}pub fn next(&self)->[u8;32]{self.next}}
/// 🧮️ Only the current page is hashed; no aggregate closure is retained.
pub struct BlobPageVerifier{loan:BlobPageLoan,identity:Option<(usize,usize)>,at:usize,hash:Hasher,header:[u8;HEADER],ready:bool,failed:bool,cancelled:bool}
impl BlobPageVerifier{
 pub fn new(loan:BlobPageLoan)->Result<Self,ValueError>{if loan.size>268435456||u64::from(loan.pages)!=loan.size.div_ceil(BODY as u64).max(1)||loan.index>=loan.pages||loan.index==0&&loan.digest!=loan.root{return Err(invalid())}Ok(Self{loan,identity:None,at:0,hash:Hasher::new(),header:[0;HEADER],ready:false,failed:false,cancelled:false})}
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✍️ Reads and hashes one funded source fragment, returning the page only after complete verification.
 pub fn step<'a>(&mut self,source:&'a dyn ByteReadSource,effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,Option<VerifiedBlobPage<'a>>),ValueError>{
  if self.cancelled{return Err(ValueError::literal(ValueRefusalKind::Canceled,"blob page cancelled"))}if self.failed||self.ready{return Err(invalid())}
  let length=(self.loan.size-u64::from(self.loan.index)*BODY as u64).min(BODY as u64)as usize;let total=HEADER+length;let identity=(source as *const dyn ByteReadSource as *const () as usize,source.byte_len());
  if identity.1!=total||self.identity.is_some_and(|id|id!=identity){self.failed=true;return Err(invalid())}
  let g=effect.grant();let overhead=size_of::<Hasher>()+size_of::<usize>()+size_of::<Option<(usize,usize)>>() + size_of::<bool>();let final_copy=size_of::<VerifiedBlobPage<'_>>()+size_of::<[u8;32]>();let available=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);let remaining=total-self.at;let mut n=remaining.min(4096).min(g.maximum_copy_bytes.saturating_sub(overhead)).min(available);
  if n==remaining&&g.maximum_copy_bytes<overhead+n+final_copy{n=n.saturating_sub(1)}
  if n==0||g.maximum_items==0||g.maximum_depth==0{return Ok((Default::default(),None))}let mut scratch=[0;4096];if !effect.performed(n as u64)?{return Ok((Default::default(),None))}let got=source.read_bytes(self.at,&mut scratch[..n]);if got!=n{self.failed=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:usize::from(got!=0),copied_bytes:got,..Default::default()}))}
  self.identity=Some(identity);if self.at<HEADER{let count=n.min(HEADER-self.at);self.header[self.at..self.at+count].copy_from_slice(&scratch[..count]);}self.hash.update(&scratch[..n]);self.at+=n;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:n+overhead+if self.at==total{final_copy}else{0},..Default::default()};
  if self.at<total{return Ok((progress,None))}let h=&self.header;let mut next=[0;32];next.copy_from_slice(&h[24..56]);
  if &h[..4]!=b"SPB1"||u32::from_be_bytes(h[4..8].try_into().unwrap())!=self.loan.index||u32::from_be_bytes(h[8..12].try_into().unwrap())!=self.loan.pages||u64::from_be_bytes(h[12..20].try_into().unwrap())!=self.loan.size||u32::from_be_bytes(h[20..24].try_into().unwrap())as usize!=length||self.hash.finalize().as_bytes()!=&self.loan.digest||(self.loan.index+1==self.loan.pages)!=next.iter().all(|b|*b==0){self.failed=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:n+overhead,..Default::default()}))}
  self.ready=true;Ok((progress,Some(VerifiedBlobPage{loan:self.loan,source,payload_offset:HEADER,payload_len:length,next})))
 }
}

#[path = "📥️session/🦀️.rs"]
pub mod session;
