//! 🧭️ One-byte-at-a-time TIFF IFD0 orientation inspection.
use super::Orientation;

#[derive(Default)]
pub(super) struct ExifScan {bytes:[u8;10],index:usize,directory:usize,entries:usize,entry:usize,little:bool,phase:u8,orientation:Orientation}
impl ExifScan {
 pub(super) fn orientation(&self)->Orientation {self.orientation}
 fn short(&self,at:usize)->u16 {let b=[self.bytes[at],self.bytes[at+1]];if self.little {u16::from_le_bytes(b)}else{u16::from_be_bytes(b)}}
 fn long(&self,at:usize)->u32 {let b=[self.bytes[at],self.bytes[at+1],self.bytes[at+2],self.bytes[at+3]];if self.little {u32::from_le_bytes(b)}else{u32::from_be_bytes(b)}}
 /// ⏭️ Reads at most one source byte and returns completion plus bytes read.
 pub(super) fn step(&mut self,block:&[u8])->(bool,usize) {
  if self.phase==3 {return (true,0);}
  let offset=match self.phase {0=>Some(self.index),1=>self.directory.checked_add(self.index),2=>self.entry.checked_mul(12).and_then(|n|self.directory.checked_add(2)?.checked_add(n)?.checked_add(self.index)),_=>None};
  let Some(byte)=offset.and_then(|at|block.get(at)).copied() else {self.phase=3;return (true,0)};
  self.bytes[self.index]=byte;self.index+=1;
  match self.phase {
   0 if self.index==8=>{
    self.little=match self.bytes[..4] {[73,73,42,0]=>true,[77,77,0,42]=>false,_=>{self.phase=3;return (true,1)}};
    self.directory=self.long(4) as usize;self.index=0;self.phase=1;
   },
   1 if self.index==2=>{self.entries=usize::from(self.short(0));self.index=0;self.phase=if self.entries==0 {3}else{2};},
   2 if self.index==10=>{
    if self.short(0)==0x0112&&self.short(2)==3&&self.long(4)==1 {if let Some(value)=Orientation::from_exif(self.short(8).min(255)) {self.orientation=value;self.phase=3;return (true,1)}}
    self.entry+=1;self.index=0;if self.entry==self.entries {self.phase=3;}
   },
   _=>{},
  }
  (self.phase==3,1)
 }
}
#[cfg(test)] #[path="🧪️tests/🦀️.rs"] mod tests;
