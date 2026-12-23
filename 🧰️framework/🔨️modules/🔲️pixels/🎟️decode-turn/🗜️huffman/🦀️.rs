//! 🗜️ Canonical prefix codes and the least-significant-bit-first cursor shared by DEFLATE and VP8L.
use crate::DecodeError;

/// 🔎️ Code lengths up to this many bits resolve with one table lookup.
pub const LOOKUP_BITS:u32=8;
/// 📏️ Entries one code occupies in the lookup arena.
pub const LOOKUP_LENGTH:usize=1<<LOOKUP_BITS;
const TRUNCATED:DecodeError=DecodeError::Invalid("The compressed data ends too early. | Die komprimierten Daten enden vorzeitig.");
const BROKEN:DecodeError=DecodeError::Invalid("The compressed data holds an invalid prefix code. | Die komprimierten Daten enthalten einen ungültigen Präfixcode.");

/// 🚰️ Reads least-significant-bit-first fields from a byte slice the caller keeps.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
pub struct BitCursor{pub at:usize,pub end:usize,bits:u64,count:u32}
impl BitCursor{
 pub fn new(at:usize,end:usize)->Self{Self{at,end,bits:0,count:0}}
 fn fill(&mut self,data:&[u8]){while self.count<=56&&self.at<self.end&&self.at<data.len(){self.bits|=u64::from(data[self.at])<<self.count;self.at+=1;self.count+=8;}}
 fn consume(&mut self,count:u32)->Result<(),DecodeError>{if count>self.count{return Err(TRUNCATED)}self.bits>>=count;self.count-=count;Ok(())}
 /// 🔢️ Reads `count` (at most 32) bits.
 pub fn read(&mut self,data:&[u8],count:u32)->Result<u32,DecodeError>{self.fill(data);let value=(self.bits&((1u64<<count)-1))as u32;self.consume(count)?;Ok(value)}
 /// ⏭️ Drops the bits left in the current byte.
 pub fn align(&mut self){let extra=self.count%8;self.bits>>=extra;self.count-=extra;}
}

/// 🌳️ One canonical code whose symbols and lookup table live in caller-owned arenas.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
pub struct Code{counts:[u16;16],symbols_at:u32,lookup_at:u32,single:u32}
impl Code{
 /// 🏗️ Builds the code of `lengths` into `symbols[symbols_at..symbols_at+lengths.len()]` and `lookup[lookup_at..lookup_at+LOOKUP_LENGTH]`.
 pub fn build(lengths:&[u8],symbols:&mut[u16],symbols_at:usize,lookup:&mut[u16],lookup_at:usize)->Result<Self,DecodeError>{
  let mut code=Self{counts:[0;16],symbols_at:symbols_at as u32,lookup_at:lookup_at as u32,single:0};let mut used=0;let mut last=0;
  for(symbol,&length)in lengths.iter().enumerate(){if length>15{return Err(BROKEN)}if length>0{code.counts[usize::from(length)]+=1;used+=1;last=symbol;}}
  lookup[lookup_at..lookup_at+LOOKUP_LENGTH].fill(0);
  if used==1{code.single=last as u32+1;return Ok(code)}
  let mut left=1i32;for length in 1..16{left=(left<<1)-i32::from(code.counts[length]);if left<0{return Err(BROKEN)}}
  let mut offsets=[0u16;16];let mut next=[0u32;16];let mut first=0u32;
  for length in 1..16{offsets[length]=offsets[length-1]+code.counts[length-1];first=(first+u32::from(code.counts[length-1]))<<1;next[length]=first;}
  for(symbol,&length)in lengths.iter().enumerate(){
   let length=usize::from(length);if length==0{continue}
   symbols[symbols_at+usize::from(offsets[length])]=symbol as u16;offsets[length]+=1;
   let value=next[length];next[length]+=1;
   if length as u32<=LOOKUP_BITS{let mut index=(value.reverse_bits()>>(32-length))as usize;while index<LOOKUP_LENGTH{lookup[lookup_at+index]=((symbol as u16)<<4)|length as u16;index+=1<<length;}}
  }
  Ok(code)
 }
 /// 🎯️ Reads the next symbol.
 pub fn decode(&self,cursor:&mut BitCursor,data:&[u8],symbols:&[u16],lookup:&[u16])->Result<u16,DecodeError>{
  if self.single!=0{return Ok((self.single-1)as u16)}
  cursor.fill(data);
  let entry=lookup[self.lookup_at as usize+(cursor.bits as usize&(LOOKUP_LENGTH-1))];
  if entry!=0{cursor.consume(u32::from(entry&15))?;return Ok(entry>>4)}
  let(mut value,mut first,mut index)=(0u32,0u32,0u32);
  for length in 1..16{
   value|=cursor.read(data,1)?;let count=u32::from(self.counts[length]);
   if value<first+count{return Ok(symbols[(self.symbols_at+index+value-first)as usize])}
   index+=count;first=(first+count)<<1;value<<=1;
  }
  Err(BROKEN)
 }
}
