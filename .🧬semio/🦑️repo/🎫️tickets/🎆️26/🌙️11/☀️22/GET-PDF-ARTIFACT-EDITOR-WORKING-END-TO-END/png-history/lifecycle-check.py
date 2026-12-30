"""🧪 Extract concrete grants and compact DEFLATE into an instrumented lifecycle witness."""
from pathlib import Path
import subprocess,sys,zlib
root=Path.cwd();ticket=Path(__file__).parent;gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
path=root/'🧰️framework/🔨️modules/🔲️pixels/🗜️deflate/🦀️.rs'
source=path.read_text(encoding='utf-8');source='\n'.join(line for line in source.splitlines() if not line.startswith('//!'))
source=source.replace('pub(super) const ZLIB_ENCODE_BLOCK','const ZLIB_ENCODE_BLOCK').replace('pub(super) struct ZlibEncodeCursor','struct ZlibEncodeCursor').replace('pub(super) fn ','fn ')
physical=(root/'🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs').read_text(encoding='utf-8')
def extract(start,end):
 a=physical.index(start);return physical[a:physical.index(end,a)]
grant='#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]\n'+extract('pub struct RetainedCloneGrant {','\nimpl RetainedCloneGrant')
demand='#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]\n'+extract('pub struct RetirementDemand {','\n/// 🎬️')
admit=extract('pub fn retained_clone_grant_admits(','\n/// 📫️')
compact=(ticket/'compact.rs').read_text(encoding='utf-8');frame=(ticket/'lifecycle.rs').read_text(encoding='utf-8')
main=r'''
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Measuring;static TRACK:AtomicBool=AtomicBool::new(false);static GOT:AtomicUsize=AtomicUsize::new(0);static RELEASED:AtomicUsize=AtomicUsize::new(0);static FAIL:AtomicUsize=AtomicUsize::new(0);
fn fail()->bool{let n=FAIL.load(Ordering::SeqCst);if n==0{false}else{FAIL.fetch_sub(1,Ordering::SeqCst)==1}}
unsafe impl GlobalAlloc for Measuring{
 unsafe fn alloc(&self,l:Layout)->*mut u8{if fail(){return std::ptr::null_mut()}let p=unsafe{System.alloc(l)};if !p.is_null()&&TRACK.load(Ordering::SeqCst){GOT.fetch_add(l.size(),Ordering::SeqCst);}p}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){if TRACK.load(Ordering::SeqCst){RELEASED.fetch_add(l.size(),Ordering::SeqCst);}unsafe{System.dealloc(p,l)}}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if fail(){return std::ptr::null_mut()}let q=unsafe{System.realloc(p,l,n)};if !q.is_null()&&TRACK.load(Ordering::SeqCst){GOT.fetch_add(n,Ordering::SeqCst);RELEASED.fetch_add(l.size(),Ordering::SeqCst);}q}
}
#[global_allocator]static ALLOC:Measuring=Measuring;
fn begin(){GOT.store(0,Ordering::SeqCst);RELEASED.store(0,Ordering::SeqCst);TRACK.store(true,Ordering::SeqCst)}
fn end()->(usize,usize){TRACK.store(false,Ordering::SeqCst);(GOT.load(Ordering::SeqCst),RELEASED.load(Ordering::SeqCst))}
fn allow(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn main(){
 let dir=std::env::args().nth(1).unwrap();let input:Vec<u8>=(0..33).map(|i|if i==0{0}else{((i-1)%7)as u8}).collect();let source=input.as_ptr();let mut donor=Some(input);
 let birth=Frame::birth_demand(33);let mut cap=allow(birth);cap.maximum_capacity_bytes-=1;let mut copy=allow(birth);copy.maximum_copy_bytes-=1;let mut depth=allow(birth);depth.maximum_depth=0;let mut item=allow(birth);item.maximum_items=0;
 for short in [cap,copy,depth,item]{begin();assert!(Frame::admit(&mut donor,short).unwrap().is_none());let denied=end();assert_eq!(denied,(0,0));assert_eq!(donor.as_ref().unwrap().as_ptr(),source);}
 begin();FAIL.store(2,Ordering::SeqCst);assert!(matches!(Frame::admit(&mut donor,allow(birth)),Err(HistoryError::Allocation)));let failed=end();assert_eq!(failed,(32768,32768));assert_eq!(donor.as_ref().unwrap().as_ptr(),source);
 begin();let mut frame=Frame::admit(&mut donor,allow(birth)).unwrap().unwrap();let admitted=end();assert!(donor.is_none());assert_eq!(frame.image.as_ref().unwrap().as_ptr(),source);assert_eq!(admitted,(birth.capacity_bytes,0));
 let step=frame.step_demand();let mut cap=allow(step);cap.maximum_capacity_bytes-=1;let mut copy=allow(step);copy.maximum_copy_bytes-=1;let mut depth=allow(step);depth.maximum_depth=0;let mut item=allow(step);item.maximum_items=0;
 for denied_grant in [cap,copy,depth,item]{begin();assert!(!frame.step(denied_grant,u64::MAX).unwrap());let denial=end();assert_eq!(denial,(0,0));assert_eq!(frame.cursor.as_ref().unwrap().total,0);assert!(frame.output.as_ref().unwrap().is_empty());}
 assert!(!frame.step(allow(step),0).unwrap());
 begin();assert!(frame.step(allow(step),SIMULATED_WORK).unwrap());let applied=end();assert_eq!(applied,(step.capacity_bytes,step.capacity_bytes));assert!(frame.done);
 let insertions=frame.cursor.as_ref().unwrap().insertions;let logical_index=insertions*(std::mem::size_of::<CompactUndo>()+3*std::mem::size_of::<u32>());let output_len=frame.output.as_ref().unwrap().len();assert!(step.copy_bytes>=logical_index+33+output_len);
 let mut batch=Vec::new();batch.try_reserve_exact(46).unwrap();begin();write_zlib(frame.image.as_ref().unwrap(),&mut batch).unwrap();let batch_alloc=end();assert_eq!(batch_alloc,(0,0));
 assert_eq!(zlib_decompress(&batch).unwrap(),*frame.image.as_ref().unwrap());assert_eq!(zlib_decompress(frame.output.as_ref().unwrap()).unwrap(),*frame.image.as_ref().unwrap());
 std::fs::write(format!("{dir}/lifecycle.raw"),frame.image.as_ref().unwrap()).unwrap();std::fs::write(format!("{dir}/lifecycle.compact"),frame.output.as_ref().unwrap()).unwrap();std::fs::write(format!("{dir}/lifecycle.batch"),&batch).unwrap();
 frame.cancel();assert!(!frame.step(allow(step),u64::MAX).unwrap());let mut releases=Vec::new();
 while let Some(demand)=frame.release_demand(){let mut denied=allow(demand);denied.maximum_release_bytes-=1;begin();assert_eq!(frame.release(denied),0);assert_eq!(end(),(0,0));begin();let actual=frame.release(allow(demand));let observed=end();assert_eq!(actual,demand.release_bytes);assert_eq!(observed,(0,actual));releases.push(actual);}
 assert!(frame.terminal());assert_eq!(releases.len(),6);
 let mut donor=Some(vec![3u8;33]);let mut cancelled=Frame::admit(&mut donor,allow(birth)).unwrap().unwrap();cancelled.cancel();assert!(!cancelled.step(allow(step),u64::MAX).unwrap());assert_eq!(cancelled.cursor.as_ref().unwrap().total,0);assert!(cancelled.output.as_ref().unwrap().is_empty());while let Some(demand)=cancelled.release_demand(){assert_eq!(cancelled.release(allow(demand)),demand.release_bytes);}assert!(cancelled.terminal());
 println!("birth_capacity={} birth_initialized={} step_scratch={} step_copy_quote={} index_record_writes={} compressed={} batch_step_heap={} batch_stack_tables={} releases={:?}",birth.capacity_bytes,birth.copy_bytes,applied.0,step.copy_bytes,logical_index,output_len,batch_alloc.0,2*WINDOW*std::mem::size_of::<i32>(),releases);
}
'''
src=gen/'png-lifecycle-extract.rs';binary=gen/('png-lifecycle.exe' if sys.platform=='win32' else 'png-lifecycle');files=[gen/('lifecycle.'+s) for s in ['raw','compact','batch']]
try:
 src.write_text(source+'\n'+grant+'\n'+demand+'\n'+admit+'\n#[derive(Debug,PartialEq,Eq)] enum HistoryError{Extent,Finished,Allocation}\n'+compact+'\n'+frame.replace('//! 🧪 Test-only lifecycle gate; not an Original Source authorization or a production quote.\n','')+'\n'+main,encoding='utf-8')
 subprocess.run(['rustup.exe' if sys.platform=='win32' else 'rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src),'-o',str(binary)],check=True)
 subprocess.run([str(binary),str(gen)],check=True)
 raw=files[0].read_bytes()
 for file in files[1:]:
  decoder=zlib.decompressobj();decoded=decoder.decompress(file.read_bytes())+decoder.flush();assert decoded==raw and decoder.eof and not decoder.unused_data
 print('Python zlib independently decoded both frame and batch output')
finally:
 for f in [src,binary,*files]:f.unlink(missing_ok=True)
