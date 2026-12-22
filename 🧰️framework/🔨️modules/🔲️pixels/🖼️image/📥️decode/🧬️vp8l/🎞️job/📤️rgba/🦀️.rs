//! 📤️ Funded transfer from owned RGBA pixels to the common byte-raster representation.
#[path = "📄️paged-output.rs"]
pub mod paged_output;
pub use paged_output::PagedRasterOutput;
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RgbaTransferError{Cancelled,Bounds,NotReady}
/// 🧵️ Owns both preallocated buffers and publishes bytes only after retiring the source.
pub struct RgbaTransfer{source:Option<Vec<[u8;4]>>,destination:Option<Vec<u8>>,total:usize,index:usize}
impl RgbaTransfer{
    /// 🎟️ Moves the exact pixel source and an empty, sufficiently reserved byte destination.
    pub fn admit(source:&mut Option<Vec<[u8;4]>>,destination:&mut Option<Vec<u8>>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,RgbaTransferError>,ValueError>{
        if cancelled{return Ok(Err(RgbaTransferError::Cancelled));}let (Some(src),Some(dst))=(source.as_ref(),destination.as_ref()) else{return Ok(Err(RgbaTransferError::Bounds));};let Some(bytes)=src.len().checked_mul(4) else{return Ok(Err(RgbaTransferError::Bounds));};if !dst.is_empty()||dst.capacity()<bytes{return Ok(Err(RgbaTransferError::Bounds));}
        let copy=size_of::<Self>()+size_of::<Option<Vec<[u8;4]>>>()+size_of::<Option<Vec<u8>>>();let grant=effect.grant();if grant.maximum_items<3||grant.maximum_copy_bytes<copy||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        let total=src.len();let owner=Self{source:source.take(),destination:destination.take(),total,index:0};Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:3,copied_bytes:copy,..Default::default()}))))
    }
    pub fn copied_pixels(&self)->usize{self.index}
    pub fn copied(&self)->bool{self.index==self.total}
    pub fn source_retired(&self)->bool{self.source.is_none()}
    pub fn next_release_demand(&self)->usize{self.source.as_ref().map_or(0,|v|v.capacity()*size_of::<[u8;4]>())}
    /// ▶️ Pays for one pixel copy into the preallocated byte buffer.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,RgbaTransferError>,ValueError>{
        if cancelled{return Ok(Err(RgbaTransferError::Cancelled));}if self.copied(){return Ok(Ok(None));}let bytes=size_of::<usize>()+size_of::<Vec<u8>>()+4;let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<5||!effect.performed(5)?{return Ok(Ok(None));}
        let pixel=self.source.as_ref().expect("retained raster")[self.index];self.destination.as_mut().expect("retained bytes").extend_from_slice(&pixel);self.index+=1;Ok(Ok(Some(RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()})))
    }
    /// ♻️ Releases the complete pixel allocation before byte publication.
    pub fn retire_source(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,RgbaTransferError>,ValueError>{
        if cancelled{return Ok(Err(RgbaTransferError::Cancelled));}if !self.copied()||self.source.is_none(){return Ok(Err(RgbaTransferError::NotReady));}let released=self.source.as_ref().unwrap().capacity()*size_of::<[u8;4]>();let bytes=size_of::<Option<Vec<[u8;4]>>>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_release_bytes<released||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        drop(self.source.take());Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,released_bytes:released,..Default::default()})))
    }
    /// 📤️ Transfers finished bytes only after source retirement.
    pub fn take_result(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vec<u8>,RetainedCloneProgress)>,RgbaTransferError>,ValueError>{
        if cancelled{return Ok(Err(RgbaTransferError::Cancelled));}if !self.copied()||self.source.is_some()||self.destination.is_none(){return Ok(Err(RgbaTransferError::NotReady));}let bytes=2*size_of::<Option<Vec<u8>>>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        Ok(Ok(Some((self.destination.take().unwrap(),RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    pub(crate) fn retirement_empty(&self)->bool{self.source.is_none()&&self.destination.is_none()}
    pub(crate) fn retirement_demand(&self)->crate::retire_one::Quote{if self.source.is_some(){crate::retire_one::option_vector(&self.source)}else{crate::retire_one::option_vector(&self.destination)}}
    pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.is_some(){crate::retire_one::release_option_vec(&mut self.source,effect)}else{crate::retire_one::release_option_vec(&mut self.destination,effect)}}
    /// 🛑️ Returns both owned buffers for caller-funded cleanup of an abandoned transfer.
    pub fn abandon(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<((Option<Vec<[u8;4]>>,Option<Vec<u8>>),RetainedCloneProgress)>,RgbaTransferError>,ValueError>{
        if cancelled{return Ok(Err(RgbaTransferError::Cancelled));}if input.is_none(){return Ok(Err(RgbaTransferError::NotReady));}let bytes=size_of::<Option<Self>>()+size_of::<Option<Vec<[u8;4]>>>()+size_of::<Option<Vec<u8>>>();let grant=effect.grant();if grant.maximum_items<3||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        let Self{source,destination,..}=input.take().unwrap();Ok(Ok(Some(((source,destination),RetainedCloneProgress{copied_items:3,copied_bytes:bytes,..Default::default()}))))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
