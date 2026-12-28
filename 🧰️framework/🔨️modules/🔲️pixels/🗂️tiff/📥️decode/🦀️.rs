//! 🗂️ Resumable baseline TIFF decoding of the first page under caller-funded turns.
//! See [TIFF 6.0](https://www.itu.int/itudoc/itu-t/com16/tiff-fx/docs/tiff6.pdf).
use semio_framework_pixels_decode_turn::{DecodeControl,DecodeError,DecodeInput,DecodeMachine,fill_zero,reserve};
pub use semio_framework_pixels_decode_turn::ResumableDecode;
use semio_framework_pixels_raster::RasterImage;

#[path="🗜️stream/🦀️.rs"]
mod stream;
#[path="🎚️deep/🦀️.rs"]
mod deep;
use stream::{Stream,WINDOW};

const INVALID:DecodeError=DecodeError::Invalid("Invalid TIFF file. | Ungültige TIFF-Datei.");
const TRUNCATED:DecodeError=DecodeError::Invalid("The TIFF file ends too early. | Die TIFF-Datei endet vorzeitig.");
const BIG:DecodeError=DecodeError::Unsupported("BigTIFF is not supported. | BigTIFF wird nicht unterstützt.");
const PAGES:DecodeError=DecodeError::Unsupported("Multi-page TIFF is not supported. Save one page and import it. | Mehrseitige TIFF-Dateien werden nicht unterstützt. Speichere eine Seite und importiere sie.");
const DEPTH:DecodeError=DecodeError::Unsupported("Only TIFF with 8 or 16 bits per sample is supported (not 1, 4 or 32 bit). | Nur TIFF mit 8 oder 16 Bit je Kanal wird unterstützt (nicht 1, 4 oder 32 Bit).");
const COMPRESSION:DecodeError=DecodeError::Unsupported("This TIFF compression (for example JPEG or fax) is not supported. | Diese TIFF-Kompression (zum Beispiel JPEG oder Fax) wird nicht unterstützt.");
const CMYK:DecodeError=DecodeError::Unsupported("CMYK TIFF is not supported. Convert it to RGB. | CMYK-TIFF wird nicht unterstützt. Wandle es in RGB um.");
const COLOR:DecodeError=DecodeError::Unsupported("Only grey, RGB, RGBA and palette TIFF is supported (not YCbCr or Lab). | Nur Graustufen-, RGB-, RGBA- und Paletten-TIFF wird unterstützt (nicht YCbCr oder Lab).");
const PLANAR:DecodeError=DecodeError::Unsupported("TIFF with separate colour planes is not supported. | TIFF mit getrennten Farbebenen wird nicht unterstützt.");
const SAMPLES:DecodeError=DecodeError::Unsupported("TIFF with floating point, signed or extra channels is not supported. | TIFF mit Gleitkomma-, vorzeichenbehafteten oder zusätzlichen Kanälen wird nicht unterstützt.");
const LAYOUT:DecodeError=DecodeError::Unsupported("This TIFF predictor or fill order is not supported. | Dieser TIFF-Prädiktor oder diese Bitfüllreihenfolge wird nicht unterstützt.");
/// 📦️ Pixels one step converts.
const CHUNK:usize=256;
const TAGS:[u16;20]=[254,256,257,258,259,262,266,273,277,278,279,284,317,320,322,323,324,325,338,339];

/// 🏷️ Where the values of one directory entry lie.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
struct Field{kind:u16,count:u32,at:u32}

/// 🧵️ One TIFF decode: directory entries, bounded allocations, then one segment row at a time.
#[derive(semio_framework_value::RetireOwned)]
pub struct TiffDecodeJob{
 input:DecodeInput,control:DecodeControl,phase:&'static str,little:bool,directory:usize,entries:usize,entry:usize,fields:[Field;20],
 width:usize,height:usize,compression:u16,photometric:u16,samples:usize,predictor:bool,associated:bool,
 tiled:bool,segment_width:usize,segment_height:usize,across:usize,segments:usize,segment:usize,segment_row:usize,x:usize,previous:[u8;4],done:usize,deep:bool,previous_deep:[u16;4],
 palette:[[u8;3];256],palette_at:usize,palette_wide:bool,row:Vec<u8>,stream:Stream,image:RasterImage,
}

impl TiffDecodeJob{
 pub fn new(input:DecodeInput)->Result<Self,(DecodeError,DecodeInput)>{
  if input.data.len()<8||input.data.len()>input.max_bytes||!(input.data.starts_with(b"II")||input.data.starts_with(b"MM")){return Err((INVALID,input))}
  let little=input.data[0]==b'I';
  Ok(Self{input,control:Default::default(),phase:"header",little,directory:0,entries:0,entry:0,fields:[Field::default();20],width:0,height:0,compression:1,photometric:0,samples:1,predictor:false,associated:false,tiled:false,segment_width:0,segment_height:0,across:1,segments:0,segment:0,segment_row:0,x:0,previous:[0;4],done:0,deep:false,previous_deep:[0;4],palette:[[0;3];256],palette_at:0,palette_wide:false,row:Vec::new(),stream:Stream::new(1),image:RasterImage::default()})
 }
 fn short(&self,at:usize)->Result<u16,DecodeError>{let bytes:[u8;2]=self.input.data.get(at..at+2).ok_or(TRUNCATED)?.try_into().map_err(|_|TRUNCATED)?;Ok(if self.little{u16::from_le_bytes(bytes)}else{u16::from_be_bytes(bytes)})}
 fn long(&self,at:usize)->Result<u32,DecodeError>{let bytes:[u8;4]=self.input.data.get(at..at+4).ok_or(TRUNCATED)?.try_into().map_err(|_|TRUNCATED)?;Ok(if self.little{u32::from_le_bytes(bytes)}else{u32::from_be_bytes(bytes)})}
 fn field(&self,tag:u16)->Option<Field>{TAGS.iter().position(|known|*known==tag).map(|index|self.fields[index]).filter(|field|field.count>0)}
 fn value(&self,field:Field,index:usize)->Result<u32,DecodeError>{
  if index>=field.count as usize{return Err(INVALID)}
  let at=field.at as usize;
  match field.kind{1=>self.input.data.get(at+index).copied().map(u32::from).ok_or(TRUNCATED),3=>self.short(at+index*2).map(u32::from),4=>self.long(at+index*4),_=>Err(INVALID)}
 }
 fn single(&self,tag:u16,absent:u32)->Result<u32,DecodeError>{match self.field(tag){Some(field)=>self.value(field,0),None=>Ok(absent)}}
 fn header(&mut self)->Result<(),DecodeError>{
  match self.short(2)?{42=>{},43=>return Err(BIG),_=>return Err(INVALID)}
  self.directory=self.long(4)? as usize;
  if self.directory<8{return Err(INVALID)}
  self.entries=usize::from(self.short(self.directory)?);
  if self.entries==0||self.directory+2+self.entries*12>self.input.data.len(){return Err(TRUNCATED)}
  self.phase="entries";Ok(())
 }
 fn read_entry(&mut self)->Result<(),DecodeError>{
  let at=self.directory+2+self.entry*12;let tag=self.short(at)?;
  if let Some(index)=TAGS.iter().position(|known|*known==tag){
   let kind=self.short(at+2)?;let count=self.long(at+4)?;
   let size=match kind{1=>1u64,3=>2,4=>4,_=>return Err(INVALID)};
   let bytes=size*u64::from(count);let data_at=if bytes<=4{(at+8)as u64}else{u64::from(self.long(at+8)?)};
   if data_at+bytes>self.input.data.len()as u64{return Err(TRUNCATED)}
   self.fields[index]=Field{kind,count,at:data_at as u32};
  }
  self.entry+=1;if self.entry==self.entries{self.phase="pages";}
  Ok(())
 }
 fn pages(&mut self)->Result<(),DecodeError>{
  let next=self.long(self.directory+2+self.entries*12).unwrap_or(0)as usize;
  if next!=0{
   let count=usize::from(self.short(next)?).min(128);let mut thumbnail=false;
   for index in 0..count{let at=next+2+index*12;if self.short(at)?==254{let value=if self.short(at+2)?==3{u32::from(self.short(at+8)?)}else{self.long(at+8)?};thumbnail=value&1!=0;}}
   if !thumbnail{return Err(PAGES)}
  }
  self.phase="layout";Ok(())
 }
 fn layout(&mut self)->Result<(),DecodeError>{
  self.width=self.single(256,0)? as usize;self.height=self.single(257,0)? as usize;
  if self.width==0||self.height==0{return Err(INVALID)}
  if self.width.checked_mul(self.height).map_or(true,|pixels|pixels>self.input.max_pixels){return Err(DecodeError::Invalid("TIFF pixel limit exceeded"))}
  self.compression=match self.single(259,1)?{1=>1,5=>5,8|32946=>8,32773=>32773,_=>return Err(COMPRESSION)};
  self.samples=self.single(277,1)? as usize;
  let bits=self.field(258).ok_or(DEPTH)?;
  self.deep=self.value(bits,0)?==16;
  let depth=if self.deep{16}else{8};
  for index in 0..(bits.count as usize).min(8){if self.value(bits,index)?!=depth{return Err(DEPTH)}}
  self.photometric=self.single(262,1)? as u16;
  if self.deep&&self.photometric==3{return Err(DEPTH)}
  let colors=match self.photometric{0|1|3=>1,2=>3,5=>return Err(CMYK),_=>return Err(COLOR)};
  if self.samples<colors||self.samples>colors+1||self.photometric==3&&self.samples!=1{return Err(SAMPLES)}
  if let Some(field)=self.field(339){for index in 0..(field.count as usize).min(8){if self.value(field,index)?!=1{return Err(SAMPLES)}}}
  self.associated=self.samples>colors&&self.single(338,0)?==1;
  if self.single(284,1)?!=1&&self.samples>1{return Err(PLANAR)}
  if self.single(266,1)?!=1{return Err(LAYOUT)}
  self.predictor=match self.single(317,1)?{1=>false,2=>true,_=>return Err(LAYOUT)};
  self.tiled=self.field(322).is_some();
  if self.tiled{
   self.segment_width=self.single(322,0)? as usize;self.segment_height=self.single(323,0)? as usize;
   if self.segment_width==0||self.segment_height==0||self.segment_width>65536||self.segment_height>65536{return Err(INVALID)}
   self.across=self.width.div_ceil(self.segment_width);self.segments=self.across*self.height.div_ceil(self.segment_height);
  }else{
   self.segment_width=self.width;self.segment_height=(self.single(278,u32::MAX)? as usize).min(self.height);
   if self.segment_height==0{return Err(INVALID)}
   self.segments=self.height.div_ceil(self.segment_height);
  }
  let(offsets,counts)=if self.tiled{(324,325)}else{(273,279)};
  if self.field(offsets).map_or(true,|field|(field.count as usize)<self.segments)||self.field(counts).map_or(true,|field|(field.count as usize)<self.segments){return Err(INVALID)}
  self.stream=Stream::new(self.compression);
  self.phase=if self.photometric==3{if self.field(320).map_or(true,|field|field.count!=768||field.kind!=3){return Err(INVALID)}"palette"}else{"allocate"};
  Ok(())
 }
 fn palette(&mut self)->Result<(),DecodeError>{
  let field=self.field(320).ok_or(INVALID)?;
  if self.palette_at==0{for index in 0..768{if self.value(field,index)?>255{self.palette_wide=true;break}}}
  for _ in 0..64.min(256-self.palette_at){
   for channel in 0..3{let value=self.value(field,channel*256+self.palette_at)?;self.palette[self.palette_at][channel]=if self.palette_wide{(value>>8)as u8}else{value as u8};}
   self.palette_at+=1;
  }
  if self.palette_at==256{self.phase="allocate";}
  Ok(())
 }
 fn row_bytes(&self)->usize{self.segment_width*self.samples*if self.deep{2}else{1}}
 fn origin(&self)->(usize,usize){if self.tiled{(self.segment%self.across*self.segment_width,self.segment/self.across*self.segment_height)}else{(0,self.segment*self.segment_height)}}
 fn begin_segment(&mut self)->Result<(),DecodeError>{
  let(offsets,counts)=if self.tiled{(324,325)}else{(273,279)};
  let at=u64::from(self.value(self.field(offsets).ok_or(INVALID)?,self.segment)?);let length=u64::from(self.value(self.field(counts).ok_or(INVALID)?,self.segment)?);
  if at+length>self.input.data.len()as u64{return Err(TRUNCATED)}
  self.stream.begin(&self.input.data,at as usize,(at+length)as usize)?;self.segment_row=0;self.row.clear();self.phase="fill";Ok(())
 }
 fn emit(&mut self){
  let(x0,y0)=self.origin();let out_width=self.segment_width.min(self.width-x0);let y=y0+self.segment_row;
  if self.x==0{self.previous=[0;4];}
  let count=CHUNK.min(out_width-self.x);
  for x in self.x..self.x+count{
   let mut sample=[0u8;4];
   for channel in 0..self.samples{let mut value=self.row[x*self.samples+channel];if self.predictor{value=value.wrapping_add(self.previous[channel]);self.previous[channel]=value;}sample[channel]=value;}
   let mut pixel=match self.photometric{0=>[255-sample[0],255-sample[0],255-sample[0],255],1=>[sample[0],sample[0],sample[0],255],2=>[sample[0],sample[1],sample[2],255],_=>{let color=self.palette[usize::from(sample[0])];[color[0],color[1],color[2],255]}};
   let colors=if self.photometric==2{3}else{1};
   if self.samples>colors{
    let alpha=sample[colors];pixel[3]=alpha;
    if self.associated{for value in &mut pixel[..3]{*value=if alpha==0{0}else{((u32::from(*value)*255+u32::from(alpha)/2)/u32::from(alpha)).min(255)as u8};}}
   }
   self.image.pixels[(y*self.width+x0+x)*4..][..4].copy_from_slice(&pixel);
  }
  self.x+=count;self.done+=count;
  if self.x<out_width{return}
  self.end_row();
 }
}

impl DecodeMachine for TiffDecodeJob{
 fn control(&self)->&DecodeControl{&self.control}
 fn control_mut(&mut self)->&mut DecodeControl{&mut self.control}
 fn finished(&self)->bool{self.phase=="complete"}
 fn pixels(&self)->(usize,usize){(self.done,self.width*self.height)}
 fn copy_demand(&self)->usize{match self.phase{"layout"=>512,"allocate"|"allocate-row"|"allocate-window"=>size_of::<Vec<u8>>(),"initialize"=>(CHUNK*4).min(self.width*self.height*4-self.image.pixels.len()),"window"=>(CHUNK*4).min(WINDOW-self.stream.window.len()),"fill"=>stream::CHUNK,"header"|"entries"|"segment"=>32,_=>CHUNK*4}}
 fn capacity_demand(&self)->usize{match self.phase{"allocate"=>self.width*self.height*4,"allocate-row"=>self.row_bytes(),"allocate-window"=>WINDOW,_=>0}}
 fn step(&mut self)->Result<(),DecodeError>{
  match self.phase{
   "header"=>self.header(),
   "entries"=>self.read_entry(),
   "pages"=>self.pages(),
   "layout"=>self.layout(),
   "palette"=>self.palette(),
   "allocate"=>{reserve(&mut self.image.pixels,self.width*self.height*4)?;self.image.width=self.width as u32;self.image.height=self.height as u32;self.phase="initialize";Ok(())}
   "initialize"=>{if fill_zero(&mut self.image.pixels,self.width*self.height*4,CHUNK*4){self.phase="allocate-row";}Ok(())}
   "allocate-row"=>{let bytes=self.row_bytes();reserve(&mut self.row,bytes)?;self.phase=if self.compression==8{"allocate-window"}else{"segment"};Ok(())}
   "allocate-window"=>{reserve(&mut self.stream.window,WINDOW)?;self.phase="window";Ok(())}
   "window"=>{if fill_zero(&mut self.stream.window,WINDOW,CHUNK*4){self.phase="segment";}Ok(())}
   "segment"=>self.begin_segment(),
   "fill"=>{let total=self.row_bytes();self.stream.pull(&self.input.data,&mut self.row,total)?;if self.row.len()==total{self.phase="emit";}Ok(())}
   "emit"=>{if self.deep{self.emit_deep();}else{self.emit();}Ok(())}
   _=>Err(DecodeError::Incomplete),
  }
 }
 fn color_type(&self)->u8{match self.photometric{3=>3,2=>if self.samples>3{6}else{2},_=>if self.samples>1{4}else{0}}}
 fn image(&self)->&RasterImage{&self.image}
 fn image_mut(&mut self)->&mut RasterImage{&mut self.image}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
