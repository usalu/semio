import sys,pathlib
E=pathlib.Path(sys.argv[1])/'✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
def edit(rel,pairs):
    p=E/rel;t=p.read_text()
    for old,new in pairs:
        assert t.count(old)==1,(rel,old[:90],t.count(old));t=t.replace(old,new)
    p.write_text(t)
S='🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs'
edit(S,[
 ('''pub fn admit_encoded_extent(snapshot: &RasterSnapshot, width: u32, height: u32, locale: &str) -> Result<(), Fault> {
    if u64::from(width) * u64::from(height) > semio_framework_pixels::editing::MAX_IMAGE_PIXELS as u64 {''','''pub fn admit_encoded_extent(snapshot: &RasterSnapshot, width: u32, height: u32, locale: &str) -> Result<(), Fault> {
    admit_encoded_extent_within(snapshot, width, height, semio_framework_pixels::editing::MAX_IMAGE_PIXELS as u64, locale)
}

/// 📷️ Most pixels of a sequential JPEG, whose decoder holds one row of blocks and decodes a large picture reduced.
pub const STREAMED_JPEG_PIXELS: u64 = 50_000_000;

/// 🔎️ Whether the bytes start a sequential JPEG: its frame marker is baseline or extended sequential.
pub fn sequential_jpeg(bytes: &[u8]) -> bool {
    if !bytes.starts_with(&[255, 216]) {
        return false;
    }
    let mut at = 2;
    while at + 4 <= bytes.len() && bytes[at] == 255 {
        match bytes[at + 1] {
            192 | 193 => return true,
            194..=195 | 197..=199 | 201..=203 | 205..=207 | 218 => return false,
            255 => at += 1,
            _ => at += 2 + usize::from(u16::from_be_bytes([bytes[at + 2], bytes[at + 3]])),
        }
    }
    false
}

/// 🚦️ The most source pixels an encoded image of these starting bytes may have.
pub fn source_pixel_limit(bytes: &[u8]) -> u64 {
    if sequential_jpeg(bytes) { STREAMED_JPEG_PIXELS } else { semio_framework_pixels::editing::MAX_IMAGE_PIXELS as u64 }
}

/// 🚦️ [`source_pixel_limit`] read from the start of a base64 file.
pub fn prefix_pixel_limit(text: &str) -> u64 {
    let length = text.len().min(HEADER_PREFIX_CHARACTERS) / 4 * 4;
    text.as_bytes().get(..length).and_then(|head| semio_framework_io_base64::base64_standard_decode(head).ok()).map_or(semio_framework_pixels::editing::MAX_IMAGE_PIXELS as u64, |bytes| source_pixel_limit(&bytes))
}

/// 🔬️ The largest of 8, 4, 2 and 1 whose reduced decode is still at least the extent the import keeps.
pub fn jpeg_reduction(width: u32, height: u32) -> u32 {
    let (kept_width, kept_height) = fitted_extent(width, height);
    [8, 4, 2].into_iter().find(|by| width.div_ceil(*by) >= kept_width && height.div_ceil(*by) >= kept_height).unwrap_or(1)
}

/// 🚦️ Judges an encoded image with a given source limit by the extent it keeps after import.
pub fn admit_encoded_extent_within(snapshot: &RasterSnapshot, width: u32, height: u32, limit: u64, locale: &str) -> Result<(), Fault> {
    if u64::from(width) * u64::from(height) > limit {'''),
 ('    admit_encoded_extent(snapshot, width, height, locale)\n}','    admit_encoded_extent_within(snapshot, width, height, source_pixel_limit(bytes), locale)\n}'),
])
F='🎞️reserved-import/📂️file/🦀️.rs'
edit(F,[
 ('    extent: Option<(u32, u32)>,','    extent: Option<(u32, u32)>,\n    pixel_limit: u64,'),
 ('self.extent = self.extent.or_else(|| file.payload.get(offset..).and_then(base64_ingress::image_storage::prefix_extent));',
  'self.extent = self.extent.or_else(|| file.payload.get(offset..).and_then(base64_ingress::image_storage::prefix_extent));\n            self.pixel_limit = self.pixel_limit.max(file.payload.get(offset..).map_or(0, base64_ingress::image_storage::prefix_pixel_limit));'),
 ('base64_ingress::image_storage::admit_encoded_extent(input.snapshot, width, height, locale)?;','base64_ingress::image_storage::admit_encoded_extent_within(input.snapshot, width, height, self.pixel_limit, locale)?;'),
])
B='🎞️reserved-import/🪜️base64/🦀️.rs'
edit(B,[
 ('pub job:Option<PngDecodeJob>,pub properties:','pub source:Option<(u32,u32)>,pub job:Option<PngDecodeJob>,pub properties:'),
 ('JpegDecodeJob::new(JpegDecodeInput{data,max_pixels:MAX_IMAGE_PIXELS,','JpegDecodeJob::new(JpegDecodeInput{data,max_pixels:limit,'),
 ('  let Some(image)=png.image.as_mut() else{return Ok(true)};\n  let to=image_storage::fitted_extent(image.width,image.height);\n  if to==(image.width,image.height){return Ok(true)}',
  '  let source=png.source;\n  let Some(image)=png.image.as_mut() else{return Ok(true)};\n  let to=image_storage::fitted_extent(image.width,image.height);\n  if to==(image.width,image.height){self.fitted_from=self.fitted_from.or(source);return Ok(true)}'),
 ('self.fitted_from=Some((image.width,image.height));(image.width,image.height,image.pixels)=(to.0,to.1,output);','self.fitted_from=Some(source.unwrap_or((image.width,image.height)));(image.width,image.height,image.pixels)=(to.0,to.1,output);'),
])
p=E/B;t=p.read_text()
a='self.orientation=encoded_orientation(&data);';i=t.index(a,t.index('fn begin_foreign'))
t=t[:i+len(a)]+'\n    let extent=image_storage::header_extent(&data);let limit=image_storage::source_pixel_limit(&data)as usize;'+t[i+len(a):]
a='max_working_bytes:536870912}){Ok(job)=>Ok((job,';assert t.count(a)==1
t=t.replace(a,'max_working_bytes:536870912}){Ok(mut job)=>{let by=extent.map_or(1,|(width,height)|image_storage::jpeg_reduction(width,height));if by>1&&job.reduce(by as usize).is_ok(){self.source=extent;}Ok((job,')
j=t.index('Err((error,input))=>',t.index(a.replace('Ok(job)','Ok(mut job)') if False else 'if by>1&&job.reduce'))
head=t[:j];tail=t[j:]
assert head.endswith('}})),') or head.rstrip().endswith(')),'),head[-60:]
head=head.rstrip()[:-1]+'},'
p.write_text(head+tail)
C='🎮️commands/📥️import-png/🦀️.rs'
edit(C,[('pub const MAX_FILE_BYTES: u32 = 16 * 1024 * 1024;','pub const MAX_FILE_BYTES: u32 = 47 * 1024 * 1024;')])
