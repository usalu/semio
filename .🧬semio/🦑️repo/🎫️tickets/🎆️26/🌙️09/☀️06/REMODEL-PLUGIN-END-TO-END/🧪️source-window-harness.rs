#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct OriginalWireSourceIdentity{address:usize,extent:usize,range_start:usize,authority:Option<(u64,u64)>}
trait RetainedWireByteSource{fn original_source_identity(&self)->OriginalWireSourceIdentity;fn byte_at(&self,index:usize)->Option<u8>;fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>;fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]>;}
struct Pages(Vec<u8>);impl RetainedWireByteSource for Pages{
 fn original_source_identity(&self)->OriginalWireSourceIdentity{OriginalWireSourceIdentity{address:self.0.as_ptr() as usize,extent:self.0.len(),range_start:0,authority:Some((7,9))}}
 fn byte_at(&self,index:usize)->Option<u8>{self.0.get(index).copied()}
 fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>{self.0.get(start..start.checked_add(length)?)}
 fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]>{let end=start.checked_add(maximum.min(3-start%3))?.min(self.0.len());if start>=end{return None}self.0.get(start..end)}
}
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/📦️document/🪟️window/🦀️.rs"] mod window;
fn main(){let args:Vec<usize>=std::env::args().skip(1).map(|x|x.parse().unwrap()).collect();let source=Pages((10..18).collect());let window=window::SourceWindow::new(&source,args[0]);assert_eq!(window.original_source_identity(),source.original_source_identity());assert!(window.contiguous(usize::MAX,1).is_none());assert!(window.contiguous_prefix(usize::MAX,1).is_none());let byte=window.byte_at(args[1]).map_or(-1,i32::from);let exact=window.contiguous(args[1],args[2]).map_or(-1,|x|x.len()as i32);let prefix=window.contiguous_prefix(args[1],args[2]).map_or(-1,|x|x.len()as i32);println!("{byte} {exact} {prefix}");}
