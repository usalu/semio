from pathlib import Path
import difflib, sys
root = Path.cwd()
ticket = Path(__file__).parent
pixels = root / "🧰️framework/🔨️modules/🔲️pixels"
check = (ticket / "png-adam7-cold-check.py").read_text()
scope = {"__file__": str(ticket / "png-adam7-cold-check.py")}
exec(check[:check.index("def bounded_scanline")]+check[check.index("def bounded_deflate"):check.index("def setup")], scope)
replace = scope["replace"]
def scanline(text):
    old = "    pub fn from_vec(data: Vec<u8>) -> Result<Self, RasterError> {"
    new = """    pub fn from_vec(data: Vec<u8>) -> Result<Self, RasterError> {
        Self::from_vec_with_pixel_limit(data, usize::MAX)
    }

    pub(super) fn from_vec_with_pixel_limit(data: Vec<u8>, maximum_pixels: usize) -> Result<Self, RasterError> {"""
    text = replace(text, old, new)
    old = "            if ty == *b\"IDAT\" {\n                if after_idat.is_some() {"
    new = """            if pos == 8 && ty != *b"IHDR" { return Err(RasterError::Codec("png: IHDR must be first".into())); }
            if ty == *b"IHDR" && (pos != 8 || ihdr.is_some()) { return Err(RasterError::Codec("png: duplicate IHDR".into())); }
            if ty == *b"IDAT" {
                if after_idat.is_some() {"""
    text = replace(text, old, new)
    old = "        let ihdr = ihdr.ok_or_else(|| RasterError::Codec(\"png: missing IHDR\".into()))?;"
    new = old + "\n        (ihdr.width as usize).checked_mul(ihdr.height as usize).filter(|pixels| *pixels <= maximum_pixels).ok_or_else(|| RasterError::Codec(\"PNG pixel limit exceeded\".into()))?;"
    text = replace(text, old, new)
    old = "            return Self::interlaced(&data, ihdr, &palette, &palette_alpha, gray_trans, rgb_trans);"
    new = """            let raw_extent = png_adam7_raw_extent(&ihdr)?;
            return Self::interlaced(&data, ihdr, &palette, &palette_alpha, gray_trans, rgb_trans, raw_extent);"""
    text = replace(text, old, new)
    old = "fn interlaced(data: &[u8], ihdr: Ihdr, palette: &[[u8; 3]], palette_alpha: &[u8], gray_trans: Option<u32>, rgb_trans: Option<(u32, u32, u32)>) -> Result<Self, RasterError> {"
    text = replace(text, old, old.replace(") -> Result<Self", ", raw_extent: usize) -> Result<Self"))
    old = "let raw = deflate::zlib_decompress(&idat).map_err(RasterError::Codec)?;"
    new = """let raw = deflate::zlib_decompress_bounded(&idat, raw_extent).map_err(RasterError::Codec)?;
        if raw.len() != raw_extent { return Err(RasterError::Codec("PNG Adam7 raw extent mismatch".into())); }"""
    text = replace(text, old, new)
    helper = (ticket / "png-adam7-cold-proposal-extent.rs").read_text()
    return replace(text, "impl PngScanlineDecoder {", helper + "\nimpl PngScanlineDecoder {")
def codec(text):
    old = """pub fn decode_png(data: &[u8]) -> Result<RasterImage, RasterError> {
    decode_png_input(data.len(), || PngScanlineDecoder::new(data))
}"""
    new = """pub fn decode_png(data: &[u8]) -> Result<RasterImage, RasterError> {
    decode_png_input(data.len(), MAXIMUM_BLOCKING_PNG_PIXELS, || PngScanlineDecoder::from_vec_with_pixel_limit(data.to_vec(), MAXIMUM_BLOCKING_PNG_PIXELS))
}"""
    text = replace(text, old, new)
    old = """pub fn decode_png_owned(data: Vec<u8>) -> Result<RasterImage, RasterError> {
    decode_png_input(data.len(), || PngScanlineDecoder::from_vec(data))
}"""
    new = """pub fn decode_png_owned(data: Vec<u8>, maximum_pixels: usize) -> Result<RasterImage, RasterError> {
    let maximum_pixels = maximum_pixels.min(MAXIMUM_BLOCKING_PNG_PIXELS);
    decode_png_input(data.len(), maximum_pixels, || PngScanlineDecoder::from_vec_with_pixel_limit(data, maximum_pixels))
}"""
    text = replace(text, old, new)
    text = replace(text, "pub const MAXIMUM_BLOCKING_PNG_INPUT_BYTES: usize = 64 * 1024 * 1024;", "pub const MAXIMUM_BLOCKING_PNG_INPUT_BYTES: usize = 64 * 1024 * 1024;\n\n/// 🖼️ The maximum pixel count for blocking PNG decoding.\nconst MAXIMUM_BLOCKING_PNG_PIXELS: usize = 16_777_216;")
    text = replace(text, "fn decode_png_input(length: usize, open:", "fn decode_png_input(length: usize, maximum_pixels: usize, open:")
    return replace(text, "*pixels <= 16_777_216", "*pixels <= maximum_pixels")
def pdf(text):
    return replace(text, "semio_framework_pixels::decode_png_owned(data).ok()", "semio_framework_pixels::decode_png_owned(data, PICTURE_SOURCE_PIXELS as usize).ok()")
pdf_source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs"
def deflate(text):
    text = scope["bounded_deflate"](text)
    text = replace(text, "    if maximum != usize::MAX { out.try_reserve_exact(maximum).map_err(|_| \"DEFLATE output allocation refused\")?; }\n", "")
    for append, amount in (("    out.extend_from_slice(&br.data[br.pos..end]);", "len as usize"), ("            out.push(sym as u8);", "1"), ("            for _ in 0..length {", "length")):
        text = replace(text, append, "    out.try_reserve(" + amount + ").map_err(|_| \"DEFLATE output allocation refused\")?;\n" + append)
    return text
def unit(text):
    addition = (ticket / "png-adam7-cold-proposed-unit.rs").read_text()
    if "fn owned_png_respects_parsed_pixel_limit_and_unique_header()" in text: raise ValueError("unit already present")
    return text + "\n" + addition
files = [(pixels / "🧪️tests/🔬️unit/🦀️.rs", unit), (pdf_source, pdf), (pixels / "🔄️scanline-decoder/🦀️.rs", scanline), (pixels / "🗜️deflate/🦀️.rs", deflate), (pixels / "📤️png-encoding-core/🦀️.rs", codec)]
patch=[]
for path, transform in files:
    before=path.read_text(); after=transform(before); rel=path.relative_to(root).as_posix()
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+rel,tofile="b/"+rel))
proposal=ticket/"png-adam7-cold-proposal.patch"
result="".join(patch)
if sys.argv[1:] == ["--check"]:
    if not proposal.exists() or proposal.read_text()!=result: raise SystemExit("proposal does not match the live source")
    print("proposal matches current source")
elif sys.argv[1:]: raise SystemExit("usage: png-adam7-cold-patch.py [--check]")
else:
    proposal.write_text(result)
    print("wrote", proposal)
