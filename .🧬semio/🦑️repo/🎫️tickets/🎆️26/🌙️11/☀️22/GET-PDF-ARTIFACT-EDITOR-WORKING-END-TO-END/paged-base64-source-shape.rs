extern crate self as semio_framework_io_base64;
extern crate self as semio_framework_value;
#[derive(Clone, Copy, Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone, Copy, Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
pub enum ValueRefusalKind{InvalidValue,WorkLimit}
pub struct ValueError;
impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{unimplemented!()}pub fn invariant(_:&'static str)->Self{unimplemented!()}}
pub struct RetainedAllocationEffect<'a>{_p:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{pub fn funds(&mut self,_:RetirementDemand,_:u64)->Result<bool,ValueError>{unimplemented!()}pub fn performed(&mut self,_:u64)->Result<bool,ValueError>{unimplemented!()}}
pub fn decode_standard_quad(_:[u8;4],_:usize,_:bool)->Result<([u8;3],usize),()>{unimplemented!()}
pub mod paged{
 use super::*;
 pub trait Utf8Text{fn text_chunk(&self,index:usize)->Option<&str>;}
 impl Utf8Text for str{fn text_chunk(&self,_:usize)->Option<&str>{unimplemented!()}}
 pub struct PagedUtf8<const N:usize>;
 impl<const N:usize> PagedUtf8<N>{pub fn len(&self)->usize{unimplemented!()}}
 impl<const N:usize> Utf8Text for PagedUtf8<N>{fn text_chunk(&self,_:usize)->Option<&str>{unimplemented!()}}
 pub struct PagedBytes<const N:usize>;
 impl<const N:usize> Default for PagedBytes<N>{fn default()->Self{Self}}
 impl<const N:usize> PagedBytes<N>{
  pub fn byte_backing_demand(&self)->Result<RetirementDemand,ValueError>{unimplemented!()}
  pub fn byte_backing_work(&self)->Result<u64,ValueError>{unimplemented!()}
  pub fn cold_free_slots(&self)->usize{unimplemented!()}
  pub fn reserve_byte_backing_funded(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{unimplemented!()}
  pub fn cold_push_slice(&mut self,_:&[u8])->usize{unimplemented!()}
 }
}
