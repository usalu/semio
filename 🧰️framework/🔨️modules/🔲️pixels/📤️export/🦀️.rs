//! 📤️ Every banded image file writer behind one interface: packed RGBA8 rows go in band by band, file bytes come out in small appends, so no image and no file is ever held whole.

#[path="../🪟️bmp/✍️encode/🦀️.rs"]
pub mod bmp;
#[path="../🎞️gif/✍️encode/🦀️.rs"]
pub mod gif;
#[path="../🖼️tiff/✍️encode/🦀️.rs"]
pub mod tiff;
#[path="../🕸️webp/✍️encode/🦀️.rs"]
pub mod webp;

use semio_framework_pixels::{jpeg_encoding::JpegRowEncoder,png_encoding::PngRowEncoder};

/// 🔲️ Widest and tallest image the BMP, TIFF, GIF and WebP writers take.
pub const MAXIMUM_SIDE:u32=16_384;
/// 🧱️ Pixels one BMP, TIFF, GIF or WebP encode call consumes at most.
pub const PIXELS_PER_CALL:usize=1024;
/// 📏️ Most bytes one BMP, TIFF, GIF or WebP encode call appends.
pub const FORMAT_APPEND_BYTES:usize=4608;

/// 🧭️ Next pixel, in row order, of one banded writer.
pub(crate) struct PixelCursor{width:usize,height:usize,pixel:usize}
impl PixelCursor{
    pub(crate) fn new(width:u32,height:u32)->Result<Self,&'static str>{
        if width==0||height==0||width>MAXIMUM_SIDE||height>MAXIMUM_SIDE{return Err("export-extent");}
        Ok(Self{width:width as usize,height:height as usize,pixel:0})
    }
    pub(crate) fn done(&self)->bool{self.pixel==self.width*self.height}
    /// 🧱️ Claims up to [`PIXELS_PER_CALL`] pixels from `band`, the packed rows starting at `first_row`: the index of the first one and their RGBA bytes, empty when the next pixel lies outside the band.
    pub(crate) fn take<'band>(&mut self,band:&'band[u8],first_row:u32,output:&Vec<u8>)->Result<(usize,&'band[u8]),&'static str>{
        if output.capacity()-output.len()<FORMAT_APPEND_BYTES{return Err("export-page-not-drained");}
        let at=self.pixel;let first=first_row as usize*self.width;let end=(first+band.len()/4/self.width*self.width).min(self.width*self.height);
        if at<first||at>=end{return Ok((at,&[]));}
        let count=(end-at).min(PIXELS_PER_CALL);self.pixel+=count;
        Ok((at,&band[(at-first)*4..][..count*4]))
    }
}

/// 🗂️ The file format of one export.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImageExportFormat{
    Png,
    /// 📸️ `quality` is 1..=100; `background` is the opaque colour behind transparent pixels.
    Jpeg{quality:u8,background:[u8;3]},
    Bmp,
    Tiff,
    Gif,
    Webp,
}
impl ImageExportFormat{
    pub fn filename(self)->&'static str{match self{Self::Png=>"image.png",Self::Jpeg{..}=>"image.jpg",Self::Bmp=>"image.bmp",Self::Tiff=>"image.tiff",Self::Gif=>"image.gif",Self::Webp=>"image.webp"}}
    pub fn mime_type(self)->&'static str{match self{Self::Png=>"image/png",Self::Jpeg{..}=>"image/jpeg",Self::Bmp=>"image/bmp",Self::Tiff=>"image/tiff",Self::Gif=>"image/gif",Self::Webp=>"image/webp"}}
    /// 🚦️ Progress stage name of this format's encoding.
    pub fn encode_stage(self)->&'static str{match self{Self::Png=>"encode",Self::Jpeg{..}=>"encode-jpeg",Self::Bmp=>"encode-bmp",Self::Tiff=>"encode-tiff",Self::Gif=>"encode-gif",Self::Webp=>"encode-webp"}}
    /// 📏️ Exact file size of a `width` x `height` image, for the formats whose size does not depend on the pixels.
    pub fn file_bytes(self,width:u32,height:u32)->Option<u64>{match self{Self::Bmp=>Some(bmp::BmpRowEncoder::file_bytes(width,height)),Self::Tiff=>Some(tiff::TiffRowEncoder::file_bytes(width,height)),Self::Webp=>Some(webp::WebpRowEncoder::file_bytes(width,height)),Self::Png|Self::Jpeg{..}|Self::Gif=>None}}
}

/// 🌐️ English and German label of one export progress stage.
pub fn stage_labels(stage:&str)->(&'static str,&'static str){
    match stage{
        "prepare"=>("Preparing layers","Ebenen werden vorbereitet"),
        "composite"=>("Rendering layers","Ebenen werden gerendert"),
        "encode"=>("Encoding PNG","PNG wird kodiert"),
        "encode-jpeg"=>("Encoding JPEG","JPEG wird kodiert"),
        "encode-bmp"=>("Encoding BMP","BMP wird kodiert"),
        "encode-tiff"=>("Encoding TIFF","TIFF wird kodiert"),
        "encode-gif"=>("Encoding GIF","GIF wird kodiert"),
        "encode-webp"=>("Encoding WebP","WebP wird kodiert"),
        "scale"=>("Scaling image","Bild wird skaliert"),
        _=>("Preparing download","Download wird vorbereitet"),
    }
}

/// 📤️ The row writer of one export.
pub enum ImageRowEncoder{Png(PngRowEncoder),Jpeg(JpegRowEncoder),Bmp(bmp::BmpRowEncoder),Tiff(tiff::TiffRowEncoder),Gif(gif::GifRowEncoder),Webp(webp::WebpRowEncoder)}
impl ImageRowEncoder{
    /// 📏️ Most bytes one [`ImageRowEncoder::encode`] call appends, over all formats.
    pub const MAXIMUM_APPEND_BYTES:usize={
        let mut bytes=FORMAT_APPEND_BYTES;
        if PngRowEncoder::MAXIMUM_APPEND_BYTES>bytes{bytes=PngRowEncoder::MAXIMUM_APPEND_BYTES;}
        if JpegRowEncoder::MAXIMUM_APPEND_BYTES>bytes{bytes=JpegRowEncoder::MAXIMUM_APPEND_BYTES;}
        bytes
    };
    pub fn new(format:ImageExportFormat,width:u32,height:u32)->Result<Self,&'static str>{
        Ok(match format{
            ImageExportFormat::Png=>Self::Png(PngRowEncoder::new(width,height).map_err(|_|"export-extent")?),
            ImageExportFormat::Jpeg{quality,background}=>Self::Jpeg(JpegRowEncoder::new(width,height,quality,background)?),
            ImageExportFormat::Bmp=>Self::Bmp(bmp::BmpRowEncoder::new(width,height)?),
            ImageExportFormat::Tiff=>Self::Tiff(tiff::TiffRowEncoder::new(width,height)?),
            ImageExportFormat::Gif=>Self::Gif(gif::GifRowEncoder::new(width,height)?),
            ImageExportFormat::Webp=>Self::Webp(webp::WebpRowEncoder::new(width,height)?),
        })
    }
    pub fn done(&self)->bool{match self{Self::Png(rows)=>rows.done(),Self::Jpeg(rows)=>rows.done(),Self::Bmp(rows)=>rows.done(),Self::Tiff(rows)=>rows.done(),Self::Gif(rows)=>rows.done(),Self::Webp(rows)=>rows.done()}}
    /// 🧱️ Appends file bytes from `band`, the packed RGBA rows starting at `first_row`, and returns the input bytes consumed; zero means the next pixel lies outside the band. `output` must have [`ImageRowEncoder::MAXIMUM_APPEND_BYTES`] of spare capacity and is never reallocated.
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,&'static str>{
        match self{
            Self::Png(rows)=>rows.encode(band,first_row,output).map_err(|_|"export-png"),
            Self::Jpeg(rows)=>rows.encode(band,first_row,output),
            Self::Bmp(rows)=>rows.encode(band,first_row,output),
            Self::Tiff(rows)=>rows.encode(band,first_row,output),
            Self::Gif(rows)=>rows.encode(band,first_row,output),
            Self::Webp(rows)=>rows.encode(band,first_row,output),
        }
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
pub(crate) mod test_support;
