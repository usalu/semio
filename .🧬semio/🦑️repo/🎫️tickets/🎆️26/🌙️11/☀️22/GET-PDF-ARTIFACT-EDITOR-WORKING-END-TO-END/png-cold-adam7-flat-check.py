from pathlib import Path
import difflib,json,struct,subprocess,sys,tempfile,zlib
from PIL import Image
import fitz

ticket=Path(__file__).parent
src=(ticket/"png-adam7-cold-mounted-check.py").read_text();scope={"__file__":str(ticket/"png-adam7-cold-mounted-check.py")};exec(src[:src.index("assert sys.argv[1:]")],scope)
scan=scope["scan"];codec=(scope["pixels"]/"📤️png-encoding-core/🦀️.rs").read_text()
def replace(s,a,b):assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def candidate_scan(s):
 s=replace(s,"    Queued(std::collections::VecDeque<Vec<u8>>),","    Queued(std::collections::VecDeque<Vec<u8>>),\n    Whole { pixels: Vec<u8>, next_y: usize },")
 s=replace(s,"struct PngScanlineStream {","enum PngAdam7Pixels { Rows(Vec<Vec<u8>>), Whole(Vec<u8>) }\n\nstruct PngScanlineStream {")
 s=replace(s,"        Self::from_vec_with_pixel_limit(data, usize::MAX)","        Self::from_vec_with_mode(data, usize::MAX, false)")
 old="    pub(super) fn from_vec_with_pixel_limit(data: Vec<u8>, maximum_pixels: usize) -> Result<Self, RasterError> {"
 new=old+"\n        Self::from_vec_with_mode(data, maximum_pixels, true)\n    }\n\n    fn from_vec_with_mode(data: Vec<u8>, maximum_pixels: usize, whole: bool) -> Result<Self, RasterError> {"
 s=replace(s,old,new)
 s=replace(s,"Self::interlaced(&data, ihdr, &palette, &palette_alpha, gray_trans, rgb_trans, raw_extent)","Self::interlaced(&data, ihdr, &palette, &palette_alpha, gray_trans, rgb_trans, raw_extent, whole)")
 s=replace(s,"rgb_trans: Option<(u32, u32, u32)>, raw_extent: usize) -> Result<Self, RasterError> {","rgb_trans: Option<(u32, u32, u32)>, raw_extent: usize, whole: bool) -> Result<Self, RasterError> {")
 old="        let mut rgba_rows: Vec<Vec<u8>> = (0..height).map(|_| vec![0u8; width as usize * 4]).collect();"
 new="""        let stride = (width as usize).checked_mul(4).ok_or_else(|| RasterError::Codec("PNG output extent overflow".into()))?;
        let mut rgba = if whole {
            let extent = stride.checked_mul(height as usize).ok_or_else(|| RasterError::Codec("PNG output extent overflow".into()))?;
            let mut pixels = Vec::new();
            pixels.try_reserve_exact(extent).map_err(|_| RasterError::Codec("PNG output buffer could not be allocated".into()))?;
            pixels.resize(extent, 0);
            PngAdam7Pixels::Whole(pixels)
        } else {
            PngAdam7Pixels::Rows((0..height).map(|_| vec![0u8; stride]).collect())
        };"""
 s=replace(s,old,new)
 old="""                let y = sy + j as u32 * sty;
                for i in 0..pw as usize {"""
 new="""                let y = sy + j as u32 * sty;
                let target = match &mut rgba {
                    PngAdam7Pixels::Rows(rows) => rows[y as usize].as_mut_slice(),
                    PngAdam7Pixels::Whole(pixels) => &mut pixels[y as usize * stride..(y as usize + 1) * stride],
                };
                for i in 0..pw as usize {"""
 s=replace(s,old,new)
 s=replace(s,"rgba_rows[y as usize][x * 4..x * 4 + 4].copy_from_slice(&px);","target[x * 4..x * 4 + 4].copy_from_slice(&px);")
 s=replace(s,"        Ok(Self { width, height, rows: PngScanlineSource::Queued(rgba_rows.into()) })", """        let rows = match rgba {
            PngAdam7Pixels::Rows(rows) => PngScanlineSource::Queued(rows.into()),
            PngAdam7Pixels::Whole(pixels) => PngScanlineSource::Whole { pixels, next_y: 0 },
        };
        Ok(Self { width, height, rows })""")
 marker="    pub fn width(&self) -> u32 {"
 method="""    pub(super) fn take_interlaced_pixels(&mut self) -> Option<Vec<u8>> {
        let PngScanlineSource::Whole { pixels, next_y } = &mut self.rows else { return None };
        if *next_y != 0 { return None; }
        *next_y = self.height as usize;
        Some(std::mem::take(pixels))
    }

"""
 s=replace(s,marker,method+marker)
 marker="            PngScanlineSource::Queued(queue) => return Ok(queue.pop_front().map_or(PngScanlineStep::Done, PngScanlineStep::Row)),"
 extra="""            PngScanlineSource::Whole { pixels, next_y } => {
                if *next_y >= height as usize { return Ok(PngScanlineStep::Done); }
                let stride = width as usize * 4;
                let row = pixels[*next_y * stride..(*next_y + 1) * stride].to_vec();
                *next_y += 1;
                return Ok(PngScanlineStep::Row(row));
            }"""
 return replace(s,marker,marker+"\n"+extra)
def candidate_codec(s):
 anchor="    let mut pixels = Vec::new();\n    pixels.try_reserve_exact(extent).map_err(|_| RasterError::Codec(\"PNG output buffer could not be allocated\".into()))?;"
 replacement="""    if let Some(pixels) = source.take_interlaced_pixels() {
        if pixels.len() != extent { return Err(RasterError::Codec("PNG decoded extent mismatch".into())); }
        return Ok(RasterImage { width, height, pixels });
    }
"""+anchor
 return replace(s,anchor,replacement)
assert sys.argv[1:] in ([],["--mounted"])
mounted=sys.argv[1:]==["--mounted"]
if mounted:
 import hashlib
 hashes=json.loads((ticket/"🗑️generated/png-flat-mount-hashes.json").read_text())
 assert hashlib.sha256(scan.encode()).hexdigest()==hashes["scan"],"live scanline differs from staged candidate"
 assert hashlib.sha256(codec.encode()).hexdigest()==hashes["codec"],"live codec differs from staged candidate"
 old_full=(ticket/"🗑️generated/png-flat-pre-mount.rs").read_text()
 new_full=scope["setup"](True)
else:
 new_scan=candidate_scan(scan);new_codec=candidate_codec(codec)
 old_input=scope["extract"](codec,"fn","decode_png_input(");new_input=scope["extract"](new_codec,"fn","decode_png_input(")
 old_full=scope["setup"](True)
 scope["scan"]=new_scan
 new_full=scope["setup"](True)
 new_full=replace(new_full,old_input,new_input)
new_full=replace(new_full,"            PngAdam7Pixels::Whole(pixels)\n", "            FLAT_PTR.store(pixels.as_ptr() as usize, Ordering::SeqCst);\n            PngAdam7Pixels::Whole(pixels)\n")
common="""static FLAT_PTR:AtomicUsize=AtomicUsize::new(0);
static REFUSE:AtomicUsize=AtomicUsize::new(0);
struct RefusingAllocator;
unsafe impl std::alloc::GlobalAlloc for RefusingAllocator {
 unsafe fn alloc(&self,layout:std::alloc::Layout)->*mut u8 {if layout.size()==REFUSE.load(Ordering::SeqCst){return std::ptr::null_mut()} unsafe{std::alloc::GlobalAlloc::alloc(&std::alloc::System,layout)}}
 unsafe fn dealloc(&self,ptr:*mut u8,layout:std::alloc::Layout){unsafe{std::alloc::GlobalAlloc::dealloc(&std::alloc::System,ptr,layout)}}
}
#[global_allocator] static ALLOCATOR:RefusingAllocator=RefusingAllocator;
"""
main="""fn main(){
 let args:Vec<_>=std::env::args_os().collect();let bytes=std::fs::read(&args[1]).unwrap();let max=args[3].to_str().unwrap().parse::<usize>().unwrap();
 FLAT_PTR.store(0,Ordering::SeqCst);let mut cold=None;let owned=bytes.clone();
 if args[5]=="deny"{REFUSE.store(max*4,Ordering::SeqCst);}
 let result=decode_png_owned(owned,max);REFUSE.store(0,Ordering::SeqCst);
 match result{
  Ok(image)=>{
   #[cfg(flat)] if bytes[28]==1 {assert_eq!(FLAT_PTR.load(Ordering::SeqCst),image.pixels.as_ptr() as usize);}
   std::fs::write(&args[2],&image.pixels).unwrap();println!("ok {} {}",image.width,image.height);cold=Some(image.pixels);
  },
  Err(error)=>println!("err {:?}",error),
 }
 let mut rows=PngScanlineDecoder::from_vec(bytes).unwrap();
 let width=rows.width();let height=rows.height();
 #[cfg(flat)] if FLAT_PTR.load(Ordering::SeqCst)!=0 {assert!(matches!(rows.rows,PngScanlineSource::Queued(_)));}
 let mut out=Vec::new();let mut turn=0;loop{turn+=1;match rows.step([1,37,4096][turn%3]).unwrap(){PngScanlineStep::Pending=>{},PngScanlineStep::Row(row)=>out.extend(row),PngScanlineStep::Done=>break}}
 assert_eq!(out.len(),width as usize*height as usize*4);assert_eq!(Some(out),cold);
}"""
main=main.replace(" let mut rows=PngScanlineDecoder::from_vec(bytes).unwrap();", " if args[4]==\"valid\" {\n let mut rows=PngScanlineDecoder::from_vec(bytes).unwrap();").replace(" assert_eq!(out.len(),width as usize*height as usize*4);assert_eq!(Some(out),cold);\n}"," assert_eq!(out.len(),width as usize*height as usize*4);assert_eq!(Some(out),cold);\n }\n}")
def write_chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
ADAM=((0,0,8,8),(4,0,8,8),(0,4,4,8),(2,0,4,4),(0,2,2,4),(1,0,2,2),(0,1,1,2))
def png_fixture(w,h,color,depth,key=None):
 spp={0:1,2:3,4:2,6:4}[color];maxv=(1<<depth)-1
 pixels=[tuple(((x*31+y*47+k*67)*257 if depth==16 else x*31+y*47+k*67)% (maxv+1) for k in range(spp)) for y in range(h) for x in range(w)]
 if key is not None:pixels[0]=tuple(key)+(pixels[0][len(key):] if len(key)<spp else ())
 raw=bytearray()
 for sx,sy,dx,dy in ADAM:
  xs=range(sx,w,dx);ys=range(sy,h,dy)
  if len(xs)==0 or len(ys)==0:continue
  for y in ys:
   raw.append(0);samples=[value for x in xs for value in pixels[y*w+x]]
   if depth<8:
    accumulator=0;bits=0
    for value in samples:
     accumulator=(accumulator<<depth)|value;bits+=depth
     if bits==8:raw.append(accumulator);accumulator=0;bits=0
    if bits:raw.append(accumulator<<(8-bits))
   else:
    for value in samples:raw.extend(value.to_bytes(depth//8,"big"))
 ihdr=struct.pack(">IIBBBBB",w,h,depth,color,0,0,1);parts=[write_chunk(b"IHDR",ihdr)]
 if key is not None:parts.append(write_chunk(b"tRNS",b"".join(v.to_bytes(2,"big") for v in key)))
 parts.extend((write_chunk(b"IDAT",zlib.compress(raw)),write_chunk(b"IEND",b"")))
 return b"\x89PNG\r\n\x1a\n"+b"".join(parts)
def split_idat(png):
 out=bytearray(b"\x89PNG\r\n\x1a\n")
 for ty,body in scope["chunks_of"](png):
  if ty==b"IDAT":
   for at in range(0,len(body),11):out+=write_chunk(ty,body[at:at+11])
  else:out+=write_chunk(ty,body)
 return bytes(out)
def malformed(png,kind):
 if kind=="palette":
  out=bytearray(b"\x89PNG\r\n\x1a\n")
  for ty,body in scope["chunks_of"](png):out+=write_chunk(ty,body[:3] if ty==b"PLTE" else body[:1] if ty==b"tRNS" else body)
  return bytes(out)
 if kind=="truncated":return png[:-3]
 if kind=="crc":
  out=bytearray(png);out[-5]^=1;return bytes(out)
 rows=scope["chunks_of"](png);raw=zlib.decompress(b"".join(body for ty,body in rows if ty==b"IDAT"))
 if kind=="short-raw":raw=raw[:-1]
 elif kind=="long-raw":raw+=b"\0"
 elif kind=="filter":raw=bytes([5])+raw[1:]
 else:raise AssertionError(kind)
 out=bytearray(b"\x89PNG\r\n\x1a\n")
 for ty,body in rows:out+=write_chunk(ty,zlib.compress(raw) if ty==b"IDAT" else body)
 return bytes(out)
gen=ticket/"🗑️generated"
with tempfile.TemporaryDirectory(prefix="png-flat-proof-",dir=gen) as d:
 work=Path(d);bins={};compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings"]
 for mode,text in (("baseline",old_full),("flat",new_full)):
  rs=work/(mode+".rs");rs.write_text(text[:text.index("fn main(){")]+common+main);exe=work/(mode+(".exe" if sys.platform=="win32" else ""));bins[mode]=exe
  flags=["--cfg","flat"] if mode=="flat" else []
  subprocess.run(compiler+flags+["--target","wasm32-wasip2","--emit=metadata","--crate-type=lib",str(rs),"-o",str(work/(mode+".rmeta"))],check=True)
  subprocess.run(compiler+flags+["-C","opt-level=1",str(rs),"-o",str(exe)],check=True)
 fixtures=[(gen/"adam7-37x33.png").read_bytes(),(gen/"adam7-1x1.png").read_bytes(),(gen/"adam7-indexed.png").read_bytes(),(gen/"ordinary-rgba.png").read_bytes()]
 fixtures += [png_fixture(17,13,0,1,[1]),png_fixture(17,13,0,2,[2]),png_fixture(17,13,0,4,[9]),png_fixture(17,13,0,8,[93]),png_fixture(17,13,2,8,[10,20,30]),png_fixture(17,13,4,8),png_fixture(17,13,6,8),png_fixture(9,7,2,16),png_fixture(9,7,6,16)]
 fixtures += [split_idat(fixtures[0]),split_idat(fixtures[2])]
 declared=json.loads((ticket/"png-cold-adam7-flat-cases.json").read_text())
 assert len(fixtures)==len(declared["cases"])
 for png,case in zip(fixtures,declared["cases"]):
  assert (int.from_bytes(png[16:20],"big"),int.from_bytes(png[20:24],"big"),png[24],png[25],png[28])==(case["width"],case["height"],case["depth"],case["color"],case["interlace"]),case
 def run(data,maximum,valid,deny=False):
  inp=work/"in.png";inp.write_bytes(data);result=[]
  for mode,exe in bins.items():
   out=work/(mode+".rgba");p=subprocess.run([str(exe),str(inp),str(out),str(maximum),"valid" if valid else "invalid","deny" if deny else "allow"],capture_output=True,text=True,check=True)
   result.append((p.stdout,out.read_bytes() if p.stdout.startswith("ok") else None))
  assert result[0]==result[1],result
  return result[0]
 for png in fixtures:
  image=Image.open(__import__("io").BytesIO(png)).convert("RGBA");w,h=image.size
  result=run(png,w*h,True);assert result[0].startswith("ok")
  actual=result[1];reference=image.tobytes()
  if png[25]==0 and png[24] in (2,4):
   assert all(actual[i:i+3]==reference[i:i+3] for i in range(0,len(actual),4))
   pix=fitz.Pixmap(png);assert pix.n==2
   expected=bytes(value for i in range(0,len(actual),4) for value in (actual[i] if actual[i+3] else 0,actual[i+3]))
   assert pix.samples==expected
  else:assert actual==reference,(w,h,png[24:29])
  assert run(png,w*h-1,False)[0].startswith("err")
 denied=run(fixtures[0],37*33,False,True)[0]
 assert "PNG output buffer could not be allocated" in denied,denied
 assert run(malformed(fixtures[2],"palette"),4_194_304,False)[0].startswith("err")
 for kind in ("truncated","crc","short-raw","long-raw","filter"):
  assert run(malformed(fixtures[0],kind),4_194_304,False)[0].startswith("err"),kind
 print(json.dumps({"validCases":len(fixtures),"oneShortPixel":len(fixtures),"corruptCases":6,"physicalOutputAllocationRefusal":1,"originalRowQueue":"all valid fixtures, 1/37/4096 steps","oracle":"Pillow and MuPDF gray transparency","flatPointer":"allocation equals final RasterImage pointer","native":"passed","wasip2":"metadata only","mode":"mounted exact" if mounted else "ticket candidate"}))
