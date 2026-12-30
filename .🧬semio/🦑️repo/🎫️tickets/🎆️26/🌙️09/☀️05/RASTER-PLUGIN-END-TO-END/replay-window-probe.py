"""🧪️ Generate an exact replay-method harness with an independently modeled source."""
import json
from pathlib import Path
root=Path(__file__).resolve().parents[7]
base=root/"🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/📦️document"
source=(base/"🦀️.rs").read_text();start=source.index(" pub(super) fn replay_bytes<");end=source.index(" /// 🧵️ Consumes a byte payload run",start);method=source[start:end].replace("pub(super) fn replay_bytes", "fn replay_bytes", 1)
fixture=json.loads((base/"🪟️window/🧪️tests/🔣️.json").read_text())
window=base/"🪟️window/🦀️.rs"
module=('#[path="'+window.as_posix()+'"] mod source_window;') if window.exists() else ''
head=r'''extern crate self as semio_framework_replication_wire_core;
use std::cell::Cell;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OriginalWireSourceIdentity{pub address:usize,pub extent:usize,pub range_start:usize,pub authority:Option<(u64,u64)>}
pub trait RetainedWireByteSource{fn original_source_identity(&self)->OriginalWireSourceIdentity;fn byte_at(&self,index:usize)->Option<u8>;fn contiguous(&self,_:usize,_:usize)->Option<&[u8]>{None}fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]>{self.contiguous(start,maximum).filter(|v|!v.is_empty())}}
#[derive(Debug)]struct ValueError;#[derive(Debug)]struct PackRefusal;impl From<ValueError> for PackRefusal{fn from(_:ValueError)->Self{Self}}
#[derive(Debug,PartialEq,Eq)]enum Token{Byte(u8),End}
#[derive(Default)]struct RetainedAllocationEffect<'a>{steps:usize,marker:std::marker::PhantomData<&'a ()>}
struct Demand{capacity_bytes:usize}struct Driver{position:usize,stop:Option<usize>}impl Driver{fn normal_demands(&self)->Result<Demand,PackRefusal>{Ok(Demand{capacity_bytes:0})}fn one<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,range:(usize,usize),_:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Token>,PackRefusal>{effect.steps+=1;if self.stop==Some(self.position){self.stop=None;return Ok(Some(Token::End))}if self.position==range.1-range.0{return Ok(Some(Token::End))}let b=source.byte_at(range.0+self.position).ok_or(PackRefusal)?;self.position+=1;Ok(Some(Token::Byte(b)))}}
struct Owner{driver:Driver}impl Owner{fn driver_mut(&mut self)->Option<&mut Driver>{Some(&mut self.driver)}}enum RecordCursor{Document(Owner),Body}
'''
tail=r'''}
struct Source{bytes:Vec<u8>,page:usize,prefix:Cell<usize>,scalar:Cell<usize>,requested_end:Cell<usize>,contiguous:bool,extent:usize}
impl RetainedWireByteSource for Source{fn original_source_identity(&self)->OriginalWireSourceIdentity{OriginalWireSourceIdentity{address:self.bytes.as_ptr() as usize,extent:self.extent,range_start:0,authority:None}}fn byte_at(&self,index:usize)->Option<u8>{self.scalar.set(self.scalar.get()+1);self.bytes.get(index).copied()}fn contiguous_prefix(&self,start:usize,max:usize)->Option<&[u8]>{self.prefix.set(self.prefix.get()+1);self.requested_end.set(self.requested_end.get().max(start.saturating_add(max)));if !self.contiguous{return None}let end=((start/self.page+1)*self.page).min(self.bytes.len()).min(start.saturating_add(max));self.bytes.get(start..end).filter(|v|!v.is_empty())}}
fn make(contiguous:bool)->Source{Source{bytes:(0..16).collect(),page:4,prefix:Cell::new(0),scalar:Cell::new(0),requested_end:Cell::new(0),contiguous,extent:16}}
fn replay(source:&Source,range:(usize,usize),maximum:usize)->(Result<(usize,Option<Token>),PackRefusal>,Vec<u8>,usize){let mut cursor=RecordCursor::Document(Owner{driver:Driver{position:0,stop:None}});let mut effect=RetainedAllocationEffect::default();let mut out=Vec::new();let result=cursor.replay_bytes(source,range,maximum,&mut effect,&mut|v|{out.push(v);Ok(())});(result,out,effect.steps)}
#[test]fn page_window_avoids_scalar_lookups(){let source=make(true);let (result,out,steps)=replay(&source,(0,16),16);assert_eq!(result.unwrap(),(16,None));assert_eq!(out,(0..16).collect::<Vec<_>>());assert_eq!(steps,16);assert_eq!(source.scalar.get(),0);assert_eq!(source.prefix.get(),4);}
#[test]fn fallback_and_short_source_preserve_failure(){let source=make(false);let (result,out,steps)=replay(&source,(0,16),16);assert_eq!(result.unwrap(),(16,None));assert_eq!(out,(0..16).collect::<Vec<_>>());assert_eq!(steps,16);assert_eq!(source.scalar.get(),16);assert_eq!(source.prefix.get(),1);let mut short=make(true);short.bytes.truncate(10);let(result,out,_)=replay(&short,(0,16),16);assert!(result.is_err());assert_eq!(out,(0..10).collect::<Vec<_>>());}
'''
tail=tail.replace("#[test]fn ","fn ")
tail=tail.replace("bytes:(0..16).collect(),page:4", "bytes:vec!["+",".join(map(str,fixture["bytes"]))+"],page:"+str(fixture["pageSize"]))
tail=tail.replace("(0..16).collect::<Vec<_>>()", "vec!["+",".join(map(str,fixture["bytes"]))+"]")
tail+=r'''
struct Intermittent{inner:Source}
impl RetainedWireByteSource for Intermittent{fn original_source_identity(&self)->OriginalWireSourceIdentity{self.inner.original_source_identity()}fn byte_at(&self,index:usize)->Option<u8>{self.inner.byte_at(index)}fn contiguous_prefix(&self,index:usize,max:usize)->Option<&[u8]>{if self.inner.prefix.get()==0{self.inner.prefix.set(1);return None}self.inner.contiguous_prefix(index,max)}}
fn main(){page_window_avoids_scalar_lookups();fallback_and_short_source_preserve_failure();let intermittent=Intermittent{inner:make(true)};let window=source_window::SourceWindow::new(&intermittent,16);for i in 0..16{assert_eq!(window.byte_at(i),Some(i as u8));}assert_eq!(intermittent.inner.prefix.get(),1);assert_eq!(intermittent.inner.scalar.get(),16);let source=make(true);let (result,out,steps)=replay(&source,(3,13),10);assert_eq!(result.unwrap(),(10,None));assert_eq!(out,(3..13).collect::<Vec<_>>());assert_eq!(steps,10);assert!(source.requested_end.get()<=13);let source=make(true);let(result,out,steps)=replay(&source,(0,16),0);assert_eq!(result.unwrap(),(0,None));assert!(out.is_empty());assert_eq!(steps,0);assert_eq!(source.prefix.get(),0);assert_eq!(source.scalar.get(),0);let source=make(true);let mut cursor=RecordCursor::Document(Owner{driver:Driver{position:0,stop:Some(6)}});let mut effect=RetainedAllocationEffect::default();let mut out=Vec::new();let first=cursor.replay_bytes(&source,(0,16),16,&mut effect,&mut|v|{out.push(v);Ok(())}).unwrap();assert_eq!(first,(6,Some(Token::End)));let second=cursor.replay_bytes(&source,(0,16),10,&mut effect,&mut|v|{out.push(v);Ok(())}).unwrap();assert_eq!(second,(10,None));assert_eq!(out,(0..16).collect::<Vec<_>>());assert_eq!(effect.steps,17);println!("replay window cases passed");}
''' 
(Path(__file__).parent/"🗑️generated/replay-window.rs").write_text(head+module+"\nimpl RecordCursor {\n"+method+tail)
