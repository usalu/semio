from pathlib import Path
import io,json,struct,subprocess,sys,tempfile,zlib
from PIL import Image

ticket=Path(__file__).parent
s=(ticket/"png-cold-adam7-idat-segments.py").read_text();scope={"__file__":str(ticket/"png-cold-adam7-idat-segments.py")};exec(s[:s.index("if sys.argv[1:]==[\"--prepare\"]:")],scope)
replace=scope["replace"];original=scope["scan"];new=scope["new_scan"]
original=replace(original,"        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;","        IDAT_CAP.store(idat.capacity(), Ordering::SeqCst);\n        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;")
old="        let chunks = read_chunks(data).map_err(RasterError::Codec)?;";probe=old+"\n        META_CAP.store(chunks.capacity() * std::mem::size_of::<PngChunk>(), Ordering::SeqCst);"
original=replace(original,old,probe);new=replace(new,old,probe)
inner=scope["scope"];inner["scan"]=original;baseline=inner["setup"](True);inner["scan"]=new;inner["pixel_deflate"]=scope["new_deflate"];segmented=inner["setup"](True)
gen=ticket/"🗑️generated"
def chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
def repack(png,level,split,variant="valid"):
 rows=inner["chunks_of"](png);packed=b"".join(body for kind,body in rows if kind==b"IDAT");raw=zlib.decompress(packed);packed=zlib.compress(raw,level)
 if variant=="short-raw":packed=zlib.compress(raw[:-1],level)
 if variant=="long-raw":packed=zlib.compress(raw+b"\0",level)
 if variant=="bad-adler":packed=packed[:-1]+bytes([packed[-1]^1])
 if variant=="pre-adler-extra":packed=packed[:-4]+b"\x12\x34"+packed[-4:]
 out=bytearray(b"\x89PNG\r\n\x1a\n");inserted=False
 for kind,body in rows:
  if kind==b"IDAT":
   if not inserted:
    out+=chunk(kind,b"")
    for at in range(0,len(packed),split):out+=chunk(kind,packed[at:at+split])
    out+=chunk(kind,b"");inserted=True
  else:out+=chunk(kind,body)
 if variant=="bad-crc":out[-5]^=1
 if variant=="truncated":out=out[:-3]
 return bytes(out),len(packed)
compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings","--target","wasm32-wasip2","-C","opt-level=1"]
jco=Path("node_modules/@bytecodealliance/jco/dist/jco.js");assert jco.exists()
with tempfile.TemporaryDirectory(prefix="png-idat-wasi-",dir=gen) as d:
 work=Path(d);rows=[];bad=[];fixtures=[gen/"adam7-37x33.png",gen/"adam7-1x1.png",gen/"adam7-indexed.png"]
 def embedded(path):return "include_bytes!("+json.dumps(str(path.resolve()),ensure_ascii=False)+")"
 for path in fixtures:
  for level in (0,1,9):
   for split in (1,2,3,11,1024):
    data,compressed=repack(path.read_bytes(),level,split);image=Image.open(io.BytesIO(data)).convert("RGBA");width,height=image.size
    inp=work/("input-"+str(len(rows)));out=work/("output-"+str(len(rows)));inp.write_bytes(data);out.write_bytes(image.tobytes())
    rows.append("("+embedded(inp)+","+embedded(out)+","+str(width*height)+","+str(compressed)+"),")
 for kind in ("short-raw","long-raw","bad-adler","bad-crc","truncated"):
  data,_=repack(fixtures[0].read_bytes(),6,3,kind);inp=work/("invalid-"+kind);inp.write_bytes(data);bad.append(embedded(inp)+",")
 extra,_=repack(fixtures[0].read_bytes(),6,3,"pre-adler-extra");extra_file=work/"extra";extra_file.write_bytes(extra)
 ordinary,_=repack((gen/"ordinary-rgba.png").read_bytes(),6,3,"pre-adler-extra");ordinary_file=work/"ordinary";ordinary_file.write_bytes(ordinary)
 expected_file=work/"extra-pixels";expected_file.write_bytes(Image.open(fixtures[0]).convert("RGBA").tobytes())
 main="""static IDAT_CAP:AtomicUsize=AtomicUsize::new(0);static META_CAP:AtomicUsize=AtomicUsize::new(0);
fn main(){
 let cases:&[(&[u8],&[u8],usize,usize)]=&[__CASES__];let bad:&[&[u8]]=&[__BAD__];
 for (bytes,expected,pixels,compressed) in cases.iter().copied(){
  IDAT_CAP.store(0,Ordering::SeqCst);META_CAP.store(0,Ordering::SeqCst);
  let image=decode_png_owned(bytes.to_vec(),pixels).unwrap();assert_eq!(image.pixels,expected);
  let idat=IDAT_CAP.load(Ordering::SeqCst);let metadata=META_CAP.load(Ordering::SeqCst);
  #[cfg(segmented)] assert_eq!(idat,0);
  #[cfg(not(segmented))] assert!(idat>=compressed);
  println!("{compressed} {idat} {metadata}");
  assert!(decode_png_owned(bytes.to_vec(),pixels-1).is_err());
 }
 for bytes in bad{assert!(decode_png_owned(bytes.to_vec(),4_194_304).is_err());}
 assert_eq!(decode_png_owned(__EXTRA__.to_vec(),4_194_304).unwrap().pixels,__EXPECTED__);
 assert!(decode_png_owned(__ORDINARY__.to_vec(),4_194_304).is_err());
 println!("cases={} corrupt={} surplus=parity",cases.len(),bad.len());
}""".replace("__CASES__","\n".join(rows)).replace("__BAD__","\n".join(bad)).replace("__EXTRA__",embedded(extra_file)).replace("__EXPECTED__",embedded(expected_file)).replace("__ORDINARY__",embedded(ordinary_file))
 outputs=[]
 for mode,text in (("baseline",baseline),("segmented",segmented)):
  rs=work/(mode+".rs");rs.write_text(text[:text.index("fn main(){")]+main);component=work/(mode+".wasm")
  subprocess.run(compiler+(["--cfg","segmented"] if mode=="segmented" else [])+[str(rs),"-o",str(component)],check=True)
  result=subprocess.run(["node",str(jco),"run",str(component),"--jco-dir",str(work/(mode+"-jco"))],capture_output=True,text=True,timeout=90,check=True)
  values=result.stdout.splitlines();assert values[-1]=="cases=45 corrupt=5 surplus=parity";outputs.append([tuple(map(int,x.split())) for x in values[:-1]])
 assert len(outputs[0])==len(outputs[1])==45
 for old,new in zip(*outputs):assert old[0]==new[0] and old[1]>=old[0] and new[1]==0 and old[2]==new[2]
 print(json.dumps({"cases":45,"corrupt":5,"preAdlerSurplus":"cold accept; regular rejects","representative":outputs[0][:5],"candidateMetadata":[x[2] for x in outputs[1][:5]],"candidateIdat":[x[1] for x in outputs[1][:5]],"runtime":"Jco Wasip2"}))
