//! 🌊️ A funded reusable byte band with a caller-owned held decoder loan.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress};
#[derive(semio_framework_value::RetireOwned)]
pub struct FundedBand { bytes: Vec<u8>, stride: usize, maximum: usize, limit: usize, cancelled: bool }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BandError { Invalid, Cancelled, Allocation, Work }
impl FundedBand {
 pub fn new(width:usize,rows:usize)->Result<Self,BandError>{Self::new_with_first(width,rows,rows)}
 pub fn new_with_first(width:usize,maximum_rows:usize,first_rows:usize)->Result<Self,BandError>{
  if width==0||maximum_rows==0||maximum_rows>128||first_rows==0||first_rows>maximum_rows{return Err(BandError::Invalid)}
  let stride=width.checked_mul(4).ok_or(BandError::Invalid)?;
  let maximum=stride.checked_mul(maximum_rows).filter(|n|*n<=64*1024*1024).ok_or(BandError::Invalid)?;
  let limit=stride.checked_mul(first_rows).ok_or(BandError::Invalid)?;
  Ok(Self{bytes:Vec::new(),stride,maximum,limit,cancelled:false})
 }
 pub fn demand(&self,input:&[u8])->(usize,usize,u64){
  if self.cancelled||self.limit==0||self.bytes.len()==self.limit||input.is_empty(){return(0,0,0)}
  if self.bytes.capacity()==0{return(std::mem::size_of::<Vec<u8>>(),self.maximum,1)}
  let n=input.len().min(self.limit-self.bytes.len()).min(4096);(n,0,n as u64)
 }
 pub fn advance(&mut self,input:&[u8],effect:&mut RetainedAllocationEffect<'_>)->Result<(usize,RetainedCloneProgress),BandError>{
  if self.cancelled{return Err(BandError::Cancelled)}
  if self.limit==0{return Err(BandError::Invalid)}
  let(copy,capacity,requested)=self.demand(input);if requested==0{return Ok((0,Default::default()))}
  let grant:RetainedCloneGrant=effect.grant();let available=effect.remaining_work_units().map_err(|_|BandError::Work)?;
  if grant.maximum_items<1||grant.maximum_depth<1||capacity>0&&(grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||available<1||effect.actual().is_some()){return Ok((0,Default::default()))}
  let count=if capacity>0{0}else{copy.min(grant.maximum_copy_bytes).min(usize::try_from(available).unwrap_or(usize::MAX))};
  let work=if capacity>0{1}else{count as u64};if work==0{return Ok((0,Default::default()))}
  if !effect.performed(work).map_err(|_|BandError::Work)?{return Err(BandError::Work)}
  let before=self.bytes.capacity();
  if capacity>0{self.bytes.try_reserve_exact(self.maximum).map_err(|_|BandError::Allocation)?;}else{self.bytes.extend_from_slice(&input[..count]);}
  let actual=self.bytes.capacity()-before;if capacity>0{*effect.actual()=Some(actual);}
  if actual>capacity{self.cancelled=true;return Err(BandError::Work)}
  Ok((count,RetainedCloneProgress{copied_items:1,copied_bytes:count,retained_capacity_bytes:actual,released_bytes:0}))
 }
 /// 🔁️ The owning tiler calls this only after every tile has finished reading the full active band.
 pub fn finish_filing(&mut self,next_rows:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,BandError>{
  if self.cancelled{return Err(BandError::Cancelled)}
  if self.limit==0||self.bytes.len()!=self.limit||next_rows>self.maximum/self.stride{return Err(BandError::Invalid)}
  let grant=effect.grant();if grant.maximum_items<1||grant.maximum_depth<1||effect.remaining_work_units().map_err(|_|BandError::Work)?<1{return Ok(Default::default())}
  if !effect.performed(1).map_err(|_|BandError::Work)?{return Err(BandError::Work)}
  self.bytes.clear();self.limit=self.stride*next_rows;
  Ok(RetainedCloneProgress{copied_items:1,..Default::default()})
 }
 pub fn cancel(&mut self){self.cancelled=true}
 pub fn accepted(&self)->usize{self.bytes.len()}
 pub fn bytes(&self)->Option<&[u8]>{(!self.cancelled&&self.limit>0&&self.bytes.len()==self.limit).then_some(self.bytes.as_slice())}
}

/// 🪢️ Tracks a decoder's stable borrowed band; the caller must hold it without resuming or mutation until consumed.
#[derive(semio_framework_value::RetireOwned)]
pub struct HeldBand { top:usize, stride:usize, address:usize, length:usize, consumed:usize }
impl HeldBand {
 pub fn new(top:usize,stride:usize,source:&[u8])->Result<Self,BandError>{
  if stride==0||source.is_empty()||source.len()%stride!=0{return Err(BandError::Invalid)}
  Ok(Self{top,stride,address:source.as_ptr() as usize,length:source.len(),consumed:0})
 }
 pub fn consumed(&self)->usize{self.consumed}
 pub fn remaining(&self)->usize{self.length-self.consumed}
 pub fn ready_to_resume(&self)->bool{self.consumed==self.length}
 pub fn offer(&mut self,band:&mut FundedBand,top:usize,source:&[u8],effect:&mut RetainedAllocationEffect<'_>)->Result<(usize,RetainedCloneProgress),BandError>{
  if top!=self.top||band.stride!=self.stride||source.as_ptr() as usize!=self.address||source.len()!=self.length||self.ready_to_resume(){return Err(BandError::Invalid)}
  let result=band.advance(&source[self.consumed..],effect)?;self.consumed+=result.0;Ok(result)
 }
}
