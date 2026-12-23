//! 🪶️ Resumable VP8L decoding into an RGBA buffer.
//! See [RFC 9649 §3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3).
use crate::tables::DISTANCE_MAP;
use semio_framework_pixels_decode_turn::{DecodeError,fill_zero,reserve,huffman::{BitCursor,Code,LOOKUP_LENGTH}};
use semio_framework_pixels_raster::RasterImage;

const INVALID:DecodeError=DecodeError::Invalid("Invalid lossless WebP data. | Ungültige verlustfreie WebP-Daten.");
const GROUPS:DecodeError=DecodeError::Unsupported("This lossless WebP uses more than 4096 prefix code groups, which is not supported. | Dieses verlustfreie WebP verwendet mehr als 4096 Präfixcodegruppen; das wird nicht unterstützt.");
/// 📦️ Pixels one step handles.
const CHUNK:usize=256;
const MAXIMUM_GROUPS:usize=4096;
const MAXIMUM_ALPHABET:usize=256+24+2048;
const SINGLE_GROUP_SYMBOLS:usize=MAXIMUM_ALPHABET+256*3+40;
const CODE_ORDER:[usize;19]=[17,18,0,1,2,3,4,5,16,6,7,8,9,10,11,12,13,14,15];
const PREDICTOR:u8=0;
const COLOR:u8=1;
const PALETTE:u8=3;
const ENTROPY:u8=4;
const MAIN:u8=5;

/// 🗄️ The prefix codes of one image and the arenas they live in.
#[derive(Default,semio_framework_value::RetireOwned)]
struct Arena{codes:Vec<Code>,symbols:Vec<u16>,lookup:Vec<u16>}

/// 🔁️ One transform of the stream and the image width it applies to.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
struct Transform{kind:u8,bits:u32,width:usize}

/// 🧵️ The state of one VP8L stream.
#[derive(semio_framework_value::RetireOwned)]
pub struct Lossless{
 cursor:BitCursor,phase:u8,pub width:usize,pub height:usize,pub alpha_used:bool,headerless:bool,coded_width:usize,
 transforms:[Transform;4],transform_count:usize,seen:u8,
 purpose:u8,image_width:usize,image_height:usize,cache_bits:u32,main_cache_bits:u32,meta_bits:u32,meta_width:usize,groups:usize,
 predictor:Vec<u32>,color:Vec<u32>,palette:Vec<u32>,palette_count:usize,entropy:Vec<u32>,cache:Vec<u32>,
 single:Arena,many:Arena,use_many:bool,
 code_index:usize,symbol:usize,remaining:usize,previous:u8,length_code:Code,length_symbols:[u16;19],length_lookup:[u16;256],lengths:[u8;MAXIMUM_ALPHABET],
 position:usize,copy_left:usize,distance:usize,
}

const HEADER:u8=0;
const ALLOCATE:u8=1;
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
 pub fn new()->Self{Self{cursor:BitCursor::default(),phase:HEADER,width:0,height:0,alpha_used:false,headerless:false,coded_width:0,transforms:[Transform::default();4],transform_count:0,seen:0,purpose:MAIN,image_width:0,image_height:0,cache_bits:0,main_cache_bits:0,meta_bits:0,meta_width:0,groups:1,predictor:Vec::new(),color:Vec::new(),palette:Vec::new(),palette_count:0,entropy:Vec::new(),cache:Vec::new(),single:Arena::default(),many:Arena::default(),use_many:false,code_index:0,symbol:0,remaining:0,previous:8,length_code:Code::default(),length_symbols:[0;19],length_lookup:[0;256],lengths:[0;MAXIMUM_ALPHABET],position:0,copy_left:0,distance:0}}
 /// 🏁️ Starts a stream with its own header in `data[at..end]`.
 pub fn begin(&mut self,at:usize,end:usize){self.cursor=BitCursor::new(at,end);self.phase=HEADER;}
 /// 🏁️ Starts the headerless stream of an alpha plane of known extent.
 pub fn begin_headerless(&mut self,at:usize,end:usize,width:usize,height:usize){self.begin(at,end);self.headerless=true;self.width=width;self.height=height;}
 pub fn finished(&self)->bool{self.phase==DONE}
 pub fn done_pixels(&self)->usize{match self.phase{DONE=>self.width*self.height,PIXELS if self.purpose==MAIN=>self.position/2,INVERSE=>self.width*self.height/2,_=>0}}
 pub fn copy_demand(&self,image:&RasterImage)->usize{match self.phase{ALLOCATE|SUB_ALLOCATE|ARENA_CODES|ARENA_SYMBOLS|ARENA_LOOKUP=>size_of::<Vec<u32>>(),FILL=>(CHUNK*4).min(self.width*self.height*4-image.pixels.len()),HEADER|TRANSFORM|IMAGE|CACHE=>32,_=>CHUNK*4}}
 pub fn capacity_demand(&self,image:&RasterImage)->usize{
  match self.phase{
   ALLOCATE=>if self.cache.capacity()==0{2048*4}else if self.single.codes.capacity()==0{5*size_of::<Code>()}else if self.single.symbols.capacity()==0{SINGLE_GROUP_SYMBOLS*2}else if self.single.lookup.capacity()==0{5*LOOKUP_LENGTH*2}else if image.pixels.capacity()==0{self.width*self.height*4}else{0},
   SUB_ALLOCATE=>self.image_width*self.image_height*4,
   ARENA_CODES=>self.groups*5*size_of::<Code>(),
   ARENA_SYMBOLS=>self.groups*self.group_symbols()*2,
   ARENA_LOOKUP=>self.groups*5*LOOKUP_LENGTH*2,
   _=>0,
  }
 }
 fn green_size(&self)->usize{256+24+if self.cache_bits>0{1<<self.cache_bits}else{0}}
 fn group_symbols(&self)->usize{self.green_size()+256*3+40}
 fn read(&mut self,data:&[u8],count:u32)->Result<u32,DecodeError>{self.cursor.read(data,count)}
 fn start_image(&mut self,purpose:u8,width:usize,height:usize){self.purpose=purpose;self.image_width=width;self.image_height=height;self.position=0;self.copy_left=0;self.phase=CACHE;}
 fn sub(&mut self)->&mut Vec<u32>{match self.purpose{PREDICTOR=>&mut self.predictor,COLOR=>&mut self.color,PALETTE=>&mut self.palette,_=>&mut self.entropy}}
 fn header(&mut self,data:&[u8],max_pixels:usize)->Result<(),DecodeError>{
  if !self.headerless{
   if self.read(data,8)?!=0x2f{return Err(INVALID)}
   self.width=self.read(data,14)? as usize+1;self.height=self.read(data,14)? as usize+1;self.alpha_used=self.read(data,1)?==1;
   if self.read(data,3)?!=0{return Err(INVALID)}
  }
  if self.width*self.height>max_pixels{return Err(DecodeError::Invalid("WebP pixel limit exceeded"))}
  self.coded_width=self.width;self.phase=ALLOCATE;Ok(())
 }
 fn allocate(&mut self,image:&mut RasterImage)->Result<(),DecodeError>{
  if self.cache.capacity()==0{return reserve(&mut self.cache,2048)}
  if self.single.codes.capacity()==0{return reserve(&mut self.single.codes,5)}
  if self.single.symbols.capacity()==0{return reserve(&mut self.single.symbols,SINGLE_GROUP_SYMBOLS)}
  if self.single.lookup.capacity()==0{return reserve(&mut self.single.lookup,5*LOOKUP_LENGTH)}
  self.single.codes.resize(5,Code::default());self.single.symbols.resize(SINGLE_GROUP_SYMBOLS,0);self.single.lookup.resize(5*LOOKUP_LENGTH,0);
  if image.pixels.capacity()==0{reserve(&mut image.pixels,self.width*self.height*4)?;image.width=self.width as u32;image.height=self.height as u32;}
  self.phase=FILL;Ok(())
 }
 fn transform(&mut self,data:&[u8])->Result<(),DecodeError>{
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
 fn cache_header(&mut self,data:&[u8])->Result<(),DecodeError>{
  self.cache_bits=0;
  if self.read(data,1)?==1{self.cache_bits=self.read(data,4)?;if !(1..=11).contains(&self.cache_bits){return Err(INVALID)}}
  self.cache.clear();self.cache.resize(if self.cache_bits>0{1<<self.cache_bits}else{0},0);
  self.use_many=false;self.groups=1;
  if self.purpose==MAIN&&self.read(data,1)?==1{
   self.meta_bits=self.read(data,3)?+2;self.main_cache_bits=self.cache_bits;self.meta_width=self.image_width.div_ceil(1<<self.meta_bits);
   let height=self.image_height.div_ceil(1<<self.meta_bits);self.start_image(ENTROPY,self.meta_width,height);return Ok(())
  }
  self.phase=if self.purpose==MAIN{self.code_index=0;CODE_START}else{SUB_ALLOCATE};Ok(())
 }
 fn count_groups(&mut self){
  let end=self.entropy.len().min(self.position+CHUNK);
  for value in &self.entropy[self.position..end]{self.groups=self.groups.max(((value>>8)&0xffff)as usize+1);}
  self.position=end;
  if end==self.entropy.len(){self.position=0;self.code_index=0;self.phase=ARENA_CODES;}
 }
 fn code_start(&mut self,data:&[u8])->Result<(),DecodeError>{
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
 fn code_lengths(&mut self,data:&[u8])->Result<(),DecodeError>{
  let alphabet=match self.code_index%5{0=>self.green_size(),4=>40,_=>256};
  for _ in 0..CHUNK/2{
   if self.symbol>=alphabet||self.remaining==0{self.phase=CODE_BUILD;break}
   self.remaining-=1;
   let code=self.length_code.decode(&mut self.cursor,data,&self.length_symbols,&self.length_lookup)? as u8;
   if code<16{self.lengths[self.symbol]=code;self.symbol+=1;if code!=0{self.previous=code;}continue}
   let(bits,offset)=match code{16=>(2,3),17=>(3,3),_=>(7,11)};
   let repeat=self.read(data,bits)? as usize+offset;
   if self.symbol+repeat>alphabet{return Err(INVALID)}
   let value=if code==16{self.previous}else{0};
   self.lengths[self.symbol..self.symbol+repeat].fill(value);self.symbol+=repeat;
  }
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
 fn symbol_of(&mut self,data:&[u8],code:usize)->Result<u16,DecodeError>{
  let arena=if self.use_many{&self.many}else{&self.single};
  arena.codes[code].decode(&mut self.cursor,data,&arena.symbols,&arena.lookup)
 }
 fn prefixed(&mut self,data:&[u8],symbol:usize)->Result<usize,DecodeError>{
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
 fn pixels(&mut self,data:&[u8],image:&mut RasterImage)->Result<(),DecodeError>{
  let total=self.image_width*self.image_height;
  for _ in 0..CHUNK{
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
   PALETTE=>{for index in 1..self.palette.len(){let(a,b)=(split(self.palette[index]),split(self.palette[index-1]));self.palette[index]=join(&std::array::from_fn::<u8,4,_>(|i|a[i].wrapping_add(b[i])));}self.phase=TRANSFORM;}
   ENTROPY=>{self.purpose=MAIN;self.image_width=self.coded_width;self.image_height=self.height;self.cache_bits=self.main_cache_bits;self.cache.clear();self.cache.resize(if self.cache_bits>0{1<<self.cache_bits}else{0},0);self.groups=1;self.use_many=true;self.phase=COUNT_GROUPS;}
   _=>self.phase=INVERSE,
  }
  Ok(())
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
 pub fn step(&mut self,data:&[u8],image:&mut RasterImage,max_pixels:usize)->Result<(),DecodeError>{
  match self.phase{
   HEADER=>return self.header(data,max_pixels),
   ALLOCATE=>return self.allocate(image),
   FILL=>if fill_zero(&mut image.pixels,self.width*self.height*4,CHUNK*4){self.phase=TRANSFORM;},
   TRANSFORM=>return self.transform(data),
   IMAGE=>self.start_image(MAIN,self.coded_width,self.height),
   CACHE=>return self.cache_header(data),
   SUB_ALLOCATE=>{
    let total=self.image_width*self.image_height;
    let target=self.sub();reserve(target,total)?;target.resize(total,0);
    self.code_index=0;self.phase=CODE_START;
   }
   COUNT_GROUPS=>self.count_groups(),
   ARENA_CODES=>{if self.groups>MAXIMUM_GROUPS{return Err(GROUPS)}let count=self.groups*5;reserve(&mut self.many.codes,count)?;self.many.codes.resize(count,Code::default());self.phase=ARENA_SYMBOLS;}
   ARENA_SYMBOLS=>{let count=self.groups*self.group_symbols();reserve(&mut self.many.symbols,count)?;self.many.symbols.resize(count,0);self.phase=ARENA_LOOKUP;}
   ARENA_LOOKUP=>{let count=self.groups*5*LOOKUP_LENGTH;reserve(&mut self.many.lookup,count)?;self.many.lookup.resize(count,0);self.phase=CODE_START;}
   CODE_START=>return self.code_start(data),
   CODE_LENGTHS=>return self.code_lengths(data),
   CODE_BUILD=>return self.code_build(),
   PIXELS=>return self.pixels(data,image),
   INVERSE=>self.inverse(image),
   _=>return Err(DecodeError::Incomplete),
  }
  Ok(())
 }
}
