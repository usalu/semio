//! 🕸️ Resumable still WebP decoding under caller-funded turns: lossless (VP8L) and lossy (VP8) with an ALPH alpha plane.
//! See [RFC 9649](https://www.rfc-editor.org/rfc/rfc9649.html).
use semio_framework_pixels_decode_turn::{DecodeControl,DecodeError,DecodeInput,DecodeMachine,fill_zero,reserve};
pub use semio_framework_pixels_decode_turn::ResumableDecode;
use semio_framework_pixels_raster::RasterImage;

#[path="🌫️lossy/📊️tables/🦀️.rs"]
mod tables;
#[path="🪶️lossless/🦀️.rs"]
mod lossless;
#[path="🌫️lossy/🦀️.rs"]
mod lossy;
use lossless::Lossless;
use lossy::Lossy;

const INVALID:DecodeError=DecodeError::Invalid("Invalid WebP file. | Ungültige WebP-Datei.");
const TRUNCATED:DecodeError=DecodeError::Invalid("The WebP file ends too early. | Die WebP-Datei endet vorzeitig.");
const ANIMATED:DecodeError=DecodeError::Unsupported("Animated WebP is not supported. Export one frame as a still image. | Animiertes WebP wird nicht unterstützt. Exportiere ein Einzelbild.");
const ALPHA:DecodeError=DecodeError::Unsupported("This WebP alpha compression is not supported. | Diese WebP-Alpha-Kompression wird nicht unterstützt.");
/// 📦️ Bytes one plane step handles.
const CHUNK:usize=1024;
const MAXIMUM_CHUNKS:usize=4096;

/// 🧩️ The next RIFF chunk at `at`: its four character code and payload range.
fn chunk(data:&[u8],at:usize)->Option<([u8;4],usize,usize)>{
 let header=data.get(at..at+8)?;let length=u32::from_le_bytes(header[4..8].try_into().ok()?)as usize;
 let end=(at+8).checked_add(length).filter(|end|*end<=data.len())?;
 Some((header[..4].try_into().ok()?,at+8,end))
}

/// 🧭️ The TIFF-structured EXIF block of a WebP file, for reading its orientation.
pub fn exif_orientation_block(data:&[u8])->Option<&[u8]>{
 if data.get(..4)!=Some(b"RIFF")||data.get(8..12)!=Some(b"WEBP"){return None}
 let mut at=12;
 for _ in 0..MAXIMUM_CHUNKS{
  let(code,start,end)=chunk(data,at)?;
  if &code==b"EXIF"{let block=&data[start..end];return Some(block.strip_prefix(b"Exif\0\0").unwrap_or(block))}
  at=end+(end-start)%2;
 }
 None
}

/// 🧵️ One WebP decode: chunk walk, then the lossless stream, or the lossy frame with its alpha plane.
#[derive(semio_framework_value::RetireOwned)]
pub struct WebpDecodeJob{
 input:DecodeInput,control:DecodeControl,phase:&'static str,at:usize,chunks:usize,stream:usize,stream_end:usize,alpha:usize,alpha_end:usize,filtering:u8,position:usize,plane:Vec<u8>,lossless:Lossless,lossy:Lossy,image:RasterImage,
}

impl WebpDecodeJob{
 pub fn new(input:DecodeInput)->Result<Self,(DecodeError,DecodeInput)>{
  if input.data.len()<20||input.data.len()>input.max_bytes||input.data[..4]!=*b"RIFF"||input.data[8..12]!=*b"WEBP"{return Err((INVALID,input))}
  Ok(Self{input,control:Default::default(),phase:"chunks",at:12,chunks:0,stream:0,stream_end:0,alpha:0,alpha_end:0,filtering:0,position:0,plane:Vec::new(),lossless:Lossless::new(),lossy:Lossy::new(),image:RasterImage::default()})
 }
 fn walk(&mut self)->Result<(),DecodeError>{
  let riff=u32::from_le_bytes(self.input.data[4..8].try_into().map_err(|_|INVALID)?)as usize;
  if riff.checked_add(8).map_or(true,|length|length>self.input.data.len()){return Err(TRUNCATED)}
  let(code,start,end)=chunk(&self.input.data,self.at).ok_or(TRUNCATED)?;
  self.chunks+=1;if self.chunks>MAXIMUM_CHUNKS{return Err(INVALID)}
  match &code{
   b"VP8X"=>{if end-start<10{return Err(INVALID)}if self.input.data[start]&2!=0{return Err(ANIMATED)}}
   b"ANIM"|b"ANMF"=>return Err(ANIMATED),
   b"ALPH"=>{self.alpha=start;self.alpha_end=end;}
   b"VP8L"=>{self.lossless.begin(start,end);self.phase="lossless";return Ok(())}
   b"VP8 "=>{self.stream=start;self.stream_end=end;self.phase="lossy-header";return Ok(())}
   _=>{}
  }
  self.at=end+(end-start)%2;Ok(())
 }
 fn alpha_start(&mut self)->Result<(),DecodeError>{
  if self.alpha_end<=self.alpha{return Err(INVALID)}
  let header=self.input.data[self.alpha];self.filtering=(header>>2)&3;
  match header&3{
   0=>{if self.alpha_end-self.alpha-1<self.lossy.width*self.lossy.height{return Err(TRUNCATED)}self.phase="alpha-plane";}
   1=>{self.lossless.begin_headerless(self.alpha+1,self.alpha_end,self.lossy.width,self.lossy.height);self.phase="alpha-stream";}
   _=>return Err(ALPHA),
  }
  Ok(())
 }
 fn alpha_copy(&mut self){
  let total=self.lossy.width*self.lossy.height;let end=total.min(self.plane.len()+CHUNK);
  if self.input.data[self.alpha]&3==0{let start=self.alpha+1+self.plane.len();let count=end-self.plane.len();self.plane.extend_from_slice(&self.input.data[start..start+count]);}
  else{for index in self.plane.len()..end{self.plane.push(self.image.pixels[index*4+1]);}}
  if end==total{self.position=0;self.phase="alpha-unfilter";}
 }
 fn alpha_unfilter(&mut self){
  let width=self.lossy.width;let total=width*self.lossy.height;let end=total.min(self.position+CHUNK);
  for index in self.position..end{
   let(x,y)=(index%width,index/width);
   let predicted=match self.filtering{
    0=>0,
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

impl DecodeMachine for WebpDecodeJob{
 fn control(&self)->&DecodeControl{&self.control}
 fn control_mut(&mut self)->&mut DecodeControl{&mut self.control}
 fn finished(&self)->bool{self.phase=="complete"}
 fn pixels(&self)->(usize,usize){
  let(total,done)=match self.phase{"lossless"=>(self.lossless.width*self.lossless.height,self.lossless.done_pixels()),_=>(self.lossy.width*self.lossy.height,self.lossy.done_pixels())};
  (if self.finished(){self.image.pixels.len()/4}else{done.min(total)},if self.finished(){self.image.pixels.len()/4}else{total})
 }
 fn copy_demand(&self)->usize{match self.phase{"lossless"|"alpha-stream"=>self.lossless.copy_demand(&self.image),"lossy"|"lossy-header"=>self.lossy.copy_demand(),"alpha-allocate"=>size_of::<Vec<u8>>(),"alpha-plane"|"alpha-unfilter"|"alpha-apply"=>CHUNK,_=>32}}
 fn capacity_demand(&self)->usize{match self.phase{"lossless"|"alpha-stream"=>self.lossless.capacity_demand(&self.image),"lossy"=>self.lossy.capacity_demand(&self.image),"alpha-allocate"=>self.lossy.width*self.lossy.height,_=>0}}
 fn step(&mut self)->Result<(),DecodeError>{
  let max=self.input.max_pixels;
  match self.phase{
   "chunks"=>self.walk()?,
   "lossless"=>{self.lossless.step(&self.input.data,&mut self.image,max)?;if self.lossless.finished(){self.phase="complete";}}
   "lossy-header"=>{self.lossy.step(&self.input.data,self.stream,self.stream_end,&mut self.image,max)?;self.phase=if self.alpha>0{"alpha-allocate"}else{"lossy"};}
   "alpha-allocate"=>{let total=self.lossy.width*self.lossy.height;reserve(&mut self.plane,total)?;self.alpha_start()?;}
   "alpha-stream"=>{self.lossless.step(&self.input.data,&mut self.image,max)?;if self.lossless.finished(){self.phase="alpha-plane";}}
   "alpha-plane"=>self.alpha_copy(),
   "alpha-unfilter"=>self.alpha_unfilter(),
   "lossy"=>{self.lossy.step(&self.input.data,self.stream,self.stream_end,&mut self.image,max)?;if self.lossy.finished(){self.position=0;self.phase=if self.alpha>0{"alpha-apply"}else{"complete"};}}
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
