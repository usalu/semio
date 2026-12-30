from pathlib import Path
import json,subprocess,sys,tempfile
from PIL import Image
import fitz

ticket=Path(__file__).parent
source=(ticket/"png-adam7-cold-mounted-check.py").read_text()
scope={"__file__":str(ticket/"png-adam7-cold-mounted-check.py")}
exec(source[:source.index("assert sys.argv[1:]")],scope)
generated=ticket/"🗑️generated"
root=Path.cwd()
picture=(root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs").read_text()
assert "decode_png_owned(data, PICTURE_SOURCE_PIXELS as usize)" in picture
assert "png_adam7_raw_extent(&ihdr)?" in scope["scan"]
assert "pub fn decode_png_owned(data: Vec<u8>, maximum_pixels: usize)" in (scope["pixels"]/"📤️png-encoding-core/🦀️.rs").read_text()
images=[generated/"adam7-37x33.png",generated/"adam7-1x1.png",generated/"adam7-indexed.png",generated/"ordinary-rgba.png"]
specs={row["fixture"]:row for row in json.loads((ticket/"png-adam7-cold-cases.json").read_text())}
jco=root/"node_modules/@bytecodealliance/jco/dist/jco.js"
assert jco.exists(),"existing Jco unavailable"
with tempfile.TemporaryDirectory(prefix="adam7-mounted-wasi-",dir=generated) as d:
 work=Path(d);rows=[];block_types=set()
 for path in images:
  for level in (0,1,9):
   png,raw=scope["reencode"](path.read_bytes(),level)
   inp=work/("input-"+str(len(rows))+".png");inp.write_bytes(png)
   image=Image.open(inp).convert("RGBA");width,height=image.size;expected=image.tobytes();spec=specs[path.name]
   assert (width,height,len(raw),png[28],png[25],png[24])==(spec["width"],spec["height"],spec["rawBytes"],spec["interlace"],spec["colorType"],spec["bitDepth"])
   pix=fitz.Pixmap(str(inp));assert pix.n==4
   premultiplied=bytearray(expected)
   for at in range(0,len(premultiplied),4):
    alpha=premultiplied[at+3];assert alpha in (0,255)
    if alpha==0:premultiplied[at:at+3]=bytes(3)
   assert pix.samples==premultiplied,(path,level)
   stream=b"".join(body for kind,body in scope["chunks_of"](png) if kind==b"IDAT");block_types.add((stream[2]>>1)&3)
   rgba=work/("expected-"+str(len(rows))+".rgba");rgba.write_bytes(expected)
   rows.append((inp.resolve(),rgba.resolve(),width*height,len(raw),bool(png[28])))
 assert len(rows)==12 and block_types=={0,1,2}
 def rust_bytes(path):return "include_bytes!("+json.dumps(str(path),ensure_ascii=False)+")"
 cases="\n".join("    ("+rust_bytes(inp)+","+rust_bytes(out)+","+str(pixels)+","+str(raw)+","+str(interlace).lower()+")," for inp,out,pixels,raw,interlace in rows)
 main="""fn main(){
 let cases:&[(&[u8],&[u8],usize,usize,bool)]=&[
__CASES__
 ];
 for (bytes,expected,max_pixels,raw_size,interlaced) in cases.iter().copied(){
  let ihdr=parse_ihdr(&bytes[16..29]).unwrap();
  #[cfg(bounded)]{
   assert_eq!(png_cold_raw_extent(&ihdr,max_pixels,raw_size),Ok(raw_size));
   assert_eq!(png_cold_raw_extent(&ihdr,max_pixels-1,raw_size),Err(PngColdBoundError::PixelLimit));
   assert_eq!(png_cold_raw_extent(&ihdr,max_pixels,raw_size-1),Err(PngColdBoundError::RawLimit));
   let before=INTERLACED_STARTS.load(Ordering::SeqCst);
   assert!(matches!(decode_png_owned(bytes.to_vec(),max_pixels-1),Err(RasterError::Codec(message)) if message=="PNG pixel limit exceeded"));
   assert_eq!(INTERLACED_STARTS.load(Ordering::SeqCst),before);
   let mut idat=Vec::new();for(kind,body) in read_chunks(bytes).unwrap(){if kind==*b"IDAT"{idat.extend_from_slice(body)}}
   assert_eq!(deflate::zlib_decompress_bounded(&idat,raw_size).unwrap().len(),raw_size);
   assert!(deflate::zlib_decompress_bounded(&idat,raw_size-1).is_err());
   let image=decode_png_owned(bytes.to_vec(),max_pixels).unwrap();
   assert_eq!(image.pixels,expected);assert_eq!(image.width as usize*image.height as usize,max_pixels);
   assert_eq!(INTERLACED_STARTS.load(Ordering::SeqCst)-before,usize::from(interlaced));
  }
  #[cfg(not(bounded))]{let image=decode_png(bytes).unwrap();assert_eq!(image.pixels,expected);assert_eq!(image.width as usize*image.height as usize,max_pixels);}
 }
 println!("{}-cases={}",if cfg!(bounded){"mounted"}else{"baseline"},cases.len());
} """.replace("__CASES__",cases)
 for mode in ("original","bounded"):
  full=(generated/"png-cold-pre-bound-baseline.rs").read_text() if mode=="original" else scope["setup"](True)
  assert full.count("fn main(){")==1
  rs=work/(mode+".rs");rs.write_text(full[:full.index("fn main(){")]+main)
  compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings","--target","wasm32-wasip2","-C","opt-level=1"]
  if mode=="bounded":compiler += ["--cfg","bounded"]
  component=work/(mode+".wasm");subprocess.run(compiler+[str(rs),"-o",str(component)],check=True)
  result=subprocess.run(["node",str(jco),"run",str(component),"--jco-dir",str(work/(mode+"-jco"))],capture_output=True,text=True,timeout=90,check=True)
  print(result.stdout.strip());assert result.stdout.strip()==("baseline-cases=12" if mode=="original" else "mounted-cases=12")
 print("Jco Preview 2: 12 cases, independent zlib/Pillow/MuPDF, exact and one-short policies, DEFLATE types 0/1/2")
