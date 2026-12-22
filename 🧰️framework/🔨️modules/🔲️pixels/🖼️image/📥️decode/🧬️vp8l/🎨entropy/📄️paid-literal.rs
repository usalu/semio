//! 🎨 Original-page literal decoding with separately paid bit and table turns.
use std::mem::size_of;
use semio_framework_pixels_vp8l::entropy::{LiteralError,LiteralTurn};
pub use semio_framework_pixels_vp8l::huffman::PrefixTable;
use semio_framework_value::{ByteReadSource,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,paged::PagedBytes,retained_clone::retained_clone_grant_admits};

/// 🧵️ Retains one source borrow and five paid table borrows through literal reconstruction.
pub struct PaidPagedLiteral<'s,'t,const N:usize>{
 source:&'s PagedBytes<N>,trees:[&'t dyn PrefixTable;5],position:usize,end:usize,width:u32,total:usize,emitted:usize,channel:u8,code:u32,depth:usize,pixel:[u8;4],pending:Option<(u32,usize)>,complete:bool,failure:Option<LiteralError>,backref:Option<u16>,
}
impl<'s,'t,const N:usize> PaidPagedLiteral<'s,'t,N>{
 /// 🎟️ Binds only a valid source extent and five completed uncached tables.
 pub fn admit(source:&'s PagedBytes<N>,start:usize,end:usize,trees:[&'t dyn PrefixTable;5],width:u32,height:u32,maximum_pixels:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,LiteralError>,ValueError>{
  if cancelled{return Ok(Err(LiteralError::Cancelled))}let total=usize::try_from(u64::from(width)*u64::from(height)).ok();
  if width==0||height==0||width>16384||height>16384||total.is_none_or(|n|n>maximum_pixels)||start>end||source.len().checked_mul(8).is_none_or(|n|end>n){return Ok(Err(LiteralError::Bounds))}
  if trees.iter().zip([280,256,256,256,40]).enumerate().any(|(i,(t,n))|!t.ready()||t.alphabet_size()!=n||(i<4&&t.active_symbols()==0)){return Ok(Err(LiteralError::Trees))}
  let bytes=size_of::<Self>();let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<bytes||g.maximum_depth==0||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None))}
  Ok(Ok(Some((Self{source,trees,position:start,end,width,total:total.unwrap(),emitted:0,channel:0,code:0,depth:0,pixel:[0;4],pending:None,complete:false,failure:None,backref:None},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
 }
 pub fn complete(&self)->bool{self.complete}
 pub fn failure(&self)->Option<LiteralError>{self.failure}
 pub fn backreference(&self)->Option<(u16,usize,usize)>{self.backref.map(|s|(s,self.position,self.emitted))}
 pub fn frontier(&self)->(usize,usize,u8,u32,usize,bool,bool){(self.position,self.emitted,self.channel,self.code,self.depth,self.pending.is_some(),self.complete)}
 /// 📏️ Quotes the next source read or the separate original table lookup.
 pub fn next_demand(&self)->Result<(RetirementDemand,u64,usize),ValueError>{
  if self.complete||self.failure.is_some(){return Ok((Default::default(),0,0))}
  let base=size_of::<Self>();
  if let Some((code,depth))=self.pending{let(d,w,items)=self.trees[usize::from(self.channel)].prefix_demand(code,depth)?;return Ok((RetirementDemand{copy_bytes:base.checked_add(d.copy_bytes).ok_or_else(||ValueError::invariant("VP8L literal copy quote overflow"))?,depth:d.depth.max(1),..d},w.checked_add(1).ok_or_else(||ValueError::invariant("VP8L literal work quote overflow"))?,items.checked_add(1).ok_or_else(||ValueError::invariant("VP8L literal item quote overflow"))?))}
  if self.channel<4&&self.trees[usize::from(self.channel)].single_symbol().is_none()&&self.position<self.end{let index=self.position/8;let work=self.source.retained_bytes().get_source_work_demand(index)?.checked_add(1).ok_or_else(||ValueError::invariant("VP8L source work quote overflow"))?;return Ok((RetirementDemand{copy_bytes:base,depth:self.source.byte_read_depth(index)?.max(1),..Default::default()},work,1))}
  Ok((RetirementDemand{copy_bytes:base,depth:1,..Default::default()},1,1))
 }
 fn accept(&mut self,symbol:u16){self.code=0;self.depth=0;if self.channel==0&&symbol>=280{self.failure=Some(LiteralError::ColorCache)}else if self.channel==0&&symbol>=256{self.backref=Some(symbol);self.failure=Some(LiteralError::BackReference)}else if symbol>255{self.failure=Some(LiteralError::InvalidCode)}else{self.pixel[[1usize,0,2,3][usize::from(self.channel)]]=symbol as u8;self.channel+=1}}
 /// ▶️ Pays one bit read, canonical lookup, singleton, or pixel transition.
 pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<LiteralTurn>,LiteralError>,ValueError>{
  if cancelled{return Ok(Err(LiteralError::Cancelled))}if self.complete||self.failure.is_some(){return Ok(Ok(None))}
  let(d,w,items)=self.next_demand()?;let g=effect.grant();if g.maximum_items<items||!retained_clone_grant_admits(g,d)||effect.remaining_work_units()?<w{return Ok(Ok(None))}
  let base=size_of::<Self>();let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:base,..Default::default()};let mut pixel=None;
  if let Some((code,depth))=self.pending{
   if !effect.performed(1)?{return Ok(Ok(None))}let nested=RetainedCloneGrant{maximum_items:g.maximum_items-1,maximum_copy_bytes:g.maximum_copy_bytes-base,..g};
   let(symbol,paid)=self.trees[usize::from(self.channel)].prefix_paid(code,depth,&mut effect.nested(nested))?.ok_or_else(||ValueError::invariant("funded VP8L prefix stalled"))?;if !paid.fits(nested){return Err(ValueError::invariant("VP8L prefix receipt exceeded its grant").with_retained_progress(paid))}progress.copied_items+=paid.copied_items;progress.copied_bytes+=paid.copied_bytes;progress.retained_capacity_bytes+=paid.retained_capacity_bytes;progress.released_bytes+=paid.released_bytes;self.pending=None;self.code=code;self.depth=depth;if let Some(symbol)=symbol{self.accept(symbol)}else if depth==15{self.failure=Some(LiteralError::InvalidCode)}
  }else if self.channel==4{if !effect.performed(1)?{return Ok(Ok(None))}pixel=Some(self.pixel);self.emitted+=1;self.channel=0;self.pixel=[0;4];self.complete=self.emitted==self.total}
  else if let Some(symbol)=self.trees[usize::from(self.channel)].single_symbol(){if !effect.performed(1)?{return Ok(Ok(None))}self.accept(symbol)}
  else if self.position==self.end{if !effect.performed(1)?{return Ok(Ok(None))}self.failure=Some(LiteralError::Truncated)}
  else{if !effect.performed(w)?{return Ok(Ok(None))}let byte=self.source.byte_at(self.position/8).ok_or_else(||ValueError::invariant("VP8L original source changed"))?;let bit=(byte>>(self.position%8))&1;self.position+=1;self.pending=Some(((self.code<<1)|u32::from(bit),self.depth+1))}
  Ok(Ok(Some(LiteralTurn{progress,pixel,complete:self.complete,failure:self.failure})))
 }
}

#[cfg(test)]
#[path="🧪️paid-literal.rs"]
mod tests;
