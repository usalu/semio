"""🧪 Compare real batch DEFLATE and two bounded cursors on filtered RGBA streams."""
from pathlib import Path
import subprocess,sys,zlib
root=Path.cwd();ticket=Path(__file__).parent;gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
path=root/'🧰️framework/🔨️modules/🔲️pixels/🗜️deflate/🦀️.rs'
full=path.read_text(encoding='utf-8');source=full.split('//#endregion Compress')[0]
source='\n'.join(line for line in source.splitlines() if not line.startswith('//!'))
source=source.replace('pub(super) const ZLIB_ENCODE_BLOCK','const ZLIB_ENCODE_BLOCK').replace('pub(super) struct ZlibEncodeCursor','struct ZlibEncodeCursor').replace('pub(super) fn ','fn ')
a=full.index('pub(super) fn write_zlib(');b=full.index('\n#[cfg(any(test, feature = "testkit"))]',a)
batch=full[a:b].replace('pub(super) fn','fn')
history=(ticket/'history.rs').read_text(encoding='utf-8');retained=(ticket/'retained.rs').read_text(encoding='utf-8')
main=r'''
use std::time::Instant;
fn batch_data(data:&[u8])->Vec<u8>{let mut out=Vec::new();write_zlib(data,&mut out).unwrap();out}
fn rebuild(data:&[u8])->Vec<u8>{let mut c=HistoryCursor::new(data.len()).unwrap();let mut out=Vec::new();for(i,part)in data.chunks(4096).enumerate(){c.push(part,(i+1)*4096>=data.len(),&mut out).unwrap();}out}
fn retained(data:&[u8])->Vec<u8>{let mut c=RetainedCursor::new(data.len()).unwrap();let mut out=Vec::new();for(i,part)in data.chunks(4096).enumerate(){c.push(part,(i+1)*4096>=data.len(),&mut out).unwrap();}out}
fn main(){
 let args:Vec<_>=std::env::args().collect();let side:usize=args[1].parse().unwrap();let kind=&args[2];let dir=&args[3];
 let mut seed=0x9e3779b9u32;let mut tile=Vec::with_capacity(8192);for i in 0..8192{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;tile.push(if i%4==3 {255}else{seed as u8});}
 let mut bytes=Vec::with_capacity(side*(side*4+1));for row in 0..side{bytes.push(0);for col in 0..side*4{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;let index=row*side*4+col;bytes.push(if col%4==3 {255}else if kind=="tile" {tile[index%tile.len()]}else{seed as u8});}}
 std::fs::write(format!("{dir}/bench.raw"),&bytes).unwrap();
 for (name,encoder) in [("batch",batch_data as fn(&[u8])->Vec<u8>),("rebuild",rebuild),("retained",retained)]{
  let mut previous=None;let mut times=Vec::new();
  for _ in 0..2{let start=Instant::now();let out=encoder(&bytes);let micros=start.elapsed().as_micros();if let Some(ref prior)=previous{assert_eq!(prior,&out);}times.push(micros);previous=Some(out);}
  let out=previous.unwrap();std::fs::write(format!("{dir}/bench.{name}"),&out).unwrap();println!("{side} {kind} {name} raw={} compressed={} us={},{}",bytes.len(),out.len(),times[0],times[1]);
 }
}
'''
src=gen/'png-bench-extract.rs';binary=gen/('png-bench.exe' if sys.platform=='win32' else 'png-bench');outputs=[gen/('bench.'+s) for s in ['raw','batch','rebuild','retained']]
try:
 src.write_text(source+'\n'+batch+'\n'+history+'\n'+retained+'\n'+main,encoding='utf-8')
 subprocess.run(['rustup.exe' if sys.platform=='win32' else 'rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1','-Awarnings',str(src),'-o',str(binary)],check=True)
 for side in [512,1024,2048]:
  for kind in ['tile','noise']:
   subprocess.run([str(binary),str(side),kind,str(gen)],check=True)
   raw=outputs[0].read_bytes()
   for path in outputs[1:]:
    z=zlib.decompressobj();decoded=z.decompress(path.read_bytes())+z.flush();assert decoded==raw and z.eof and not z.unused_data and not z.unconsumed_tail,(side,kind,path.name)
   print(f'{side} {kind}: all three streams independently decoded',flush=True)
finally:
 for f in [src,binary,*outputs]:f.unlink(missing_ok=True)
