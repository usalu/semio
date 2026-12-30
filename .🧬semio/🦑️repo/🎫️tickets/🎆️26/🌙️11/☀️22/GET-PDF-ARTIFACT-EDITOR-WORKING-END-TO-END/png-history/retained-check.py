"""🧪 Compare retained versus rebuilt history with independent zlib."""
from pathlib import Path
import subprocess,sys,zlib
root=Path.cwd();ticket=Path(__file__).parent;gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
path=root/'🧰️framework/🔨️modules/🔲️pixels/🗜️deflate/🦀️.rs'
source=path.read_text(encoding='utf-8').split('//#endregion Compress')[0]
source='\n'.join(line for line in source.splitlines() if not line.startswith('//!'))
source=source.replace('pub(super) const ZLIB_ENCODE_BLOCK','const ZLIB_ENCODE_BLOCK').replace('pub(super) struct ZlibEncodeCursor','struct ZlibEncodeCursor').replace('pub(super) fn ','fn ')
rebuild=(ticket/'history.rs').read_text(encoding='utf-8')
rebuild=rebuild.replace('cur: u8, nbits: u8, a: u32, b: u32, started: bool, finished: bool,','cur: u8, nbits: u8, a: u32, b: u32, started: bool, finished: bool, insertions:usize,')
rebuild=rebuild.replace('started: false, finished: false })','started: false, finished: false, insertions:0 })')
rebuild=rebuild.replace('let insert=|position:usize,head:', 'let writes=std::cell::Cell::new(0usize);\n            let insert=|position:usize,head:')
rebuild=rebuild.replace('if position+MIN_MATCH<=all.len(){let hash=', 'if position+MIN_MATCH<=all.len(){writes.set(writes.get()+1);let hash=')
rebuild=rebuild.replace('let(code,n)=LITERAL_CODES[256];writer.write_bits(code,n)?;', 'self.insertions+=writes.get();\n            let(code,n)=LITERAL_CODES[256];writer.write_bits(code,n)?;')
retained=(ticket/'retained.rs').read_text(encoding='utf-8')
main=r'''
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicUsize,Ordering};
struct FailAllocator;static FAIL:AtomicUsize=AtomicUsize::new(0);
fn fail()->bool{let n=FAIL.load(Ordering::SeqCst);if n==0{false}else{FAIL.fetch_sub(1,Ordering::SeqCst)==1}}
unsafe impl GlobalAlloc for FailAllocator {unsafe fn alloc(&self,l:Layout)->*mut u8 {if fail(){std::ptr::null_mut()}else{unsafe{System.alloc(l)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if fail(){std::ptr::null_mut()}else{unsafe{System.realloc(p,l,n)}}}}
#[global_allocator]static ALLOC:FailAllocator=FailAllocator;
fn run(name:&str,data:&[u8],dir:&str,block:usize){
 let mut old=HistoryCursor::new(data.len()).unwrap();let mut retained=RetainedCursor::new(data.len()).unwrap();let mut a=Vec::new();let mut b=Vec::new();
 if data.is_empty(){old.push(&[],true,&mut a).unwrap();retained.push(&[],true,&mut b).unwrap();}
 else {for (i,chunk) in data.chunks(block).enumerate(){let last=(i+1)*block>=data.len();let prior=retained.insertions;old.push(chunk,last,&mut a).unwrap();retained.push(chunk,last,&mut b).unwrap();assert!(retained.insertions-prior<=chunk.len()+2);}}
 assert!(retained.insertions<=data.len());assert_eq!(a,b,"rebuilt and retained encoded bytes differ: {name}");
 let snapshot=(retained.total,retained.next_insert,retained.cur,retained.nbits,retained.a,retained.b,retained.head.clone(),retained.prev.clone(),retained.tag.clone(),retained.bytes.clone(),b.clone());
 assert_eq!(retained.push(&[],true,&mut b),Err(HistoryError::Finished));
 assert_eq!((retained.total,retained.next_insert,retained.cur,retained.nbits,retained.a,retained.b,retained.head.clone(),retained.prev.clone(),retained.tag.clone(),retained.bytes.clone(),b.clone()),snapshot);
 for (suffix,bytes) in [("raw",data),("rebuild",a.as_slice()),("retain",b.as_slice())]{std::fs::write(format!("{dir}/{name}.{suffix}"),bytes).unwrap();}
 println!("{name}: rebuild-inserts={} retained-inserts={} rebuild-bytes={} retained-bytes={}",old.insertions,retained.insertions,a.len(),b.len());
}
fn main(){
 let dir=std::env::args().nth(1).unwrap();let mut seed=0x9e3779b9u32;let mut tile=Vec::new();for _ in 0..8192{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;tile.push(seed as u8);}
 let tiled:Vec<u8>=tile.iter().copied().cycle().take(262144).collect();let mut noise=Vec::new();for _ in 0..131073{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;noise.push(seed as u8);}
 let mut alias=Vec::new();for i in 0..160000{alias.push(if i%32768<6 {(i%251) as u8}else{((i%32768)*13%251) as u8});}
 run("tile",&tiled,&dir,4096);run("noise",&noise,&dir,4096);run("white",&vec![255;131072],&dir,4096);run("alias",&alias,&dir,4096);run("empty",&[],&dir,4096);
 for block in [1,2,3,257,4095,4096]{let size=if block<4{300}else{32771};run(&format!("frag{block}"),&tiled[..size],&dir,block);}
 let mut cursor=RetainedCursor::new(4).unwrap();let mut out=vec![42];let snapshot=(cursor.total,cursor.next_insert,cursor.a,cursor.b,cursor.head.clone(),cursor.prev.clone(),cursor.tag.clone(),cursor.bytes.clone(),out.clone());
 assert_eq!(cursor.push(&[1,2],true,&mut out),Err(HistoryError::Extent));assert_eq!(cursor.push(&vec![0;4097],false,&mut out),Err(HistoryError::Extent));
 FAIL.store(1,Ordering::SeqCst);let refused=cursor.push(&[1],false,&mut out);assert_eq!(refused,Err(HistoryError::Allocation));
 FAIL.store(2,Ordering::SeqCst);let refused=cursor.push(&[1],false,&mut out);assert_eq!(refused,Err(HistoryError::Allocation));
 assert_eq!((cursor.total,cursor.next_insert,cursor.a,cursor.b,cursor.head.clone(),cursor.prev.clone(),cursor.tag.clone(),cursor.bytes.clone(),out.clone()),snapshot);
 cursor.push(&[1,2],false,&mut out).unwrap();
 let resumed=(cursor.total,cursor.next_insert,cursor.cur,cursor.nbits,cursor.a,cursor.b,cursor.head.clone(),cursor.prev.clone(),cursor.tag.clone(),cursor.bytes.clone(),out.clone());
 FAIL.store(1,Ordering::SeqCst);assert_eq!(cursor.push(&[3],false,&mut out),Err(HistoryError::Allocation));
 assert_eq!(cursor.push(&[3,4,5],false,&mut out),Err(HistoryError::Extent));
 assert_eq!((cursor.total,cursor.next_insert,cursor.cur,cursor.nbits,cursor.a,cursor.b,cursor.head.clone(),cursor.prev.clone(),cursor.tag.clone(),cursor.bytes.clone(),out.clone()),resumed);
 cursor.push(&[3,4],true,&mut out).unwrap();
 let mut seam=RetainedCursor::new(4).unwrap();let mut bytes=Vec::new();
 seam.push(&[1,2],false,&mut bytes).unwrap();assert_eq!(seam.next_insert,0);
 seam.push(&[3],false,&mut bytes).unwrap();assert_eq!(seam.next_insert,1);
 seam.push(&[4],false,&mut bytes).unwrap();assert_eq!(seam.next_insert,2);
 seam.push(&[],true,&mut bytes).unwrap();
 let mut overflow=RetainedCursor::new(usize::MAX).unwrap();overflow.total=usize::MAX-1;let mut output=vec![7];
 assert_eq!(overflow.push(&[1,2],false,&mut output),Err(HistoryError::Extent));assert_eq!(output,vec![7]);
}
'''
names=['tile','noise','white','alias','empty','frag1','frag2','frag3','frag257','frag4095','frag4096']
src=gen/'png-retained-extract.rs';binary=gen/('png-retained-check.exe' if sys.platform=='win32' else 'png-retained-check');files=[gen/(name+'.'+s) for name in names for s in ['raw','rebuild','retain']]
try:
 src.write_text(source+'\n'+rebuild+'\n'+retained+'\n'+main,encoding='utf-8')
 subprocess.run(['rustup.exe' if sys.platform=='win32' else 'rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src),'-o',str(binary)],check=True)
 subprocess.run([str(binary),str(gen)],check=True)
 for name in names:
  raw=(gen/(name+'.raw')).read_bytes()
  for suffix in ['rebuild','retain']:
   data=(gen/(name+'.'+suffix)).read_bytes();decoder=zlib.decompressobj();decoded=decoder.decompress(data)+decoder.flush()
   assert decoded==raw and decoder.eof and not decoder.unused_data and not decoder.unconsumed_tail,(name,suffix)
   try:zlib.decompress(data[:-1]+bytes([data[-1]^1]))
   except zlib.error:pass
   else:raise AssertionError((name,suffix,'checksum'))
 print('Python zlib decoded all rebuilt and retained streams and rejected corrupt checksums')
finally:
 for f in [src,binary,*files]:f.unlink(missing_ok=True)
