from pathlib import Path
import io,json,statistics,struct,subprocess,sys,tempfile,zlib
from PIL import Image

ticket=Path(__file__).parent
s=(ticket/"png-cold-adam7-contiguous-strict.py").read_text();scope={"__file__":str(ticket/"png-cold-adam7-contiguous-strict.py")};exec(s[:s.index("if sys.argv[1:]==[\"--prepare\"]:")],scope)
inner=scope["scope"];inner["scan"]=scope["scan"];baseline=inner["setup"](True);inner["scan"]=scope["new_scan"];inner["pixel_deflate"]=scope["new_deflate"];candidate=inner["setup"](True)
W,H=768,512
pixels=bytes(c for y in range(H) for x in range(W) for c in ((x*13+y*7+x*y%47)%256,(x*3+y*17+x*y%29)%256,(x*19+y*5+x*y%71)%256,(x*11+y*3)%256))
raw=bytearray()
for sx,sy,dx,dy in ((0,0,8,8),(4,0,8,8),(0,4,4,8),(2,0,4,4),(0,2,2,4),(1,0,2,2),(0,1,1,2)):
 for y in range(sy,H,dy):
  raw.append(0)
  for x in range(sx,W,dx):raw.extend(pixels[(y*W+x)*4:(y*W+x+1)*4])
packed=zlib.compress(raw,6)
def chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
ihdr=struct.pack(">IIBBBBB",W,H,8,6,0,0,1)
png=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",ihdr)+b"".join(chunk(b"IDAT",packed[i:i+65536]) for i in range(0,len(packed),65536))+chunk(b"IEND",b"")
assert Image.open(io.BytesIO(png)).convert("RGBA").tobytes()==pixels and zlib.decompress(packed)==raw
main="""fn main(){
 let args:Vec<_>=std::env::args_os().collect();let source=std::fs::read(&args[1]).unwrap();let raw_size=args[4].to_str().unwrap().parse::<usize>().unwrap();
 let mut idat=Vec::new();for(kind,body)in read_chunks(&source).unwrap(){if kind==*b"IDAT"{idat.extend_from_slice(body)}}
 for turn in 0..6{
  let now=std::time::Instant::now();let image=decode_png_owned(std::hint::black_box(source.clone()),4_194_304).unwrap();let decode=now.elapsed().as_nanos();
  let now=std::time::Instant::now();let raw=deflate::zlib_decompress_bounded(std::hint::black_box(&idat),raw_size).unwrap();let bulk=now.elapsed().as_nanos();
  if turn==0 {std::fs::write(&args[2],&image.pixels).unwrap();std::fs::write(&args[3],&raw).unwrap();}
  std::hint::black_box((image,raw));if turn>0{println!("{decode} {bulk}");}
 }
}"""
gen=ticket/"🗑️generated"
with tempfile.TemporaryDirectory(prefix="png-idat-bench-",dir=gen) as d:
 work=Path(d);inp=work/"large.png";inp.write_bytes(png);bins={};compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings","-C","opt-level=3"]
 for mode,text in (("baseline",baseline),("candidate",candidate)):
  rs=work/(mode+".rs");rs.write_text(text[:text.index("fn main(){")]+main);exe=work/(mode+(".exe" if sys.platform=="win32" else ""));bins[mode]=exe
  subprocess.run(compiler+[str(rs),"-o",str(exe)],check=True)
 results={}
 for mode in ("baseline","candidate","candidate","baseline"):
  out=work/"out.rgba";expanded=work/"raw";p=subprocess.run([str(bins[mode]),str(inp),str(out),str(expanded),str(len(raw))],capture_output=True,text=True,check=True)
  assert out.read_bytes()==pixels and expanded.read_bytes()==raw
  numbers=[tuple(map(int,line.split())) for line in p.stdout.splitlines()];assert len(numbers)==5;results.setdefault(mode,[]).extend(numbers)
 medians={k:{"decodeMs":statistics.median(x[0] for x in v)/1e6,"bulkMs":statistics.median(x[1] for x in v)/1e6} for k,v in results.items()}
 print(json.dumps({"size":[W,H],"rgbaBytes":len(pixels),"rawBytes":len(raw),"compressedBytes":len(packed),"samplesPerMode":10,"medians":medians,"decodeRatio":medians["candidate"]["decodeMs"]/medians["baseline"]["decodeMs"],"bulkRatio":medians["candidate"]["bulkMs"]/medians["baseline"]["bulkMs"],"oracle":["Pillow","Python zlib"],"target":"native extracted source"},indent=2))
