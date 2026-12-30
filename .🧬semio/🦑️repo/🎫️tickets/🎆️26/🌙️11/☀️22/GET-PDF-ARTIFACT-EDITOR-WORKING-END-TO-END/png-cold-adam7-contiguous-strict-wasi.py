from pathlib import Path
import io,json,struct,subprocess,sys,tempfile,zlib
from PIL import Image

ticket=Path(__file__).parent
s=(ticket/"png-cold-adam7-contiguous-strict.py").read_text();scope={"__file__":str(ticket/"png-cold-adam7-contiguous-strict.py")};exec(s[:s.index("if sys.argv[1:]==[\"--prepare\"]:")],scope)
replace=scope["replace"];original=scope["scan"];new=scope["new_scan"]
original=replace(original,"        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;","        IDAT_CAP.store(idat.capacity(), Ordering::SeqCst);\n        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;")
new=replace(new,"        let raw = deflate::zlib_decompress_bounded_strict(&idat, raw_extent).map_err(RasterError::Codec)?;","        IDAT_CAP.store(idat.capacity(), Ordering::SeqCst);\n        let raw = deflate::zlib_decompress_bounded_strict(&idat, raw_extent).map_err(RasterError::Codec)?;")
old="        let chunks = read_chunks(data).map_err(RasterError::Codec)?;";probe=old+"\n        META_CAP.store(chunks.capacity() * std::mem::size_of::<PngChunk>(), Ordering::SeqCst);"
original=replace(original,old,probe);new=replace(new,old,probe)
inner=scope["scope"];inner["scan"]=original;baseline=inner["setup"](True);inner["scan"]=new;inner["pixel_deflate"]=scope["new_deflate"];segmented=inner["setup"](True)
gen=ticket/"🗑️generated";cases=json.loads((ticket/"png-cold-adam7-idat-strict-cases.json").read_text())
def chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
def repack(png,level,split,variant="valid"):
 rows=inner["chunks_of"](png);packed=b"".join(body for kind,body in rows if kind==b"IDAT");raw=zlib.decompress(packed);packed=zlib.compress(raw,level)
 if variant=="valid":
  check=zlib.decompressobj();assert check.decompress(packed)==raw and check.eof and check.unused_data==b""
 if variant=="short-raw":packed=zlib.compress(raw[:-1],level)
 if variant=="long-raw":packed=zlib.compress(raw+b"\0",level)
 if variant=="bad-adler":packed=packed[:-1]+bytes([packed[-1]^1])
 if variant=="pre-adler-extra":packed=packed[:-4]+b"\x12\x34"+packed[-4:]
 if variant=="nonzero-padding":
  assert raw==bytes(5)
  bits=[1,1,0]+[int(bit) for _ in range(5) for bit in "00110000"]+[0]*7;body=bytearray((len(bits)+7)//8)
  for index,bit in enumerate(bits):body[index//8]|=bit<<(index%8)
  assert len(bits)==50 and body[-1]&252==0;body[-1]|=252
  packed=b"\x78\x01"+bytes(body)+struct.pack(">I",zlib.adler32(raw));reader=zlib.decompressobj()
  assert reader.decompress(packed)==raw and reader.eof and reader.unused_data==b""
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
 work=Path(d);rows=[];bad=[];fixtures=[gen/name for name in cases["fixtures"]]
 def embedded(path):return "include_bytes!("+json.dumps(str(path.resolve()),ensure_ascii=False)+")"
 for path in fixtures:
  for level in cases["levels"]:
   for split in cases["chunkWidths"]:
    data,compressed=repack(path.read_bytes(),level,split);image=Image.open(io.BytesIO(data)).convert("RGBA");width,height=image.size
    inp=work/("input-"+str(len(rows)));out=work/("output-"+str(len(rows)));inp.write_bytes(data);out.write_bytes(image.tobytes())
    rows.append("("+embedded(inp)+","+embedded(out)+","+str(width*height)+","+str(compressed)+"),")
 for kind in cases["negative"]:
  data,_=repack(fixtures[0].read_bytes(),6,3,kind);inp=work/("invalid-"+kind);inp.write_bytes(data);bad.append(embedded(inp)+",")
 extra,_=repack(fixtures[0].read_bytes(),6,3,"pre-adler-extra");extra_file=work/"extra";extra_file.write_bytes(extra)
 ordinary,_=repack((gen/"ordinary-rgba.png").read_bytes(),6,3,"pre-adler-extra");ordinary_file=work/"ordinary";ordinary_file.write_bytes(ordinary)
 expected_file=work/"extra-pixels";expected_file.write_bytes(Image.open(fixtures[0]).convert("RGBA").tobytes())
 padded,_=repack(fixtures[1].read_bytes(),6,1,"nonzero-padding");padded_file=work/"padded";padded_file.write_bytes(padded)
 canonical=b"".join(body for kind,body in inner["chunks_of"](fixtures[0].read_bytes()) if kind==b"IDAT");raw=zlib.decompress(canonical);raw_file=work/"raw";raw_file.write_bytes(raw)
 main="""static IDAT_CAP:AtomicUsize=AtomicUsize::new(0);static META_CAP:AtomicUsize=AtomicUsize::new(0);
fn main(){
 let cases:&[(&[u8],&[u8],usize,usize)]=&[__CASES__];let bad:&[&[u8]]=&[__BAD__];
 for (bytes,expected,pixels,compressed) in cases.iter().copied(){
  IDAT_CAP.store(0,Ordering::SeqCst);META_CAP.store(0,Ordering::SeqCst);
  let image=decode_png_owned(bytes.to_vec(),pixels).unwrap();assert_eq!(image.pixels,expected);
  let idat=IDAT_CAP.load(Ordering::SeqCst);let metadata=META_CAP.load(Ordering::SeqCst);
  #[cfg(segmented)] assert!(idat>=compressed);
  #[cfg(not(segmented))] assert!(idat>=compressed);
  println!("{compressed} {idat} {metadata}");
  assert!(decode_png_owned(bytes.to_vec(),pixels-1).is_err());
 }
 for bytes in bad{assert!(decode_png_owned(bytes.to_vec(),4_194_304).is_err());}
 #[cfg(segmented)] assert!(decode_png_owned(__EXTRA__.to_vec(),4_194_304).is_err());
 #[cfg(not(segmented))] assert_eq!(decode_png_owned(__EXTRA__.to_vec(),4_194_304).unwrap().pixels,__EXPECTED__);
 assert!(decode_png_owned(__ORDINARY__.to_vec(),4_194_304).is_err());
 assert_eq!(decode_png_owned(__PADDED__.to_vec(),1).unwrap().pixels,vec![0,0,0,0]);
 let mut idat=Vec::new();for(kind,body)in read_chunks(__EXTRA__).unwrap(){if kind==*b"IDAT"{idat.extend_from_slice(body)}}
 assert_eq!(deflate::zlib_decompress_bounded(&idat,__RAW__.len()).unwrap(),__RAW__);
 assert!(deflate::zlib_decompress_bounded(&idat,__RAW__.len()-1).is_err());
 println!("cases={} corrupt={} surplus=strict padding=accepted helper=unchanged",cases.len(),bad.len());
}""".replace("__CASES__","\n".join(rows)).replace("__BAD__","\n".join(bad)).replace("__EXTRA__",embedded(extra_file)).replace("__EXPECTED__",embedded(expected_file)).replace("__ORDINARY__",embedded(ordinary_file)).replace("__PADDED__",embedded(padded_file)).replace("__RAW__",embedded(raw_file))
 outputs=[]
 for mode,text in (("baseline",baseline),("segmented",segmented)):
  rs=work/(mode+".rs");rs.write_text(text[:text.index("fn main(){")]+main);component=work/(mode+".wasm")
  subprocess.run(compiler+(["--cfg","segmented"] if mode=="segmented" else [])+[str(rs),"-o",str(component)],check=True)
  result=subprocess.run(["node",str(jco),"run",str(component),"--jco-dir",str(work/(mode+"-jco"))],capture_output=True,text=True,timeout=90,check=True)
  values=result.stdout.splitlines();assert values[-1]=="cases=45 corrupt=5 surplus=strict padding=accepted helper=unchanged";outputs.append([tuple(map(int,x.split())) for x in values[:-1]])
 assert len(outputs[0])==len(outputs[1])==45
 for old,new in zip(*outputs):assert old[0]==new[0] and old[1]>=old[0] and new[1]==old[1] and old[2]==new[2]
 print(json.dumps({"cases":45,"corrupt":5,"preAdlerSurplus":"strict candidate and regular reject","paddingBits":"six nonzero padding bits accepted","contiguousHelper":"unchanged","representative":outputs[0][:5],"candidateMetadata":[x[2] for x in outputs[1][:5]],"candidateIdat":[x[1] for x in outputs[1][:5]],"runtime":"Jco Wasip2"}))
