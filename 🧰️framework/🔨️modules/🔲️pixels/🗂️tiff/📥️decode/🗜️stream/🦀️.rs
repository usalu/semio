//! 🗜️ One TIFF strip or tile as a resumable byte stream: uncompressed, PackBits, LZW or zlib DEFLATE.
use semio_framework_pixels_decode_turn::{DecodeError,huffman::{BitCursor,Code,LOOKUP_LENGTH}};

/// 📦️ Bytes one call produces at most.
pub const CHUNK:usize=512;
/// 🪟️ Bytes DEFLATE back references may reach.
pub const WINDOW:usize=32768;
const TRUNCATED:DecodeError=DecodeError::Invalid("The TIFF image data ends too early. | Die TIFF-Bilddaten enden vorzeitig.");
const BAD_LZW:DecodeError=DecodeError::Invalid("Invalid TIFF LZW data. | Ungültige TIFF-LZW-Daten.");
const BAD_DEFLATE:DecodeError=DecodeError::Invalid("Invalid TIFF Deflate data. | Ungültige TIFF-Deflate-Daten.");
const OLD_LZW:DecodeError=DecodeError::Unsupported("TIFF with the old LZW bit order is not supported. | TIFF mit der alten LZW-Bitreihenfolge wird nicht unterstützt.");
const LENGTH_BASE:[u16;29]=[3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
const LENGTH_EXTRA:[u8;29]=[0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
const DISTANCE_BASE:[u16;30]=[1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
const DISTANCE_EXTRA:[u8;30]=[0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];
const ORDER:[usize;19]=[16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];

/// 🧵️ The decompression state of the current segment; `window` stays empty unless the segment is DEFLATE.
#[derive(semio_framework_value::RetireOwned)]
pub struct Stream{
 compression:u16,at:usize,end:usize,run:usize,literal:bool,value:u8,
 bits:u32,bit_count:u32,width:u32,next:u16,previous:u16,first:u8,stack_len:usize,prefix:[u16;4096],suffix:[u8;4096],stack:[u8;4096],
 cursor:BitCursor,phase:u8,last_block:bool,distance:usize,produced:usize,codes:[Code;2],symbols:[u16;339],lookup:[u16;768],
 pub window:Vec<u8>,
}

impl Stream{
 pub fn new(compression:u16)->Self{Self{compression,at:0,end:0,run:0,literal:false,value:0,bits:0,bit_count:0,width:9,next:258,previous:u16::MAX,first:0,stack_len:0,prefix:[0;4096],suffix:[0;4096],stack:[0;4096],cursor:BitCursor::default(),phase:0,last_block:false,distance:0,produced:0,codes:[Code::default();2],symbols:[0;339],lookup:[0;768],window:Vec::new()}}
 /// 🏁️ Starts the segment stored in `data[at..end]`.
 pub fn begin(&mut self,data:&[u8],at:usize,end:usize)->Result<(),DecodeError>{
  self.at=at;self.end=end;self.run=0;self.bits=0;self.bit_count=0;self.width=9;self.next=258;self.previous=u16::MAX;self.stack_len=0;self.cursor=BitCursor::new(at,end);self.phase=0;self.last_block=false;self.produced=0;
  if self.compression==5&&end-at>1&&data[at]==0&&data[at+1]&1!=0{return Err(OLD_LZW)}
  Ok(())
 }
 /// 🚰️ Appends up to [`CHUNK`] bytes of the segment to `out`, never past `total`.
 pub fn pull(&mut self,data:&[u8],out:&mut Vec<u8>,total:usize)->Result<(),DecodeError>{
  let limit=total.min(out.len()+CHUNK);
  match self.compression{1=>self.stored(data,out,limit),32773=>self.pack_bits(data,out,limit),5=>self.lzw(data,out,limit),_=>self.deflate(data,out,limit)}
 }
 fn byte(&mut self,data:&[u8])->Result<u8,DecodeError>{if self.at>=self.end{return Err(TRUNCATED)}let value=data[self.at];self.at+=1;Ok(value)}
 fn stored(&mut self,data:&[u8],out:&mut Vec<u8>,limit:usize)->Result<(),DecodeError>{
  let count=(limit-out.len()).min(self.end-self.at);if count==0&&limit>out.len(){return Err(TRUNCATED)}
  out.extend_from_slice(&data[self.at..self.at+count]);self.at+=count;Ok(())
 }
 fn pack_bits(&mut self,data:&[u8],out:&mut Vec<u8>,limit:usize)->Result<(),DecodeError>{
  for _ in 0..CHUNK*2{
   if out.len()>=limit{break}
   if self.run>0{let value=if self.literal{self.byte(data)?}else{self.value};out.push(value);self.run-=1;continue}
   let header=self.byte(data)? as i8;
   if header>=0{self.run=header as usize+1;self.literal=true;}
   else if header!=-128{self.run=(1-i16::from(header))as usize;self.literal=false;self.value=self.byte(data)?;}
  }
  Ok(())
 }
 fn code(&mut self,data:&[u8])->Result<u16,DecodeError>{
  while self.bit_count<self.width{self.bits=(self.bits<<8)|u32::from(self.byte(data)?);self.bit_count+=8;}
  self.bit_count-=self.width;let code=(self.bits>>self.bit_count)&((1<<self.width)-1);self.bits&=(1<<self.bit_count)-1;Ok(code as u16)
 }
 fn lzw(&mut self,data:&[u8],out:&mut Vec<u8>,limit:usize)->Result<(),DecodeError>{
  for _ in 0..CHUNK*2{
   if out.len()>=limit{break}
   if self.stack_len>0{self.stack_len-=1;out.push(self.stack[self.stack_len]);continue}
   let code=self.code(data)?;
   if code==256{self.width=9;self.next=258;self.previous=u16::MAX;continue}
   if code==257{return Err(TRUNCATED)}
   if self.previous==u16::MAX{if code>255{return Err(BAD_LZW)}self.first=code as u8;self.stack[0]=self.first;self.stack_len=1;self.previous=code;continue}
   if code>self.next||code>=4096{return Err(BAD_LZW)}
   let mut walk=code;
   if code==self.next{self.stack[0]=self.first;self.stack_len=1;walk=self.previous;}
   while walk>257{if self.stack_len>=4095{return Err(BAD_LZW)}self.stack[self.stack_len]=self.suffix[usize::from(walk)];self.stack_len+=1;walk=self.prefix[usize::from(walk)];}
   if walk>255{return Err(BAD_LZW)}
   self.first=walk as u8;self.stack[self.stack_len]=self.first;self.stack_len+=1;
   if self.next<4096{self.prefix[usize::from(self.next)]=self.previous;self.suffix[usize::from(self.next)]=self.first;self.next+=1;if u32::from(self.next)==(1<<self.width)-1&&self.width<12{self.width+=1;}}
   self.previous=code;
  }
  Ok(())
 }
 fn emit(&mut self,out:&mut Vec<u8>,byte:u8){out.push(byte);self.window[self.produced%WINDOW]=byte;self.produced+=1;}
 fn tables(&mut self,literals:&[u8],distances:&[u8])->Result<(),DecodeError>{
  self.codes=[Code::build(literals,&mut self.symbols,0,&mut self.lookup,0)?,Code::build(distances,&mut self.symbols,288,&mut self.lookup,LOOKUP_LENGTH)?];Ok(())
 }
 fn block(&mut self,data:&[u8])->Result<(),DecodeError>{
  if self.last_block{return Err(TRUNCATED)}
  self.last_block=self.cursor.read(data,1)?==1;
  match self.cursor.read(data,2)?{
   0=>{self.cursor.align();let length=self.cursor.read(data,16)?;let check=self.cursor.read(data,16)?;if length!=check^0xffff{return Err(BAD_DEFLATE)}self.run=length as usize;self.phase=2;}
   1=>{let mut literals=[8u8;288];literals[144..256].fill(9);literals[256..280].fill(7);self.tables(&literals,&[5u8;30])?;self.phase=3;}
   2=>{
    let literal_count=self.cursor.read(data,5)? as usize+257;let distance_count=self.cursor.read(data,5)? as usize+1;let code_count=self.cursor.read(data,4)? as usize+4;
    if literal_count>286||distance_count>30{return Err(BAD_DEFLATE)}
    let mut order=[0u8;19];for index in 0..code_count{order[ORDER[index]]=self.cursor.read(data,3)? as u8;}
    let code=Code::build(&order,&mut self.symbols,320,&mut self.lookup,LOOKUP_LENGTH*2)?;
    let mut lengths=[0u8;316];let mut index=0;let total=literal_count+distance_count;
    while index<total{
     let symbol=code.decode(&mut self.cursor,data,&self.symbols,&self.lookup)?;
     let(value,repeat)=match symbol{0..=15=>(symbol as u8,1),16=>{if index==0{return Err(BAD_DEFLATE)}(lengths[index-1],3+self.cursor.read(data,2)?)},17=>(0,3+self.cursor.read(data,3)?),_=>(0,11+self.cursor.read(data,7)?)};
     for _ in 0..repeat{if index>=total{return Err(BAD_DEFLATE)}lengths[index]=value;index+=1;}
    }
    self.tables(&lengths[..literal_count],&lengths[literal_count..total])?;self.phase=3;
   }
   _=>return Err(BAD_DEFLATE),
  }
  Ok(())
 }
 fn deflate(&mut self,data:&[u8],out:&mut Vec<u8>,limit:usize)->Result<(),DecodeError>{
  for _ in 0..CHUNK*2{
   if out.len()>=limit{break}
   match self.phase{
    0=>{let method=self.cursor.read(data,8)?;let flags=self.cursor.read(data,8)?;if method&15!=8||(method*256+flags)%31!=0||flags&32!=0{return Err(BAD_DEFLATE)}self.phase=1;}
    1=>self.block(data)?,
    2=>if self.run==0{self.phase=1;}else{let byte=self.cursor.read(data,8)? as u8;self.run-=1;self.emit(out,byte);},
    3=>{
     let symbol=self.codes[0].decode(&mut self.cursor,data,&self.symbols,&self.lookup)?;
     if symbol<256{self.emit(out,symbol as u8);}
     else if symbol==256{self.phase=1;}
     else{
      let index=usize::from(symbol-257);if index>=29{return Err(BAD_DEFLATE)}
      self.run=usize::from(LENGTH_BASE[index])+self.cursor.read(data,u32::from(LENGTH_EXTRA[index]))? as usize;
      let code=usize::from(self.codes[1].decode(&mut self.cursor,data,&self.symbols,&self.lookup)?);if code>=30{return Err(BAD_DEFLATE)}
      self.distance=usize::from(DISTANCE_BASE[code])+self.cursor.read(data,u32::from(DISTANCE_EXTRA[code]))? as usize;
      if self.distance>self.produced||self.distance>WINDOW{return Err(BAD_DEFLATE)}
      self.phase=4;
     }
    }
    _=>{let byte=self.window[(self.produced-self.distance)%WINDOW];self.emit(out,byte);self.run-=1;if self.run==0{self.phase=3;}}
   }
  }
  Ok(())
 }
}
