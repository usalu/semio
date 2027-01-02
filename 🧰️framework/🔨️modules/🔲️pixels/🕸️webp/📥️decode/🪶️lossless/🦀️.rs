//! 🪶️ Resumable VP8L decoding into an RGBA buffer.
//! See [RFC 9649 §3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3).
use crate::{tables::DISTANCE_MAP,WEBP_STEP_WORK_LIMIT};
use semio_framework_value::paged::ByteReadSource;
use semio_framework_pixels_decode_turn::{DecodeError,fill_zero,reserve,huffman::{BitCursor,Code,LOOKUP_LENGTH}};
use semio_framework_pixels_raster::RasterImage;

const INVALID:DecodeError=DecodeError::Invalid("Invalid lossless WebP data. | Ungültige verlustfreie WebP-Daten.");
const GROUPS:DecodeError=DecodeError::Unsupported("This lossless WebP uses more than 4096 prefix code groups, which is not supported. | Dieses verlustfreie WebP verwendet mehr als 4096 Präfixcodegruppen; das wird nicht unterstützt.");
/// 📦️ Pixels one step handles.
const CHUNK:usize=256;
const PREFIX_LOOKAHEAD:u64=8;
const PIXEL_SOURCE_BYTES:u64=8;
const PIXEL_LOCAL_WORK:u64=128;
const LENGTH_SOURCE_BYTES:u64=3;
const LENGTH_LOCAL_WORK:u64=48;
const MAXIMUM_GROUPS:usize=4096;
const MAXIMUM_ALPHABET:usize=256+24+2048;
const SINGLE_GROUP_SYMBOLS:usize=MAXIMUM_ALPHABET+256*3+40;
const CODE_ORDER:[usize;19]=[17,18,0,1,2,3,4,5,16,6,7,8,9,10,11,12,13,14,15];
const PREDICTOR:u8=0;
const COLOR:u8=1;
const PALETTE:u8=3;
const ENTROPY:u8=4;
const MAIN:u8=5;

fn fill_limit<T>() -> usize { (CHUNK * 4 / size_of::<T>().max(1)).max(1) }

fn initialization_demand<T>(values: &Vec<T>, total: usize) -> (usize, usize) {
 if values.capacity() < total {
  (size_of::<Vec<T>>(), total * size_of::<T>())
 } else {
  (total.saturating_sub(values.len()).min(fill_limit::<T>()) * size_of::<T>(), 0)
 }
}

fn initialize<T: Clone + Default>(values: &mut Vec<T>, total: usize) -> Result<bool, DecodeError> {
 if values.capacity() < total {
  let additional = total - values.len();
  reserve(values, additional)?;
  return Ok(false);
 }
 Ok(fill_zero(values, total, fill_limit::<T>()))
}

/// 🗄️ The prefix codes of one image and the arenas they live in.
#[derive(Default,semio_framework_value::RetireOwned)]
struct Arena{codes:Vec<Code>,symbols:Vec<u16>,lookup:Vec<u16>}

/// 🔁️ One transform of the stream and the image width it applies to.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
struct Transform{kind:u8,bits:u32,width:usize}

/// 🧵️ The state of one VP8L stream.
#[derive(semio_framework_value::RetireOwned)]
pub struct Lossless{
 cursor:BitCursor,phase:u8,source_work:u64,pub width:usize,pub height:usize,pub alpha_used:bool,headerless:bool,coded_width:usize,
 transforms:[Transform;4],transform_count:usize,seen:u8,
 purpose:u8,image_width:usize,image_height:usize,cache_bits:u32,main_cache_bits:u32,meta_bits:u32,meta_width:usize,groups:usize,
 predictor:Vec<u32>,color:Vec<u32>,palette:Vec<u32>,palette_count:usize,entropy:Vec<u32>,cache:Vec<u32>,
 single:Arena,many:Arena,use_many:bool,
 code_index:usize,symbol:usize,remaining:usize,previous:u8,length_code:Code,length_symbols:[u16;19],length_lookup:[u16;256],lengths:[u8;MAXIMUM_ALPHABET],
 position:usize,copy_left:usize,distance:usize,
}

const HEADER:u8=0;
const SINGLE_CODES:u8=1;
const FILL:u8=2;
const TRANSFORM:u8=3;
const IMAGE:u8=4;
const CACHE:u8=5;
const SUB_ALLOCATE:u8=6;
const COUNT_GROUPS:u8=7;
const ARENA_CODES:u8=8;
const ARENA_SYMBOLS:u8=9;
const ARENA_LOOKUP:u8=10;
const CODE_START:u8=11;
const CODE_LENGTHS:u8=12;
const CODE_BUILD:u8=13;
const PIXELS:u8=14;
const INVERSE:u8=15;
const DONE:u8=16;
const PALETTE_INVERSE:u8=17;
const SINGLE_SYMBOLS:u8=18;
const SINGLE_LOOKUP:u8=19;
const ALLOCATE_RASTER:u8=20;
const FILL_CACHE:u8=21;

fn split(argb:u32)->[u8;4]{[(argb>>16)as u8,(argb>>8)as u8,argb as u8,(argb>>24)as u8]}
fn join(rgba:&[u8])->u32{u32::from(rgba[3])<<24|u32::from(rgba[0])<<16|u32::from(rgba[1])<<8|u32::from(rgba[2])}
fn average(a:[u8;4],b:[u8;4])->[u8;4]{std::array::from_fn(|i|((u16::from(a[i])+u16::from(b[i]))/2)as u8)}
fn load(pixels:&[u8],index:usize)->[u8;4]{[pixels[index*4],pixels[index*4+1],pixels[index*4+2],pixels[index*4+3]]}
fn clamp(value:i32)->u8{value.clamp(0,255)as u8}
fn predict(mode:u32,l:[u8;4],t:[u8;4],tr:[u8;4],tl:[u8;4])->[u8;4]{
 match mode{
  1=>l,2=>t,3=>tr,4=>tl,5=>average(average(l,tr),t),6=>average(l,tl),7=>average(l,t),8=>average(tl,t),9=>average(t,tr),10=>average(average(l,tl),average(t,tr)),
  11=>{let(mut left,mut top)=(0,0);for i in 0..4{let p=i32::from(l[i])+i32::from(t[i])-i32::from(tl[i]);left+=(p-i32::from(l[i])).abs();top+=(p-i32::from(t[i])).abs();}if left<top{l}else{t}}
  12=>std::array::from_fn(|i|clamp(i32::from(l[i])+i32::from(t[i])-i32::from(tl[i]))),
  13=>{let a=average(l,t);std::array::from_fn(|i|clamp(i32::from(a[i])+(i32::from(a[i])-i32::from(tl[i]))/2))}
  _=>[0,0,0,255],
 }
}

impl Lossless{
 pub fn new()->Self{Self{cursor:BitCursor::default(),phase:HEADER,source_work:1,width:0,height:0,alpha_used:false,headerless:false,coded_width:0,transforms:[Transform::default();4],transform_count:0,seen:0,purpose:MAIN,image_width:0,image_height:0,cache_bits:0,main_cache_bits:0,meta_bits:0,meta_width:0,groups:1,predictor:Vec::new(),color:Vec::new(),palette:Vec::new(),palette_count:0,entropy:Vec::new(),cache:Vec::new(),single:Arena::default(),many:Arena::default(),use_many:false,code_index:0,symbol:0,remaining:0,previous:8,length_code:Code::default(),length_symbols:[0;19],length_lookup:[0;256],lengths:[0;MAXIMUM_ALPHABET],position:0,copy_left:0,distance:0}}
 /// 🏁️ Starts a stream with its own header in `data[at..end]`.
 pub fn begin(&mut self,at:usize,end:usize){self.cursor=BitCursor::new(at,end);self.phase=HEADER;}
 /// 🏁️ Starts the headerless stream of an alpha plane of known extent.
 pub fn begin_headerless(&mut self,at:usize,end:usize,width:usize,height:usize){self.begin(at,end);self.headerless=true;self.width=width;self.height=height;}
 pub fn finished(&self)->bool{self.phase==DONE}
 pub fn done_pixels(&self)->usize{match self.phase{DONE=>self.width*self.height,PIXELS if self.purpose==MAIN=>self.position/2,INVERSE=>self.width*self.height/2,_=>0}}
 pub(super) fn set_source_work(&mut self, work:u64){self.source_work=work.max(1);}
 fn funded_iterations(&self,maximum:usize,local:u64,reads:u64,reserved:u64)->usize{
  let lookahead=PREFIX_LOOKAHEAD.saturating_mul(self.source_work);
  let cost=local.saturating_add(reads.saturating_mul(self.source_work));
  let limit=WEBP_STEP_WORK_LIMIT.saturating_sub(lookahead.saturating_add(reserved))/cost;
  maximum.min(limit.max(1) as usize)
 }
 fn pixel_iterations(&self)->usize{
  self.funded_iterations(CHUNK,PIXEL_LOCAL_WORK,PIXEL_SOURCE_BYTES,0)
   .min(self.image_width*self.image_height-self.position)
 }
 fn length_copy_demand(&self)->usize{self.code_alphabet()-self.symbol}
 fn length_iterations(&self)->usize{
  self.funded_iterations(CHUNK/2,LENGTH_LOCAL_WORK,LENGTH_SOURCE_BYTES,self.length_copy_demand() as u64)
   .min(self.remaining)
 }
 /// 📖️ Bounds the actual source lookups in one funded lossless step.
 pub(super) fn source_reads(&self)->u64{match self.phase{
  HEADER|TRANSFORM|CACHE|CODE_START=>32,
  CODE_LENGTHS=>PREFIX_LOOKAHEAD+self.length_iterations() as u64*LENGTH_SOURCE_BYTES,
  PIXELS=>PREFIX_LOOKAHEAD+self.pixel_iterations() as u64*PIXEL_SOURCE_BYTES,
  _=>0,
 }}
 fn initialization_demand(&self) -> Option<(usize, usize)> {
  match self.phase {
   SINGLE_CODES => Some(initialization_demand(&self.single.codes, 5)),
   SINGLE_SYMBOLS => Some(initialization_demand(&self.single.symbols, SINGLE_GROUP_SYMBOLS)),
   SINGLE_LOOKUP => Some(initialization_demand(&self.single.lookup, 5 * LOOKUP_LENGTH)),
   FILL_CACHE => Some(initialization_demand(&self.cache, self.cache_size())),
   SUB_ALLOCATE => Some(initialization_demand(self.sub_ref(), self.image_width * self.image_height)),
   ARENA_CODES if self.groups > MAXIMUM_GROUPS => Some((0, 0)),
   ARENA_CODES => Some(initialization_demand(&self.many.codes, self.groups * 5)),
   ARENA_SYMBOLS => Some(initialization_demand(&self.many.symbols, self.groups * self.group_symbols())),
   ARENA_LOOKUP => Some(initialization_demand(&self.many.lookup, self.groups * 5 * LOOKUP_LENGTH)),
   _ => None,
  }
 }
 pub fn copy_demand(&self,image:&RasterImage)->usize{
  if let Some((copy, _)) = self.initialization_demand() { return copy }
  match self.phase {
   ALLOCATE_RASTER => size_of::<Vec<u8>>() + 2 * size_of::<u32>(),
   FILL => (CHUNK * 4).min(self.width * self.height * 4 - image.pixels.len()),
   HEADER | TRANSFORM | IMAGE | CACHE => 32,
   CODE_LENGTHS => self.length_copy_demand(),
   PIXELS => self.pixel_iterations()*if self.cache_bits>0{8}else{4},
   PALETTE_INVERSE => (self.palette.len()-self.position).min(CHUNK)*size_of::<u32>(),
   CODE_START => self.lengths.len() + Code::build_copy_demand(19) + 64,
   CODE_BUILD => Code::build_copy_demand(self.code_alphabet()),
   _ => CHUNK * 4,
  }
 }
 pub fn capacity_demand(&self,image:&RasterImage)->usize{
  if let Some((_, capacity)) = self.initialization_demand() { return capacity }
  match self.phase{
   ALLOCATE_RASTER if image.pixels.capacity() < self.width*self.height*4 => self.width*self.height*4,
   _=>0,
  }
 }
 /// ⛽️ Bounds CPU work in canonical prefix code construction.
 pub fn local_work_demand(&self)->u64{match self.phase{
  CODE_START=>self.lengths.len() as u64+Code::build_work_demand(19)+128,
  CODE_LENGTHS=>self.length_copy_demand() as u64+self.length_iterations() as u64*LENGTH_LOCAL_WORK,
  CODE_BUILD=>Code::build_work_demand(self.code_alphabet()),
  PIXELS=>self.pixel_iterations() as u64*PIXEL_LOCAL_WORK,
  PALETTE_INVERSE=>(self.palette.len()-self.position).min(CHUNK) as u64*16,
  _=>0,
 }}
 fn code_alphabet(&self)->usize{match self.code_index%5{0=>self.green_size(),4=>40,_=>256}}
 fn green_size(&self)->usize{256+24+if self.cache_bits>0{1<<self.cache_bits}else{0}}
 fn group_symbols(&self)->usize{self.green_size()+256*3+40}
 fn read(&mut self,data:&(impl ByteReadSource+?Sized),count:u32)->Result<u32,DecodeError>{self.cursor.read(data,count)}
 fn start_image(&mut self,purpose:u8,width:usize,height:usize){self.purpose=purpose;self.image_width=width;self.image_height=height;self.position=0;self.copy_left=0;self.phase=CACHE;}
 fn sub_ref(&self) -> &Vec<u32> {
  match self.purpose { PREDICTOR => &self.predictor, COLOR => &self.color, PALETTE => &self.palette, _ => &self.entropy }
 }
 fn sub(&mut self)->&mut Vec<u32>{match self.purpose{PREDICTOR=>&mut self.predictor,COLOR=>&mut self.color,PALETTE=>&mut self.palette,_=>&mut self.entropy}}
 fn header(&mut self,data:&(impl ByteReadSource+?Sized),max_pixels:usize)->Result<(),DecodeError>{
  if !self.headerless{
   if self.read(data,8)?!=0x2f{return Err(INVALID)}
   self.width=self.read(data,14)? as usize+1;self.height=self.read(data,14)? as usize+1;self.alpha_used=self.read(data,1)?==1;
   if self.read(data,3)?!=0{return Err(INVALID)}
  }
  if self.width*self.height>max_pixels{return Err(DecodeError::Invalid("WebP pixel limit exceeded"))}
  self.coded_width=self.width;self.phase=SINGLE_CODES;Ok(())
 }
 fn allocate_raster(&mut self,image:&mut RasterImage)->Result<(),DecodeError>{
  let extent=self.width*self.height*4;
  if image.pixels.capacity()<extent{let remaining=extent-image.pixels.len();reserve(&mut image.pixels,remaining)?;}
  image.width=self.width as u32;
  image.height=self.height as u32;
  self.phase=FILL;
  Ok(())
 }
 fn transform(&mut self,data:&(impl ByteReadSource+?Sized))->Result<(),DecodeError>{
  if self.read(data,1)?==0{self.phase=IMAGE;return Ok(())}
  let kind=self.read(data,2)? as u8;
  if self.seen&(1<<kind)!=0{return Err(INVALID)}
  self.seen|=1<<kind;
  let width=self.coded_width;let index=self.transform_count;self.transform_count+=1;
  self.transforms[index]=Transform{kind,bits:0,width};
  match kind{
   0|1=>{let bits=self.read(data,3)?+2;self.transforms[index].bits=bits;self.start_image(if kind==0{PREDICTOR}else{COLOR},width.div_ceil(1<<bits),self.height.div_ceil(1<<bits));}
   2=>{}
   _=>{
    self.palette_count=self.read(data,8)? as usize+1;
    let bits=if self.palette_count>16{0}else if self.palette_count>4{1}else if self.palette_count>2{2}else{3};
    self.transforms[index].bits=bits;self.coded_width=width.div_ceil(1<<bits);self.start_image(PALETTE,self.palette_count,1);
   }
  }
  Ok(())
 }
 fn cache_header(&mut self,data:&(impl ByteReadSource+?Sized))->Result<(),DecodeError>{
  self.cache_bits=0;
  if self.read(data,1)?==1{self.cache_bits=self.read(data,4)?;if !(1..=11).contains(&self.cache_bits){return Err(INVALID)}}
  self.use_many=false;self.groups=1;
  if self.purpose==MAIN&&self.read(data,1)?==1{
   self.meta_bits=self.read(data,3)?+2;self.main_cache_bits=self.cache_bits;self.meta_width=self.image_width.div_ceil(1<<self.meta_bits);
   let height=self.image_height.div_ceil(1<<self.meta_bits);self.start_image(ENTROPY,self.meta_width,height);return Ok(())
  }
  self.cache.clear();self.phase=FILL_CACHE;Ok(())
 }
 fn cache_size(&self)->usize{if self.cache_bits>0{1<<self.cache_bits}else{0}}
 fn fill_cache(&mut self)->Result<(),DecodeError>{
  let size=self.cache_size();
  if initialize(&mut self.cache,size)?{
   self.phase=if self.use_many{COUNT_GROUPS}else if self.purpose==MAIN{self.code_index=0;CODE_START}else{SUB_ALLOCATE};
  }
  Ok(())
 }
 fn count_groups(&mut self){
  let end=self.entropy.len().min(self.position+CHUNK);
  for value in &self.entropy[self.position..end]{self.groups=self.groups.max(((value>>8)&0xffff)as usize+1);}
  self.position=end;
  if end==self.entropy.len(){self.position=0;self.code_index=0;self.phase=ARENA_CODES;}
 }
 fn code_start(&mut self,data:&(impl ByteReadSource+?Sized))->Result<(),DecodeError>{
  let alphabet=match self.code_index%5{0=>self.green_size(),4=>40,_=>256};
  self.lengths.fill(0);
  if self.read(data,1)?==1{
   let count=self.read(data,1)?+1;let bits=if self.read(data,1)?==1{8}else{1};
   let first=self.read(data,bits)? as usize;if first>=alphabet{return Err(INVALID)}self.lengths[first]=1;
   if count==2{let second=self.read(data,8)? as usize;if second>=alphabet{return Err(INVALID)}self.lengths[second]=1;}
   self.phase=CODE_BUILD;return Ok(())
  }
  let count=self.read(data,4)? as usize+4;let mut order=[0u8;19];
  for index in 0..count{order[CODE_ORDER[index]]=self.read(data,3)? as u8;}
  self.length_code=Code::build(&order,&mut self.length_symbols,0,&mut self.length_lookup,0)?;
  self.remaining=alphabet;
  if self.read(data,1)?==1{let bits=2+2*self.read(data,3)?;self.remaining=2+self.read(data,bits)? as usize;if self.remaining>alphabet{return Err(INVALID)}}
  self.symbol=0;self.previous=8;self.phase=CODE_LENGTHS;Ok(())
 }
 fn code_lengths(&mut self,data:&(impl ByteReadSource+?Sized))->Result<(),DecodeError>{
  let alphabet=match self.code_index%5{0=>self.green_size(),4=>40,_=>256};
  for _ in 0..self.length_iterations(){
   if self.symbol>=alphabet||self.remaining==0{break}
   self.remaining-=1;
   let code=self.length_code.decode(&mut self.cursor,data,&self.length_symbols,&self.length_lookup)? as u8;
   if code<16{self.lengths[self.symbol]=code;self.symbol+=1;if code!=0{self.previous=code;}continue}
   let(bits,offset)=match code{16=>(2,3),17=>(3,3),_=>(7,11)};
   let repeat=self.read(data,bits)? as usize+offset;
   if self.symbol+repeat>alphabet{return Err(INVALID)}
   let value=if code==16{self.previous}else{0};
   self.lengths[self.symbol..self.symbol+repeat].fill(value);self.symbol+=repeat;
  }
  if self.symbol==alphabet||self.remaining==0{self.phase=CODE_BUILD;}
  Ok(())
 }
 fn code_build(&mut self)->Result<(),DecodeError>{
  let green=self.green_size();let group=self.code_index/5;let channel=self.code_index%5;
  let alphabet=match channel{0=>green,4=>40,_=>256};
  let symbols_at=group*self.group_symbols()+if channel==0{0}else{green+(channel-1)*256};
  let arena=if self.use_many{&mut self.many}else{&mut self.single};
  arena.codes[self.code_index]=Code::build(&self.lengths[..alphabet],&mut arena.symbols,symbols_at,&mut arena.lookup,self.code_index*LOOKUP_LENGTH)?;
  self.code_index+=1;
  self.phase=if self.code_index==self.groups*5{PIXELS}else{CODE_START};Ok(())
 }
 fn symbol_of(&mut self,data:&(impl ByteReadSource+?Sized),code:usize)->Result<u16,DecodeError>{
  let arena=if self.use_many{&self.many}else{&self.single};
  arena.codes[code].decode(&mut self.cursor,data,&arena.symbols,&arena.lookup)
 }
 fn prefixed(&mut self,data:&(impl ByteReadSource+?Sized),symbol:usize)->Result<usize,DecodeError>{
  if symbol<4{return Ok(symbol+1)}
  let extra=(symbol-2)>>1;Ok(((2+(symbol&1))<<extra)+self.read(data,extra as u32)? as usize+1)
 }
 fn pixel(&self,image:&RasterImage,index:usize)->u32{
  if self.purpose==MAIN{join(&image.pixels[index*4..index*4+4])}else{match self.purpose{PREDICTOR=>self.predictor[index],COLOR=>self.color[index],PALETTE=>self.palette[index],_=>self.entropy[index]}}
 }
 fn put(&mut self,image:&mut RasterImage,argb:u32){
  if self.purpose==MAIN{image.pixels[self.position*4..self.position*4+4].copy_from_slice(&split(argb));}else{let at=self.position;self.sub()[at]=argb;}
  if self.cache_bits>0{let index=(0x1e35_a7bdu32.wrapping_mul(argb)>>(32-self.cache_bits))as usize;self.cache[index]=argb;}
  self.position+=1;
 }
 fn pixels(&mut self,data:&(impl ByteReadSource+?Sized),image:&mut RasterImage)->Result<(),DecodeError>{
  let total=self.image_width*self.image_height;
  for _ in 0..self.pixel_iterations(){
   if self.position>=total{break}
   if self.copy_left>0{let value=self.pixel(image,self.position-self.distance);self.put(image,value);self.copy_left-=1;continue}
   let group=if self.use_many{let x=self.position%self.image_width;let y=self.position/self.image_width;((self.entropy[(y>>self.meta_bits)*self.meta_width+(x>>self.meta_bits)]>>8)&0xffff)as usize}else{0};
   let base=group*5;
   let green=usize::from(self.symbol_of(data,base)?);
   if green<256{
    let red=u32::from(self.symbol_of(data,base+1)?);let blue=u32::from(self.symbol_of(data,base+2)?);let alpha=u32::from(self.symbol_of(data,base+3)?);
    self.put(image,alpha<<24|red<<16|(green as u32)<<8|blue);
   }else if green<280{
    let length=self.prefixed(data,green-256)?;
    let symbol=usize::from(self.symbol_of(data,base+4)?);let code=self.prefixed(data,symbol)?;
    self.distance=if code>120{code-120}else{let entry=DISTANCE_MAP[code-1];let offset=i64::from(entry>>4)*self.image_width as i64+8-i64::from(entry&15);offset.max(1)as usize};
    if self.distance>self.position||self.position+length>total{return Err(INVALID)}
    self.copy_left=length;
   }else{
    let value=*self.cache.get(green-280).ok_or(INVALID)?;self.put(image,value);
   }
  }
  if self.position<total{return Ok(())}
  self.position=0;
  match self.purpose{
   PREDICTOR|COLOR=>self.phase=TRANSFORM,
   PALETTE=>{self.position=1;self.phase=PALETTE_INVERSE;}
   ENTROPY=>{self.purpose=MAIN;self.image_width=self.coded_width;self.image_height=self.height;self.cache_bits=self.main_cache_bits;self.cache.clear();self.groups=1;self.use_many=true;self.phase=FILL_CACHE;}
   _=>self.phase=INVERSE,
  }
  Ok(())
 }
 fn inverse_palette(&mut self){
  let end=(self.position+CHUNK).min(self.palette.len());
  for index in self.position..end{
   let (delta,previous)=(split(self.palette[index]),split(self.palette[index-1]));
   self.palette[index]=join(&std::array::from_fn::<u8,4,_>(|i|delta[i].wrapping_add(previous[i])));
  }
  self.position=end;
  if end==self.palette.len(){self.position=0;self.phase=TRANSFORM;}
 }
 fn inverse(&mut self,image:&mut RasterImage){
  if self.transform_count==0{self.phase=DONE;return}
  let transform=self.transforms[self.transform_count-1];let width=transform.width;let height=self.height;
  let coded=if transform.kind==3{width.div_ceil(1<<transform.bits)}else{width};
  let total=width*height;let count=CHUNK.min(total-self.position);
  let pixels=&mut image.pixels;
  for step in self.position..self.position+count{
   let index=if transform.kind==3{total-1-step}else{step};let x=index%width;let y=index/width;
   let value=match transform.kind{
    0=>{
     let current=load(pixels,index);
     let predicted=if y==0{if x==0{[0,0,0,255]}else{load(pixels,index-1)}}else if x==0{load(pixels,index-width)}else{
      let mode=(self.predictor[(y>>transform.bits)*width.div_ceil(1<<transform.bits)+(x>>transform.bits)]>>8)&15;
      predict(mode,load(pixels,index-1),load(pixels,index-width),load(pixels,index-width+1),load(pixels,index-width-1))
     };
     std::array::from_fn(|i|current[i].wrapping_add(predicted[i]))
    }
    1=>{
     let[mut red,green,mut blue,alpha]=load(pixels,index);
     let code=self.color[(y>>transform.bits)*width.div_ceil(1<<transform.bits)+(x>>transform.bits)];
     let delta=|factor:u32,channel:u8|((i32::from(factor as u8 as i8)*i32::from(channel as i8))>>5)as u8;
     red=red.wrapping_add(delta(code,green));blue=blue.wrapping_add(delta(code>>8,green)).wrapping_add(delta(code>>16,red));
     [red,green,blue,alpha]
    }
    2=>{let[red,green,blue,alpha]=load(pixels,index);[red.wrapping_add(green),green,blue.wrapping_add(green),alpha]}
    _=>{
     let packed=pixels[(y*coded+(x>>transform.bits))*4+1];let per=8usize>>transform.bits;
     let entry=usize::from(packed>>((x&((1<<transform.bits)-1))*per))&((1<<per)-1);
     if entry<self.palette_count{split(self.palette[entry])}else{[0;4]}
    }
   };
   pixels[index*4..index*4+4].copy_from_slice(&value);
  }
  self.position+=count;
  if self.position==total{self.position=0;self.transform_count-=1;}
 }
 pub fn step(&mut self,data:&(impl ByteReadSource+?Sized),image:&mut RasterImage,max_pixels:usize)->Result<(),DecodeError>{
  match self.phase{
   HEADER=>return self.header(data,max_pixels),
   SINGLE_CODES=>if initialize(&mut self.single.codes,5)?{self.phase=SINGLE_SYMBOLS;},
   SINGLE_SYMBOLS=>if initialize(&mut self.single.symbols,SINGLE_GROUP_SYMBOLS)?{self.phase=SINGLE_LOOKUP;},
   SINGLE_LOOKUP=>if initialize(&mut self.single.lookup,5*LOOKUP_LENGTH)?{self.phase=ALLOCATE_RASTER;},
   ALLOCATE_RASTER=>return self.allocate_raster(image),
   FILL=>if fill_zero(&mut image.pixels,self.width*self.height*4,CHUNK*4){self.phase=TRANSFORM;},
   TRANSFORM=>return self.transform(data),
   IMAGE=>self.start_image(MAIN,self.coded_width,self.height),
   CACHE=>return self.cache_header(data),
   FILL_CACHE=>return self.fill_cache(),
   SUB_ALLOCATE => {
    let count = self.image_width * self.image_height;
    if initialize(self.sub(), count)? { self.code_index = 0; self.phase = CODE_START; }
   }
   COUNT_GROUPS=>self.count_groups(),
   ARENA_CODES => {
    if self.groups > MAXIMUM_GROUPS { return Err(GROUPS) }
    if initialize(&mut self.many.codes, self.groups * 5)? { self.phase = ARENA_SYMBOLS; }
   }
   ARENA_SYMBOLS => {
    let count = self.groups * self.group_symbols();
    if initialize(&mut self.many.symbols, count)? { self.phase = ARENA_LOOKUP; }
   }
   ARENA_LOOKUP => {
    if initialize(&mut self.many.lookup, self.groups * 5 * LOOKUP_LENGTH)? { self.phase = CODE_START; }
   }
   CODE_START=>return self.code_start(data),
   CODE_LENGTHS=>return self.code_lengths(data),
   CODE_BUILD=>return self.code_build(),
   PIXELS=>return self.pixels(data,image),
   PALETTE_INVERSE=>self.inverse_palette(),
   INVERSE=>self.inverse(image),
   _=>return Err(DecodeError::Incomplete),
  }
  Ok(())
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
