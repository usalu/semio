from pathlib import Path
import difflib,json,struct,subprocess,sys,tempfile,zlib
from PIL import Image

ticket=Path(__file__).parent
source=(ticket/"png-adam7-cold-mounted-check.py").read_text();scope={"__file__":str(ticket/"png-adam7-cold-mounted-check.py")};exec(source[:source.index("assert sys.argv[1:]")],scope)
scan=scope["scan"];deflate=scope["pixel_deflate"]
if "--mounted" in sys.argv:
 live_scan,live_deflate=scan,deflate
 scan=(ticket/"🗑️generated/png-contiguous-strict-baseline-scan.rs").read_text()
 deflate=(ticket/"🗑️generated/png-contiguous-strict-baseline-deflate.rs").read_text()
def replace(text,old,new):
 assert text.count(old)==1,(old,text.count(old));return text.replace(old,new)
def segmented_deflate(text):
 old=scope["extract"](text,"fn","inflate_raw(")
 new=old.replace("fn inflate_raw(data:","fn inflate_raw<const STRICT: bool>(data:").replace("    Ok(out)\n}","    if STRICT && br.pos != data.len() { return Err(\"zlib stream length does not match its deflate data\".into()); }\n    Ok(out)\n}")
 text=replace(text,old,new)
 old=scope["extract"](text,"fn","zlib_decompress_bounded(")
 new=old.replace("fn zlib_decompress_bounded(data:","fn zlib_decompress_bounded_impl<const STRICT: bool>(data:").replace("inflate_raw(raw, maximum)","inflate_raw::<STRICT>(raw, maximum)")
 wrappers="fn zlib_decompress_bounded(data: &[u8], maximum: usize) -> Result<Vec<u8>, String> { zlib_decompress_bounded_impl::<false>(data, maximum) }\n\npub(super) fn zlib_decompress_bounded_strict(data: &[u8], maximum: usize) -> Result<Vec<u8>, String> { zlib_decompress_bounded_impl::<true>(data, maximum) }\n\n"
 return replace(text,old,wrappers+new)
def segmented_scan(text):
 return replace(text,"deflate::zlib_decompress_bounded(&idat, raw_extent)","deflate::zlib_decompress_bounded_strict(&idat, raw_extent)")
scope["pixel_deflate"]=deflate
new_scan=segmented_scan(scan);new_deflate=segmented_deflate(deflate)
if "--mounted" in sys.argv:
 anchor="    #[test]\n    fn cold_adam7_moves_its_raster_and_streamed_rows_stay_queued()"
 law=(ticket/"🗑️generated/focused-law.rs").read_text()
 expected=replace(new_scan,anchor,law+"\n"+anchor)
 assert live_scan==expected and live_deflate==new_deflate, "live source differs from staged patch and law"
 new_scan=live_scan;new_deflate=live_deflate
if sys.argv[1:]==["--prepare"]:
 gen=ticket/"🗑️generated";gen.mkdir(exist_ok=True)
 (gen/"png-contiguous-strict-baseline-scan.rs").write_text(scan)
 (gen/"png-contiguous-strict-baseline-deflate.rs").write_text(deflate)
 patch=[]
 for name,before,after in (("scanline",scan,new_scan),("deflate",deflate,new_deflate)):
  patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+name,tofile="b/"+name))
 (gen/"png-idat-contiguous-strict-proposal.patch").write_text("".join(patch))
 print("prepared source-derived proposal; no build was launched")
 sys.exit(0)
if sys.argv[1:] not in (["--run"],["--mounted"]):raise SystemExit("use --prepare for source-only staging or --run after explicit scheduling")
old_scan=replace(scan,"        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;","        IDAT_CAP.store(idat.capacity(), Ordering::SeqCst);\n        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;")
old_scan=replace(old_scan,"        let chunks = read_chunks(data).map_err(RasterError::Codec)?;","        let chunks = read_chunks(data).map_err(RasterError::Codec)?;\n        META_CAP.store(chunks.capacity() * std::mem::size_of::<PngChunk>(), Ordering::SeqCst);")
new_scan=replace(new_scan,"        let raw = deflate::zlib_decompress_bounded_strict(&idat, raw_extent).map_err(RasterError::Codec)?;","        IDAT_CAP.store(idat.capacity(), Ordering::SeqCst);\n        let raw = deflate::zlib_decompress_bounded_strict(&idat, raw_extent).map_err(RasterError::Codec)?;")
new_scan=replace(new_scan,"        let chunks = read_chunks(data).map_err(RasterError::Codec)?;","        let chunks = read_chunks(data).map_err(RasterError::Codec)?;\n        META_CAP.store(chunks.capacity() * std::mem::size_of::<PngChunk>(), Ordering::SeqCst);")
scope["scan"]=old_scan;baseline=scope["setup"](True)
scope["scan"]=new_scan;scope["pixel_deflate"]=new_deflate;segmented=scope["setup"](True)
main="""static IDAT_CAP:AtomicUsize=AtomicUsize::new(0);static META_CAP:AtomicUsize=AtomicUsize::new(0);
fn main(){
 let args:Vec<_>=std::env::args_os().collect();let source=std::fs::read(&args[1]).unwrap();let max=args[3].to_str().unwrap().parse::<usize>().unwrap();
 if args.get(4).is_some_and(|mode|mode=="contiguous") {
  let chunks=read_chunks(&source).unwrap();let mut bytes=Vec::new();for(kind,body)in chunks{if kind==*b"IDAT"{bytes.extend_from_slice(body)}}
  match deflate::zlib_decompress_bounded(&bytes,max){Ok(raw)=>{std::fs::write(&args[2],raw).unwrap();println!("ok");},Err(error)=>println!("err {error}")};return;
 }
 match decode_png_owned(source,max){Ok(image)=>{std::fs::write(&args[2],image.pixels).unwrap();println!("ok {} {}",IDAT_CAP.load(Ordering::SeqCst),META_CAP.load(Ordering::SeqCst));},Err(error)=>println!("err {:?}",error)}
}"""
compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings"]
gen=ticket/"🗑️generated";cases=json.loads((ticket/"png-cold-adam7-idat-strict-cases.json").read_text())
with tempfile.TemporaryDirectory(prefix="png-idat-segments-",dir=gen) as d:
 work=Path(d);bins={}
 for mode,text in (("baseline",baseline),("segmented",segmented)):
  rs=work/(mode+".rs");rs.write_text(text[:text.index("fn main(){")]+main);exe=work/(mode+(".exe" if sys.platform=="win32" else ""));bins[mode]=exe
  subprocess.run(compiler+["--target","wasm32-wasip2","--emit=metadata","--crate-type=lib",str(rs),"-o",str(work/(mode+".rmeta"))],check=True)
  subprocess.run(compiler+["-C","opt-level=1",str(rs),"-o",str(exe)],check=True)
 def chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
 def repack(png,level,split,variant="valid"):
  rows=scope["chunks_of"](png);packed=b"".join(body for kind,body in rows if kind==b"IDAT");raw=zlib.decompress(packed);packed=zlib.compress(raw,level)
  if variant=="valid":
   check=zlib.decompressobj();assert check.decompress(packed)==raw and check.eof and check.unused_data==b""
  if variant=="short-raw":packed=zlib.compress(raw[:-1],level)
  if variant=="long-raw":packed=zlib.compress(raw+b"\0",level)
  if variant=="bad-adler":packed=packed[:-1]+bytes([packed[-1]^1])
  if variant=="pre-adler-extra":packed=packed[:-4]+b"\x12\x34"+packed[-4:]
  if variant=="nonzero-padding":
   assert raw==bytes(5)
   bits=[1,1,0]+[int(bit) for _ in range(5) for bit in "00110000"]+[0]*7
   body=bytearray((len(bits)+7)//8)
   for index,bit in enumerate(bits):body[index//8]|=bit<<(index%8)
   assert len(bits)==50 and body[-1]&252==0
   body[-1]|=252
   packed=b"\x78\x01"+bytes(body)+struct.pack(">I",zlib.adler32(raw))
   reader=zlib.decompressobj();assert reader.decompress(packed)==raw and reader.eof and reader.unused_data==b""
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
 def run(data,maximum):
  inp=work/"in.png";inp.write_bytes(data);result=[]
  for mode,exe in bins.items():
   out=work/(mode+".rgba");p=subprocess.run([str(exe),str(inp),str(out),str(maximum)],capture_output=True,text=True,check=True);fields=p.stdout.split()
   result.append((fields,out.read_bytes() if fields[0]=="ok" else None))
  return result
 fixtures=[gen/name for name in cases["fixtures"]]
 count=0;observed=[]
 for source_path in fixtures:
  for level in cases["levels"]:
   for split in cases["chunkWidths"]:
    data,compressed=repack(source_path.read_bytes(),level,split);image=Image.open(__import__("io").BytesIO(data)).convert("RGBA");w,h=image.size
    old,new=run(data,w*h);assert old[0][0]==new[0][0]=="ok" and old[1]==new[1]==image.tobytes()
    assert int(old[0][1])>=compressed and int(new[0][1])==int(old[0][1])
    assert int(old[0][2])==int(new[0][2]);observed.append((compressed,int(old[0][1]),int(new[0][1]),int(new[0][2])))
    assert all(r[0][0]=="err" for r in run(data,w*h-1));count+=1
 for kind in cases["negative"]:
  data,_=repack(fixtures[0].read_bytes(),6,3,kind);assert all(r[0][0]=="err" for r in run(data,4_194_304)),kind
 extra,_=repack(fixtures[0].read_bytes(),6,3,"pre-adler-extra");actual=run(extra,4_194_304);expected=Image.open(fixtures[0]).convert("RGBA").tobytes()
 assert actual[0][0][0]=="ok" and actual[0][1]==expected and actual[1][0][0]=="err"
 ordinary,_=repack((gen/"ordinary-rgba.png").read_bytes(),6,3,"pre-adler-extra");assert all(r[0][0]=="err" for r in run(ordinary,4_194_304))
 padded,_=repack(fixtures[1].read_bytes(),6,1,"nonzero-padding");assert all(r[0][0]=="ok" and r[1]==bytes(4) for r in run(padded,1))
 splitrows=scope["chunks_of"](extra);badstream=b"".join(body for kind,body in splitrows if kind==b"IDAT")
 try:zlib.decompress(badstream);raise AssertionError("independent zlib accepted extra bytes")
 except zlib.error:pass
 canonical=b"".join(body for kind,body in scope["chunks_of"](fixtures[0].read_bytes()) if kind==b"IDAT");raw=zlib.decompress(canonical)
 inp=work/"contiguous.png";inp.write_bytes(extra)
 for exe in bins.values():
  out=work/"helper.raw";p=subprocess.run([str(exe),str(inp),str(out),str(len(raw)),"contiguous"],capture_output=True,text=True,check=True);assert p.stdout.strip()=="ok" and out.read_bytes()==raw
  p=subprocess.run([str(exe),str(inp),str(out),str(len(raw)-1),"contiguous"],capture_output=True,text=True,check=True);assert p.stdout.startswith("err ")
 print(json.dumps({"validCases":count,"oneShortPixel":count,"invalidCases":5,"preAdlerExtra":"baseline cold accepts; strict candidate and streamed reject","paddingBits":"six nonzero padding bits accepted","contiguousHelper":"surplus accepted and one-short raw rejected","representativeAllocations":observed[:5],"idatOwnedCapacity":"unchanged contiguous buffer","metadata":"same measured chunk descriptor capacity","oracle":["Pillow","Python zlib"],"wasip2":"metadata only"}))
