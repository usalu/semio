from pathlib import Path
import json,random,subprocess,sys,tempfile
from PIL import Image

ticket=Path(__file__).parent
assert sys.argv[1:]==["--mounted"]
scope={"__file__":str(ticket/"png-cold-rgba8-fast-check.py")}
src=(ticket/"png-cold-rgba8-fast-check.py").read_text();exec(src[:src.index("gen=ticket/")],scope)
full=scope["full"];old,new=scope["old"],scope["new"];assert full.count(new)==1
codec=(scope["scope"]["pixels"]/"📤️png-encoding-core/🦀️.rs").read_text()
unit=(ticket/"png-cold-rgba8-fast-unit.rs").read_text();assert codec.endswith(unit)
extract=scope["scope"]["extract"]
chunks=scope["scope"]["chunks"];checksums=scope["scope"]["checksums"]
base=full[:full.index("fn main(){")]
helpers="\n".join(extract(chunks,"fn",name+"(") for name in ("write_chunk","begin_chunk","finish_chunk"))
helpers+="\n"+extract(checksums,"fn","crc32(")+"\n"+extract(codec,"fn","assemble_png(")+"\n"
gen=ticket/"🗑️generated";compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings"]
with tempfile.TemporaryDirectory(prefix="png-rgba8-mounted-wasi-",dir=gen) as d:
 work=Path(d);rs=work/"unit.rs";rs.write_text(base+helpers+unit);exe=work/("unit.exe" if sys.platform=="win32" else "unit")
 subprocess.run(compiler+["--test",str(rs),"-o",str(exe)],check=True)
 result=subprocess.run([str(exe),"--nocapture"],capture_output=True,text=True,check=True);print(result.stdout.strip())
 w,h=257,11;rng=random.Random(8261);rgba=bytes(rng.randrange(256) for _ in range(w*h*4));rows=[]
 for filter_type in range(5):
  path=work/("filter-"+str(filter_type)+".png");path.write_bytes(scope["png"](rgba,w,h,filter_type));assert Image.open(path).convert("RGBA").tobytes()==rgba;rows.append((path,rgba,True))
 for mode in ("RGB","L","P"):
  path=work/("fallback-"+mode+".png");image=Image.frombytes("RGBA",(w,h),rgba).convert(mode)
  if mode=="P":image.info["transparency"]=bytes([0,128,255,255])
  image.save(path);rows.append((path,Image.open(path).convert("RGBA").tobytes(),False))
 for name in ("adam7-37x33.png","adam7-indexed.png"):
  path=gen/name;rows.append((path,Image.open(path).convert("RGBA").tobytes(),False))
 entries=[]
 def embedded(path):return "include_bytes!("+json.dumps(str(path.resolve()),ensure_ascii=False)+")"
 for i,(path,pixels,fast) in enumerate(rows):
  expected=work/("pixels-"+str(i));expected.write_bytes(pixels);entries.append("("+embedded(path)+","+embedded(expected)+","+str(fast).lower()+"),")
 main="""fn main(){
 let cases:&[(&[u8],&[u8],bool)]=&[
__CASES__
 ];
 for (bytes,expected,fast) in cases.iter().copied(){
  let mut decoder=PngScanlineDecoder::new(bytes).unwrap();let width=decoder.width()as usize;let mut output=Vec::with_capacity(expected.len());
  WATCH.store(width*16,Ordering::Relaxed);COUNT.store(0,Ordering::Relaxed);
  loop{match decoder.step(37).unwrap(){PngScanlineStep::Pending=>{},PngScanlineStep::Row(row)=>output.extend_from_slice(&row),PngScanlineStep::Done=>break}}
  WATCH.store(0,Ordering::Relaxed);let count=COUNT.load(Ordering::Relaxed);assert_eq!(output,expected);if fast{println!("{count}");}
 }
 println!("cases={}",cases.len());
}""".replace("__CASES__","\n".join(entries))
 jco=Path("node_modules/@bytecodealliance/jco/dist/jco.js");assert jco.exists()
 for mode in ("original","mounted"):
  actual=base.replace(new,old) if mode=="original" else base
  rs=work/(mode+".rs");rs.write_text(actual+scope["allocator"]+main);component=work/(mode+".wasm")
  subprocess.run(compiler+["--target","wasm32-wasip2","-C","opt-level=2",str(rs),"-o",str(component)],check=True)
  result=subprocess.run(["node",str(jco),"run",str(component),"--jco-dir",str(work/(mode+"-jco"))],capture_output=True,text=True,timeout=90,check=True)
  values=result.stdout.splitlines();assert values[-1]=="cases=10";assert list(map(int,values[:-1]))==([11]*5 if mode=="original" else [0]*5),(mode,values)
  print(mode,"Jco/WASI: 10 exact Pillow fixtures, five allocation counts",values[:-1])
