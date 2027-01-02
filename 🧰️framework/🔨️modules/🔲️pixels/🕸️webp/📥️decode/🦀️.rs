//! 🕸️ Resumable still WebP decoding under caller-funded turns: lossless (VP8L) and lossy (VP8) with an ALPH alpha plane.
//! See [RFC 9649](https://www.rfc-editor.org/rfc/rfc9649.html).
use semio_framework_pixels_decode_turn::{DecodeControl,DecodeMachine};
pub use semio_framework_pixels_decode_turn::{DecodeError,DecodeInput,ResumableDecode};
use semio_framework_pixels_raster::RasterImage;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,PagedList,PagedListReservationOutcome,paged::{ByteReadSource,PagedBytes},retained_clone::{RetainedCloneProgress,retained_clone_grant_admits},retirement::{RetireOwned,controlled::ControlledRetirement}};

#[path="🌫️lossy/📊️tables/🦀️.rs"]
mod tables;
#[path="🪶️lossless/🦀️.rs"]
mod lossless;
#[path="🌫️lossy/🦀️.rs"]
mod lossy;
#[path="📄️paging.rs"]
mod paging;
pub use paging::PagedWebpDecodeJob;
#[path="🧭️header.rs"]
mod header;
pub use header::{StillWebpHeader, probe_still_webp};
use lossless::Lossless;
use lossy::Lossy;

const INVALID:DecodeError=DecodeError::Invalid("Invalid WebP file. | Ungültige WebP-Datei.");
const TRUNCATED:DecodeError=DecodeError::Invalid("The WebP file ends too early. | Die WebP-Datei endet vorzeitig.");
const ANIMATED:DecodeError=DecodeError::Unsupported("Animated WebP is not supported. Export one frame as a still image. | Animiertes WebP wird nicht unterstützt. Exportiere ein Einzelbild.");
const ALPHA:DecodeError=DecodeError::Unsupported("This WebP alpha compression is not supported. | Diese WebP-Alpha-Kompression wird nicht unterstützt.");
/// 📦️ Bytes one plane step handles.
const CHUNK:usize=1024;
const ALPHA_FILTER_STEP:usize=128;
const MAXIMUM_ALPHA_PIXELS:usize=1<<28;
const ALPHA_PAGE_DEPTH:usize=8;
const MAXIMUM_CHUNKS:usize=4096;
/// ⏱️ Work available to one bounded still WebP step in interactive hosts.
pub const WEBP_STEP_WORK_LIMIT:u64=16_384;

/// 🧩️ The next RIFF chunk at `at`: its four character code and payload range.
fn chunk(data:&(impl ByteReadSource+?Sized),at:usize,limit:usize)->Option<([u8;4],usize,usize)>{
 let mut header=[0;8];
 let start=at.checked_add(header.len())?;
 if start>limit||data.read_bytes(at,&mut header)!=header.len(){return None}
 let length=u32::from_le_bytes(header[4..8].try_into().ok()?)as usize;
 let end=start.checked_add(length)?;
 if end.checked_add(length%2)?>limit{return None}
 Some((header[..4].try_into().ok()?,start,end))
}

/// 📏️ Bounds all WebP chunk reads to the declared RIFF container.
fn riff_extent(data:&(impl ByteReadSource+?Sized))->Option<usize>{
 let mut size=[0;4];
 if data.read_bytes(4,&mut size)!=size.len(){return None}
 let length=u32::from_le_bytes(size)as usize;
 if length<4||length%2!=0{return None}
 length.checked_add(8).filter(|end|*end<=data.byte_len())
}

/// 🧭️ The TIFF-structured EXIF block of a WebP file, for reading its orientation.
pub fn exif_orientation_block(data:&[u8])->Option<&[u8]>{
 if data.get(..4)!=Some(b"RIFF")||data.get(8..12)!=Some(b"WEBP"){return None}
 let limit=riff_extent(data)?;
 let mut at=12;
 for _ in 0..MAXIMUM_CHUNKS{
  let(code,start,end)=chunk(data,at,limit)?;
  if &code==b"EXIF"{let block=&data[start..end];return Some(block.strip_prefix(b"Exif\0\0").unwrap_or(block))}
  at=end+(end-start)%2;
 }
 None
}

/// 🧭️ A bounded RIFF metadata walk that retains no source bytes.
#[derive(Default)]
pub struct WebpExifChunks{header:[u8;12],index:usize,at:usize,limit:usize,chunks:usize,start:usize,end:usize,phase:u8,found:Option<(usize,usize)>}
impl WebpExifChunks{
 /// ✅️ Whether the first EXIF block or the end of the declared RIFF was reached.
 pub fn done(&self)->bool{self.phase==3}
 /// 📍️ The TIFF payload range within the unchanged original, once complete.
 pub fn range(&self)->Option<(usize,usize)>{if self.done(){self.found}else{None}}
 /// ⏭️ Reads at most one input byte and reports completion and bytes read.
 pub fn step(&mut self,data:&(impl ByteReadSource+?Sized))->(bool,usize){
  if self.done(){return (true,0)}
  if self.phase==1&&(self.chunks>=MAXIMUM_CHUNKS||self.at.checked_add(8).is_none_or(|end|end>self.limit)){self.phase=3;return (true,0)}
  let offset=match self.phase{0=>Some(self.index),1=>self.at.checked_add(self.index),2=>self.start.checked_add(self.index),_=>None};
  let Some(byte)=offset.and_then(|at|data.byte_at(at)) else{self.phase=3;return (true,0)};
  self.header[self.index]=byte;self.index+=1;
  match self.phase{
   0 if self.index==12=>{
    let length=u32::from_le_bytes(self.header[4..8].try_into().unwrap()) as usize;
    let limit=length.checked_add(8).filter(|end|length>=4&&length%2==0&&*end<=data.byte_len());
    if &self.header[..4]!=b"RIFF"||&self.header[8..12]!=b"WEBP"||limit.is_none(){self.phase=3;}else{self.limit=limit.unwrap();self.at=12;self.index=0;self.phase=1;}
   },
   1 if self.index==8=>{
    let length=u32::from_le_bytes(self.header[4..8].try_into().unwrap()) as usize;
    let bounds=self.at.checked_add(8).and_then(|start|start.checked_add(length).and_then(|end|end.checked_add(length%2).filter(|next|*next<=self.limit).map(|next|(start,end,next))));
    self.chunks+=1;self.index=0;
    if let Some((start,end,next))=bounds{if &self.header[..4]==b"EXIF"{self.start=start;self.end=end;if length<6{self.found=Some((start,end));self.phase=3;}else{self.phase=2;}}else{self.at=next;}}else{self.phase=3;}
   },
   2 if self.index==6=>{let start=if &self.header[..6]==b"Exif\0\0"{self.start+6}else{self.start};self.found=Some((start,self.end));self.phase=3;},
   _=>{}
  }
  (self.done(),1)
 }
}

/// 🧵️ One WebP decode: chunk walk, then the lossless stream, or the lossy frame with its alpha plane.
#[derive(semio_framework_value::RetireOwned)]
pub struct WebpDecodeJob<S:ByteReadSource+RetireOwned=Vec<u8>>{
 source:S,max_pixels:usize,source_depth:usize,source_work:u64,control:DecodeControl,phase:&'static str,riff_limit:usize,at:usize,chunks:usize,stream:usize,stream_end:usize,lossless_stream:bool,canvas:Option<(u32,u32)>,exif:Option<(usize,usize)>,alpha:usize,alpha_end:usize,alpha_compressed:bool,filtering:u8,position:usize,plane:PagedList<u8,MAXIMUM_ALPHA_PIXELS>,lossless:Lossless,lossy:Lossy,image:RasterImage,
}

impl WebpDecodeJob<Vec<u8>>{
 pub fn new(input:DecodeInput)->Result<Self,(DecodeError,DecodeInput)>{
  let DecodeInput{data,max_pixels,max_bytes}=input;
  Self::from_source(data,max_pixels,max_bytes).map_err(|(error,data)|(error,DecodeInput{data,max_pixels,max_bytes}))
 }
 /// 🧾️ Returns the owned encoded bytes only after the entire still has decoded successfully.
 pub fn into_validated_encoding(self)->Result<Vec<u8>,(DecodeError,Self)>{
  if let Err(error)=self.check(){return Err((error,self))}
  if !self.finished()||self.source.is_empty(){return Err((DecodeError::Incomplete,self))}
  Ok(self.source)
 }


 /// 📤️ Transfers a verified encoding once while the decoder keeps its working storage.
 pub fn take_validated_encoding(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Vec<u8>,RetainedCloneProgress)>,DecodeError>{
  self.check()?;
  if !self.finished()||self.source.is_empty(){return Err(DecodeError::Incomplete)}
  let demand=RetirementDemand{copy_bytes:size_of::<Vec<u8>>(),depth:1,..Default::default()};
  let grant=effect.grant();
  if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand){return Ok(None)}
  if effect.remaining_work_units().map_err(|_|DecodeError::WorkLimit)?<1{return Ok(None)}
  if !effect.performed(1).map_err(|_|DecodeError::WorkLimit)?{return Ok(None)}
  Ok(Some((std::mem::take(&mut self.source),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
 }
}

impl<S:ByteReadSource+RetireOwned> WebpDecodeJob<S>{
 fn from_source(source:S,max_pixels:usize,max_bytes:usize)->Result<Self,(DecodeError,S)>{
  if !valid_source(&source,max_bytes){return Err((INVALID,source))}
  Ok(Self::with_source(source,max_pixels,1,0))
 }
 fn with_source(source:S,max_pixels:usize,source_depth:usize,source_work:u64)->Self{
  let mut lossless=Lossless::new();
  lossless.set_source_work(source_work);
  Self{source,max_pixels,source_depth,source_work,control:Default::default(),phase:"chunks",riff_limit:0,at:12,chunks:0,stream:0,stream_end:0,lossless_stream:false,canvas:None,exif:None,alpha:0,alpha_end:0,alpha_compressed:false,filtering:0,position:0,plane:PagedList::new(),lossless,lossy:Lossy::new(),image:RasterImage::default()}
 }
 fn walk(&mut self)->Result<(),DecodeError>{
  let data=&self.source;
  if self.riff_limit==0{self.riff_limit=riff_extent(data).ok_or(TRUNCATED)?;}
  let limit=self.riff_limit;
  if self.at==limit{
   if self.stream==0{return Err(TRUNCATED)}
   if self.lossless_stream{
    self.lossless.begin(self.stream,self.stream_end);
    self.phase="lossless";
   }else{
    self.phase="lossy-header";
   }
   return Ok(())
  }
  let(code,start,end)=chunk(data,self.at,limit).ok_or(TRUNCATED)?;
  self.chunks+=1;
  if self.chunks>MAXIMUM_CHUNKS{return Err(INVALID)}
  let padding=(end-start)%2;
  if padding!=0&&data.byte_at(end).ok_or(TRUNCATED)?!=0{return Err(INVALID)}
  match &code{
   b"VP8X"=>{
    let mut header=[0;10];
    if end-start!=header.len()||self.canvas.is_some()||self.stream!=0||self.alpha!=0{return Err(INVALID)}
    if data.read_bytes(start,&mut header)!=header.len(){return Err(TRUNCATED)}
    if header[0]&2!=0{return Err(ANIMATED)}
    let width=u32::from_le_bytes([header[4],header[5],header[6],0])+1;
    let height=u32::from_le_bytes([header[7],header[8],header[9],0])+1;
    if u64::from(width)*u64::from(height)>self.max_pixels as u64{return Err(DecodeError::Invalid("WebP pixel limit exceeded"))}
    self.canvas=Some((width,height));
   }
   b"EXIF" if self.exif.is_none()=>{
    let mut prefix=[0;6];
    let start=if end-start>=prefix.len()&&data.read_bytes(start,&mut prefix)==prefix.len()&&prefix==*b"Exif\0\0"{start+prefix.len()}else{start};
    self.exif=Some((start,end));
   }
   b"ANIM"|b"ANMF"=>return Err(ANIMATED),
   b"ALPH"=>{
    if self.alpha!=0||self.stream!=0||start==end{return Err(INVALID)}
    self.alpha=start;
    self.alpha_end=end;
   }
   b"VP8L"|b"VP8 "=>{
    if self.stream!=0||(&code==b"VP8L"&&self.alpha!=0){return Err(INVALID)}
    self.stream=start;
    self.stream_end=end;
    self.lossless_stream=&code==b"VP8L";
   }
   _=>{}
  }
  self.at=end+padding;
  Ok(())
 }
 fn check_canvas(&self,width:usize,height:usize)->Result<(),DecodeError>{
  if self.canvas.is_some_and(|(x,y)|x as usize!=width||y as usize!=height){return Err(INVALID)}
  Ok(())
 }
 fn source_reads(&self)->u64{
  match self.phase{
   "chunks"=>32,
   "lossless"|"alpha-stream"=>self.lossless.source_reads(),
   "lossy-header"|"lossy"=>self.lossy.source_reads(),
   "alpha-header"=>1,
   "alpha-plane" if !self.alpha_compressed=>1,
   _=>0,
  }
 }
 fn alpha_header(&mut self)->Result<(),DecodeError>{
  if self.alpha_end<=self.alpha{return Err(INVALID)}
  let header=self.source.byte_at(self.alpha).ok_or(TRUNCATED)?;self.filtering=(header>>2)&3;
  match header&3{
   0=>{if self.alpha_end-self.alpha-1<self.lossy.width*self.lossy.height{return Err(TRUNCATED)}}
   1=>{self.alpha_compressed=true;}
   _=>return Err(ALPHA),
  }
  self.phase="alpha-allocate";Ok(())
 }
 fn alpha_extent(&self)->usize{self.lossy.width*self.lossy.height}
 fn alpha_page_demand(&self)->RetirementDemand{
  let extent=self.alpha_extent();
  RetirementDemand{
   copy_bytes:self.plane.next_capacity_copy_byte_demand(extent).unwrap_or(0),
   capacity_bytes:self.plane.next_capacity_allocation_bytes(extent).ok().flatten().unwrap_or(0),
   depth:self.plane.next_capacity_depth_demand(extent).unwrap_or(1).max(1),
   ..Default::default()
  }
 }
 fn alpha_lookup_work(&self,index:usize)->u64{self.plane.get_source_work_demand(index).unwrap_or(0)}
 fn alpha_copy(&mut self)->Result<(),DecodeError>{
  let from=self.plane.len();
  let remaining=(self.alpha_extent()-from).min(CHUNK);
  let mut chunk=[0;CHUNK];
  let bytes=if self.alpha_compressed{
   for (at,value) in chunk[..remaining].iter_mut().enumerate(){*value=self.image.pixels[(from+at)*4+1];}
   &chunk[..remaining]
  }else{
   let fragment=self.source.contiguous_fragment(self.alpha+1+from).ok_or(TRUNCATED)?;
   &fragment[..fragment.len().min(remaining)]
  };
  if self.plane.extend_reserved_from_slice(bytes)!=bytes.len(){return Err(INVALID)}
  if self.plane.len()==self.alpha_extent(){self.position=0;self.phase="alpha-unfilter";}
  Ok(())
 }
 fn alpha_unfilter(&mut self){
  if self.filtering==0{self.position=0;self.phase="lossy";return}
  let width=self.lossy.width;let total=self.alpha_extent();let end=total.min(self.position+ALPHA_FILTER_STEP);
  for index in self.position..end{
   let(x,y)=(index%width,index/width);
   let predicted=match self.filtering{
    _ if index==0=>0,
    _ if y==0=>self.plane[index-1],
    _ if x==0=>self.plane[index-width],
    1=>self.plane[index-1],
    2=>self.plane[index-width],
    _=>(i32::from(self.plane[index-1])+i32::from(self.plane[index-width])-i32::from(self.plane[index-width-1])).clamp(0,255)as u8,
   };
   self.plane[index]=self.plane[index].wrapping_add(predicted);
  }
  self.position=end;
  if end==total{self.position=0;self.phase="lossy";}
 }
 fn alpha_apply(&mut self){
  let total=self.plane.len();let end=total.min(self.position+CHUNK/4);
  for index in self.position..end{self.image.pixels[index*4+3]=self.plane[index];}
  self.position=end;
  if end==total{self.phase="complete";}
 }
}

/// 📋️ Checks a bounded signature without taking source ownership.
fn valid_source(source:&(impl ByteReadSource+?Sized),max_bytes:usize)->bool{
 let mut header=[0;12];
 (20..=max_bytes).contains(&source.byte_len())&&source.read_bytes(0,&mut header)==header.len()
  &&header[..4]==*b"RIFF"&&header[8..12]==*b"WEBP"
}

impl<const N:usize> WebpDecodeJob<PagedBytes<N>>{
 fn paged_input_quote(pages:&PagedBytes<N>,max_pixels:usize,max_bytes:usize)->Result<(RetirementDemand,u64,u64),DecodeError>{
  if max_pixels==0||!(20..=max_bytes).contains(&pages.len()){return Err(INVALID)}
  let depth=pages.byte_read_depth(0).map_err(|_|DecodeError::WorkLimit)?;
  let source_work=pages.retained_bytes().get_source_work_demand(pages.len()-1).map_err(|_|DecodeError::WorkLimit)?;
  let copy_bytes=size_of::<Option<Self>>()+size_of::<Option<PagedBytes<N>>>();
  let demand=RetirementDemand{copy_bytes,depth:depth.max(1),..Default::default()};
  let work=source_work.saturating_mul(12).saturating_add((copy_bytes as u64).max(16));
  Ok((demand,work,source_work))
 }
 /// 📥️ Admits exact immutable pages after funding signature reads and the owner transfer.
 pub fn admit_paged(source:&mut ControlledRetirement<PagedBytes<N>>,max_pixels:usize,max_bytes:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,DecodeError>{
  if !source.original_is_untouched(){return Err(DecodeError::Incomplete)}
  let pages=source.original().ok_or(DecodeError::Incomplete)?;
  let (demand,admission_work,source_work)=Self::paged_input_quote(pages,max_pixels,max_bytes)?;
  if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units().map_err(|_|DecodeError::WorkLimit)?<admission_work{return Ok(None)}
  if !effect.performed(admission_work).map_err(|_|DecodeError::WorkLimit)?{return Ok(None)}
  if !valid_source(pages,max_bytes){return Err(INVALID)}
  let pages=source.take_original().ok_or(DecodeError::Incomplete)?;
  Ok(Some((Self::with_source(pages,max_pixels,demand.depth,source_work),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
 }
}

impl<S:ByteReadSource+RetireOwned> DecodeMachine for WebpDecodeJob<S>{
 fn control(&self)->&DecodeControl{&self.control}
 fn control_mut(&mut self)->&mut DecodeControl{&mut self.control}
 fn finished(&self)->bool{self.phase=="complete"}
 fn pixels(&self)->(usize,usize){
  let(total,done)=match self.phase{"lossless"=>(self.lossless.width*self.lossless.height,self.lossless.done_pixels()),_=>(self.lossy.width*self.lossy.height,self.lossy.done_pixels())};
  (if self.finished(){self.image.pixels.len()/4}else{done.min(total)},if self.finished(){self.image.pixels.len()/4}else{total})
 }
 fn copy_demand(&self)->usize{match self.phase{"lossless"|"alpha-stream"=>self.lossless.copy_demand(&self.image),"lossy"|"lossy-header"=>self.lossy.copy_demand(),"alpha-allocate"=>self.alpha_page_demand().copy_bytes,"alpha-plane"|"alpha-unfilter"|"alpha-apply"=>CHUNK,"chunks"=>64,_=>32}}
 fn capacity_demand(&self)->usize{match self.phase{"lossless"|"alpha-stream"=>self.lossless.capacity_demand(&self.image),"lossy"=>self.lossy.capacity_demand(&self.image),"alpha-allocate"=>self.alpha_page_demand().capacity_bytes,_=>0}}
 fn depth_demand(&self)->usize{
  let source=if self.source_work!=0&&self.source_reads()!=0{self.source_depth}else{1};
  let plane=match self.phase{
   "alpha-allocate"=>self.alpha_page_demand().depth,
   "alpha-plane"|"alpha-unfilter"|"alpha-apply"=>ALPHA_PAGE_DEPTH,
   _=>1,
  };
  source.max(plane)
 }
 fn work_demand(&self)->u64{
  let compute=(self.copy_demand() as u64).max(if matches!(self.phase,"lossless"|"alpha-stream"){self.lossless.local_work_demand()}else{0}).max(16);
  let plane_work=match self.phase{
   "alpha-plane"=>4*self.plane.push_reserved_source_work_demand().unwrap_or(ALPHA_PAGE_DEPTH as u64),
   "alpha-unfilter" if self.filtering!=0=>{
    let end=self.alpha_extent().min(self.position+ALPHA_FILTER_STEP);
    5*(end-self.position) as u64*self.alpha_lookup_work(end.saturating_sub(1))
   },
   "alpha-apply"=>{
    let end=self.alpha_extent().min(self.position+CHUNK/4);
    (end-self.position) as u64*self.alpha_lookup_work(end.saturating_sub(1))
   },
   _=>0,
  };
  compute.saturating_add(plane_work).saturating_add(self.source_work.max(1).saturating_mul(self.source_reads()))
 }
 fn has_funded_step(&self)->bool{self.phase=="alpha-allocate"&&self.plane.capacity()<self.alpha_extent()}
 fn funded_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,DecodeError>{
  let extent=self.alpha_extent();
  match self.plane.reserve_exact_capacity_one(extent,effect).result.map_err(|_|DecodeError::AllocationFailed)?{
   PagedListReservationOutcome::Denied=>Ok(Default::default()),
   PagedListReservationOutcome::Ready(progress)=>Ok(RetainedCloneProgress{
    copied_items:usize::from(progress.progressed),
    copied_bytes:progress.placed_bytes,
    retained_capacity_bytes:progress.allocated_bytes,
    ..Default::default()
   }),
  }
 }
 fn step(&mut self)->Result<(),DecodeError>{
  let max=self.max_pixels;
  match self.phase{
   "chunks"=>self.walk()?,
   "lossless"=>{
    let reading_header=self.lossless.width==0;
    self.lossless.step(&self.source,&mut self.image,max)?;
    if reading_header{self.check_canvas(self.lossless.width,self.lossless.height)?;}
    if self.lossless.finished(){self.phase="complete";}
   }
   "lossy-header"=>{
    self.lossy.step(&self.source,self.stream,self.stream_end,&mut self.image,max)?;
    if self.lossy.measured(){
     self.check_canvas(self.lossy.width,self.lossy.height)?;
     self.phase=if self.alpha>0{"alpha-header"}else{"lossy"};
    }
   }
   "alpha-header"=>self.alpha_header()?,
    "alpha-allocate"=>{
     if self.plane.capacity()<self.alpha_extent(){return Err(DecodeError::WorkLimit)}
     if self.alpha_compressed{
      self.lossless.begin_headerless(self.alpha+1,self.alpha_end,self.lossy.width,self.lossy.height);
      self.phase="alpha-stream";
     }else{self.phase="alpha-plane";}
    }
   "alpha-stream"=>{self.lossless.step(&self.source,&mut self.image,max)?;if self.lossless.finished(){self.phase="alpha-plane";}}
   "alpha-plane"=>self.alpha_copy()?,
   "alpha-unfilter"=>self.alpha_unfilter(),
   "lossy"=>{self.lossy.step(&self.source,self.stream,self.stream_end,&mut self.image,max)?;if self.lossy.finished(){self.position=0;self.phase=if self.alpha>0{"alpha-apply"}else{"complete"};}}
   "alpha-apply"=>self.alpha_apply(),
   _=>return Err(DecodeError::Incomplete),
  }
  Ok(())
 }
 fn color_type(&self)->u8{if self.alpha>0||self.lossless.alpha_used{6}else{2}}
 fn image(&self)->&RasterImage{&self.image}
 fn image_mut(&mut self)->&mut RasterImage{&mut self.image}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
