from pathlib import Path
import json,random,struct,subprocess,sys,tempfile,zlib
from PIL import Image

ticket=Path(__file__).parent
source=(ticket/"png-adam7-cold-mounted-check.py").read_text();scope={"__file__":str(ticket/"png-adam7-cold-mounted-check.py")}
exec(source[:source.index("assert sys.argv[1:]")],scope)
old="""        let spp = samples_per_pixel(stream.ihdr.color_type);
        let samples = unpack_samples(&recon, width as usize, spp, stream.ihdr.bit_depth);
        let mut row = vec![0u8; width as usize * 4];
        for i in 0..width as usize {
            let px = pixel_to_rgba(&samples[i * spp..i * spp + spp], &stream.ihdr, &stream.palette, &stream.palette_alpha, stream.gray_trans, stream.rgb_trans).map_err(RasterError::Codec)?;
            row[i * 4..i * 4 + 4].copy_from_slice(&px);
        }
        stream.prev = Some(recon);"""
new="""        let row = if stream.ihdr.color_type == 6 && stream.ihdr.bit_depth == 8 {
            recon.clone()
        } else {
            let spp = samples_per_pixel(stream.ihdr.color_type);
            let samples = unpack_samples(&recon, width as usize, spp, stream.ihdr.bit_depth);
            let mut row = vec![0u8; width as usize * 4];
            for i in 0..width as usize {
                let px = pixel_to_rgba(&samples[i * spp..i * spp + spp], &stream.ihdr, &stream.palette, &stream.palette_alpha, stream.gray_trans, stream.rgb_trans).map_err(RasterError::Codec)?;
                row[i * 4..i * 4 + 4].copy_from_slice(&px);
            }
            row
        };
        stream.prev = Some(recon);"""
assert sys.argv[1:] in ([],["--mounted"])
mounted=sys.argv[1:]==["--mounted"]
assert scope["scan"].count(new if mounted else old)==1
full=scope["setup"](True)
assert full.count(new if mounted else old)==1
allocator="""use std::alloc::{GlobalAlloc,Layout,System};
static WATCH:AtomicUsize=AtomicUsize::new(0);static COUNT:AtomicUsize=AtomicUsize::new(0);
struct Observer;
unsafe impl GlobalAlloc for Observer {
 unsafe fn alloc(&self,layout:Layout)->*mut u8 {if layout.size()==WATCH.load(Ordering::Relaxed){COUNT.fetch_add(1,Ordering::Relaxed);}unsafe{System.alloc(layout)}}
 unsafe fn dealloc(&self,ptr:*mut u8,layout:Layout){unsafe{System.dealloc(ptr,layout)}}
}
#[global_allocator] static OBSERVER:Observer=Observer;
"""
main="""fn main(){
 let args:Vec<_>=std::env::args_os().collect();let bytes=std::fs::read(&args[1]).unwrap();let budget=args[3].to_str().unwrap().parse::<usize>().unwrap();
 let mut decoder=PngScanlineDecoder::new(&bytes).unwrap();let (width,height)=(decoder.width(),decoder.height());let mut output=Vec::with_capacity(width as usize*height as usize*4);
 WATCH.store(width as usize*16,Ordering::Relaxed);COUNT.store(0,Ordering::Relaxed);
 loop{match decoder.step(budget).unwrap(){PngScanlineStep::Pending=>{},PngScanlineStep::Row(row)=>output.extend_from_slice(&row),PngScanlineStep::Done=>break}}
 WATCH.store(0,Ordering::Relaxed);let count=COUNT.load(Ordering::Relaxed);std::fs::write(&args[2],output).unwrap();println!("{count}");
}"""
def chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
def paeth(a,b,c):
 p=a+b-c;pa,pb,pc=abs(p-a),abs(p-b),abs(p-c)
 return a if pa<=pb and pa<=pc else b if pb<=pc else c
def filtered(pixels,w,h,kind):
 out=bytearray();stride=w*4
 for y in range(h):
  row=pixels[y*stride:(y+1)*stride];prior=pixels[(y-1)*stride:y*stride] if y else bytes(stride);out.append(kind)
  for i,v in enumerate(row):
   left=row[i-4] if i>=4 else 0;up=prior[i];upper=prior[i-4] if i>=4 else 0
   predictor=(0,left,up,(left+up)//2,paeth(left,up,upper))[kind];out.append((v-predictor)&255)
 return bytes(out)
def png(pixels,w,h,kind):
 raw=filtered(pixels,w,h,kind);ihdr=struct.pack(">IIBBBBB",w,h,8,6,0,0,0)
 packed=zlib.compress(raw);assert zlib.decompress(packed)==raw
 return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",ihdr)+chunk(b"IDAT",packed)+chunk(b"IEND",b"")
gen=ticket/"🗑️generated";cases=json.loads((ticket/"png-cold-rgba8-fast-cases.json").read_text());w,h=cases["width"],cases["height"];rng=random.Random(8261);rgba=bytes(rng.randrange(256) for _ in range(w*h*4))
compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings"]
with tempfile.TemporaryDirectory(prefix="png-rgba8-row-",dir=gen) as d:
 work=Path(d);bins={};output={}
 for mode in ("original","candidate"):
  code=(full.replace(new,old) if mode=="original" else full) if mounted else (full if mode=="original" else full.replace(old,new))
  code=code[:code.index("fn main(){")]+allocator+main
  rs=work/(mode+".rs");rs.write_text(code);exe=work/(mode+(".exe" if sys.platform=="win32" else ""));bins[mode]=exe
  subprocess.run(compiler+["--target","wasm32-wasip2","--emit=metadata","--crate-type=lib",str(rs),"-o",str(work/(mode+".rmeta"))],check=True)
  subprocess.run(compiler+["-C","opt-level=2",str(rs),"-o",str(exe)],check=True)
 for kind in cases["filterTypes"]:
  inp=work/("filter-"+str(kind)+".png");inp.write_bytes(png(rgba,w,h,kind));image=Image.open(inp).convert("RGBA");assert image.tobytes()==rgba
  for budget in cases["budgets"]:
   counts=[];arrays=[]
   for mode,exe in bins.items():
    out=work/(mode+".rgba");p=subprocess.run([str(exe),str(inp),str(out),str(budget)],capture_output=True,text=True,check=True);counts.append(int(p.stdout));arrays.append(out.read_bytes())
   assert arrays[0]==arrays[1]==rgba,(kind,budget)
   assert counts[0]-counts[1]==h,(kind,budget,counts)
   output[str(kind)+":"+str(budget)]=counts
 for mode in cases["fallbackModes"]:
  path=work/("fallback-"+mode+".png")
  image=Image.frombytes("RGBA",(w,h),rgba).convert(mode)
  if mode=="P":image.info["transparency"]=bytes([0,128,255,255])
  image.save(path)
  expected=Image.open(path).convert("RGBA").tobytes();arrays=[]
  for exe in bins.values():
   out=work/"fallback.rgba";subprocess.run([str(exe),str(path),str(out),"37"],capture_output=True,text=True,check=True);arrays.append(out.read_bytes())
  assert arrays[0]==arrays[1]==expected,mode
 for path in (gen/name for name in cases["adam7Fallback"]):
  expected=Image.open(path).convert("RGBA").tobytes();arrays=[]
  for mode,exe in bins.items():
   out=work/(mode+".rgba");subprocess.run([str(exe),str(path),str(out),"37"],capture_output=True,text=True,check=True);arrays.append(out.read_bytes())
  assert arrays[0]==arrays[1]==expected,path
 print(json.dumps({"filters":5,"budgets":[1,37,4096],"dimensions":[w,h],"perRowAllocationBytes":w*16,"originalMinusCandidateAllocations":h,"counts":output,"adam7Fallback":2,"ordinaryFallback":cases["fallbackModes"],"oracle":["Pillow","Python zlib"],"scope":"mounted cold streamed scanline extraction" if mounted else "candidate cold streamed scanline extraction"},indent=2))
