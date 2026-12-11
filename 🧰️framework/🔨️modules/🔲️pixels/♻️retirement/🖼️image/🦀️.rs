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
/// 🎨️ Original RGBA sources may own contiguous generated pixels or independently retired pages.
#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub enum RasterSourceLease{Contiguous(RasterLease),Paged(PagedRasterLease)}
impl RasterSourceLease{
 pub fn width(&self)->u32{match self{Self::Contiguous(image)=>image.width,Self::Paged(image)=>image.width}}
 pub fn height(&self)->u32{match self{Self::Contiguous(image)=>image.height,Self::Paged(image)=>image.height}}
 pub fn byte_len(&self)->usize{match self{Self::Contiguous(image)=>image.pixels.len(),Self::Paged(image)=>image.samples.len().saturating_mul(4)}}
 pub fn same_owner(&self,other:&Self)->bool{match(self,other){(Self::Contiguous(a),Self::Contiguous(b))=>Arc::ptr_eq(&a.0,&b.0),(Self::Paged(a),Self::Paged(b))=>Arc::ptr_eq(&a.0,&b.0),_=>false}}
 pub fn rgba(&self,index:usize)->Option<[u8;4]>{match self{Self::Contiguous(image)=>{let at=index.checked_mul(4)?;image.pixels.get(at..at.checked_add(4)?)?.try_into().ok()},Self::Paged(image)=>image.samples.get(index).copied()}}
}
impl crate::png_encoding::PagedPngRasterSource for PagedRasterLease{
 fn width(&self)->u32{self.width}
 fn height(&self)->u32{self.height}
 fn byte_len(&self)->usize{self.samples.len().saturating_mul(4)}
 fn byte_at(&self,index:usize)->Option<u8>{self.samples.get(index/4).map(|sample|sample[index%4])}
 fn byte_depth(&self,index:usize)->Result<usize,semio_framework_value::ValueError>{self.samples.next_get_depth_demand(index/4).map_err(Into::into)}
}
