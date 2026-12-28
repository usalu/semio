//! 🗜️ Rewrites decoded pixels as the Flate rows a page takes: colour and, where a pixel is not opaque, its alpha for a soft mask.
use semio_framework_deflate::{checksum::adler32_update,RetainedDeflateEncoder};
use semio_framework_pixels::PagedRaster;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,retirement::{RetireOwned,RetirementCursor,RetirementStep}};
use std::sync::Arc;

/// 🧮️ Compressor events one turn may run, which also bounds the bytes it writes.
pub const ROW_EVENTS_PER_TURN:usize=4096;
const ZLIB_HEADER:[u8;2]=[0x78,0x01];
const UP:u8=2;

/// 🧵️ The compressor's matching pages, closed under grant before they are dropped.
#[derive(Default)]
struct Compressor(RetainedDeflateEncoder);
pub struct CompressorClose(RetainedDeflateEncoder);
impl RetireOwned for Compressor{
 type RetirementCursor=CompressorClose;
 fn retirement_seed(mut self)->Self::RetirementCursor{self.0.begin_close();CompressorClose(self.0)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<CompressorClose>())}
 fn controlled_retirement_supported()->bool{true}
}
impl CompressorClose{
 fn close_step(&mut self,_body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetirementStep{
  match self.0.close_step(effect){
   Err(error)=>RetirementStep::Failure(error.into(),0),
   Ok(step)=>{let progress=step.progress();if self.0.terminal_is_empty()&&progress==Default::default(){RetirementStep::Complete(0)}else{RetirementStep::Progress(progress,1)}}
  }
 }
}
impl RetirementCursor for CompressorClose{
 fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(std::mem::size_of::<Self>())}
 fn next_demand(&self,_body:usize)->Result<RetirementDemand,ValueError>{self.0.retirement_demands()}
 semio_framework_value::native_retirement_reply!();
}

/// 📚️ Colour rows first, then alpha rows; each plane is one zlib stream of Up-filtered rows.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct PageRowsJob{compressor:Compressor,source:Option<semio_framework_pixels::retirement::PagedRasterLease>,colour:Vec<u8>,alpha:Vec<u8>,at:usize,pending:Option<u8>,adler:u32,masked:bool,plane:u8,translucent:bool,complete:bool}
impl PageRowsJob{
 /// 🏁️ Starts the rows of one raster; the matching pages of an earlier picture are reused.
 pub fn begin(&mut self,raster:Arc<PagedRaster>)->Result<(),ValueError>{
  if self.compressor.0.is_complete(){self.compressor.0.restart()?;}
  self.source=Some(semio_framework_pixels::retirement::PagedRasterLease(raster));self.colour.clear();self.alpha.clear();self.colour.extend_from_slice(&ZLIB_HEADER);self.at=0;self.pending=None;self.adler=1;self.plane=0;self.translucent=false;self.complete=false;Ok(())
 }
 pub fn busy(&self)->bool{self.source.is_some()}
 pub fn complete(&self)->bool{self.complete}
 /// 📏️ Room for one turn's output in the plane now written.
 pub fn output(&mut self)->&mut Vec<u8>{if self.plane==0{&mut self.colour}else{&mut self.alpha}}
 pub fn demands(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{capacity_bytes:self.compressor.0.next_capacity_byte_demand()?,copy_bytes:self.compressor.0.next_copy_byte_demand()?,depth:self.compressor.0.next_depth_demand()?,..Default::default()})}
 fn channels(&self)->usize{if self.plane==0{3}else{1}}
 fn length(&self)->usize{self.source.as_ref().map_or(0,|source|source.0.height as usize*(1+source.0.width as usize*self.channels()))}
 /// 🔢️ The byte at `at` of the plane's filtered rows.
 fn byte(&mut self)->Option<u8>{
  let source=&self.source.as_ref()?.0;let channels=self.channels();let width=source.width as usize;
  let stride=1+width*channels;if self.at>=source.height as usize*stride{return None;}
  let(row,column)=(self.at/stride,self.at%stride);if column==0{return Some(UP);}
  let(pixel,channel)=((column-1)/channels,(column-1)%channels);let channel=if self.plane==0{channel}else{3};
  let sample=source.samples.get(row*width+pixel)?;let above=if row==0{0}else{source.samples.get((row-1)*width+pixel)?[channel]};
  if sample[3]!=255{self.translucent=true;}
  Some(sample[channel].wrapping_sub(above))
 }
 /// 👣️ One compressor event under the caller's grant.
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.complete{return Ok(Default::default());}
  if self.pending.is_none(){if let Some(byte)=self.byte(){self.pending=Some(byte);self.adler=adler32_update(self.adler,&[byte]);self.at+=1;}}
  let ended=self.pending.is_none()&&self.at>=self.length();
  let mut written=[0u8];let step=self.compressor.0.advance(&mut self.pending,ended,&mut written,effect)?;
  if step.written_bytes==1{let byte=written[0];self.output().push(byte);}
  if step.complete{
   let tail=self.adler.to_be_bytes();self.output().extend_from_slice(&tail);
   if self.plane==0&&self.translucent{self.compressor.0.restart()?;self.plane=1;self.at=0;self.adler=1;self.alpha.extend_from_slice(&ZLIB_HEADER);}else{self.masked=self.plane==1;self.complete=true;}
  }
  Ok(step.progress)
 }
 /// 📤️ Hands the finished streams over and releases the raster.
 pub fn take(&mut self)->(Arc<[u8]>,Option<Arc<[u8]>>){
  self.source=None;self.complete=false;
  let colour=Arc::from(self.colour.as_slice());let alpha=self.masked.then(||Arc::from(self.alpha.as_slice()));
  self.masked=false;(colour,alpha)
 }
}
