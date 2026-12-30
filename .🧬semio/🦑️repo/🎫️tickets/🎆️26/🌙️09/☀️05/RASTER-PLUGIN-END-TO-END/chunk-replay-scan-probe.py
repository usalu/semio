"""🔎️ Extract chunk_one into a toy segment source to count its source scans."""
from pathlib import Path
source=Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📦️document/🦀️.rs").read_text()
start=source.index(" fn chunk_one<")
end=source.index("\n }\n}\nimpl RetainedValueDriver",start)+3
function=source[start:end]
assert "self.chunk_offset=0" in function and "segment_one(&mut self.chunk_segment,input,range" in function
prefix=r'''#![allow(dead_code)]
use std::cell::Cell;
mod semio_framework_replication_codec { pub const KIND_CHUNK:u8=1; }
#[derive(Clone,Copy)] struct Header {kind:u8,payload_offset:u64,stored_len:u64,raw_len:u64}
#[derive(Clone,Copy)] struct Entry {offset:u64,stored_len:u64,raw_len:u64,crc32:u32,blake3:[u8;32]}
enum Event {Begin(Header),RawByte{segment:Header,value:u8},Complete{segment:Header}}
enum Admission {Complete}
#[derive(Debug)] struct PackRefusal;
fn invalid(_: &'static str)->PackRefusal{PackRefusal} fn capacity()->PackRefusal{PackRefusal}
trait RetainedWireByteSource {fn byte_at(&self,i:usize)->Option<u8>;}
struct Input {bytes:Vec<u8>,reads:Cell<usize>}
impl RetainedWireByteSource for Input {fn byte_at(&self,i:usize)->Option<u8>{self.reads.set(self.reads.get()+1);self.bytes.get(i).copied()}}
struct Segment {done:bool}
impl Segment {fn preflight(&self)->Result<(),Admission>{if self.done{Err(Admission::Complete)}else{Ok(())}} fn replay(&mut self)->Result<(),PackRefusal>{self.done=false;Ok(())} fn verified_payload_crc32c(&self,_:Header)->Option<u32>{Some(7)}}
struct Catalog {entries:Vec<Entry>} impl Catalog {fn chunk(&self,id:u64)->Result<Entry,PackRefusal>{self.entries.get(id as usize).copied().ok_or(PackRefusal)}}
fn catalog_fault(_:PackRefusal)->PackRefusal{PackRefusal}
struct Hash; struct Digest([u8;32]); impl Hash {fn new()->Self{Self} fn update(&mut self,_:&[u8]){} fn finalize(&self)->Digest{Digest([0;32])}} impl Digest {fn as_bytes(&self)->&[u8;32]{&self.0}}
mod semio_framework_hash {pub(crate) use crate::Hash as Hasher;}
enum Token {Byte(u8)}
enum Chunks {None,Read{index:usize,end:usize,seen:u64,found:bool,verified:bool}}
struct RetainedDocumentDriver {chunks:Chunks,ids:Vec<u64>,catalog:Catalog,chunk_segment:Segment,chunk_offset:usize,chunk_complete:bool,chunk_hash:Hash,input_work:usize}
fn segment_one<S:RetainedWireByteSource+?Sized>(cursor:&mut Segment,input:&S,range:(usize,usize),offset:&mut usize,_:&mut bool,_:usize)->Result<Option<Event>,PackRefusal>{
 if *offset==range.1-range.0 {cursor.done=true;return Ok(None)}
 let at=*offset; let byte=input.byte_at(range.0+at).ok_or(PackRefusal)?; *offset+=1;
 let header=|payload_offset|Header{kind:1,payload_offset,stored_len:1,raw_len:1};
 Ok(match at {1=>Some(Event::Begin(header(2))),2=>Some(Event::RawByte{segment:header(2),value:byte}),3=>Some(Event::Complete{segment:header(2)}),6=>Some(Event::Begin(header(7))),7=>Some(Event::RawByte{segment:header(7),value:byte}),8=>Some(Event::Complete{segment:header(7)}),_=>None})
}
impl RetainedDocumentDriver {'''
suffix=r'''
}
fn main(){
 let input=Input{bytes:(0..16).collect(),reads:Cell::new(0)};
 let entries=[2,7].into_iter().map(|offset|Entry{offset,stored_len:1,raw_len:1,crc32:7,blake3:[0;32]}).collect();
 let mut driver=RetainedDocumentDriver{chunks:Chunks::Read{index:0,end:2,seen:0,found:false,verified:false},ids:vec![0,1],catalog:Catalog{entries},chunk_segment:Segment{done:false},chunk_offset:0,chunk_complete:false,chunk_hash:Hash::new(),input_work:0};
 let mut output=Vec::new();for _ in 0..100 {if matches!(driver.chunks,Chunks::None){break} if let Some(Token::Byte(value))=driver.chunk_one(&input,(0,16),0).unwrap(){output.push(value)}}
 assert!(matches!(driver.chunks,Chunks::None));assert_eq!(output,vec![2,7]);assert_eq!(input.reads.get(),32);assert_eq!(driver.input_work,32);println!("2 selected chunks, 16 source bytes: 32 reads; exact selected output {:?}",output);
}
'''
Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/chunk-replay-probe.rs").write_text(prefix+function+suffix)
