//! 📏️ Streaming fixed-Huffman matching retains only the canonical window: one matcher measures and spells the ordinary codec.
use super::*;

/// 🔤️ One decision of the greedy matcher, in stream order.
pub(super) enum Token{Literal(u8),Match{length:u16,distance:u32}}

/// 🪟️ The canonical window and hash chains over caller-chosen storage.
struct Matcher<P,B>{head:P,previous:P,bytes:B,received:usize,position:usize,work:usize,misses:usize,skip:usize}
impl<P:AsRef<[u32]>+AsMut<[u32]>,B:AsRef<[u8]>+AsMut<[u8]>> Matcher<P,B>{
 fn new(head:P,previous:P,bytes:B)->Self{Self{head,previous,bytes,received:0,position:0,work:0,misses:0,skip:0}}
 fn at(&self,position:usize)->u8{let bytes=self.bytes.as_ref();bytes[position%bytes.len()]}
 fn push(&mut self,byte:u8,checkpoint:&mut impl FnMut()->Result<(),ValueError>,sink:&mut impl FnMut(Token))->Result<(),ValueError>{
  if self.received>=u32::MAX as usize{return Err(ValueError::new(ValueRefusalKind::WorkLimit,"Deflate measurement exceeds position width"))}
  let length=self.bytes.as_ref().len();self.bytes.as_mut()[self.received%length]=byte;self.received+=1;
  while self.received-self.position>=MAX_MATCH+2{self.consume(checkpoint,sink)?;}Ok(())
 }
 fn finish(&mut self,checkpoint:&mut impl FnMut()->Result<(),ValueError>,sink:&mut impl FnMut(Token))->Result<(),ValueError>{while self.position<self.received{self.consume(checkpoint,sink)?;}checkpoint()}
 fn tick(&mut self,checkpoint:&mut impl FnMut()->Result<(),ValueError>)->Result<(),ValueError>{self.work=self.work.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Deflate measurement work overflow"))?;if self.work%256==0{checkpoint()?;}Ok(())}
 fn consume(&mut self,checkpoint:&mut impl FnMut()->Result<(),ValueError>,sink:&mut impl FnMut(Token))->Result<(),ValueError>{
  let i=self.position;let available=self.received-i;let(mut best,mut distance)=(0,0);let skipping=self.skip>0;
  if !skipping&&available>=MIN_MATCH{let hash=hash3(self.at(i),self.at(i+1),self.at(i+2));let mut candidate=self.head.as_ref()[hash];let mut chain=0;
   while candidate!=u32::MAX&&chain<MAX_CHAIN{self.tick(checkpoint)?;let position=candidate as usize;if i-position>WINDOW_SIZE{break}let mut length=0;while length<available.min(MAX_MATCH){self.tick(checkpoint)?;if self.at(position+length)!=self.at(i+length){break}length+=1;}if length>best{best=length;distance=i-position;}if best>=NICE_MATCH{break}candidate=self.previous.as_ref()[position%WINDOW_SIZE];chain+=1;}
  }
  let consumed=if best>=MIN_MATCH{sink(Token::Match{length:best as u16,distance:distance as u32});best}else{sink(Token::Literal(self.at(i)));1};
  if best>=MIN_MATCH{self.misses=0;self.skip=0;}else if skipping{self.skip-=1;self.misses+=1;}else{self.misses+=1;self.skip=self.misses>>SKIP_SHIFT;}
  let end=i+consumed;let inserted=if skipping{i}else if consumed>MAX_INSERT{i+1}else{end};while self.position<end{let position=self.position;if position<inserted&&self.received-position>=MIN_MATCH{let hash=hash3(self.at(position),self.at(position+1),self.at(position+2));self.previous.as_mut()[position%WINDOW_SIZE]=self.head.as_ref()[hash];self.head.as_mut()[hash]=position as u32;}self.position+=1;self.tick(checkpoint)?;}Ok(())
 }
}

/// 🔢️ The fixed-Huffman bits one token spells.
fn token_bits(token:&Token)->usize{match *token{
 Token::Literal(byte)=>if byte<=143{8}else{9},
 Token::Match{length,distance}=>{let length=length_index_for(length);let symbol=257+length;(if symbol<=279{7}else{8})+usize::from(LENGTH_EXTRA[length])+5+usize::from(DIST_EXTRA[distance_index_for(distance)])}
}}

/// 🗜️ Counts the ordinary greedy codec without constructing raw or compressed output buffers.
pub struct DeflateMeasure{matcher:Matcher<[u32;HASH_SIZE],[u8;WINDOW_SIZE+512]>,bits:usize}
impl DeflateMeasure{
 /// 🌱️ Inline storage has the same empty chains and final fixed-block header as the producer.
 pub fn new()->Self{Self{matcher:Matcher::new([u32::MAX;HASH_SIZE],[u32::MAX;WINDOW_SIZE],[0;WINDOW_SIZE+512]),bits:3}}
 /// 🧼️ Starts another independently compressed segment with the same inline window.
 pub fn reset(&mut self){let matcher=&mut self.matcher;matcher.head.fill(u32::MAX);matcher.previous.fill(u32::MAX);matcher.received=0;matcher.position=0;matcher.work=0;matcher.misses=0;matcher.skip=0;self.bits=3;}
 /// 📥️ Consumes one borrowed byte, retaining at most 260 bytes of lookahead.
 pub fn push(&mut self,byte:u8,checkpoint:&mut impl FnMut()->Result<(),ValueError>)->Result<(),ValueError>{let bits=&mut self.bits;self.matcher.push(byte,checkpoint,&mut|token|*bits=bits.saturating_add(token_bits(&token)))}
 /// 🏁️ Finishes the same final end-of-block symbol and byte padding as ordinary Deflate.
 pub fn finish(&mut self,checkpoint:&mut impl FnMut()->Result<(),ValueError>)->Result<usize,ValueError>{let bits=&mut self.bits;self.matcher.finish(checkpoint,&mut|token|*bits=bits.saturating_add(token_bits(&token)))?;self.bits.checked_add(7).and_then(|bits|bits.checked_add(7)).map(|bits|bits/8).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Deflate measured byte count overflow"))}
}
impl Default for DeflateMeasure{fn default()->Self{Self::new()}}

/// 🌊️ Spells the same bytes as [`deflate`] from input pushed in any slices, holding only the window and the output.
pub struct DeflateStream{matcher:Matcher<Vec<u32>,Vec<u8>>,writer:BitWriter,codes:Vec<u16>,lengths:[u8;288],distance_codes:Vec<u16>,distances:[u8;30]}
impl DeflateStream{
 /// 🌱️ An empty stream with its block header written.
 pub fn new()->Self{
  let lengths=fixed_literal_length_lengths();let distances=fixed_distance_lengths();let mut writer=BitWriter::new();writer.write_bits(1,1);writer.write_bits(1,2);
  Self{matcher:Matcher::new(vec![u32::MAX;HASH_SIZE],vec![u32::MAX;WINDOW_SIZE],vec![0;WINDOW_SIZE+512]),codes:canonical_codes(&lengths),distance_codes:canonical_codes(&distances),writer,lengths,distances}
 }
 /// ➕️ Takes the next input bytes; the work is linear in their count.
 pub fn push(&mut self,input:&[u8])->Result<(),ValueError>{
  let Self{matcher,writer,codes,lengths,distance_codes,distances}=self;
  for &byte in input{matcher.push(byte,&mut||Ok(()),&mut|token|spell(writer,codes,lengths,distance_codes,distances,token))?;}Ok(())
 }
 /// 📏️ Output bytes spelled so far.
 pub fn output_len(&self)->usize{self.writer.bytes.len()}
 /// 🏁️ The complete raw Deflate stream.
 pub fn finish(mut self)->Result<Vec<u8>,ValueError>{
  let Self{matcher,writer,codes,lengths,distance_codes,distances}=&mut self;
  matcher.finish(&mut||Ok(()),&mut|token|spell(writer,codes,lengths,distance_codes,distances,token))?;
  self.writer.write_huffman_code(self.codes[256],self.lengths[256]);Ok(self.writer.finish())
 }
}
impl Default for DeflateStream{fn default()->Self{Self::new()}}

fn spell(writer:&mut BitWriter,codes:&[u16],lengths:&[u8],distance_codes:&[u16],distances:&[u8],token:Token){match token{
 Token::Literal(byte)=>writer.write_huffman_code(codes[usize::from(byte)],lengths[usize::from(byte)]),
 Token::Match{length,distance}=>{
  let index=length_index_for(length);writer.write_huffman_code(codes[257+index],lengths[257+index]);
  if LENGTH_EXTRA[index]>0{writer.write_bits(u32::from(length-LENGTH_BASE[index]),u32::from(LENGTH_EXTRA[index]));}
  let index=distance_index_for(distance);writer.write_huffman_code(distance_codes[index],distances[index]);
  if DIST_EXTRA[index]>0{writer.write_bits(distance-DIST_BASE[index],u32::from(DIST_EXTRA[index]));}
 }
}}
