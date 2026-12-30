from pathlib import Path
import io,json,subprocess,sys,tempfile
from PIL import Image
import fitz

ticket=Path(__file__).parent
s=(ticket/"png-cold-adam7-flat-check.py").read_text();scope={"__file__":str(ticket/"png-cold-adam7-flat-check.py")};exec(s[:s.index("gen=ticket/")],scope)
gen=ticket/"🗑️generated"
fixtures=[(gen/"adam7-37x33.png").read_bytes(),(gen/"adam7-1x1.png").read_bytes(),(gen/"adam7-indexed.png").read_bytes(),(gen/"ordinary-rgba.png").read_bytes()]
fixtures += [scope["png_fixture"](17,13,0,1,[1]),scope["png_fixture"](17,13,0,2,[2]),scope["png_fixture"](17,13,0,4,[9]),scope["png_fixture"](17,13,0,8,[93]),scope["png_fixture"](17,13,2,8,[10,20,30]),scope["png_fixture"](17,13,4,8),scope["png_fixture"](17,13,6,8),scope["png_fixture"](9,7,2,16),scope["png_fixture"](9,7,6,16)]
fixtures += [scope["split_idat"](fixtures[0]),scope["split_idat"](fixtures[2])]
invalid=[scope["malformed"](fixtures[2],"palette")]+[scope["malformed"](fixtures[0],x) for x in ("truncated","crc","short-raw","long-raw","filter")]
compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings","--target","wasm32-wasip2","-C","opt-level=1"]
jco=Path("node_modules/@bytecodealliance/jco/dist/jco.js");assert jco.exists()
with tempfile.TemporaryDirectory(prefix="png-flat-wasi-",dir=gen) as d:
 work=Path(d);rows=[];corrupt=[]
 def embedded(path):return "include_bytes!("+json.dumps(str(path.resolve()),ensure_ascii=False)+")"
 for i,png in enumerate(fixtures):
  image=Image.open(io.BytesIO(png)).convert("RGBA");w,h=image.size;expected=bytearray(image.tobytes())
  if png[25]==0 and png[24] in (2,4):
   pix=fitz.Pixmap(png);assert pix.n==2
   for at in range(w*h):expected[at*4+3]=pix.samples[at*2+1]
  inp=work/("input-"+str(i));out=work/("rgba-"+str(i));inp.write_bytes(png);out.write_bytes(expected)
  rows.append("("+embedded(inp)+","+embedded(out)+","+str(w*h)+","+str(bool(png[28])).lower()+"),")
 for i,png in enumerate(invalid):
  inp=work/("bad-"+str(i));inp.write_bytes(png);corrupt.append(embedded(inp)+",")
 main="""fn main(){
 let cases:&[(&[u8],&[u8],usize,bool)]=&[__CASES__];let bad:&[&[u8]]=&[__BAD__];
 for (bytes,expected,pixels,interlaced) in cases.iter().copied(){
  FLAT_PTR.store(0,Ordering::SeqCst);let image=decode_png_owned(bytes.to_vec(),pixels).unwrap();assert_eq!(image.pixels,expected);
  #[cfg(flat)] if interlaced{assert_eq!(FLAT_PTR.load(Ordering::SeqCst),image.pixels.as_ptr()as usize);}
  assert!(decode_png_owned(bytes.to_vec(),pixels-1).is_err());
  let mut rows=PngScanlineDecoder::from_vec(bytes.to_vec()).unwrap();
  if interlaced{assert!(matches!(rows.rows,PngScanlineSource::Queued(_)));}
  let mut out=Vec::new();let mut turn=0;loop{turn+=1;match rows.step([1,37,4096][turn%3]).unwrap(){PngScanlineStep::Pending=>{},PngScanlineStep::Row(row)=>out.extend(row),PngScanlineStep::Done=>break}}
  assert_eq!(out,expected);
 }
 for bytes in bad{assert!(decode_png_owned(bytes.to_vec(),4_194_304).is_err());}
 println!("cases={} corrupt={}",cases.len(),bad.len());
}""".replace("__CASES__","\n".join(rows)).replace("__BAD__","\n".join(corrupt))
 for mode,text in (("baseline",scope["old_full"]),("flat",scope["new_full"])):
  rs=work/(mode+".rs");rs.write_text(text[:text.index("fn main(){")]+scope["common"]+main);component=work/(mode+".wasm")
  subprocess.run(compiler+(["--cfg","flat"] if mode=="flat" else [])+[str(rs),"-o",str(component)],check=True)
  result=subprocess.run(["node",str(jco),"run",str(component),"--jco-dir",str(work/(mode+"-jco"))],capture_output=True,text=True,timeout=90,check=True)
  assert result.stdout.strip()=="cases=15 corrupt=6",result.stdout
  print(mode,result.stdout.strip())
