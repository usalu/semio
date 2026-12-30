"""🧪 Compare compact and native-width cursors with two decoders."""
from pathlib import Path
import subprocess,sys,tempfile,zlib
root=Path.cwd();ticket=Path(__file__).parent;gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
path=root/'🧰️framework/🔨️modules/🔲️pixels/🗜️deflate/🦀️.rs'
source=path.read_text(encoding='utf-8');source='\n'.join(line for line in source.splitlines() if not line.startswith('//!'))
source=source.replace('pub(super) const ZLIB_ENCODE_BLOCK','const ZLIB_ENCODE_BLOCK').replace('pub(super) struct ZlibEncodeCursor','struct ZlibEncodeCursor').replace('pub(super) fn ','fn ')
history='#[derive(Debug,PartialEq,Eq)] enum HistoryError { Extent, Finished, Allocation }'
retained=(ticket/'retained.rs').read_text(encoding='utf-8');compact=(ticket/'compact.rs').read_text(encoding='utf-8')
bounded=len(sys.argv)>1
if bounded:
 if len(sys.argv)!=3 or sys.argv[1] not in ('--paced-match','--owned-frame') or not sys.argv[2].isdecimal() or not 1<=int(sys.argv[2])<=16384:
  raise SystemExit('usage: compact-check.py [--paced-match|--owned-frame <1..16384>]')
 budget=int(sys.argv[2])
 mode=sys.argv[1]
if bounded and mode=='--paced-match':
 gen=Path(tempfile.mkdtemp(prefix='png-match-',dir=gen))
 start=compact.index("                    let mut candidate=self.head[hash(position)]")
 stop=compact.index("\n                }\n                let length=if best_len",start)
 match_patch=(
  "                    let mut search=MatchSearch::new(position,end,self.head[hash(position)]);\n"
  f"                    (best_len,best_dist)=loop {{let (spent,answer)=search.advance({budget},&self.prev,&self.tag,get);\n"
  f"                        assert!((1..={budget}).contains(&spent));\n"
  "                        if let Some(answer)=answer {break answer;}\n"
  "                    };"
 )
 compact=(ticket/'match-search.rs').read_text(encoding='utf-8')+'\n'+compact[:start]+match_patch+compact[stop:]
 print(f'checking compact cursor with {budget}-unit match slices',flush=True)
main=r'''
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicUsize,Ordering};
struct FailAllocator;static FAIL:AtomicUsize=AtomicUsize::new(0);
fn fail()->bool{let n=FAIL.load(Ordering::SeqCst);if n==0{false}else{FAIL.fetch_sub(1,Ordering::SeqCst)==1}}
unsafe impl GlobalAlloc for FailAllocator {unsafe fn alloc(&self,l:Layout)->*mut u8 {if fail(){std::ptr::null_mut()}else{unsafe{System.alloc(l)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if fail(){std::ptr::null_mut()}else{unsafe{System.realloc(p,l,n)}}}}
#[global_allocator]static ALLOC:FailAllocator=FailAllocator;
fn run(name:&str,data:&[u8],dir:&str,block:usize){
 let mut old=RetainedCursor::new(data.len()).unwrap();let mut compact=CompactCursor::new(data.len()).unwrap();let mut a=Vec::new();let mut b=Vec::new();
 if data.is_empty(){old.push(&[],true,&mut a).unwrap();compact.push(&[],true,&mut b).unwrap();}
 else {for (i,chunk) in data.chunks(block).enumerate(){let last=(i+1)*block>=data.len();old.push(chunk,last,&mut a).unwrap();compact.push(chunk,last,&mut b).unwrap();}}
 assert_eq!(a,b,"compact bytes differ {name}");assert_eq!(zlib_decompress(&b).unwrap(),data);
 assert_eq!(compact.insertions,old.insertions);let snapshot=(compact.total,compact.next_insert,compact.cur,compact.nbits,compact.a,compact.b,compact.head.clone(),compact.prev.clone(),compact.tag.clone(),compact.bytes.clone(),b.clone());
 assert_eq!(compact.push(&[],true,&mut b),Err(HistoryError::Finished));assert_eq!((compact.total,compact.next_insert,compact.cur,compact.nbits,compact.a,compact.b,compact.head.clone(),compact.prev.clone(),compact.tag.clone(),compact.bytes.clone(),b.clone()),snapshot);
 for (suffix,bytes) in [("raw",data),("compact",b.as_slice())]{std::fs::write(format!("{dir}/{name}.{suffix}"),bytes).unwrap();}
}
fn main(){
 assert_eq!(std::mem::size_of::<CompactUndo>(),20);assert_eq!(std::mem::size_of::<Undo>(),5*std::mem::size_of::<usize>());
 let dir=std::env::args().nth(1).unwrap();let mut seed=0x9e3779b9u32;let mut tile=Vec::new();for _ in 0..8192{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;tile.push(seed as u8);}
 let tiled:Vec<u8>=tile.iter().copied().cycle().take(262144).collect();let mut noise=Vec::new();for _ in 0..131073{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;noise.push(seed as u8);}
 let alias:Vec<u8>=(0..160000).map(|i|if i%32768<6 {(i%251) as u8}else{((i%32768)*13%251) as u8}).collect();
 run("ctile",&tiled,&dir,4096);run("cnoise",&noise,&dir,4096);run("cwhite",&vec![255;131072],&dir,4096);run("calias",&alias,&dir,4096);run("cempty",&[],&dir,4096);
 for block in [1,2,3,257,4095,4096]{let size=if block<4{300}else{32771};run(&format!("cfrag{block}"),&tiled[..size],&dir,block);}
 let mut c=CompactCursor::new(4).unwrap();let mut output=vec![42];let snapshot=(c.total,c.next_insert,c.cur,c.nbits,c.a,c.b,c.head.clone(),c.prev.clone(),c.tag.clone(),c.bytes.clone(),output.clone());
 assert_eq!(c.push(&[1,2],true,&mut output),Err(HistoryError::Extent));assert_eq!(c.push(&vec![0;4097],false,&mut output),Err(HistoryError::Extent));
 FAIL.store(1,Ordering::SeqCst);assert_eq!(c.push(&[1],false,&mut output),Err(HistoryError::Allocation));
 FAIL.store(2,Ordering::SeqCst);assert_eq!(c.push(&[1],false,&mut output),Err(HistoryError::Allocation));
 assert_eq!((c.total,c.next_insert,c.cur,c.nbits,c.a,c.b,c.head.clone(),c.prev.clone(),c.tag.clone(),c.bytes.clone(),output.clone()),snapshot);
 c.push(&[1,2],false,&mut output).unwrap();let snapshot=(c.total,c.next_insert,c.cur,c.nbits,c.a,c.b,c.head.clone(),c.prev.clone(),c.tag.clone(),c.bytes.clone(),output.clone());
 FAIL.store(1,Ordering::SeqCst);assert_eq!(c.push(&[3],false,&mut output),Err(HistoryError::Allocation));assert_eq!((c.total,c.next_insert,c.cur,c.nbits,c.a,c.b,c.head.clone(),c.prev.clone(),c.tag.clone(),c.bytes.clone(),output.clone()),snapshot);c.push(&[3,4],true,&mut output).unwrap();
 if let Ok(too_large)=usize::try_from(u64::from(u32::MAX)+1){assert!(matches!(CompactCursor::new(too_large),Err(HistoryError::Extent)));}
 let end=u32::MAX as usize;let base=end-6;let mut c=CompactCursor::new(end).unwrap();let mut old=RetainedCursor::new(end).unwrap();c.total=base;c.next_insert=base;old.total=base;old.next_insert=base;
 let mut a=Vec::new();let mut b=Vec::new();for(data,last)in [(&[1,2][..],false),(&[3,1,2,3][..],true)]{old.push(data,last,&mut a).unwrap();c.push(data,last,&mut b).unwrap();}
 assert_eq!(a,b);assert_eq!(c.total,end);assert_eq!(c.next_insert,end-2);assert_eq!(zlib_decompress(&b).unwrap(),vec![1,2,3,1,2,3]);
 assert!(c.tag.iter().filter(|&&v|v!=u32::MAX).all(|&v|v<=u32::MAX-3));
 std::fs::write(format!("{dir}/cnear.raw"),[1,2,3,1,2,3]).unwrap();std::fs::write(format!("{dir}/cnear.compact"),&b).unwrap();
 println!("compact/native-width streams identical; both allocation refusals and near-u32::MAX checked");
}
'''
if bounded and mode=='--owned-frame':
 frame=(ticket/'sliced-frame.rs').read_text(encoding='utf-8')
 adapter=(ticket/'sliced-frame-test.rs').read_text(encoding='utf-8').replace('SLICE_BUDGET',str(budget))
 compact=(ticket/'match-search.rs').read_text(encoding='utf-8')+'\n'+compact+'\n'+frame+'\n'+adapter
 main=main.replace('assert_eq!(a,b,"compact bytes differ {name}");','assert_eq!(a,b,"compact bytes differ {name}");check_sliced_frame(data,block,&b);').replace('fn main(){','fn main(){check_sliced_controls();').replace('assert_eq!(a,b);assert_eq!(c.total,end);','assert_eq!(a,b);check_sliced_near(&b);assert_eq!(c.total,end);')
 gen=Path(tempfile.mkdtemp(prefix='png-frame-',dir=gen))
 print(f'checking owned compact frame with {budget}-unit advances',flush=True)
names=['ctile','cnoise','cwhite','calias','cempty','cfrag1','cfrag2','cfrag3','cfrag257','cfrag4095','cfrag4096','cnear']
src=gen/'png-compact-extract.rs';binary=gen/('png-compact-check.exe' if sys.platform=='win32' else 'png-compact-check');files=[gen/(name+'.'+s) for name in names for s in ['raw','compact']]
try:
 src.write_text(source+'\n'+history+'\n'+retained+'\n'+compact+'\n'+main,encoding='utf-8')
 subprocess.run(['rustup.exe' if sys.platform=='win32' else 'rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src),'-o',str(binary)],check=True)
 subprocess.run([str(binary),str(gen)],check=True)
 for name in names:
  raw=(gen/(name+'.raw')).read_bytes();data=(gen/(name+'.compact')).read_bytes();decoder=zlib.decompressobj();decoded=decoder.decompress(data)+decoder.flush()
  assert decoded==raw and decoder.eof and not decoder.unused_data and not decoder.unconsumed_tail,name
 print(len(names),'compact streams passed independent Python zlib and product decoder')
finally:
 for f in [src,binary,*files]:f.unlink(missing_ok=True)
 if bounded:gen.rmdir()
