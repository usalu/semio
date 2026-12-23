//! 🧇️ Resumable Windows and OS/2 bitmap decoding under caller-funded turns.
//! See [Bitmap storage](https://learn.microsoft.com/en-us/windows/win32/gdi/bitmap-storage).
use semio_framework_pixels_decode_turn::{DecodeControl,DecodeError,DecodeInput,DecodeMachine,fill_zero,reserve};
pub use semio_framework_pixels_decode_turn::ResumableDecode;
use semio_framework_pixels_raster::RasterImage;

const INVALID:DecodeError=DecodeError::Invalid("Invalid BMP file. | Ungültige BMP-Datei.");
const TRUNCATED:DecodeError=DecodeError::Invalid("The BMP file ends too early. | Die BMP-Datei endet vorzeitig.");
const BAD_INDEX:DecodeError=DecodeError::Invalid("BMP palette index out of range. | BMP-Palettenindex außerhalb des Bereichs.");
const HEADER:DecodeError=DecodeError::Unsupported("This BMP header version is not supported. | Diese BMP-Kopfversion wird nicht unterstützt.");
const DEPTH:DecodeError=DecodeError::Unsupported("Only BMP with 1, 4, 8, 16, 24 or 32 bits per pixel is supported. | Nur BMP mit 1, 4, 8, 16, 24 oder 32 Bit je Pixel wird unterstützt.");
const COMPRESSION:DecodeError=DecodeError::Unsupported("BMP with embedded JPEG or PNG data or Huffman compression is not supported. | BMP mit eingebetteten JPEG- oder PNG-Daten oder Huffman-Kompression wird nicht unterstützt.");
/// 📦️ Pixels one step converts.
const CHUNK:usize=256;

/// 🧵️ One bitmap decode: header, palette, one bounded allocation and then bounded pixel runs.
#[derive(semio_framework_value::RetireOwned)]
pub struct BmpDecodeJob{
 input:DecodeInput,control:DecodeControl,phase:&'static str,width:usize,height:usize,top_down:bool,bits:u16,compression:u32,data_at:usize,stride:usize,masks:[u32;4],
 palette:[[u8;4];256],palette_len:usize,palette_at:usize,palette_stride:usize,
 x:usize,row:usize,run:usize,run_value:u8,run_index:usize,absolute:bool,image:RasterImage,
}

fn channel(pixel:u32,mask:u32,absent:u8)->u8{if mask==0{return absent}let shift=mask.trailing_zeros();let max=u64::from(mask>>shift);((u64::from((pixel&mask)>>shift)*255+max/2)/max)as u8}

impl BmpDecodeJob{
 pub fn new(input:DecodeInput)->Result<Self,(DecodeError,DecodeInput)>{
  if input.data.len()<26||input.data.len()>input.max_bytes||input.data[..2]!=*b"BM"{return Err((INVALID,input))}
  Ok(Self{input,control:Default::default(),phase:"header",width:0,height:0,top_down:false,bits:0,compression:0,data_at:0,stride:0,masks:[0;4],palette:[[0;4];256],palette_len:0,palette_at:0,palette_stride:4,x:0,row:0,run:0,run_value:0,run_index:0,absolute:false,image:RasterImage::default()})
 }
 fn u16_at(&self,at:usize)->Result<u16,DecodeError>{Ok(u16::from_le_bytes(self.input.data.get(at..at+2).ok_or(TRUNCATED)?.try_into().map_err(|_|TRUNCATED)?))}
 fn u32_at(&self,at:usize)->Result<u32,DecodeError>{Ok(u32::from_le_bytes(self.input.data.get(at..at+4).ok_or(TRUNCATED)?.try_into().map_err(|_|TRUNCATED)?))}
 fn byte_at(&self,at:usize)->Result<u8,DecodeError>{self.input.data.get(at).copied().ok_or(TRUNCATED)}
 fn header(&mut self)->Result<(),DecodeError>{
  self.data_at=self.u32_at(10)?as usize;
  let size=self.u32_at(14)?as usize;
  let(width,height,planes,colors)=match size{
   12=>(i64::from(self.u16_at(18)?),i64::from(self.u16_at(20)?),self.u16_at(22)?,{self.bits=self.u16_at(24)?;0}),
   40|52|56|64|108|124=>{self.bits=self.u16_at(28)?;self.compression=self.u32_at(30)?;(i64::from(self.u32_at(18)?as i32),i64::from(self.u32_at(22)?as i32),self.u16_at(26)?,self.u32_at(46)?as usize)},
   _=>return Err(HEADER),
  };
  if planes!=1||width<=0||height==0{return Err(INVALID)}
  self.top_down=height<0;self.width=width as usize;self.height=height.unsigned_abs()as usize;
  if self.width.checked_mul(self.height).map_or(true,|pixels|pixels>self.input.max_pixels){return Err(DecodeError::Invalid("BMP pixel limit exceeded"))}
  if ![1,4,8,16,24,32].contains(&self.bits){return Err(DEPTH)}
  match self.compression{
   0=>{},
   1 if self.bits==8&&!self.top_down=>{},
   2 if self.bits==4&&!self.top_down=>{},
   3|6 if (self.bits==16||self.bits==32)&&size!=64=>{},
   1|2=>return Err(INVALID),
   _=>return Err(COMPRESSION),
  }
  let mut palette_at=14+size;
  match(self.bits,self.compression){
   (16,0)=>self.masks=[0x7c00,0x03e0,0x001f,0],
   (32,0)=>self.masks=[0x00ff_0000,0x0000_ff00,0x0000_00ff,0],
   (16|32,_)=>{
    self.masks=[self.u32_at(54)?,self.u32_at(58)?,self.u32_at(62)?,0];
    if size>=56||size==40&&self.compression==6{self.masks[3]=self.u32_at(66)?;}
    if size==40{palette_at+=if self.compression==6{16}else{12};}
   }
   _=>{}
  }
  if self.bits<=8{
   let capacity=1usize<<self.bits;self.palette_len=if colors==0{capacity}else{colors.min(capacity)};
   self.palette_stride=if size==12{3}else{4};
   if palette_at+self.palette_len*self.palette_stride>self.input.data.len(){return Err(TRUNCATED)}
  }
  self.palette_at=palette_at;
  if self.data_at<14+size||self.data_at>self.input.data.len(){return Err(INVALID)}
  if self.compression!=1&&self.compression!=2{
   let stride=(self.width as u64*u64::from(self.bits)+31)/32*4;
   let last=stride*(self.height as u64-1)+(self.width as u64*u64::from(self.bits)+7)/8;
   if self.data_at as u64+last>self.input.data.len()as u64{return Err(TRUNCATED)}
   self.stride=stride as usize;
  }
  self.phase=if self.palette_len>0{"palette"}else{"allocate"};
  Ok(())
 }
 fn palette(&mut self){
  for index in 0..self.palette_len{let at=self.palette_at+index*self.palette_stride;let data=&self.input.data;self.palette[index]=[data[at+2],data[at+1],data[at],255];}
  self.phase="allocate";
 }
 fn rows(&mut self)->Result<(),DecodeError>{
  let count=CHUNK.min(self.width-self.x);let at=self.data_at+self.row*self.stride;
  let y=if self.top_down{self.row}else{self.height-1-self.row};
  for x in self.x..self.x+count{
   let pixel=match self.bits{
    1|4|8=>{let bits=usize::from(self.bits);let byte=self.byte_at(at+x*bits/8)?;let index=usize::from(byte>>(8-bits-x*bits%8))&((1<<bits)-1);if index>=self.palette_len{return Err(BAD_INDEX)}self.palette[index]},
    16=>{let value=u32::from(self.u16_at(at+x*2)?);[channel(value,self.masks[0],0),channel(value,self.masks[1],0),channel(value,self.masks[2],0),channel(value,self.masks[3],255)]},
    24=>[self.byte_at(at+x*3+2)?,self.byte_at(at+x*3+1)?,self.byte_at(at+x*3)?,255],
    _=>{let value=self.u32_at(at+x*4)?;[channel(value,self.masks[0],0),channel(value,self.masks[1],0),channel(value,self.masks[2],0),channel(value,self.masks[3],255)]},
   };
   self.image.pixels[(y*self.width+x)*4..][..4].copy_from_slice(&pixel);
  }
  self.x+=count;if self.x==self.width{self.x=0;self.row+=1;if self.row==self.height{self.phase="complete";}}
  Ok(())
 }
 fn put_index(&mut self,index:u8)->Result<(),DecodeError>{
  if self.x>=self.width||self.row>=self.height{return Err(INVALID)}
  if usize::from(index)>=self.palette_len{return Err(BAD_INDEX)}
  let at=((self.height-1-self.row)*self.width+self.x)*4;self.image.pixels[at..at+4].copy_from_slice(&self.palette[usize::from(index)]);self.x+=1;Ok(())
 }
 fn rle(&mut self)->Result<(),DecodeError>{
  if self.run>0{
   for _ in 0..CHUNK.min(self.run){
    let index=if self.absolute{let byte=self.byte_at(self.data_at+if self.compression==1{self.run_index}else{self.run_index/2})?;if self.compression==1{byte}else if self.run_index%2==0{byte>>4}else{byte&15}}
    else if self.compression==1{self.run_value}else if self.run_index%2==0{self.run_value>>4}else{self.run_value&15};
    self.put_index(index)?;self.run_index+=1;self.run-=1;
   }
   if self.run==0&&self.absolute{let bytes=if self.compression==1{self.run_index}else{self.run_index.div_ceil(2)};self.data_at+=bytes+bytes%2;}
   return Ok(())
  }
  if self.data_at+2>self.input.data.len(){
   if self.row>=self.height||self.row+1==self.height&&self.x==self.width{self.phase="complete";return Ok(())}
   return Err(TRUNCATED)
  }
  let count=self.input.data[self.data_at];let value=self.input.data[self.data_at+1];self.data_at+=2;
  self.run_index=0;
  if count>0{self.absolute=false;self.run=usize::from(count);self.run_value=value;return Ok(())}
  match value{
   0=>{self.x=0;self.row+=1;}
   1=>self.phase="complete",
   2=>{self.x+=usize::from(self.byte_at(self.data_at)?);self.row+=usize::from(self.byte_at(self.data_at+1)?);self.data_at+=2;if self.x>self.width||self.row>self.height{return Err(INVALID)}}
   _=>{self.absolute=true;self.run=usize::from(value);}
  }
  Ok(())
 }
}

impl DecodeMachine for BmpDecodeJob{
 fn control(&self)->&DecodeControl{&self.control}
 fn control_mut(&mut self)->&mut DecodeControl{&mut self.control}
 fn finished(&self)->bool{self.phase=="complete"}
 fn pixels(&self)->(usize,usize){let total=self.width*self.height;(if self.finished(){total}else{(self.row*self.width+self.x).min(total)},total)}
 fn copy_demand(&self)->usize{match self.phase{"header"=>128,"palette"=>1024,"allocate"=>size_of::<Vec<u8>>(),"initialize"=>(CHUNK*4).min(self.width*self.height*4-self.image.pixels.len()),_=>CHUNK*4}}
 fn capacity_demand(&self)->usize{if self.phase=="allocate"{self.width*self.height*4}else{0}}
 fn step(&mut self)->Result<(),DecodeError>{
  match self.phase{
   "header"=>self.header(),
   "palette"=>{self.palette();Ok(())}
   "allocate"=>{reserve(&mut self.image.pixels,self.width*self.height*4)?;self.image.width=self.width as u32;self.image.height=self.height as u32;self.phase="initialize";Ok(())}
   "initialize"=>{if fill_zero(&mut self.image.pixels,self.width*self.height*4,CHUNK*4){self.phase=if self.compression==1||self.compression==2{"rle"}else{"rows"};}Ok(())}
   "rows"=>self.rows(),
   "rle"=>self.rle(),
   _=>Err(DecodeError::Incomplete),
  }
 }
 fn color_type(&self)->u8{if self.masks[3]!=0||self.compression==1||self.compression==2{6}else{2}}
 fn image(&self)->&RasterImage{&self.image}
 fn image_mut(&mut self)->&mut RasterImage{&mut self.image}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
