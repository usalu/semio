from pathlib import Path
import json,struct,subprocess,sys,tempfile,zlib
from PIL import Image
import fitz
proposal_scope={"__file__":str(Path(__file__).parent/"png-adam7-cold-patch.py")}
proposal_source=(Path(__file__).parent/"png-adam7-cold-patch.py").read_text()
exec(proposal_source[:proposal_source.index("files = ")], proposal_scope)
def proposal_scanline(text):
    return proposal_scope["scanline"](text)

root=Path.cwd()
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
pixels=root/"🧰️framework/🔨️modules/🔲️pixels"
deflate_root=root/"🧰️framework/🔨️modules/🗜️deflate"
scan=(pixels/"🔄️scanline-decoder/🦀️.rs").read_text()
chunks=(pixels/"🧱️png-chunks-and-header/🦀️.rs").read_text()
filters=(pixels/"🧮️png-filters-and-samples/🦀️.rs").read_text()
checksums=(pixels/"🦀️.rs").read_text()
pixel_deflate=(pixels/"🗜️deflate/🦀️.rs").read_text()
def extract(text,kind,name):
    start=text.index(kind+" "+name);op=text.index("{",start);depth=0
    for i in range(op,len(text)):
        if text[i]=="{":depth+=1
        if text[i]=="}":
            depth-=1
            if depth==0:return text[start:i+1]
    raise AssertionError(name)
def replace(text,old,new):
    assert text.count(old)==1,(old,text.count(old))
    return text.replace(old,new)

def bounded_scanline(text):
    signature="    pub fn from_vec(data: Vec<u8>) -> Result<Self, RasterError> {"
    replacement="""    pub fn from_vec(data: Vec<u8>) -> Result<Self, RasterError> {
        Self::from_vec_with_limits(data, usize::MAX, usize::MAX)
    }
    pub fn new_with_limits(data: &[u8], maximum_pixels: usize, maximum_raw: usize) -> Result<Self, RasterError> {
        Self::from_vec_with_limits(data.to_vec(), maximum_pixels, maximum_raw)
    }
    pub fn from_vec_with_limits(data: Vec<u8>, maximum_pixels: usize, maximum_raw: usize) -> Result<Self, RasterError> {"""
    text=replace(text,signature,replacement)
    anchor='        let ihdr = ihdr.ok_or_else(|| RasterError::Codec("png: missing IHDR".into()))?;'
    text=replace(text,anchor,anchor+'\n        let expected_raw = png_cold_raw_extent(&ihdr, maximum_pixels, maximum_raw).map_err(|error| RasterError::Codec(format!("PNG limit: {error:?}")))?;')
    text=replace(text,"Self::interlaced(&data, ihdr, &palette, &palette_alpha, gray_trans, rgb_trans)","Self::interlaced(&data, ihdr, &palette, &palette_alpha, gray_trans, rgb_trans, expected_raw)")
    old="fn interlaced(data: &[u8], ihdr: Ihdr, palette: &[[u8; 3]], palette_alpha: &[u8], gray_trans: Option<u32>, rgb_trans: Option<(u32, u32, u32)>) -> Result<Self, RasterError> {"
    text=replace(text,old,old.replace(") -> Result<Self",", expected_raw: usize) -> Result<Self"))
    old="let raw = deflate::zlib_decompress(&idat).map_err(RasterError::Codec)?;"
    text=replace(text,old,'let raw = deflate::zlib_decompress_bounded(&idat, expected_raw).map_err(RasterError::Codec)?;\n        if raw.len() != expected_raw { return Err(RasterError::Codec("PNG Adam7 raw extent mismatch".into())); }')
    return text

def bounded_deflate(text):
    text=replace(text,"fn inflate_block_stored(br: &mut BitReader<'_>, out: &mut Vec<u8>)", "fn inflate_block_stored(br: &mut BitReader<'_>, out: &mut Vec<u8>, maximum: usize)")
    text=replace(text,"    out.extend_from_slice(&br.data[br.pos..end]);", '    if (len as usize) > maximum.saturating_sub(out.len()) { return Err("DEFLATE output exceeds limit".into()); }\n    out.extend_from_slice(&br.data[br.pos..end]);')
    text=replace(text,"fn inflate_codes(br: &mut BitReader<'_>, out: &mut Vec<u8>, lit: &HuffDecoder, dist: &HuffDecoder)", "fn inflate_codes(br: &mut BitReader<'_>, out: &mut Vec<u8>, lit: &HuffDecoder, dist: &HuffDecoder, maximum: usize)")
    text=replace(text,"            out.push(sym as u8);", '            if out.len() >= maximum { return Err("DEFLATE output exceeds limit".into()); }\n            out.push(sym as u8);')
    text=replace(text,"            for _ in 0..length {", '            if length > maximum.saturating_sub(out.len()) { return Err("DEFLATE output exceeds limit".into()); }\n            for _ in 0..length {')
    text=replace(text,"fn inflate_dynamic(br: &mut BitReader<'_>, out: &mut Vec<u8>)", "fn inflate_dynamic(br: &mut BitReader<'_>, out: &mut Vec<u8>, maximum: usize)")
    text=replace(text,"    inflate_codes(br, out, &lit, &dist)", "    inflate_codes(br, out, &lit, &dist, maximum)")
    text=replace(text,"fn inflate_raw(data: &[u8]) -> Result<Vec<u8>, String> {", "fn inflate_raw(data: &[u8], maximum: usize) -> Result<Vec<u8>, String> {")
    old="fn inflate_raw(data: &[u8], maximum: usize) -> Result<Vec<u8>, String> {\n    let mut br = BitReader::new(data);\n    let mut out = Vec::new();"
    text=replace(text,old,old+'\n    if maximum != usize::MAX { out.try_reserve_exact(maximum).map_err(|_| "DEFLATE output allocation refused")?; }')
    text=replace(text,"inflate_block_stored(&mut br, &mut out)?","inflate_block_stored(&mut br, &mut out, maximum)?")
    text=replace(text,"inflate_codes(&mut br, &mut out, &lit, &dist)?","inflate_codes(&mut br, &mut out, &lit, &dist, maximum)?")
    text=replace(text,"inflate_dynamic(&mut br, &mut out)?","inflate_dynamic(&mut br, &mut out, maximum)?")
    old="pub fn zlib_decompress(data: &[u8]) -> Result<Vec<u8>, String> {"
    text=replace(text,old,old+'\n    zlib_decompress_bounded(data, usize::MAX)\n}\n\npub fn zlib_decompress_bounded(data: &[u8], maximum: usize) -> Result<Vec<u8>, String> {')
    text=replace(text,"let out = inflate_raw(raw)?;","let out = inflate_raw(raw, maximum)?;")
    return text

def setup(bounded):
    driver=(ticket/"png-adam7-cold-proposal-driver.rs").read_text()
    lookup={"__ERRORS__":"📋️errors-and-tables","__BITS__":"🔁️bit-io-and-huffman","__STATE__":"🧱️inflate-state","__INFLATER__":"🚰️inflater"}
    for key,folder in lookup.items():driver=replace(driver,key,str(deflate_root/folder/"🦀️.rs"))
    code=scan
    code="\n".join(line for line in code.splitlines() if not line.startswith("//!") and line.strip()!="use super::*;").replace("pub(super) ","")
    marker=") -> Result<Self, RasterError> {\n        let chunks = read_chunks(data).map_err(RasterError::Codec)?;"
    code=replace(code,marker,') -> Result<Self, RasterError> {\n        INTERLACED_STARTS.fetch_add(1, Ordering::SeqCst);\n        let chunks = read_chunks(data).map_err(RasterError::Codec)?;')
    decomp=pixel_deflate
    decomp="\n".join(line for line in decomp.splitlines() if not line.startswith("//!"))
    table=extract(checksums,"const","CRC32_TABLE")
    ihdr=extract(chunks,"struct","Ihdr").replace("pub(super) ","")
    signature=next(line.replace("pub(super) ","") for line in chunks.splitlines() if "const PNG_SIGNATURE:" in line)
    chunk_funcs="\n".join(extract(chunks,"fn",name+"(") for name in ("read_chunks","read_chunks_from","parse_ihdr","samples_per_pixel","bpp_bytes","packed_row_bytes"))
    adam=next(line.replace("pub(super) ","") for line in filters.splitlines() if "const ADAM7:" in line)
    filter_funcs="\n".join(extract(filters,"fn",name+"(") for name in ("paeth","defilter_row","defilter_pass","unpack_samples","scale_to_8","pixel_to_rgba","adam7_pass_dims"))
    subs={"__DEFLATE__":decomp,"__IHDR__":ihdr,"__CRC__":table+";\n"+extract(checksums,"fn","crc32_update("),"__CHUNKS__":signature+"\ntype PngChunk<\u0027a> = ([u8; 4], &\u0027a [u8]);\n"+chunk_funcs,"__FILTERS__":adam+"\n"+filter_funcs,"__BOUND__":(ticket/"png-adam7-cold-bound.rs").read_text(),"__SCANLINE__":code}
    codec_source=(pixels/"📤️png-encoding-core/🦀️.rs").read_text()
    codec_code="\n".join(next(line for line in codec_source.splitlines() if name in line and "const " in line) for name in (("MAXIMUM_BLOCKING_PNG_INPUT_BYTES:","MAXIMUM_BLOCKING_PNG_PIXELS:") if bounded else ("MAXIMUM_BLOCKING_PNG_INPUT_BYTES:",)))
    codec_code+="\n"+"\n".join(extract(codec_source,"fn",name+"(") for name in ("decode_png","decode_png_owned","decode_png_input"))
    subs["__CODEC__"]=codec_code
    for key,value in subs.items():driver=replace(driver,key,value)
    return driver

def chunks_of(data):
    assert data[:8]==b"\x89PNG\r\n\x1a\n"
    at=8;rows=[]
    while at<len(data):
        n=int.from_bytes(data[at:at+4],"big");kind=data[at+4:at+8];body=data[at+8:at+8+n]
        assert zlib.crc32(kind+body)==int.from_bytes(data[at+8+n:at+12+n],"big")
        rows.append((kind,body));at+=n+12
        if kind==b"IEND":break
    return rows
def chunk(kind,body):return struct.pack(">I",len(body))+kind+body+struct.pack(">I",zlib.crc32(kind+body))
def reencode(png,level):
    rows=chunks_of(png);raw=zlib.decompress(b"".join(body for kind,body in rows if kind==b"IDAT"));packed=zlib.compress(raw,level)
    out=bytearray(b"\x89PNG\r\n\x1a\n");inserted=False
    for kind,body in rows:
        if kind==b"IDAT":
            if not inserted:
                for i in range(0,len(packed),11):out+=chunk(b"IDAT",packed[i:i+11])
                inserted=True
        else:out+=chunk(kind,body)
    return bytes(out),raw

assert sys.argv[1:] == ["--mounted"], "requires --mounted after the reviewed change is mounted"
assert "pub fn decode_png_owned(data: Vec<u8>, maximum_pixels: usize)" in (pixels/"📤️png-encoding-core/🦀️.rs").read_text()
assert "png_adam7_raw_extent(&ihdr)?" in scan
picture=(root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs").read_text()
assert "decode_png_owned(data, PICTURE_SOURCE_PIXELS as usize)" in picture
assert "const PICTURE_SOURCE_PIXELS: u64 = 4 * 1024 * 1024;" in picture
images=[generated/"adam7-37x33.png",generated/"adam7-1x1.png",generated/"adam7-indexed.png"]
ordinary=generated/"ordinary-rgba.png"
Image.open(images[0]).convert("RGBA").save(ordinary,interlace=0)
images.append(ordinary)
specs={case["fixture"]:case for case in json.loads((ticket/"png-adam7-cold-cases.json").read_text())}
cases=[]
for path in images:
    src=path.read_bytes()
    for level in (0,1,9):
        png,raw=reencode(src,level);cases.append((path.name,level,png,raw))
with tempfile.TemporaryDirectory(prefix="png-cold-bound-",dir=generated) as d:
    work=Path(d);bins={}
    for mode in ("original","bounded"):
        rs=work/(mode+".rs");rs.write_text(setup(True) if mode=="bounded" else (generated/"png-cold-pre-bound-baseline.rs").read_text());exe=work/(mode+(".exe" if sys.platform=="win32" else ""))
        compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-A","warnings","--crate-name","png_cold_"+mode]
        if mode=="bounded":compiler+=["--cfg","bounded"]
        subprocess.run(compiler+["--target","wasm32-wasip2","--emit=metadata","--crate-type=lib",str(rs),"-o",str(work/(mode+".rmeta"))],check=True)
        subprocess.run(compiler+["-C","opt-level=1",str(rs),"-o",str(exe)],check=True)
        bins[mode]=exe
    rows=[]
    for name,level,png,raw in cases:
        inp=work/"input.png";inp.write_bytes(png)
        image=Image.open(inp).convert("RGBA");width,height=image.size;expected=image.tobytes()
        spec=specs[name]
        assert (width,height,len(raw),png[28],png[25],png[24]) == (spec["width"],spec["height"],spec["rawBytes"],spec["interlace"],spec["colorType"],spec["bitDepth"])
        stream=b"".join(body for kind,body in chunks_of(png) if kind==b"IDAT")
        block_type=(stream[2] >> 1) & 3
        pix=fitz.Pixmap(str(inp))
        assert pix.n==4
        premultiplied=bytearray(expected)
        for at in range(0,len(premultiplied),4):
            alpha=premultiplied[at+3]
            assert alpha in (0,255)
            if alpha==0:premultiplied[at:at+3]=bytes(3)
        assert pix.samples==premultiplied,(name,level)
        actual=[]
        for mode,exe in bins.items():
            output=work/(mode+".rgba")
            subprocess.run([str(exe),str(inp),str(output),str(width*height),str(len(raw))],check=True,stdout=subprocess.DEVNULL)
            actual.append(output.read_bytes())
        assert actual[0]==actual[1]==expected,(name,level)
        rows.append({"fixture":name,"level":level,"pixels":width*height,"rawBytes":len(raw),"interlace":png[28],"colorType":png[25],"bitDepth":png[24],"firstBlockType":block_type})
    print(json.dumps({"validCases":len(rows),"independent":["Python zlib","Pillow","MuPDF"],"policyChecks":"exact and one short before Adam7 construction; bounded zlib exact and one short","cases":rows},indent=2))
