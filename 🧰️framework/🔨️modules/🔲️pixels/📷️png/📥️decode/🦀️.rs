//! 📥️ Budgeted PNG reconstruction with private RGBA publication.
use super::{RasterImage,Ihdr,parse_ihdr,samples_per_pixel,packed_row_bytes,bpp_bytes,ADAM7,adam7_pass_dims,pixel_to_rgba,paeth,crc32_update};
use semio_framework_deflate::{checksum::adler32_update,InflateRunBudget};
use semio_framework_deflate::{Inflater,InflateOutcome};
use semio_framework_value::{ByteReadSource, RetireOwned, RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::paged::PagedBytes;
use semio_framework_pixels_raster::PagedRaster;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, retained_clone_grant_admits};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_persistent::list::PagedList;
#[path="📝️text/🦀️.rs"] mod text;
#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub struct PngDecodeInput{pub data:Vec<u8>,pub max_pixels:usize,pub max_bytes:usize,pub max_chunks:usize}
/// 📏️ Bounds the decoded raster and traversal of the original encoded source.
#[derive(Clone, Copy, Debug)]
pub struct PngDecodeLimits {
    pub max_pixels: usize,
    pub max_bytes: usize,
    pub max_chunks: usize,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PngDecodeProgress{pub phase:&'static str,pub bytes:usize,pub total_bytes:usize,pub pixels:usize,pub total_pixels:usize,pub work:u64,pub done:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct PngDecodedProperties{pub width:u32,pub height:u32,pub color_type:u8,pub bit_depth:u8}
#[derive(Clone,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum PngDecodeError{Invalid(&'static str),Incomplete,Cancelled,WorkLimit,AllocationFailed}
impl std::fmt::Display for PngDecodeError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Invalid(v)=>f.write_str(v),Self::Incomplete=>f.write_str("PNG decode is incomplete"),Self::Cancelled=>f.write_str("PNG decode cancelled"),Self::WorkLimit=>f.write_str("PNG decode exceeds its original work authority"),Self::AllocationFailed=>f.write_str("PNG decode allocation refused")}}}
impl std::error::Error for PngDecodeError{}
fn reserve_png_vec<T,F>(bytes:&mut Vec<T>,count:usize,effect:&mut RetainedAllocationEffect<'_>,reserve:F)->Result<usize,(PngDecodeError,usize)> where F:FnOnce(&mut Vec<T>,usize)->Result<(),std::collections::TryReserveError>{
 if effect.actual().is_some()||bytes.capacity()!=0{return Err((invalid("PNG allocation marker occupied"),0))}*effect.actual()=Some(0);let result=reserve(bytes,count);let actual=bytes.capacity().saturating_mul(size_of::<T>());*effect.actual()=Some(actual);if result.is_err()||actual>effect.grant().maximum_capacity_bytes{return Err((PngDecodeError::AllocationFailed,actual))}Ok(actual)
}
fn reservation_demand<T,const N:usize>(list:&PagedList<T,N>,selected:&Option<semio_framework_value_persistent::list::PagedListReservationSelection>)->(semio_framework_value::RetirementDemand,u64){
 if let Some(selected)=selected{if list.reservation_selection_matches(selected){return(selected.demand(),selected.reserve_work_demand())}return(semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value_persistent::list::PagedListReservationSelection>>(),depth:1,..Default::default()},16)}
 (semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value_persistent::list::PagedListReservationSelection>>(),depth:1,..Default::default()},PagedList::<T,N>::reservation_selection_work_demand())
}
fn reserve_staged<T,const N:usize>(list:&mut PagedList<T,N>,selected:&mut Option<semio_framework_value_persistent::list::PagedListReservationSelection>,effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,u64),PngDecodeError>{
 if selected.as_ref().is_some_and(|s|!list.reservation_selection_matches(s)){if !effect.performed(16).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}*selected=None;return Ok((RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_framework_value_persistent::list::PagedListReservationSelection>>(),..Default::default()},16))}
 if let Some(selection)=selected.take(){let turn=list.reserve_selected(&selection,effect.grant(),effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?,effect.actual());return match turn{Ok(p)=>{if !effect.performed(p.work).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}Ok((RetainedCloneProgress{copied_items:usize::from(p.progressed),copied_bytes:p.placed_bytes,retained_capacity_bytes:p.allocated_bytes,released_bytes:p.released_allocation_bytes},p.work))},Err(error)=>{let _=effect.performed(error.work);Err(PngDecodeError::AllocationFailed)}}}
 let turn=list.select_reservation(N,effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?);let work=u64::try_from(turn.work).map_err(|_|PngDecodeError::WorkLimit)?;if !effect.performed(work).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}*selected=turn.result.map_err(|_|invalid("PNG reservation selection refused"))?;if selected.is_none(){return Err(invalid("PNG reservation selection missing"))}Ok((RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_framework_value_persistent::list::PagedListReservationSelection>>(),..Default::default()},work))
}
/// 📐️ Most pixels one PNG may hold: 256 MiB of decoded RGBA beside at most 64 MiB of source.
pub const MAXIMUM_PNG_PIXELS:usize=64*1024*1024;
#[path="🏃️batch/🦀️.rs"]
mod batch;
fn invalid(v:&'static str)->PngDecodeError{PngDecodeError::Invalid(v)}
fn be(data:&[u8],at:usize)->u32{u32::from_be_bytes(data[at..at+4].try_into().unwrap())}
fn read_array<const N: usize>(source: &impl ByteReadSource, offset: usize) -> Result<[u8; N], PngDecodeError> {
    let mut bytes = [0; N];
    if source.read_bytes(offset, &mut bytes) != N {
        return Err(invalid("Truncated PNG source"));
    }
    Ok(bytes)
}
#[derive(semio_framework_value::RetireOwned)]
struct Chunk{kind:[u8;4],start:usize,pub at:usize,end:usize,crc:u32,crc_checked:bool,check:[u8;4],check_at:usize,parse:[u8;13],copied:usize}
struct PngInflater(Inflater);
impl std::ops::Deref for PngInflater{type Target=Inflater;fn deref(&self)->&Inflater{&self.0}}
impl std::ops::DerefMut for PngInflater{fn deref_mut(&mut self)->&mut Inflater{&mut self.0}}
struct PngInflaterRetirement {pub owner:Option<PngInflater>}
impl semio_framework_value::retirement::RetireOwned for PngInflater {
 type RetirementCursor=PngInflaterRetirement;
 fn retirement_seed(self)->Self::RetirementCursor{PngInflaterRetirement {owner:Some(self)}}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<PngInflaterRetirement>())}
 fn controlled_retirement_supported()->bool{true}
}
impl PngInflaterRetirement {
 pub fn close_step(&mut self,_body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::retirement::RetirementStep{use semio_framework_value::retirement::RetirementStep;let grant=effect.grant();let Some(owner)=self.owner.as_mut()else{return RetirementStep::Complete(0);};let d=if owner.retained_terminal_is_empty(){semio_framework_value::RetirementDemand{depth:1,..Default::default()}}else{owner.retained_retirement_demands()};if grant.maximum_items==0||grant.maximum_copy_bytes<d.copy_bytes||grant.maximum_capacity_bytes<d.capacity_bytes||grant.maximum_release_bytes<d.release_bytes||grant.maximum_depth<d.depth{return RetirementStep::BudgetExhausted;}if owner.retained_terminal_is_empty(){self.owner=None;if !matches!(effect.performed(1),Ok(true)){return RetirementStep::Failure(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"PNG inflater close exceeded its original work").into(),0);}return RetirementStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()},1);}let step=owner.close_retained_step(grant.maximum_items,grant.maximum_release_bytes);let work=owner.last_retained_close_work();if work==0{return RetirementStep::BudgetExhausted;}let released=match step{semio_framework_deflate::RetainedInflateCloseStep::Complete=>0,semio_framework_deflate::RetainedInflateCloseStep::Pending{released_bytes,..}=>released_bytes};if !matches!(effect.performed(work),Ok(true)){return RetirementStep::Failure(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"PNG inflater close exceeded its original work").into(),u128::from(work));}RetirementStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:released,..Default::default()},u128::from(work))}
}
impl semio_framework_value::retirement::RetirementCursor for PngInflaterRetirement {
 semio_framework_value::native_retirement_reply!();
 fn next_demand(&self,_body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(self.owner.as_ref().map_or(Default::default(),|owner|if owner.retained_terminal_is_empty(){semio_framework_value::RetirementDemand{depth:1,..Default::default()}}else{owner.retained_retirement_demands()}))}
 fn next_computational_work(&self,_body:usize)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
 fn terminal_is_empty(&self)->bool{self.owner.is_none()}
 fn next_close_byte_demand(&self)->Option<usize>{Some(self.owner.as_ref().and_then(|owner|owner.next_retained_release_allocation_bytes()).unwrap_or(0))}
 fn next_work_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(0)}
 fn next_birth_bytes(&self,_maximum_bytes:usize)->Option<usize>{Some(0)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
/// 🧩️ Reconstruction consumes one chunk byte, inflated byte, or expanded pixel per work unit.
#[derive(semio_framework_value::RetireOwned)]
pub struct PngDecodeJob<S: RetireOwned = Vec<u8>>{
 source:S,source_depth:usize,source_work:u64,max_pixels:usize,max_chunks:usize,maximum_bytes:usize,total_bytes:usize,phase:&'static str,work:u64,bytes:usize,pixels:usize,total_pixels:usize,
 at:usize,chunks:usize,chunk:Option<Chunk>,chunk_header:[u8;8],chunk_header_at:usize,header:Option<Ihdr>,palette:Vec<[u8;3]>,palette_length:usize,alpha:Vec<u8>,birth_at:u8,alpha_length:usize,gray_trans:Option<u32>,rgb_trans:Option<(u32,u32,u32)>,had_palette:bool,had_transparency:bool,
 had_idat:bool,closed_idat:bool,exif_range:Option<(usize,usize)>,ranges:PagedList<(usize,usize),65536>,range_selection:Option<semio_framework_value_persistent::list::PagedListReservationSelection>,raster_selection:Option<semio_framework_value_persistent::list::PagedListReservationSelection>,z_length:usize,range:usize,range_at:usize,z_at:usize,z_header:[u8;2],z_header_length:usize,tail:[u8;4],tail_length:usize,inflater:Option<PngInflater>,pending:Option<u8>,output:RasterImage,paged_output:Option<PagedRaster>,allocation_at:u8,
 pass:usize,pass_width:usize,pass_height:usize,sx:u32,sy:u32,dx:u32,dy:u32,row:usize,column:usize,row_at:Option<usize>,row_bytes:usize,stride:usize,bpp:usize,filter:u8,
 current:Vec<u8>,previous:Vec<u8>,raw_bytes:usize,expected_bytes:usize,adler_a:u32,adler_b:u32,stream_done:bool,cancelled:bool,failed:Option<PngDecodeError>,last_progress:RetainedCloneProgress,last_work:u64,partial_allocated:usize,text:Option<text::PngTextState>,
}
impl PngDecodeJob{
 pub fn new(input:PngDecodeInput)->Result<Self,(PngDecodeError,PngDecodeInput)>{
  let limits = PngDecodeLimits { max_pixels: input.max_pixels, max_bytes: input.max_bytes, max_chunks: input.max_chunks };
  if let Err(error) = limits.validate(&input.data) { return Err((error, input)); }
  Ok(Self::from_source(input.data, limits))
 }
}

impl PngDecodeLimits {
    fn validate(self, source: &impl ByteReadSource) -> Result<(), PngDecodeError> {
        let valid = (1..=MAXIMUM_PNG_PIXELS).contains(&self.max_pixels)
            && (8..=67108864).contains(&self.max_bytes)
            && (1..=65536).contains(&self.max_chunks)
            && (8..=self.max_bytes).contains(&source.byte_len())
            && read_array::<8>(source, 0)? == [137,80,78,71,13,10,26,10];
        if !valid { return Err(invalid("Invalid PNG input contract")); }
        Ok(())
    }
}

impl<const N: usize> PngDecodeJob<PagedBytes<N>> {
    /// 🧮️ Quotes the fixed decoder state and movement of the encoded page owner.
    pub fn paged_birth_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<Self>>() + size_of::<Option<PagedBytes<N>>>(),
            depth: 1, ..Default::default()
        }
    }

    /// 🗃️ Moves the unchanged page owner only after the caller funds PNG admission.
    pub fn admit_paged(
        source: &mut ControlledRetirement<PagedBytes<N>>,
        limits: PngDecodeLimits,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Self, RetainedCloneProgress)>, PngDecodeError> {
        let demand=Self::paged_birth_demand();let decoder_state_work=40;
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?<decoder_state_work{return Ok(None)}
        if !source.original_is_untouched(){return Err(invalid("PNG source is no longer available for transfer"))}
        let original=source.original().ok_or(PngDecodeError::Incomplete)?;
        if !(1..=MAXIMUM_PNG_PIXELS).contains(&limits.max_pixels)||!(8..=67108864).contains(&limits.max_bytes)||!(1..=65536).contains(&limits.max_chunks)||!(8..=limits.max_bytes).contains(&original.len()){return Err(invalid("Invalid PNG input contract"))}
        let depth=original.byte_read_depth(0).map_err(|_|invalid("PNG source depth refused"))?;let work=original.retained_bytes().get_source_work_demand(original.len()-1).map_err(|_|invalid("PNG source work refused"))?;if effect.grant().maximum_depth<depth{return Ok(None)}
        let expected=[137,80,78,71,13,10,26,10];let mut at=0;while at<expected.len(){let path=original.retained_bytes().get_source_work_demand(at).map_err(|_|invalid("PNG signature lookup refused"))?;if effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?<decoder_state_work.saturating_add(path){return Ok(None)}if !effect.performed(path).map_err(|_|PngDecodeError::WorkLimit)?{return Ok(None)}let fragment=original.contiguous_at(at).ok_or_else(||invalid("Truncated PNG signature"))?;let count=fragment.len().min(expected.len()-at);if effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?<decoder_state_work.saturating_add(count as u64){return Ok(None)}if !effect.performed(count as u64).map_err(|_|PngDecodeError::WorkLimit)?{return Ok(None)}if fragment[..count]!=expected[at..at+count]{return Err(invalid("Invalid PNG input contract"))}at+=count;}
        if !effect.performed(decoder_state_work).map_err(|_|PngDecodeError::WorkLimit)?{return Ok(None)}
        let source = source.take_original().ok_or(PngDecodeError::Incomplete)?;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let mut job=Self::from_source(source,limits);job.source_depth=depth;job.source_work=work;Ok(Some((job,progress)))
    }

    /// 🖼️ Admits the original pages for independently retired paged raster output.
    pub fn admit_paged_raster(source:&mut ControlledRetirement<PagedBytes<N>>,limits:PngDecodeLimits,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,PngDecodeError>{
        let Some((mut job,progress))=Self::admit_paged(source,limits,effect)? else{return Ok(None)};
        job.paged_output=Some(PagedRaster::default());Ok(Some((job,progress)))
    }

    /// 🪪️ Borrows the encoded pages under the decoder's original ownership.
    pub fn paged_source(&self) -> &PagedBytes<N> { &self.source }
}

impl<S: ByteReadSource + RetireOwned> PngDecodeJob<S> {
 fn from_source(source: S, limits: PngDecodeLimits) -> Self {
  let total_bytes = source.byte_len();
  Self{source,source_depth:1,source_work:1,max_pixels:limits.max_pixels,max_chunks:limits.max_chunks,maximum_bytes:limits.max_bytes,total_bytes,phase:"birth",work:0,bytes:8,pixels:0,total_pixels:0,at:8,chunks:0,chunk:None,chunk_header:[0;8],chunk_header_at:0,header:None,palette:Vec::new(),palette_length:0,alpha:Vec::new(),birth_at:0,alpha_length:0,gray_trans:None,rgb_trans:None,had_palette:false,had_transparency:false,had_idat:false,closed_idat:false,exif_range:None,ranges:PagedList::empty(),range_selection:None,raster_selection:None,z_length:0,range:0,range_at:0,z_at:0,z_header:[0;2],z_header_length:0,tail:[0;4],tail_length:0,inflater:None,pending:None,output:RasterImage::default(),paged_output:None,allocation_at:0,pass:0,pass_width:0,pass_height:0,sx:0,sy:0,dx:1,dy:1,row:0,column:0,row_at:None,row_bytes:0,stride:0,bpp:0,filter:0,current:Vec::new(),previous:Vec::new(),raw_bytes:0,expected_bytes:0,adler_a:1,adler_b:0,stream_done:false,cancelled:false,failed:None,last_progress:Default::default(),last_work:0,partial_allocated:0,text:None}
 }
 fn parse_chunk(&mut self,c:Chunk)->Result<(),PngDecodeError>{
  let length=c.end-c.start;
  let h=self.header.as_ref().map(|h|(h.width,h.height,h.bit_depth,h.color_type,h.interlace));
  if h.is_none()&&c.kind!=*b"IHDR"{return Err(invalid("IHDR must be first"));}
  if c.kind!=*b"IDAT"&&self.had_idat{self.closed_idat=true;}
  match &c.kind{
   b"IHDR"=>{
    if h.is_some()||self.chunks!=1{return Err(invalid("Duplicate or misplaced IHDR"));}
    if length!=13{return Err(invalid("Invalid PNG header size"));}let data=c.parse;let width=be(&data,0);let height=be(&data,4);let depth=data[8];let color=data[9];let valid=match color{0=>matches!(depth,1|2|4|8|16),2|4|6=>matches!(depth,8|16),3=>matches!(depth,1|2|4|8),_=>false};
    if width==0||height==0||width>16384||height>16384||!valid||data[10]!=0||data[11]!=0||data[12]>1{return Err(invalid("Invalid PNG header"));}
    if width as usize*height as usize>self.max_pixels{return Err(invalid("PNG pixel limit exceeded"));}
    let header=parse_ihdr(&data).map_err(|_|invalid("Invalid PNG header"))?;self.total_pixels=width as usize*height as usize;self.header=Some(header);
   }
   b"PLTE"=>{
    let color=h.unwrap().3;let depth=h.unwrap().2;
    if self.had_palette||self.had_transparency||self.had_idat||matches!(color,0|4)||length==0||length>768||length%3!=0||color==3&&length/3>1usize<<depth{return Err(invalid("Invalid PNG palette"));}
    if c.copied!=length{return Err(invalid("Truncated PNG palette"));}
    self.palette_length=length/3;self.had_palette=true;
   }
   b"tRNS"=>{
    if self.had_transparency||self.had_idat{return Err(invalid("Invalid transparency placement"));}self.had_transparency=true;let color=h.unwrap().3;let depth=h.unwrap().2;
    match color{
     3=>{if !self.had_palette||length==0||length>self.palette_length{return Err(invalid("Invalid palette transparency"));}if c.copied!=length{return Err(invalid("Truncated PNG transparency"));}self.alpha_length=length;}
     0|2=>{if length!=if color==0{2}else{6}{return Err(invalid("Invalid sample transparency"));}let mut samples=[0u32;3];for (i,sample) in samples[..length/2].iter_mut().enumerate(){*sample=u32::from(u16::from_be_bytes([c.parse[i*2],c.parse[i*2+1]]));if *sample>(1u32<<depth)-1{return Err(invalid("Transparency exceeds sample depth"));}}if color==0{self.gray_trans=Some(samples[0]);}else{self.rgb_trans=Some((samples[0],samples[1],samples[2]));}}
     _=>return Err(invalid("Transparency is forbidden for alpha images")),
    }
   }
   b"eXIf"=>{if self.exif_range.is_none(){self.exif_range=Some((c.start,c.end));}},
   b"IDAT"=>{
    if self.closed_idat||h.unwrap().3==3&&!self.had_palette{return Err(invalid("Invalid IDAT placement"));}
    self.had_idat=true;self.ranges.push_reserved((c.start,c.end)).map_err(|_|invalid("PNG range backing was not admitted"))?;self.z_length+=length;
   }
   b"IEND"=>{
    if length!=0||!self.had_idat||self.at!=self.total_bytes||self.z_length<6{return Err(invalid("Invalid PNG end"));}
    self.phase="allocation";self.range_at=self.ranges.get(0).unwrap().0;let header=self.header.as_ref().unwrap();
    self.output.width=header.width;self.output.height=header.height;if let Some(output)=self.paged_output.as_mut(){output.width=header.width;output.height=header.height;}
    self.bpp=bpp_bytes(header);self.stride=packed_row_bytes(header.width,header.color_type,header.bit_depth);
    
    for p in 0..if header.interlace==1{7}else{1}{let(w,h)=if header.interlace==1{adam7_pass_dims(header.width,header.height,p)}else{(header.width,header.height)};if w!=0&&h!=0{self.expected_bytes+=(packed_row_bytes(w,header.color_type,header.bit_depth)+1)*h as usize;}}
    self.next_pass();
   }
   _=>if c.kind[0]&32==0{return Err(invalid("Unknown critical PNG chunk"));},
  }
  Ok(())
 }
 fn chunk_step(&mut self,grant:RetainedCloneGrant,effect:&mut RetainedAllocationEffect<'_>)->Result<usize,PngDecodeError>{
  let source=&self.source;
  if self.chunk.is_none(){
   if self.at+12>self.total_bytes||self.chunks>=self.max_chunks{return Err(invalid("Truncated PNG or chunk limit exceeded"));}
   if self.chunk_header_at<8{self.chunk_header[self.chunk_header_at]=source.byte_at(self.at+self.chunk_header_at).ok_or_else(||invalid("Truncated PNG chunk header"))?;self.chunk_header_at+=1;return Ok(0)}
   self.chunks+=1;let length=u32::from_be_bytes(self.chunk_header[..4].try_into().unwrap())as usize;let end=self.at+8+length;if length>2147483647||end+4>self.total_bytes{return Err(invalid("Invalid chunk length"));}let kind:[u8;4]=self.chunk_header[4..].try_into().unwrap();if !kind.iter().all(u8::is_ascii_alphabetic){return Err(invalid("Invalid chunk type"));}
   self.chunk_header_at=0;self.chunk=Some(Chunk{kind,start:self.at+8,at:self.at+4,end,crc:0xffffffff,crc_checked:false,check:[0;4],check_at:0,parse:[0;13],copied:0});self.bytes=self.at+4;return Ok(0);
  }
  let c=self.chunk.as_mut().unwrap();
  if c.at<c.end{let byte=source.byte_at(c.at).ok_or_else(||invalid("Truncated PNG chunk"))?;c.crc=crc32_update(c.crc,&[byte]);c.at+=1;self.bytes=c.at;return Ok(0);}
  if !c.crc_checked{if c.check_at<4{c.check[c.check_at]=source.byte_at(c.end+c.check_at).ok_or_else(||invalid("Truncated PNG CRC"))?;c.check_at+=1;return Ok(0)}if c.crc^0xffffffff!=u32::from_be_bytes(c.check){return Err(invalid("PNG CRC mismatch"));}c.crc_checked=true;return Ok(0)}
  let length=c.end-c.start;let indexed=self.header.as_ref().is_some_and(|h|h.color_type==3);let palette=c.kind==*b"PLTE"&&length<=768;let alpha=c.kind==*b"tRNS"&&indexed&&length<=256;let small=c.kind==*b"IHDR"&&length==13||c.kind==*b"tRNS"&&!indexed&&length<=6;
  if (palette||alpha||small)&&c.copied<length{let value=source.byte_at(c.start+c.copied).ok_or_else(||invalid("Truncated PNG chunk data"))?;if palette{self.palette.as_flattened_mut()[c.copied]=value}else if alpha{self.alpha[c.copied]=value}else{c.parse[c.copied]=value}c.copied+=1;return Ok(0)}
  if c.kind==*b"IDAT"&&!self.ranges.has_reserved_slot(){let step=match self.ranges.reserve_one_funded(&mut effect.nested(grant)).result{Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(step))=>step,Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Denied)=>return Err(invalid("PNG range allocation refused")),Err(semio_framework_value_persistent::list::PagedListReservationFailure::Allocation{error,..})=>{self.partial_allocated=error.allocated_bytes;return Err(invalid("PNG range allocation refused"))},Err(semio_framework_value_persistent::list::PagedListReservationFailure::Work(_))=>return Err(invalid("PNG range allocation exceeded its original work"))};if step.copied_items==0&&!self.ranges.has_reserved_slot(){return Err(invalid("PNG range allocation refused"));}return Ok(step.retained_capacity_bytes);}
  self.at=c.end+4;self.bytes=self.at;let c=self.chunk.take().unwrap();self.parse_chunk(c)?;Ok(0)
 }
 fn next_pass(&mut self){
  let h=self.header.as_ref().unwrap();
  while self.pass<if h.interlace==1{7}else{1}{
   let spec=if h.interlace==1{ADAM7[self.pass]}else{(0,0,1,1)};self.pass+=1;(self.sx,self.sy,self.dx,self.dy)=spec;
   let (w,height)=if h.interlace==1{adam7_pass_dims(h.width,h.height,self.pass-1)}else{(h.width,h.height)};
   self.pass_width=w as usize;self.pass_height=height as usize;
   if w!=0&&height!=0{self.row=0;self.row_at=None;self.column=0;self.row_bytes=packed_row_bytes(w,h.color_type,h.bit_depth);return;}
  }
  self.pass_width=0;
 }
 fn z_byte(&mut self)->Option<u8>{
  let &(start,end)=self.ranges.get(self.range)?;
  if self.range_at==end{self.range+=1;self.range_at=self.ranges.get(self.range).map(|r|r.0).unwrap_or(0);return None;}
  debug_assert!(self.range_at>=start);let value=self.source.byte_at(self.range_at)?;self.range_at+=1;self.z_at+=1;Some(value)
 }
 fn raw(&mut self,value:u8)->Result<(),PngDecodeError>{
  if self.raw_bytes>=self.expected_bytes||self.pass_width==0{return Err(invalid("Excess PNG scanline data"));}
  let Some(i)=self.row_at else{self.raw_bytes+=1;self.checksum(&[value],0..0);if value>4{return Err(invalid("Invalid PNG filter"));}self.filter=value;self.row_at=Some(0);return Ok(());};
  self.current[i]=value;self.row_arrived(1);Ok(())
 }
 fn pixel_at(&self,column:usize)->Result<[u8;4],PngDecodeError>{
  let h=self.header.as_ref().unwrap();let spp=samples_per_pixel(h.color_type);let mut samples=[0u32;4];
  for(c,v)in samples[..spp].iter_mut().enumerate(){let sample=column*spp+c;let bit=sample*h.bit_depth as usize;let at=bit/8;*v=match h.bit_depth{16=>u32::from(u16::from_be_bytes([self.current[at],self.current[at+1]])),8=>u32::from(self.current[at]),_=>u32::from(self.current[at]>>(8-h.bit_depth-bit as u8%8))&((1u32<<h.bit_depth)-1)};}
  if h.color_type==3&&samples[0]as usize>=self.palette_length{return Err(invalid("PNG palette sample is out of range"));}
  pixel_to_rgba(&samples,h,&self.palette[..self.palette_length],&self.alpha[..self.alpha_length],self.gray_trans,self.rgb_trans).map_err(|_|invalid("PNG palette sample is out of range"))
 }
 fn pixel_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(),PngDecodeError>{
  let rgba=self.pixel_at(self.column)?;let h=self.header.as_ref().unwrap();
  let at=((self.sy as usize+self.row*self.dy as usize)*h.width as usize+self.sx as usize+self.column*self.dx as usize)*4;
  if let Some(output)=self.paged_output.as_mut(){let work=output.samples.get_source_work_demand(at/4).map_err(|_|invalid("PNG paged pixel was not initialized"))?;if !effect.performed(work).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}*output.samples.get_mut(at/4).ok_or_else(||invalid("PNG paged pixel was not initialized"))?=rgba;}else{self.output.pixels[at..at+4].copy_from_slice(&rgba);}self.pixels+=1;self.finish_pixels(1);Ok(())
 }
 fn finish_pixels(&mut self,count:usize){
  self.column+=count;
  if self.column==self.pass_width{std::mem::swap(&mut self.current,&mut self.previous);self.row_at=None;self.row+=1;if self.row==self.pass_height{self.next_pass();}self.phase="inflating";}
 }
 fn finish_stream(&mut self)->Result<(),PngDecodeError>{
  if self.pending.is_some()||self.z_at!=self.z_length-4||self.inflater.as_ref().unwrap().terminal_unused_bytes()!=Some(0){return Err(invalid("Trailing DEFLATE data"));}self.stream_done=true;Ok(())
 }
 fn inflate_step(&mut self,maximum_capacity_bytes:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<usize,PngDecodeError>{
  if let Some(output)=self.paged_output.as_mut(){
   if output.samples.len()<self.total_pixels{
    if !output.samples.has_reserved_slot(){
     let grant=effect.grant();let step=match output.samples.reserve_one_funded(&mut effect.nested(grant)).result{Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(step))=>step,Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Denied)=>return Err(invalid("PNG paged raster backing refused")),Err(semio_framework_value_persistent::list::PagedListReservationFailure::Allocation{error,..})=>{self.partial_allocated=error.allocated_bytes;return Err(invalid("PNG paged raster backing refused"))},Err(semio_framework_value_persistent::list::PagedListReservationFailure::Work(_))=>return Err(invalid("PNG paged raster work refused"))};return Ok(step.retained_capacity_bytes)
    }
    let work=output.samples.push_reserved_source_work_demand().map_err(|_|invalid("PNG paged raster work refused"))?;if !effect.performed(work).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}output.samples.push_reserved([0;4]).map_err(|_|invalid("PNG paged raster backing disappeared"))?;return Ok(0)
   }
  }else if self.output.pixels.len()<self.total_pixels*4{let n=(self.total_pixels*4-self.output.pixels.len()).min(32);if !effect.performed(n as u64).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}self.output.pixels.resize(self.output.pixels.len()+n,0);return Ok(0);}
  if self.current.len()<self.stride{let n=(self.stride-self.current.len()).min(32);if !effect.performed(n as u64).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}self.current.resize(self.current.len()+n,0);return Ok(0);}
  if self.previous.len()<self.stride{let n=(self.stride-self.previous.len()).min(32);if !effect.performed(n as u64).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}self.previous.resize(self.previous.len()+n,0);return Ok(0);}
  if self.z_header_length<2{
   if let Some(b)=self.z_byte(){self.z_header[self.z_header_length]=b;self.z_header_length+=1;}if self.z_header_length==2{let cmf=self.z_header[0];let flg=self.z_header[1];if cmf&15!=8||cmf>>4>7||u16::from_be_bytes([cmf,flg])%31!=0||flg&32!=0{return Err(invalid("Invalid PNG zlib header"));}self.inflater=Some(PngInflater(Inflater::try_new_retained(1usize<<((cmf>>4)+8),32768).map_err(|_|invalid("Invalid PNG DEFLATE stream"))?));}return Ok(0);
  }
  if self.stream_done{
   if self.tail_length<4{if let Some(b)=self.z_byte(){self.tail[self.tail_length]=b;self.tail_length+=1;}return Ok(0);}
   if self.z_at!=self.z_length||be(&self.tail,0)!=((self.adler_b<<16)|self.adler_a)||self.raw_bytes!=self.expected_bytes||self.pass_width!=0||self.pixels!=self.total_pixels{return Err(invalid("PNG stream size or Adler mismatch"));}
   self.phase="complete";return Ok(0);
  }
  if self.inflater.as_ref().unwrap().next_retained_allocation_bytes().is_some(){if effect.actual().is_some(){return Err(invalid("PNG allocation marker occupied"));}let before=self.inflater.as_ref().unwrap().retained_allocated_bytes();*effect.actual()=Some(0);return match self.inflater.as_mut().unwrap().reserve_retained_history(maximum_capacity_bytes){Ok(step)=>{*effect.actual()=Some(step.allocated_bytes);if step.allocated_bytes>maximum_capacity_bytes{self.partial_allocated=step.allocated_bytes;Err(PngDecodeError::AllocationFailed)}else{Ok(step.allocated_bytes)}},Err(error)=>{self.partial_allocated=error.allocated_bytes.saturating_sub(before);*effect.actual()=Some(self.partial_allocated);Err(invalid("PNG DEFLATE allocation refused"))}};}
  if self.pending.is_none()&&self.z_at<self.z_length-4{let Some(b)=self.z_byte()else{return Ok(0);};self.pending=Some(b);}
  let result=self.inflater.as_mut().unwrap().advance(&mut self.pending,self.z_at==self.z_length-4).map_err(|_|invalid("Invalid PNG DEFLATE stream"))?;
  match result{
   InflateOutcome::Wrote(value)=>self.raw(value)?,
   InflateOutcome::Done=>self.finish_stream()?,
   InflateOutcome::NeedInput=>{},
  }
  Ok(0)
 }
 fn check(&self)->Result<(),PngDecodeError>{if self.cancelled{return Err(PngDecodeError::Cancelled);}if self.phase=="transferred"{return Err(PngDecodeError::Incomplete);}if let Some(e)=&self.failed{return Err(e.clone());}Ok(())}
 fn allocation_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<usize,PngDecodeError>{
  let result=match self.allocation_at{0 if self.paged_output.is_some()=>Ok(0),0=>reserve_png_vec(&mut self.output.pixels,self.total_pixels*4,effect,|bytes,count|bytes.try_reserve_exact(count)),1=>reserve_png_vec(&mut self.current,self.stride,effect,|bytes,count|bytes.try_reserve_exact(count)),2=>reserve_png_vec(&mut self.previous,self.stride,effect,|bytes,count|bytes.try_reserve_exact(count)),_=>{self.phase="inflating";Ok(0)}};let allocated=match result{Ok(allocated)=>allocated,Err((error,actual))=>{self.partial_allocated=actual;return Err(error)}};self.allocation_at+=1;Ok(allocated)
 }
 fn birth_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<usize,PngDecodeError>{
  let result=match self.birth_at{
   0=>reserve_png_vec(&mut self.palette,256,effect,|bytes,count|bytes.try_reserve_exact(count)),
   1=>{let count=(256-self.palette.len()).min(16);if !effect.performed(count as u64).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}self.palette.resize(self.palette.len()+count,[0;3]);if self.palette.len()<256{return Ok(0)}Ok(0)},
   2=>reserve_png_vec(&mut self.alpha,256,effect,|bytes,count|bytes.try_reserve_exact(count)),
   3=>{let count=(256-self.alpha.len()).min(32);if !effect.performed(count as u64).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}self.alpha.resize(self.alpha.len()+count,0);if self.alpha.len()<256{return Ok(0)}Ok(0)},
   _=>{self.phase="chunks";return Ok(0)}
  };let allocated=match result{Ok(n)=>n,Err((error,actual))=>{self.partial_allocated=actual;return Err(error)}};self.birth_at+=1;Ok(allocated)
 }
 fn source_action_work(&self)->u64{
  if self.pending_range_allocation(){return 0}
  if self.phase=="chunks"{let Some(c)=self.chunk.as_ref()else{return if self.chunk_header_at<8{self.source_work}else{0}};if c.at<c.end{return self.source_work}if !c.crc_checked{return if c.check_at<4{self.source_work}else{0}}let len=c.end-c.start;let indexed=self.header.as_ref().is_some_and(|h|h.color_type==3);let staged=c.kind==*b"PLTE"&&len<=768||c.kind==*b"tRNS"&&indexed&&len<=256||c.kind==*b"IHDR"&&len==13||c.kind==*b"tRNS"&&!indexed&&len<=6;if staged&&c.copied<len{return self.source_work}if c.kind==*b"IDAT"{return self.ranges.push_reserved_source_work_demand().unwrap_or(u64::MAX)}if c.kind==*b"IEND"{return self.ranges.get_source_work_demand(0).unwrap_or(0)+7}return 0}
  if self.phase=="inflating"{let output_pending=self.paged_output.as_ref().is_some_and(|o|o.samples.len()<self.total_pixels)||self.paged_output.is_none()&&self.output.pixels.len()<self.total_pixels*4;if output_pending||self.current.len()<self.stride||self.previous.len()<self.stride{return 0}let read=self.z_header_length<2||self.stream_done&&self.tail_length<4||!self.stream_done&&self.inflater.as_ref().is_some_and(|i|i.next_retained_allocation_bytes().is_none())&&self.pending.is_none()&&self.z_at<self.z_length-4;if read{let range=self.ranges.get_source_work_demand(self.range).unwrap_or(0);let next=self.ranges.get_source_work_demand(self.range+1).unwrap_or(0);return self.source_work+range+next}}
  0
 }
 fn pending_paged_output_allocation(&self)->bool{self.phase=="inflating"&&self.paged_output.as_ref().is_some_and(|output|output.samples.len()<self.total_pixels&&!output.samples.has_reserved_slot())}
 fn pending_range_allocation(&self)->bool{self.phase=="chunks"&&self.chunk.as_ref().is_some_and(|chunk|chunk.at==chunk.end&&chunk.crc_checked&&chunk.kind==*b"IDAT")&&!self.ranges.has_reserved_slot()}
 /// ⛽️ Quotes the next indivisible decoder action before any source or allocation effect.
 pub fn next_work_unit_demand(&self)->Result<u64,PngDecodeError>{if matches!(self.phase,"complete"|"transferred"){return Ok(0)}let reserve=if self.pending_range_allocation(){reservation_demand(&self.ranges,&self.range_selection).1}else if self.pending_paged_output_allocation(){reservation_demand(&self.paged_output.as_ref().unwrap().samples,&self.raster_selection).1}else if self.phase=="birth"{match self.birth_at{1=>16,3=>32,_=>0}}else if self.phase=="inflating"{if let Some(output)=self.paged_output.as_ref().filter(|output|output.samples.len()<self.total_pixels){output.samples.push_reserved_source_work_demand().unwrap_or(u64::MAX)}else if self.paged_output.is_none()&&self.output.pixels.len()<self.total_pixels*4{(self.total_pixels*4-self.output.pixels.len()).min(32) as u64}else if self.current.len()<self.stride{(self.stride-self.current.len()).min(32) as u64}else if self.previous.len()<self.stride{(self.stride-self.previous.len()).min(32) as u64}else{0}}else if self.phase=="pixels"{if let Some(output)=self.paged_output.as_ref(){let h=self.header.as_ref().ok_or(PngDecodeError::Incomplete)?;let index=(self.sy as usize+self.row*self.dy as usize)*h.width as usize+self.sx as usize+self.column*self.dx as usize;output.samples.get_source_work_demand(index).map_err(|_|invalid("PNG paged pixel was not initialized"))?}else{0}}else{0};Ok(reserve.saturating_add(self.source_action_work()).saturating_add(1))}
 pub fn next_copy_byte_demand(&self)->Result<usize,PngDecodeError>{
  if matches!(self.phase,"complete"|"transferred"){return Ok(0);}if self.phase=="birth"{return Ok(match self.birth_at{1=>80,3=>64,_=>32})}if self.pending_range_allocation(){return Ok(reservation_demand(&self.ranges,&self.range_selection).0.copy_bytes);}
  if self.pending_paged_output_allocation(){return Ok(reservation_demand(&self.paged_output.as_ref().unwrap().samples,&self.raster_selection).0.copy_bytes);}
  if self.phase=="inflating"{if let Some(output)=self.paged_output.as_ref(){if output.samples.len()<self.total_pixels{return output.samples.push_reserved_source_demand().map(|d|32+d.copy_bytes).map_err(|_|invalid("PNG paged raster copy refused"));}}}
  if self.phase=="chunks"{return Ok(32+size_of::<Chunk>());}
  if self.phase=="inflating"{if self.paged_output.is_none()&&self.output.pixels.len()<self.total_pixels*4{return Ok(32+(self.total_pixels*4-self.output.pixels.len()).min(32));}if self.current.len()<self.stride{return Ok(32+(self.stride-self.current.len()).min(32));}if self.previous.len()<self.stride{return Ok(32+(self.stride-self.previous.len()).min(32));}let copy=self.inflater.as_ref().filter(|owner|self.z_header_length==2&&!self.stream_done&&owner.next_retained_allocation_bytes().is_none()).map_or(size_of::<PngInflater>(),|owner|owner.next_advance_copy_byte_demand());return Ok(32+copy);}Ok(32)
 }
 /// 🪜️ Quotes the nesting depth of the next transition, which a range reservation raises to its page path.
 pub fn next_depth_demand(&self)->Result<usize,PngDecodeError>{
  if matches!(self.phase,"complete"|"transferred"){return Ok(0);}
  if self.pending_range_allocation(){return Ok(reservation_demand(&self.ranges,&self.range_selection).0.depth);}
  if self.pending_paged_output_allocation(){return Ok(reservation_demand(&self.paged_output.as_ref().unwrap().samples,&self.raster_selection).0.depth);}
  if self.phase=="inflating"{if let Some(output)=self.paged_output.as_ref(){if output.samples.len()<self.total_pixels{return output.samples.push_reserved_source_demand().map(|d|d.depth).map_err(|_|invalid("PNG paged raster depth refused"));}}}
  if self.phase=="pixels"{if let Some(output)=self.paged_output.as_ref(){let h=self.header.as_ref().ok_or(PngDecodeError::Incomplete)?;let index=(self.sy as usize+self.row*self.dy as usize)*h.width as usize+self.sx as usize+self.column*self.dx as usize;return output.samples.next_get_depth_demand(index).map_err(|_|invalid("PNG paged pixel depth refused"));}}
  Ok(if self.phase=="inflating"{self.source_depth.max(self.ranges.next_get_depth_demand(self.range).unwrap_or(0)).max(1)}else if self.phase=="chunks"{let append=self.chunk.as_ref().filter(|c|c.at==c.end&&c.crc_checked&&c.kind==*b"IDAT").and_then(|_|self.ranges.push_reserved_source_demand().ok()).map_or(0,|d|d.depth);self.source_depth.max(self.ranges.next_get_depth_demand(0).unwrap_or(0)).max(append).max(1)}else{1})
 }
 pub fn next_capacity_byte_demand(&self)->Result<usize,PngDecodeError>{
  if self.pending_range_allocation(){return Ok(reservation_demand(&self.ranges,&self.range_selection).0.capacity_bytes);}
  if self.pending_paged_output_allocation(){return Ok(reservation_demand(&self.paged_output.as_ref().unwrap().samples,&self.raster_selection).0.capacity_bytes);}
  if self.phase=="birth"{return Ok(match self.birth_at{0=>768,2=>256,_=>0})}if self.phase=="allocation"{return Ok(match self.allocation_at{0 if self.paged_output.is_none()=>self.total_pixels*4,1|2=>self.stride,_=>0});}
  Ok(if self.phase=="inflating"{self.inflater.as_ref().and_then(|owner|owner.next_retained_allocation_bytes()).unwrap_or(0)}else{0})
 }
 /// 🧮️ Bytes left in the active chunk checksum before the separate validation or range reservation.
 pub fn crc_bytes_remaining(&self)->usize{
  self.chunk.as_ref().map_or(0,|chunk|chunk.end.saturating_sub(chunk.at))
 }
 pub fn progress(&self)->PngDecodeProgress{PngDecodeProgress{phase:self.phase,bytes:self.bytes,total_bytes:self.total_bytes,pixels:self.pixels,total_pixels:self.total_pixels,work:self.work,done:self.phase=="complete"}}
}

impl PngDecodeJob {
 pub fn source(&self)->&[u8]{&self.source}
 /// 🧭️ Borrows the first CRC-verified eXIf payload after the complete decode.
 pub fn exif_block(&self)->Result<Option<&[u8]>,PngDecodeError>{self.result()?;match self.exif_range{Some((start,end))=>self.source.get(start..end).map(Some).ok_or_else(||invalid("Invalid PNG eXIf range")),None=>Ok(None)}}
 /// 📝️ Quotes the in-place text metadata cursor bound to this validated source.
 pub fn text_metadata_birth_demands()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:2*size_of::<Option<text::PngTextState>>(),depth:1,..Default::default()}}
 /// 🎟️ Starts metadata reconstruction only after this decoder validated its own immutable PNG source.
 pub fn begin_text_metadata(&mut self,maximum_bytes:usize,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,PngDecodeError>{self.check()?;if self.phase!="complete"||self.text.is_some(){return Err(PngDecodeError::Incomplete)}if maximum_bytes>self.maximum_bytes{return Err(invalid("PNG text ownership exceeds original source authority"))}let d=Self::text_metadata_birth_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(None)}self.text=Some(text::PngTextState::new(maximum_bytes));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
 /// 📏️ Quotes the next metadata turn under the same retained owner.
 pub fn text_metadata_demands(&self)->Result<semio_framework_value::RetirementDemand,PngDecodeError>{self.text.as_ref().ok_or(PngDecodeError::Incomplete)?.demand()}
 /// ⏭️ Advances bounded text validation, decompression, allocation or copying.
 pub fn advance_text_metadata(&mut self,grant:RetainedCloneGrant)->Result<(bool,RetainedCloneProgress),PngDecodeError>{if let Some(text)=self.text.as_mut(){text.clear_turn()}self.check()?;self.text.as_mut().ok_or(PngDecodeError::Incomplete)?.advance(&self.source,grant)}
 /// 🧾️ Reports the exact last metadata turn even when it refused.
 pub fn text_metadata_last_progress(&self)->RetainedCloneProgress{self.text.as_ref().map_or(Default::default(),|text|text.last_progress())}
 /// ⛽️ Reports the actual last metadata work, including a failed turn.
 pub fn text_metadata_last_work(&self)->u64{self.text.as_ref().map_or(0,|text|text.last_work())}
 /// 📤️ Moves ordered metadata pairs after their complete validation.
 pub fn take_text_metadata(&mut self,grant:RetainedCloneGrant)->Result<Option<(Vec<(String,String)>,RetainedCloneProgress)>,PngDecodeError>{self.check()?;self.text.as_mut().ok_or(PngDecodeError::Incomplete)?.take(grant)}
}

impl<S: ByteReadSource + RetireOwned> PngDecodeJob<S> {
 pub fn decoded_properties(&self)->Result<PngDecodedProperties,PngDecodeError>{self.result()?;let header=self.header.as_ref().ok_or(PngDecodeError::Incomplete)?;Ok(PngDecodedProperties{width:header.width,height:header.height,color_type:header.color_type,bit_depth:header.bit_depth})}
 pub fn last_turn_progress(&self)->RetainedCloneProgress{self.last_progress}
 pub fn last_turn_work(&self)->u64{self.last_work}
 /// ⏳️ The effect carries one allocation attempt: a second range reservation waits for the next turn instead of being refused.
 fn defers_range_reservation(&self,effect:&mut RetainedAllocationEffect<'_>)->bool{effect.actual().is_some()&&(self.phase=="birth"&&matches!(self.birth_at,0|2)||self.pending_range_allocation()||self.pending_paged_output_allocation()||self.phase=="allocation"&&self.allocation_at<3||self.phase=="inflating"&&self.inflater.as_ref().is_some_and(|owner|owner.next_retained_allocation_bytes().is_some()))}
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(PngDecodeProgress,RetainedCloneProgress),PngDecodeError>{
  self.advance_while(effect,&mut ||true)
 }
 /// 🪜️ Advance only while the caller permits the next funded transition.
 pub fn advance_while(&mut self,effect:&mut RetainedAllocationEffect<'_>,continue_work:&mut dyn FnMut()->bool)->Result<(PngDecodeProgress,RetainedCloneProgress),PngDecodeError>{
  let grant=effect.grant();self.last_progress=Default::default();self.last_work=0;self.check()?;let mut receipt=RetainedCloneProgress::default();
  while receipt.copied_items<grant.maximum_items{if self.phase=="complete"{break;}
   let left=InflateRunBudget{actions:grant.maximum_items-receipt.copied_items,copy_bytes:grant.maximum_copy_bytes.saturating_sub(receipt.copied_bytes),copy_overhead:32,work:effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?,read_work:0};
   if let Some(batch)=self.batch(left,grant.maximum_depth,continue_work)?{if !effect.performed(batch.work).map_err(|_|PngDecodeError::WorkLimit)?{return Err(PngDecodeError::WorkLimit)}self.work=self.work.saturating_add(batch.work);self.last_work+=batch.work;receipt.copied_items+=batch.items;receipt.copied_bytes+=batch.copy_bytes;self.last_progress=receipt;if let Some(error)=batch.failure{self.failed=Some(error.clone());return Err(error);}continue;}
   if !continue_work()||effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?==0||self.defers_range_reservation(effect){break;}let copy=self.next_copy_byte_demand()?;let capacity=self.next_capacity_byte_demand()?;if self.next_depth_demand()?>grant.maximum_depth||copy>grant.maximum_copy_bytes.saturating_sub(receipt.copied_bytes)||capacity>grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes){break;}
   let work=self.next_work_unit_demand()?;if effect.remaining_work_units().map_err(|_|PngDecodeError::WorkLimit)?<work{break;}if self.pending_range_allocation()||self.pending_paged_output_allocation(){let turn=if self.pending_range_allocation(){reserve_staged(&mut self.ranges,&mut self.range_selection,effect)}else{reserve_staged(&mut self.paged_output.as_mut().unwrap().samples,&mut self.raster_selection,effect)};match turn{Ok((step,work))=>{self.work=self.work.saturating_add(work);self.last_work=work;self.last_progress=step;return Ok((self.progress(),step))},Err(error)=>{self.last_progress.retained_capacity_bytes=effect.actual().unwrap_or(0);self.failed=Some(error.clone());return Err(error)}}}let recorded=effect.performed_work();if !effect.performed(1).map_err(|_|PngDecodeError::WorkLimit)?{break;}let source_work=self.source_action_work();if source_work>0&&!effect.performed(source_work).map_err(|_|PngDecodeError::WorkLimit)?{break;}self.partial_allocated=0;let result=match self.phase{"birth"=>self.birth_step(effect),"chunks"=>self.chunk_step(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:grant.maximum_capacity_bytes-receipt.retained_capacity_bytes,maximum_release_bytes:0,maximum_depth:grant.maximum_depth},effect),"allocation"=>self.allocation_step(effect),"pixels"=>self.pixel_step(effect).map(|_|0),"filtering"=>{self.filter_span(1);Ok(0)},_=>self.inflate_step(grant.maximum_capacity_bytes-receipt.retained_capacity_bytes,effect)};let allocated=match result{Ok(value)=>value,Err(error)=>{self.last_work+=(effect.performed_work()-recorded)as u64;receipt.copied_items+=1;receipt.copied_bytes+=copy;receipt.retained_capacity_bytes+=self.partial_allocated;self.last_progress=receipt;self.failed=Some(error.clone());return Err(error);}};let actual_work=(effect.performed_work()-recorded)as u64;self.work=self.work.saturating_add(actual_work);self.last_work+=actual_work;receipt.copied_items+=1;receipt.copied_bytes+=copy;receipt.retained_capacity_bytes+=allocated;self.last_progress=receipt;
  }
  Ok((self.progress(),receipt))
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&self)->Result<&RasterImage,PngDecodeError>{self.check()?;if self.paged_output.is_some(){return Err(invalid("PNG paged output requires its paged handoff"))}if self.phase!="complete"{return Err(PngDecodeError::Incomplete);}Ok(&self.output)}
 pub fn take_result(&mut self,grant:RetainedCloneGrant)->Result<Option<(RasterImage,RetainedCloneProgress)>,PngDecodeError>{self.check()?;if self.paged_output.is_some(){return Err(invalid("PNG paged raster requires its paged handoff"))}if self.phase!="complete"{return Err(PngDecodeError::Incomplete);}if self.text.as_ref().is_some_and(|text|!text.transferred())||grant.maximum_items==0||grant.maximum_copy_bytes<size_of::<RasterImage>()||grant.maximum_depth==0{return Ok(None);}self.phase="transferred";Ok(Some((std::mem::take(&mut self.output),RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterImage>(),..Default::default()})))}
 /// 📤️ Donates the actual paged raster under its original funded handoff.
 pub fn take_paged_result(&mut self,grant:RetainedCloneGrant)->Result<Option<(PagedRaster,RetainedCloneProgress)>,PngDecodeError>{self.check()?;if self.phase!="complete"{return Err(PngDecodeError::Incomplete)}if self.text.as_ref().is_some_and(|text|!text.transferred())||grant.maximum_items==0||grant.maximum_copy_bytes<size_of::<PagedRaster>()||grant.maximum_depth==0{return Ok(None)}let output=self.paged_output.take().ok_or_else(||invalid("PNG paged raster is absent"))?;self.phase="transferred";Ok(Some((output,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<PagedRaster>(),..Default::default()})))}
}

#[cfg(feature = "testkit")]
#[doc(hidden)]
pub mod testkit {
    use super::*;
    pub fn invalid(v:&'static str) ->PngDecodeError {
        super::invalid(v)
    }
    /// 🧪️ Exposes the original vector reservation witness to the companion laws.
    pub fn reserve_png_vec<F>(bytes:&mut Vec<u8>,count:usize,effect:&mut RetainedAllocationEffect<'_>,reserve:F)->Result<usize,(PngDecodeError,usize)> where F:FnOnce(&mut Vec<u8>,usize)->Result<(),std::collections::TryReserveError>{super::reserve_png_vec(bytes,count,effect,reserve)}

}

#[cfg(test)]
#[path="♻️close/🧪️tests/🦀️.rs"]
mod inflater_retirement_work_tests;

