//! 🧪️ The borrowed window preserves source bytes, gaps and identity across page boundaries.
use super::*;
use std::cell::Cell;
use serde_json::Value;
struct Source {bytes:Vec<u8>,page:usize,prefix:Cell<usize>,scalar:Cell<usize>,contiguous:bool}
impl RetainedWireByteSource for Source {
 fn original_source_identity(&self)->OriginalWireSourceIdentity {OriginalWireSourceIdentity{address:self.bytes.as_ptr() as usize,extent:self.bytes.len(),range_start:0,authority:None}}
 fn byte_at(&self,index:usize)->Option<u8> {self.scalar.set(self.scalar.get()+1);self.bytes.get(index).copied()}
 fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]> {self.prefix.set(self.prefix.get()+1);if !self.contiguous{return None}let end=((start/self.page+1)*self.page).min(self.bytes.len()).min(start.saturating_add(maximum));self.bytes.get(start..end).filter(|bytes|!bytes.is_empty())}
}
#[test]
fn window_matches_the_neutral_fixture_and_falls_back() {
 let f:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let bytes:Vec<u8>=f["bytes"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();let indices:Vec<usize>=f["sequential"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect();let expected:Vec<Option<u8>>=f["expected"].as_array().unwrap().iter().map(|v|v.as_u64().map(|n|n as u8)).collect();
 for contiguous in [true,false] {let source=Source{bytes:bytes.clone(),page:f["pageSize"].as_u64().unwrap() as usize,prefix:Cell::new(0),scalar:Cell::new(0),contiguous};let window=SourceWindow::new(&source,source.bytes.len());assert_eq!(window.original_source_identity(),source.original_source_identity());let actual:Vec<_>=indices.iter().map(|&i|window.byte_at(i)).collect();assert_eq!(actual,expected);if contiguous{assert_eq!(source.prefix.get(),f["pagedPrefixCalls"].as_u64().unwrap() as usize);assert_eq!(source.scalar.get(),f["pagedByteCalls"].as_u64().unwrap() as usize);}else{assert_eq!(source.scalar.get(),indices.len());assert_eq!(source.prefix.get(),f["scalarPrefixCalls"].as_u64().unwrap() as usize);}for &i in &[15,0,7,4,16] {assert_eq!(window.byte_at(i),bytes.get(i).copied());}}
}
