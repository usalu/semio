"""🧪 Compile extracted mounted primitives and compare zlib output independently."""
from pathlib import Path
import subprocess, sys, zlib
root=Path.cwd();ticket=Path(__file__).parent;gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
path=root/'🧰️framework/🔨️modules/🔲️pixels/🗜️deflate/🦀️.rs'
source=path.read_text(encoding='utf-8').split('//#endregion Compress')[0]
source='\n'.join(line for line in source.splitlines() if not line.startswith('//!'))
source=source.replace('pub(super) const ZLIB_ENCODE_BLOCK','const ZLIB_ENCODE_BLOCK').replace('pub(super) struct ZlibEncodeCursor','struct ZlibEncodeCursor').replace('pub(super) fn ','fn ')
candidate=(ticket/'history.rs').read_text(encoding='utf-8')
main=r'''
fn run(name:&str,data:&[u8],dir:&str,block:usize){
 let mut old=ZlibEncodeCursor::new();let mut before=Vec::new();
 let mut new=HistoryCursor::new(data.len()).unwrap();let mut after=Vec::new();
 if data.is_empty(){old.push(&[],true,&mut before).unwrap();new.push(&[],true,&mut after).unwrap();}
 else {for (i,chunk) in data.chunks(block).enumerate(){let last=(i+1)*block>=data.len();old.push(chunk,last,&mut before).unwrap();new.push(chunk,last,&mut after).unwrap();}}
 let snapshot=(new.total,new.cur,new.nbits,new.a,new.b,new.history.clone(),after.clone());
 assert_eq!(new.push(&[],true,&mut after),Err(HistoryError::Finished));
 assert_eq!((new.total,new.cur,new.nbits,new.a,new.b,new.history.clone(),after.clone()),snapshot);
 for (suffix,bytes) in [("raw",data),("old",before.as_slice()),("new",after.as_slice())]{std::fs::write(format!("{dir}/{name}.{suffix}"),bytes).unwrap();}
}
fn main(){
 let dir=std::env::args().nth(1).unwrap();
 let mut seed=0x9e3779b9u32;let mut tile=Vec::new();for _ in 0..8192{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;tile.push(seed as u8);}
 let tiled:Vec<u8>=tile.iter().copied().cycle().take(262144).collect();
 let mut noise=Vec::new();for _ in 0..131073{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;noise.push(seed as u8);}
 run("tile",&tiled,&dir,4096);run("noise",&noise,&dir,4096);run("empty",&[],&dir,4096);run("tail",&tiled[..32769],&dir,4096);run("white",&vec![255;131072],&dir,4096);
 for block in [1,2,3,257] {run(&format!("frag{block}"),&tiled[..300],&dir,block);}
 let mut cursor=HistoryCursor::new(4).unwrap();let mut out=vec![42];let snapshot=(cursor.total,cursor.a,cursor.b,cursor.history.clone(),out.clone());
 assert_eq!(cursor.push(&[1,2],true,&mut out),Err(HistoryError::Extent));
 assert_eq!(cursor.push(&vec![0;4097],false,&mut out),Err(HistoryError::Extent));
 assert_eq!((cursor.total,cursor.a,cursor.b,cursor.history.clone(),out.clone()),snapshot);
 cursor.push(&[1,2],false,&mut out).unwrap();let snapshot=(cursor.total,cursor.cur,cursor.nbits,cursor.a,cursor.b,cursor.history.clone(),out.clone());
 assert_eq!(cursor.push(&[3,4,5],false,&mut out),Err(HistoryError::Extent));
 assert_eq!((cursor.total,cursor.cur,cursor.nbits,cursor.a,cursor.b,cursor.history.clone(),out.clone()),snapshot);
 cursor.push(&[3,4],true,&mut out).unwrap();
}
'''
src=gen/'png-history-extract.rs';binary=gen/('png-history-check.exe' if sys.platform=='win32' else 'png-history-check')
files=[gen/(name+'.'+suffix) for name in ['tile','noise','empty','tail','white','frag1','frag2','frag3','frag257'] for suffix in ['raw','old','new']]
try:
 src.write_text(source+'\n'+candidate+'\n'+main,encoding='utf-8')
 subprocess.run(['rustup.exe' if sys.platform=='win32' else 'rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src),'-o',str(binary)],check=True)
 subprocess.run([str(binary),str(gen)],check=True)
 for name in ['tile','noise','empty','tail','white','frag1','frag2','frag3','frag257']:
  raw=(gen/(name+'.raw')).read_bytes();old=(gen/(name+'.old')).read_bytes();new=(gen/(name+'.new')).read_bytes()
  for stream in (old,new):
   decoder=zlib.decompressobj(); decoded=decoder.decompress(stream)+decoder.flush()
   assert decoded==raw and decoder.eof and not decoder.unused_data and not decoder.unconsumed_tail,name
   damaged=stream[:-1]+bytes([stream[-1]^1])
   try: zlib.decompress(damaged)
   except zlib.error: pass
   else: raise AssertionError(name+' altered checksum accepted')
   truncated=zlib.decompressobj();truncated.decompress(stream[:-1]);assert not truncated.eof,name
  print(f'{name}: raw={len(raw)} old={len(old)} history={len(new)}')
finally:
 for f in [src,binary,*files]:f.unlink(missing_ok=True)
