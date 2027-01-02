//! 🌫️ Resumable decoding of one VP8 key frame: one macroblock per step.
//! See [RFC 6386](https://www.rfc-editor.org/rfc/rfc6386.html).
use crate::tables::{AC,BANDS,BLOCK_MODES,COEFFICIENT_DEFAULTS,COEFFICIENT_UPDATES,DC,ZIGZAG};
use semio_framework_value::paged::ByteReadSource;
use semio_framework_pixels_decode_turn::{DecodeError,fill_zero,reserve};
use semio_framework_pixels_raster::RasterImage;

#[path="🔀️predict/🦀️.rs"]
mod predict;
use predict::{Edge,Plane};

const INVALID:DecodeError=DecodeError::Invalid("Invalid lossy WebP data. | Ungültige verlustbehaftete WebP-Daten.");
const TRUNCATED:DecodeError=DecodeError::Invalid("The lossy WebP data ends too early. | Die verlustbehafteten WebP-Daten enden vorzeitig.");
const INTERFRAME:DecodeError=DecodeError::Unsupported("Only still WebP images are supported, not video frames. | Nur WebP-Standbilder werden unterstützt, keine Videobilder.");
/// 📦️ Pixels one colour conversion step handles.
const CHUNK:usize=256;
const CONTEXT:usize=13;
const CATEGORIES:[&[u8];4]=[&[173,148,140],&[176,155,140,135],&[180,157,141,134,130],&[254,254,243,230,196,177,153,140,133,130,129]];
const HEADER:u8=0;
const ALLOCATE:u8=1;
const FILL:u8=2;
const MACROBLOCK:u8=3;
const FILTER:u8=4;
const CONVERT:u8=5;
const DONE:u8=6;
const HEADER_PROBABILITIES:u8=7;
const HEADER_SKIP:u8=8;
const HEADER_PROBABILITY_STEP:usize=32;
const MACROBLOCK_DC:u8=9;
const MACROBLOCK_BLOCK:u8=10;
const MACROBLOCK_RECONSTRUCT:u8=11;

/// 🎲️ The boolean entropy decoder of one partition.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
struct Bool{at:usize,end:usize,value:u32,range:u32,shifted:u32,over:u32}
impl Bool{
 fn new(data:&(impl ByteReadSource+?Sized),at:usize,end:usize)->Self{let mut coder=Self{at,end,value:0,range:255,shifted:0,over:0};coder.value=coder.byte(data)<<8;coder.value|=coder.byte(data);coder}
 fn byte(&mut self,data:&(impl ByteReadSource+?Sized))->u32{if self.at<self.end{if let Some(byte)=data.byte_at(self.at){self.at+=1;return u32::from(byte)}}self.over=self.over.saturating_add(1);0}
 fn bit(&mut self,data:&(impl ByteReadSource+?Sized),probability:u8)->bool{
  let split=1+(((self.range-1)*u32::from(probability))>>8);let big=split<<8;
  let bit=self.value>=big;
  if bit{self.range-=split;self.value-=big;}else{self.range=split;}
  while self.range<128{self.value<<=1;self.range<<=1;self.shifted+=1;if self.shifted==8{self.shifted=0;self.value|=self.byte(data);}}
  bit
 }
 fn flag(&mut self,data:&(impl ByteReadSource+?Sized))->bool{self.bit(data,128)}
 fn literal(&mut self,data:&(impl ByteReadSource+?Sized),bits:u32)->u32{(0..bits).fold(0,|value,_|(value<<1)|u32::from(self.flag(data)))}
 fn signed(&mut self,data:&(impl ByteReadSource+?Sized),bits:u32)->i32{let value=self.literal(data,bits)as i32;if self.flag(data){-value}else{value}}
 fn optional(&mut self,data:&(impl ByteReadSource+?Sized),bits:u32)->i32{if self.flag(data){self.signed(data,bits)}else{0}}
}

/// 🧵️ The state of one VP8 frame.
#[derive(semio_framework_value::RetireOwned)]
pub struct Lossy{
 phase:u8,pub width:usize,pub height:usize,columns:usize,rows:usize,first:Bool,parts:[Bool;8],part_count:usize,
 segmented:bool,segment_map:bool,segment_probabilities:[u8;3],matrices:[[i32;6];4],strengths:[[[u8;3];2];4],filter:u8,skipping:bool,skip_probability:u8,probabilities:[u8;1056],
 luma:Plane,blue:Plane,red:Plane,above:Vec<u8>,left:[u8;CONTEXT],information:Vec<u8>,coefficients:[i16;384],position:usize,pending_segment:usize,pending_split:bool,pending_modes:[u8;16],pending_luma_mode:u8,pending_chroma_mode:u8,pending_coded:bool,pending_index:usize,pending_dc:[i16;16],
}

impl Lossy{
 pub fn new()->Self{Self{phase:HEADER,width:0,height:0,columns:0,rows:0,first:Bool::default(),parts:[Bool::default();8],part_count:1,segmented:false,segment_map:false,segment_probabilities:[255;3],matrices:[[0;6];4],strengths:[[[0;3];2];4],filter:0,skipping:false,skip_probability:0,probabilities:[0;1056],luma:Plane::default(),blue:Plane::default(),red:Plane::default(),above:Vec::new(),left:[0;CONTEXT],information:Vec::new(),coefficients:[0;384],position:0,pending_segment:0,pending_split:false,pending_modes:[0;16],pending_luma_mode:0,pending_chroma_mode:0,pending_coded:false,pending_index:0,pending_dc:[0;16]}}
 /// 📏️ Whether the frame header has given the extent.
 pub fn measured(&self)->bool{!matches!(self.phase,HEADER|HEADER_PROBABILITIES|HEADER_SKIP)}
 pub fn finished(&self)->bool{self.phase==DONE}
 pub fn done_pixels(&self)->usize{match self.phase{MACROBLOCK|MACROBLOCK_DC|MACROBLOCK_BLOCK|MACROBLOCK_RECONSTRUCT=>(self.position*256/2).min(self.width*self.height/2),FILTER=>self.width*self.height/2,CONVERT=>self.width*self.height/2+self.position/2,DONE=>self.width*self.height,_=>0}}
 /// 📖️ Each boolean decision refills at most one byte. A macroblock has at most 25 blocks of 16 coefficients.
 pub(super) fn source_reads(&self)->u64{match self.phase{
  HEADER=>512,
  HEADER_PROBABILITIES=>HEADER_PROBABILITY_STEP as u64*9,
  HEADER_SKIP=>9,
  MACROBLOCK=>256,
  MACROBLOCK_DC|MACROBLOCK_BLOCK=>16*20,
  _=>0,
 }}
 pub fn copy_demand(&self)->usize{match self.phase{HEADER|MACROBLOCK|MACROBLOCK_RECONSTRUCT=>CHUNK*4,ALLOCATE=>size_of::<Vec<u8>>(),MACROBLOCK_DC|MACROBLOCK_BLOCK|FILTER=>384,_=>CHUNK*4}}
 pub fn capacity_demand(&self,image:&RasterImage)->usize{
  if self.phase!=ALLOCATE{return 0}
  let blocks=self.columns*self.rows;
  if self.luma.samples.capacity()==0{blocks*256}else if self.blue.samples.capacity()==0||self.red.samples.capacity()==0{blocks*64}else if self.above.capacity()==0{self.columns*CONTEXT}else if self.information.capacity()==0{blocks}else if image.pixels.capacity()==0{self.width*self.height*4}else{0}
 }
 /// 🧾️ Parses the frame tag and the compressed header within the declared byte range.
 fn header(&mut self,data:&(impl ByteReadSource+?Sized),at:usize,end:usize,max_pixels:usize)->Result<(),DecodeError>{
  let mut header=[0;10];
  if end.saturating_sub(at)<header.len()||data.read_bytes(at,&mut header)!=header.len(){return Err(TRUNCATED)}
  let tag=u32::from_le_bytes([header[0],header[1],header[2],0]);
  if tag&1!=0{return Err(INTERFRAME)}
  let partition=(tag>>5)as usize;
  if(tag>>1)&7>3||header[3..6]!=[0x9d,0x01,0x2a]{return Err(INVALID)}
  self.width=usize::from(u16::from_le_bytes([header[6],header[7]])&0x3fff);self.height=usize::from(u16::from_le_bytes([header[8],header[9]])&0x3fff);
  if self.width==0||self.height==0||partition==0{return Err(INVALID)}
  if self.width*self.height>max_pixels{return Err(DecodeError::Invalid("WebP pixel limit exceeded"))}
  self.columns=self.width.div_ceil(16);self.rows=self.height.div_ceil(16);
  let start=at+10;if start+partition>end{return Err(TRUNCATED)}
  let mut coder=Bool::new(data,start,start+partition);
  coder.literal(data,2);
  let mut quantizers=[0i32;4];let mut levels=[0i32;4];let mut absolute=false;
  self.segmented=coder.flag(data);
  if self.segmented{
   self.segment_map=coder.flag(data);
   if coder.flag(data){
    absolute=coder.flag(data);
    for value in &mut quantizers{*value=coder.optional(data,7);}
    for value in &mut levels{*value=coder.optional(data,6);}
   }
   if self.segment_map{for value in &mut self.segment_probabilities{*value=if coder.flag(data){coder.literal(data,8)as u8}else{255};}}
  }
  let simple=coder.flag(data);let level=coder.literal(data,6)as i32;let sharpness=coder.literal(data,3)as i32;
  let adjusted=coder.flag(data);let mut reference=[0i32;4];let mut mode=[0i32;4];
  if adjusted&&coder.flag(data){for value in reference.iter_mut().chain(&mut mode){if coder.flag(data){*value=coder.signed(data,6);}}}
  self.filter=if level==0{0}else if simple{1}else{2};
  self.part_count=1<<coder.literal(data,2);
  let mut sizes=start+partition;let mut payload=sizes+3*(self.part_count-1);
  if payload>end{return Err(TRUNCATED)}
  for index in 0..self.part_count{
   let length=if index+1<self.part_count{let mut length=[0;4];if data.read_bytes(sizes,&mut length[..3])!=3{return Err(TRUNCATED)}sizes+=3;u32::from_le_bytes(length) as usize}else{end-payload};
   if payload+length>end{return Err(TRUNCATED)}
   self.parts[index]=Bool::new(data,payload,payload+length);payload+=length;
  }
  let base=coder.literal(data,7)as i32;let deltas:[i32;5]=std::array::from_fn(|_|coder.optional(data,4));
  for segment in 0..4{
   let q=if!self.segmented{base}else if absolute{quantizers[segment]}else{base+quantizers[segment]};
   let index=|delta:i32,maximum:i32|(q+delta).clamp(0,maximum)as usize;
   self.matrices[segment]=[i32::from(DC[index(deltas[0],127)]),i32::from(AC[index(0,127)]),i32::from(DC[index(deltas[1],127)])*2,(i32::from(AC[index(deltas[2],127)])*101581>>16).max(8),i32::from(DC[index(deltas[3],117)]),i32::from(AC[index(deltas[4],127)])];
   let segment_level=if!self.segmented{level}else if absolute{levels[segment]}else{level+levels[segment]};
   for block in 0..2{
    let mut strength=segment_level;
    if adjusted{strength+=reference[0];if block==1{strength+=mode[0];}}
    let strength=strength.clamp(0,63);
    self.strengths[segment][block]=if strength==0{[0;3]}else{
     let mut interior=strength;if sharpness>0{interior>>=if sharpness>4{2}else{1};interior=interior.min(9-sharpness);}
     let interior=interior.max(1);
     [(2*strength+interior)as u8,interior as u8,if strength>=40{2}else if strength>=15{1}else{0}]
    };
   }
  }
  coder.flag(data);
  self.first=coder;self.position=0;self.phase=HEADER_PROBABILITIES;Ok(())
 }
 fn header_probabilities(&mut self,data:&(impl ByteReadSource+?Sized)){
  let end=(self.position+HEADER_PROBABILITY_STEP).min(self.probabilities.len());
  for index in self.position..end{self.probabilities[index]=if self.first.bit(data,COEFFICIENT_UPDATES[index]){self.first.literal(data,8)as u8}else{COEFFICIENT_DEFAULTS[index]};}
  self.position=end;
  if end==self.probabilities.len(){self.phase=HEADER_SKIP;}
 }
 fn header_skip(&mut self,data:&(impl ByteReadSource+?Sized)){
  self.skipping=self.first.flag(data);
  if self.skipping{self.skip_probability=self.first.literal(data,8)as u8;}
  self.position=0;self.phase=ALLOCATE;
 }
 fn allocate(&mut self,image:&mut RasterImage)->Result<(),DecodeError>{
  let blocks=self.columns*self.rows;
  self.luma.stride=self.columns*16;self.blue.stride=self.columns*8;self.red.stride=self.columns*8;
  if self.luma.samples.capacity()==0{return reserve(&mut self.luma.samples,blocks*256)}
  if self.blue.samples.capacity()==0{return reserve(&mut self.blue.samples,blocks*64)}
  if self.red.samples.capacity()==0{return reserve(&mut self.red.samples,blocks*64)}
  if self.above.capacity()==0{return reserve(&mut self.above,self.columns*CONTEXT)}
  if self.information.capacity()==0{return reserve(&mut self.information,blocks)}
  if image.pixels.capacity()==0{reserve(&mut image.pixels,self.width*self.height*4)?;image.width=self.width as u32;image.height=self.height as u32;}
  self.phase=FILL;Ok(())
 }
 fn fill(&mut self,image:&mut RasterImage){
  let blocks=self.columns*self.rows;
  if self.luma.samples.len()<blocks*256{fill_zero(&mut self.luma.samples,blocks*256,CHUNK*4);return}
  if self.blue.samples.len()<blocks*64{fill_zero(&mut self.blue.samples,blocks*64,CHUNK*4);return}
  if self.red.samples.len()<blocks*64{fill_zero(&mut self.red.samples,blocks*64,CHUNK*4);return}
  if self.above.len()<self.columns*CONTEXT{fill_zero(&mut self.above,self.columns*CONTEXT,CHUNK*4);return}
  if self.information.len()<blocks{fill_zero(&mut self.information,blocks,CHUNK*4);return}
  let total=self.width*self.height*4;
  if image.pixels.len()<total{let next=total.min(image.pixels.len()+CHUNK*4);image.pixels.resize(next,255);return}
  self.phase=MACROBLOCK;
 }
 /// 🔢️ Reads the tokens of one 4×4 block and returns the position past its last one.
 fn tokens(&mut self,data:&(impl ByteReadSource+?Sized),part:usize,kind:usize,context:usize,first:usize,quantizers:[i32;2],out:&mut[i16;16])->usize{
  let coder=&mut self.parts[part];let probabilities=&self.probabilities;
  let offset=|position:usize,context:usize|((kind*8+usize::from(BANDS[position]))*3+context)*11;
  let mut position=first;let mut p=offset(position,context);
  while position<16{
   if!coder.bit(data,probabilities[p]){return position}
   while!coder.bit(data,probabilities[p+1]){position+=1;if position==16{return 16}p=offset(position,0);}
   let(value,next)=if!coder.bit(data,probabilities[p+2]){(1,1)}else{
    let value=if!coder.bit(data,probabilities[p+3]){
     if!coder.bit(data,probabilities[p+4]){2}else{3+i32::from(coder.bit(data,probabilities[p+5]))}
    }else if!coder.bit(data,probabilities[p+6]){
     if!coder.bit(data,probabilities[p+7]){5+i32::from(coder.bit(data,159))}else{let high=i32::from(coder.bit(data,165));7+2*high+i32::from(coder.bit(data,145))}
    }else{
     let high=usize::from(coder.bit(data,probabilities[p+8]));let low=usize::from(coder.bit(data,probabilities[p+9+high]));let category=2*high+low;
     CATEGORIES[category].iter().fold(0,|value,probability|value*2+i32::from(coder.bit(data,*probability)))+3+(8<<category)
    };
    (value,2)
   };
   let value=if coder.flag(data){-value}else{value};
   out[usize::from(ZIGZAG[position])]=(value*quantizers[usize::from(position>0)])as i16;
   position+=1;p=offset(position,next);
  }
  16
 }
 fn macroblock(&mut self,data:&(impl ByteReadSource+?Sized))->Result<(),DecodeError>{
  let(column,row)=(self.position%self.columns,self.position/self.columns);let base=column*CONTEXT;
  if column==0{self.left=[0;CONTEXT];}
  let mut segment=0;
  if self.segment_map{
   let p=self.segment_probabilities;
   segment=if!self.first.bit(data,p[0]){usize::from(self.first.bit(data,p[1]))}else{2+usize::from(self.first.bit(data,p[2]))};
  }
  let skip=self.skipping&&self.first.bit(data,self.skip_probability);
  let split=!self.first.bit(data,145);
  let mut modes=[0u8;16];let mut luma_mode=0u8;
  if split{
   for y in 0..4{for x in 0..4{
    let p=(usize::from(self.above[base+x])*10+usize::from(self.left[y]))*9;
    let first=&mut self.first;let mut bit=|node:usize|first.bit(data,BLOCK_MODES[p+node]);
    let mode=if!bit(0){0}else if!bit(1){1}else if!bit(2){2}else if!bit(3){if!bit(4){3}else if!bit(5){4}else{5}}else if!bit(6){6}else if!bit(7){7}else if!bit(8){8}else{9};
    modes[y*4+x]=mode;self.above[base+x]=mode;self.left[y]=mode;
   }}
  }else{
   luma_mode=if self.first.bit(data,156){if self.first.bit(data,128){1}else{3}}else if self.first.bit(data,163){2}else{0};
   self.above[base..base+4].fill(luma_mode);self.left[..4].fill(luma_mode);
  }
  let chroma_mode=if!self.first.bit(data,142){0}else if!self.first.bit(data,114){2}else if self.first.bit(data,183){1}else{3};
  self.pending_segment=segment;self.pending_split=split;self.pending_modes=modes;self.pending_luma_mode=luma_mode;self.pending_chroma_mode=chroma_mode;self.pending_coded=false;self.pending_index=0;self.pending_dc=[0;16];
  if skip{
   self.above[base+4..base+12].fill(0);self.left[4..12].fill(0);
   if !split{self.above[base+12]=0;self.left[12]=0;}
   self.coefficients.fill(0);self.phase=MACROBLOCK_RECONSTRUCT;
  }else{self.phase=if split{MACROBLOCK_BLOCK}else{MACROBLOCK_DC};}
  Ok(())
 }
 fn macroblock_dc(&mut self,data:&(impl ByteReadSource+?Sized)){
  let(column,row)=(self.position%self.columns,self.position/self.columns);let part=row&(self.part_count-1);let matrix=self.matrices[self.pending_segment];let base=column*CONTEXT;
  let mut block=[0i16;16];let context=usize::from(self.above[base+12])+usize::from(self.left[12]);
  let count=self.tokens(data,part,1,context,0,[matrix[2],matrix[3]],&mut block);
  self.above[base+12]=u8::from(count>0);self.left[12]=u8::from(count>0);
  let mut middle=[0i32;16];
  for i in 0..4{
   let v=|n:usize|i32::from(block[n]);
   let(a0,a1,a2,a3)=(v(i)+v(12+i),v(4+i)+v(8+i),v(4+i)-v(8+i),v(i)-v(12+i));
   middle[i]=a0+a1;middle[8+i]=a0-a1;middle[4+i]=a3+a2;middle[12+i]=a3-a2;
  }
  for i in 0..4{
   let dc=middle[i*4]+3;let(a0,a1,a2,a3)=(dc+middle[i*4+3],middle[i*4+1]+middle[i*4+2],middle[i*4+1]-middle[i*4+2],dc-middle[i*4+3]);
   for(x,value)in[a0+a1,a3+a2,a0-a1,a3-a2].into_iter().enumerate(){self.pending_dc[i*4+x]=(value>>3)as i16;}
  }
  self.phase=MACROBLOCK_BLOCK;
 }
 fn macroblock_block(&mut self,data:&(impl ByteReadSource+?Sized)){
  let(column,row)=(self.position%self.columns,self.position/self.columns);let part=row&(self.part_count-1);let matrix=self.matrices[self.pending_segment];let base=column*CONTEXT;let index=self.pending_index;
  let first=usize::from(!self.pending_split);let kind=if self.pending_split{3}else{0};
  let(x,y,slot,kind,first,quantizers)=if index<16{(index%4,index/4,4,kind,first,[matrix[0],matrix[1]])}else{let i=index-16;(i%2,i/2%2,8+i/4*2,2,0,[matrix[4],matrix[5]])};
  let(column_flag,row_flag)=(base+slot+x,slot+y);let context=usize::from(self.above[column_flag])+usize::from(self.left[row_flag]);
  let mut block=[0i16;16];if index<16&&!self.pending_split{block[0]=self.pending_dc[index];}
  let count=self.tokens(data,part,kind,context,first,quantizers,&mut block);
  let coded=u8::from(count>first);self.above[column_flag]=coded;self.left[row_flag]=coded;
  self.pending_coded|=count>1||block[0]!=0;self.coefficients[index*16..index*16+16].copy_from_slice(&block);
  self.pending_index+=1;if self.pending_index==24{self.phase=MACROBLOCK_RECONSTRUCT;}
 }
 fn macroblock_reconstruct(&mut self)->Result<(),DecodeError>{
  let(column,row)=(self.position%self.columns,self.position/self.columns);let segment=self.pending_segment;let split=self.pending_split;let modes=self.pending_modes;let luma_mode=self.pending_luma_mode;let chroma_mode=self.pending_chroma_mode;let coded=self.pending_coded;
  if self.first.over>8||self.parts[row&(self.part_count-1)].over>8{return Err(TRUNCATED)}
  let(x0,y0)=(column*16,row*16);
  if split{
   let top_right:[u8;4]=std::array::from_fn(|i|if row==0{127}else{let line=(y0-1)*self.luma.stride;self.luma.samples[line+if column+1==self.columns{x0+15}else{x0+16+i}]});
   for n in 0..16{
    let(x,y)=(x0+n%4*4,y0+n/4*4);
    let top:[u8;8]=std::array::from_fn(|i|if y==0{127}else if n%4==3&&i>=4{top_right[i-4]}else{self.luma.samples[(y-1)*self.luma.stride+x+i]});
    self.luma.predict_sub(x,y,modes[n],top);
    self.luma.add_transform(x,y,&self.coefficients[n*16..]);
   }
  }else{
   self.luma.predict_block(x0,y0,16,luma_mode);
   for n in 0..16{self.luma.add_transform(x0+n%4*4,y0+n/4*4,&self.coefficients[n*16..]);}
  }
  for(channel,plane)in[&mut self.blue,&mut self.red].into_iter().enumerate(){
   plane.predict_block(column*8,row*8,8,chroma_mode);
   for n in 0..4{plane.add_transform(column*8+n%2*4,row*8+n/2*4,&self.coefficients[(16+channel*4+n)*16..]);}
  }
  self.information[self.position]=segment as u8|u8::from(split)<<2|u8::from(split||coded)<<3;
  self.position+=1;
  if self.position==self.columns*self.rows{self.position=0;self.phase=if self.filter==0{CONVERT}else{FILTER};}
  Ok(())
 }
 fn deblock(&mut self){
  let(column,row)=(self.position%self.columns,self.position/self.columns);
  let information=self.information[self.position];
  let[limit,interior,threshold]=self.strengths[usize::from(information&3)][usize::from((information>>2)&1)].map(i32::from);
  let inner=information&8!=0;let simple=self.filter==1;
  if limit>0{
   let(outer,middle)=if simple{(Edge::Simple,Edge::Simple)}else{(Edge::Macroblock,Edge::Inner)};
   let planes:[(&mut Plane,usize);3]=[(&mut self.luma,16),(&mut self.blue,8),(&mut self.red,8)];
   let mut planes=planes;
   let count=if simple{1}else{3};
   for vertical in[false,true]{
    let neighbour=if vertical{row>0}else{column>0};
    for stage in 0..2{
     for(plane,size)in planes.iter_mut().take(count){
      let size=*size;let stride=plane.stride;let origin=row*size*stride+column*size;
      let(across,along)=if vertical{(stride,1)}else{(1,stride)};
      if stage==0{if neighbour{plane.filter_edge(origin,across,along,size,limit+4,interior,threshold,outer);}}
      else if inner{for edge in(4..size).step_by(4){plane.filter_edge(origin+edge*across,across,along,size,limit,interior,threshold,middle);}}
     }
    }
   }
  }
  self.position+=1;
  if self.position==self.columns*self.rows{self.position=0;self.phase=CONVERT;}
 }
 fn chroma(&self,plane:&Plane,x:usize,y:usize)->i32{
  let(width,height)=(self.width.div_ceil(2),self.height.div_ceil(2));
  let pair=|at:usize,limit:usize|if at==0{(0,0)}else if at%2==1{let k=(at+1)/2;(k-1,k.min(limit-1))}else{(at/2,at/2-1)};
  let(near_column,far_column)=pair(x,width);let(near_row,far_row)=pair(y,height);
  let sample=|column:usize,row:usize|i32::from(plane.samples[row*plane.stride+column]);
  let near=sample(near_column,near_row);let vertical=sample(near_column,far_row);
  if x==0||self.width%2==0&&x+1==self.width{return(3*near+vertical+2)>>2}
  let horizontal=sample(far_column,near_row);let diagonal=sample(far_column,far_row);
  (((near+3*horizontal+3*vertical+diagonal+8)>>3)+near)>>1
 }
 fn convert(&mut self,image:&mut RasterImage){
  let total=self.width*self.height;let end=total.min(self.position+CHUNK);
  let high=|value:i32,factor:i32|(value*factor)>>8;let clip=|value:i32|(value>>6).clamp(0,255)as u8;
  for index in self.position..end{
   let(x,y)=(index%self.width,index/self.width);
   let luma=high(i32::from(self.luma.samples[y*self.luma.stride+x]),19077);
   let u=self.chroma(&self.blue,x,y);let v=self.chroma(&self.red,x,y);
   image.pixels[index*4..index*4+3].copy_from_slice(&[clip(luma+high(v,26149)-14234),clip(luma-high(u,6419)-high(v,13320)+8708),clip(luma+high(u,33050)-17685)]);
  }
  self.position=end;
  if end==total{self.phase=DONE;}
 }
 pub fn step(&mut self,data:&(impl ByteReadSource+?Sized),at:usize,end:usize,image:&mut RasterImage,max_pixels:usize)->Result<(),DecodeError>{
  match self.phase{
   HEADER=>self.header(data,at,end,max_pixels),
   HEADER_PROBABILITIES=>{self.header_probabilities(data);Ok(())}
   HEADER_SKIP=>{self.header_skip(data);Ok(())}
   ALLOCATE=>self.allocate(image),
   FILL=>{self.fill(image);Ok(())}
   MACROBLOCK=>self.macroblock(data),
   MACROBLOCK_DC=>{self.macroblock_dc(data);Ok(())}
   MACROBLOCK_BLOCK=>{self.macroblock_block(data);Ok(())}
   MACROBLOCK_RECONSTRUCT=>self.macroblock_reconstruct(),
   FILTER=>{self.deblock();Ok(())}
   CONVERT=>{self.convert(image);Ok(())}
   _=>Err(DecodeError::Incomplete),
  }
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
