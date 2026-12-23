//! ♻️ Image read leases retain the codec's original allocation through funded close.
use crate::RasterImage;
use semio_framework_value::retirement::{RetireOwned,arc_custody::ArcLeaseRetirement};
use std::{sync::Arc,ops::Deref,mem::size_of};
#[derive(Clone,Debug)]
pub struct RasterLease(pub Arc<RasterImage>);
impl Deref for RasterLease {type Target=RasterImage;fn deref(&self)->&RasterImage{&self.0}}
impl RetireOwned for RasterLease {
 type RetirementCursor=ArcLeaseRetirement<RasterImage>;
 fn retirement_seed(self)->Self::RetirementCursor{ArcLeaseRetirement::lease(self.0)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<ArcLeaseRetirement<RasterImage>>())}
 fn controlled_retirement_supported()->bool{true}
}
/// 🧩️ Shares a page-backed source until its original allocation can be retired.
#[derive(Clone,Debug)]
pub struct PagedRasterLease(pub Arc<crate::PagedRaster>);
impl Deref for PagedRasterLease{type Target=crate::PagedRaster;fn deref(&self)->&Self::Target{&self.0}}
impl RetireOwned for PagedRasterLease{
 type RetirementCursor=ArcLeaseRetirement<crate::PagedRaster>;
 fn retirement_seed(self)->Self::RetirementCursor{ArcLeaseRetirement::lease(self.0)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
/// 🎨️ Original RGBA sources may own contiguous generated pixels or independently retired pages; a window reads the
/// `[left, top, width, height]` rectangle of paged pixels without copying them.
#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub enum RasterSourceLease{Contiguous(RasterLease),Paged(PagedRasterLease),Window(PagedRasterLease,[u32;4])}
impl RasterSourceLease{
 pub fn width(&self)->u32{match self{Self::Contiguous(image)=>image.width,Self::Paged(image)=>image.width,Self::Window(_,[_,_,width,_])=>*width}}
 pub fn height(&self)->u32{match self{Self::Contiguous(image)=>image.height,Self::Paged(image)=>image.height,Self::Window(_,[_,_,_,height])=>*height}}
 pub fn byte_len(&self)->usize{match self{Self::Contiguous(image)=>image.pixels.len(),Self::Paged(image)=>image.samples.len().saturating_mul(4),Self::Window(image,[left,top,width,height])=>if left.checked_add(*width).is_some_and(|right|right<=image.width)&&top.checked_add(*height).is_some_and(|bottom|bottom<=image.height){(*width as usize).saturating_mul(*height as usize).saturating_mul(4)}else{0}}}
 pub fn same_owner(&self,other:&Self)->bool{match(self,other){(Self::Contiguous(a),Self::Contiguous(b))=>Arc::ptr_eq(&a.0,&b.0),(Self::Paged(a),Self::Paged(b))=>Arc::ptr_eq(&a.0,&b.0),(Self::Window(a,from),Self::Window(b,to))=>Arc::ptr_eq(&a.0,&b.0)&&from==to,_=>false}}
 pub fn rgba(&self,index:usize)->Option<[u8;4]>{match self{Self::Contiguous(image)=>{let at=index.checked_mul(4)?;image.pixels.get(at..at.checked_add(4)?)?.try_into().ok()},Self::Paged(image)=>image.samples.get(index).copied(),Self::Window(image,[left,top,width,height])=>{let width=*width as usize;if width==0||index/width>=*height as usize{return None;}image.samples.get((index/width+*top as usize)*image.width as usize+index%width+*left as usize).copied()}}}
}
