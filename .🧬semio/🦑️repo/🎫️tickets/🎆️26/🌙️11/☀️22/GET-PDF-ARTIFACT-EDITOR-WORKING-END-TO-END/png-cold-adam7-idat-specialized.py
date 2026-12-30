from pathlib import Path
import difflib,json,struct,subprocess,sys,tempfile,zlib
from PIL import Image

ticket=Path(__file__).parent
source=(ticket/"png-adam7-cold-mounted-check.py").read_text();scope={"__file__":str(ticket/"png-adam7-cold-mounted-check.py")};exec(source[:source.index("assert sys.argv[1:]")],scope)
scan=scope["scan"];deflate=scope["pixel_deflate"]
def replace(text,old,new):
 assert text.count(old)==1,(old,text.count(old));return text.replace(old,new)
def segmented_deflate(text):
 start=text.index("struct BitReader<\u0027a> {");end=text.index("//#endregion BitIo",start)
 reader="""trait ByteSource {
    fn take_span(&mut self, maximum: usize) -> Option<&[u8]>;
}
struct ByteSegments<\u0027a, I: Iterator<Item = &\u0027a [u8]>> { parts: I, rest: &\u0027a [u8] }
impl<\u0027a, I: Iterator<Item = &\u0027a [u8]>> ByteSource for ByteSegments<\u0027a, I> {
    fn take_span(&mut self, maximum: usize) -> Option<&[u8]> {
        while self.rest.is_empty() { self.rest = self.parts.next()?; }
        let count = maximum.min(self.rest.len());
        let (head, tail) = self.rest.split_at(count);
        self.rest = tail;
        Some(head)
    }
}
struct BitReader<\u0027a> { source: &\u0027a mut dyn ByteSource, remaining: usize, cur: u8, nbits: u8 }
impl<\u0027a> BitReader<\u0027a> {
    fn new(source: &\u0027a mut dyn ByteSource, remaining: usize) -> Self { Self { source, remaining, cur: 0, nbits: 0 } }
    fn read_span(&mut self, maximum: usize) -> Option<&[u8]> {
        if self.remaining == 0 { return None; }
        let bytes = self.source.take_span(maximum.min(self.remaining))?;
        self.remaining -= bytes.len();
        Some(bytes)
    }
    fn read_byte(&mut self) -> Option<u8> { self.read_span(1).map(|bytes| bytes[0]) }
    fn read_bits(&mut self, count: u8) -> Result<u32, String> {
        let mut out = 0u32;
        for i in 0..count {
            if self.nbits == 0 {
                self.cur = self.read_byte().ok_or("unexpected end of deflate stream")?;
                self.nbits = 8;
            }
            let bit = (self.cur & 1) as u32;
            self.cur >>= 1;
            self.nbits -= 1;
            out |= bit << i;
        }
        Ok(out)
    }
    fn align_byte(&mut self) { self.nbits = 0; self.cur = 0; }
}
"""
 text=text[:start]+reader+text[end:]
 old=scope["extract"](text,"fn","inflate_block_stored(")
 new="""fn inflate_block_stored(br: &mut BitReader<\u0027_>, out: &mut Vec<u8>, maximum: usize) -> Result<(), String> {
    br.align_byte();
    let mut header = [0; 4];
    for slot in &mut header { *slot = br.read_byte().ok_or("truncated stored block")?; }
    let len = u16::from_le_bytes([header[0], header[1]]);
    let nlen = u16::from_le_bytes([header[2], header[3]]);
    if len ^ 0xFFFF != nlen { return Err("stored block LEN/NLEN mismatch".into()); }
    let count = len as usize;
    if count > br.remaining { return Err("truncated stored payload".into()); }
    if count > maximum.saturating_sub(out.len()) { return Err("DEFLATE output exceeds limit".into()); }
    out.try_reserve(count).map_err(|_| "DEFLATE output allocation refused")?;
    let mut remaining = count;
    while remaining > 0 {
        let bytes = br.read_span(remaining).ok_or("truncated stored payload")?;
        out.extend_from_slice(bytes);
        remaining -= bytes.len();
    }
    Ok(())
}"""
 text=replace(text,old,new)
 old=scope["extract"](text,"fn","inflate_raw(")
 new=old.replace("fn inflate_raw(data: &[u8], maximum: usize)","fn inflate_raw(br: &mut BitReader<\u0027_>, maximum: usize)").replace("    let mut br = BitReader::new(data);\n","").replace("&mut br", "br")
 text=replace(text,old,new)
 old=scope["extract"](text,"fn","zlib_decompress_bounded(")
 new="""fn zlib_decompress_bounded(data: &[u8], maximum: usize) -> Result<Vec<u8>, String> {
    zlib_decompress_bounded_iter(std::iter::once(data), data.len(), maximum, false)
}

pub(super) fn zlib_decompress_bounded_parts(chunks: &[([u8; 4], &[u8])], maximum: usize) -> Result<Vec<u8>, String> {
    let length = chunks.iter().filter(|(kind, _)| *kind == *b"IDAT").try_fold(0usize, |n, (_, bytes)| n.checked_add(bytes.len())).ok_or("zlib input extent overflow")?;
    zlib_decompress_bounded_iter(chunks.iter().filter_map(|(kind, bytes)| (*kind == *b"IDAT").then_some(*bytes)), length, maximum, true)
}

fn zlib_decompress_bounded_iter<\u0027a, I: Iterator<Item = &\u0027a [u8]>>(parts: I, length: usize, maximum: usize, strict: bool) -> Result<Vec<u8>, String> {
    if length < 6 { return Err("zlib stream too short".into()); }
    let mut source = ByteSegments { parts, rest: &[] };
    let cmf = source.take_span(1).ok_or("zlib stream too short")?[0];
    let flg = source.take_span(1).ok_or("zlib stream too short")?[0];
    if (cmf & 0x0F) != 8 { return Err("unsupported zlib compression method".into()); }
    if !((cmf as u16) * 256 + flg as u16).is_multiple_of(31) { return Err("zlib CMF/FLG check failed".into()); }
    if flg & 0x20 != 0 { return Err("zlib preset dictionary not supported".into()); }
    let mut reader = BitReader::new(&mut source, length - 6);
    let out = inflate_raw(&mut reader, maximum)?;
    if strict && reader.remaining != 0 { return Err("zlib stream length does not match its deflate data".into()); }
    while reader.remaining > 0 { reader.read_span(usize::MAX).ok_or("truncated deflate input")?; }
    let mut trailer = [0; 4];
    for byte in &mut trailer { *byte = source.take_span(1).ok_or("zlib trailer truncated")?[0]; }
    let expect = u32::from_be_bytes(trailer);
    let got = adler32(&out);
    if got != expect { return Err(format!("adler32 mismatch: expected {expect:#010x}, got {got:#010x}")); }
    Ok(out)
}"""
 text=replace(text,old,new)
 text=text.replace("struct BitReader<'a> { source: &'a mut dyn ByteSource", "struct BitReader<'a, S: ByteSource> { source: &'a mut S")
 text=text.replace("impl<'a> BitReader<'a> {", "impl<'a, S: ByteSource> BitReader<'a, S> {")
 text=text.replace("fn new(source: &'a mut dyn ByteSource", "fn new(source: &'a mut S")
 text=text.replace("BitReader<'_>", "BitReader<'_, impl ByteSource>")
 text=replace(text,"struct ByteSegments<","struct ByteSlice<'a> { rest: &'a [u8] }\nimpl ByteSource for ByteSlice<'_> {\n    fn take_span(&mut self, maximum: usize) -> Option<&[u8]> {\n        if self.rest.is_empty() { return None; }\n        let count = maximum.min(self.rest.len());\n        let (head, tail) = self.rest.split_at(count);\n        self.rest = tail;\n        Some(head)\n    }\n}\nstruct ByteSegments<")
 text=replace(text,"zlib_decompress_bounded_iter(std::iter::once(data), data.len(), maximum, false)","zlib_decompress_bounded_source(ByteSlice { rest: data }, data.len(), maximum, false)")
 text=replace(text,"    if length < 6 { return Err(\"zlib stream too short\".into()); }\n    let mut source = ByteSegments { parts, rest: &[] };","    zlib_decompress_bounded_source(ByteSegments { parts, rest: &[] }, length, maximum, strict)\n}\n\nfn zlib_decompress_bounded_source(mut source: impl ByteSource, length: usize, maximum: usize, strict: bool) -> Result<Vec<u8>, String> {\n    if length < 6 { return Err(\"zlib stream too short\".into()); }")
 return text
def segmented_scan(text):
 old="""        let mut idat = Vec::new();
        for &(ty, chunk) in &chunks {
            if ty == *b"IDAT" {
                idat.extend_from_slice(chunk);
            }
        }
        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;"""
 new="""        let raw = deflate::zlib_decompress_bounded_parts(&chunks, raw_extent).map_err(RasterError::Codec)?;"""
 return replace(text,old,new)
new_scan=segmented_scan(scan);new_deflate=segmented_deflate(deflate)
if sys.argv[1:]==["--prepare"]:
 gen=ticket/"🗑️generated";gen.mkdir(exist_ok=True)
 patch=[]
 for name,before,after in (("scanline",scan,new_scan),("deflate",deflate,new_deflate)):
  patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+name,tofile="b/"+name))
 (gen/"png-idat-specialized-proposal.patch").write_text("".join(patch))
 print("prepared source-derived proposal; no build was launched")
 sys.exit(0)
if sys.argv[1:]!=["--run"]:raise SystemExit("use --prepare for source-only staging or --run after explicit scheduling")
old_scan=replace(scan,"        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;","        IDAT_CAP.store(idat.capacity(), Ordering::SeqCst);\n        let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;")
old_scan=replace(old_scan,"        let chunks = read_chunks(data).map_err(RasterError::Codec)?;","        let chunks = read_chunks(data).map_err(RasterError::Codec)?;\n        META_CAP.store(chunks.capacity() * std::mem::size_of::<PngChunk>(), Ordering::SeqCst);")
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
    assert int(old[0][1])>=compressed and int(new[0][1])==0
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
 print(json.dumps({"validCases":count,"oneShortPixel":count,"invalidCases":5,"preAdlerExtra":"baseline cold accepts; strict candidate and streamed reject","paddingBits":"six nonzero padding bits accepted","contiguousHelper":"surplus accepted and one-short raw rejected","representativeAllocations":observed[:5],"idatOwnedCapacity":"baseline >= compressed; segmented zero","metadata":"same measured chunk descriptor capacity","oracle":["Pillow","Python zlib"],"wasip2":"metadata only"}))
