//! 🖼️ The pictures of a scene: the original file behind a decoded raster.
use semio_framework_pixels::Orientation;
use semio_s_artifact_draw_drawing_model::picture_pixels::{self,PictureFault,VerifiedPicture};
use std::sync::Arc;
use semio_framework_value::retirement::{RetireOwned, arc_custody::ArcLease};

/// 🖥️ The longest side a screen plan decodes.
pub const SCREEN_PICTURE_SIDE:u32=2048;

/// 🗂️ What a writer needs besides the decoded pixels: the upright authored size and the file as imported.
#[derive(Debug)]
pub struct ScenePicture{pub width:u32,pub height:u32,pub media_type:&'static str,pub orientation:Orientation,pub file:Option<ScenePictureFile>,content_key:Option<[u8;32]>}
/// 📎️ The imported file and optional metadata for passing its compressed stream to a page writer.
#[derive(Debug)]
pub struct ScenePictureFile{pub bytes:Arc<Vec<u8>>,pub page:Option<PageImage>}
/// 🧭️ What a scene's pictures are needed as: decoded for a screen or whole, or left as their files where a writer passes them on.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PicturePixels{#[default]Screen,ScreenSide(u32),Whole,SvgFiles,PageFiles}
impl PicturePixels{
 /// 📏️ The longest side a decode of this use asks for.
 pub fn side(self)->Option<u32>{match self{Self::Screen=>Some(SCREEN_PICTURE_SIDE),Self::ScreenSide(side)=>Some(side),_=>None}}
 /// 📐️ A screen tier at least as large as the upright original uses the natural-size cache key.
 pub fn side_for(self,picture:&ScenePicture)->Option<u32>{self.side().filter(|side|*side<picture.width.max(picture.height))}
 /// 📨️ Whether a writer takes this picture's file as it is, so that nothing has to be decoded.
 pub fn passes(self,picture:&ScenePicture)->bool{match self{Self::SvgFiles=>picture.file.is_some()&&picture.media_type!="image/webp"&&picture.orientation==Orientation::NoTransforms,Self::PageFiles=>picture.file.as_ref().is_some_and(|file|file.page.is_some()),Self::Screen|Self::ScreenSide(_)|Self::Whole=>false}}
}
/// 🗜️ The page filter that reads a passed-on stream.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PageFilter{Dct,PngRows}
/// 📄️ A picture a page description reads without decoding: the stored extent, the colour channels of a row, the palette and where the stream lies in the file.
#[derive(Debug)]
pub struct PageImage{pub filter:PageFilter,pub width:u32,pub height:u32,pub colors:u8,pub palette:Vec<u8>,spans:Vec<(usize,usize)>}

impl RetireOwned for ScenePicture {
 type RetirementCursor = <Option<ScenePictureFile> as RetireOwned>::RetirementCursor;
 fn retirement_seed(self) -> Self::RetirementCursor { self.file.retirement_seed() }
 fn controlled_retirement_supported() -> bool { true }
}

impl RetireOwned for ScenePictureFile {
 type RetirementCursor = <(ArcLease<Vec<u8>>, Option<PageImage>) as RetireOwned>::RetirementCursor;
 fn retirement_seed(self) -> Self::RetirementCursor {
  (ArcLease::new(self.bytes), self.page).retirement_seed()
 }
 fn controlled_retirement_supported() -> bool { true }
}

impl RetireOwned for PageImage {
 type RetirementCursor = <(Vec<u8>, Vec<(usize, usize)>) as RetireOwned>::RetirementCursor;
 fn retirement_seed(self) -> Self::RetirementCursor {
  (self.palette, self.spans).retirement_seed()
 }
 fn controlled_retirement_supported() -> bool { true }
}
impl PageImage{
 /// ⚖️ The length of the stream a page takes.
 pub fn length(&self)->usize{self.spans.iter().map(|span|span.1).sum()}
 /// 📖️ Copies the stream from `at` out of the file it was found in.
 pub fn read(&self,file:&[u8],at:usize,out:&mut[u8])->usize{
  let(mut skip,mut written)=(at,0);
  for&(from,length)in&self.spans{
   if skip>=length{skip-=length;continue;}
   let count=(length-skip).min(out.len()-written);
   out[written..written+count].copy_from_slice(&file[from+skip..from+skip+count]);
   written+=count;skip=0;
   if written==out.len(){break;}
  }
  written
 }
 /// 🔎️ A grey or colour JPEG goes into a page whole; a PNG of 8-bit grey, colour or palette rows without interlace or transparency gives its compressed rows.
 fn of(media_type:&str,file:&[u8])->Option<Self>{
  if media_type=="image/jpeg"{let(width,height,colors)=jpeg_frame(file)?;return matches!(colors,1|3).then(||Self{filter:PageFilter::Dct,width,height,colors,palette:Vec::new(),spans:vec![(0,file.len())]});}
  let word=|at:usize|file.get(at..at+4).and_then(|bytes|<[u8;4]>::try_from(bytes).ok()).map(u32::from_be_bytes);
  if !file.starts_with(&[137,80,78,71,13,10,26,10])||file.get(12..16)!=Some(b"IHDR")||*file.get(24)?!=8||*file.get(28)?!=0{return None;}
  let kind=*file.get(25)?;let colors=match kind{0|3=>1,2=>3,_=>return None};
  let(mut at,mut spans,mut palette)=(8,Vec::new(),Vec::new());
  loop{
   let length=word(at)? as usize;let name=file.get(at+4..at+8)?;let data=file.get(at+8..at+8+length)?;
   match name{b"IDAT"=>spans.push((at+8,length)),b"PLTE"=>palette=data.to_vec(),b"tRNS"=>return None,b"IEND"=>break,_=>{}}
   at+=12+length;
  }
  let palette=if kind==3{palette}else{Vec::new()};
  if spans.is_empty()||kind==3&&(palette.is_empty()||palette.len()%3!=0||palette.len()>768){return None;}
  Some(Self{filter:PageFilter::PngRows,width:word(16)?,height:word(20)?,colors,palette,spans})
 }
}
impl ScenePicture{
 /// 🧱️ One picture from its header facts and its file.
 pub fn new(width:u32,height:u32,media_type:&'static str,orientation:Orientation,bytes:Arc<Vec<u8>>)->Self{let page=PageImage::of(media_type,&bytes);Self{width,height,media_type,orientation,file:Some(ScenePictureFile{bytes,page}),content_key:None}}
 /// 🔎️ Reads the header of the asset's original, which must state the authored size, and shares its bytes.
 pub fn of(original:&VerifiedPicture<'_>,pictures:PicturePixels)->Result<Arc<Self>,PictureFault>{
  let asset=original.asset();
  let info=picture_pixels::probe_asset(asset)?;
  if[info.width,info.height]!=[asset.width,asset.height]{return Err(PictureFault::Unreadable);}
  let file=match pictures{
   PicturePixels::Screen|PicturePixels::ScreenSide(_)=>None,
   PicturePixels::SvgFiles=>Some(ScenePictureFile{bytes:picture_pixels::original(original),page:None}),
   PicturePixels::Whole|PicturePixels::PageFiles=>{
    let bytes=picture_pixels::original(original);
    let page=PageImage::of(info.media_type,&bytes);
    Some(ScenePictureFile{bytes,page})
   }
  };
  Ok(Arc::new(Self{width:info.width,height:info.height,media_type:info.media_type,orientation:info.orientation,file,content_key:Some(original.digest())}))
 }
 /// 🔑️ Whether this scene picture was prepared from the same verified file content.
 pub fn matches_original(&self, original:&VerifiedPicture<'_>)->bool{self.content_key==Some(original.digest())}
 /// 📐️ The matrix that shows the stored file upright inside the unit square, y down.
 pub fn upright(&self)->Option<[f64;6]>{(self.orientation!=Orientation::NoTransforms).then(||self.orientation.unit_square())}
 /// 📏️ The size of the file's own rows and columns, before the orientation turns it.
 pub fn stored_size(&self)->[u32;2]{match self.orientation{Orientation::Rotate90|Orientation::Rotate270|Orientation::Rotate90FlipHorizontal|Orientation::Rotate270FlipHorizontal=>[self.height,self.width],_=>[self.width,self.height]}}
}

fn jpeg_frame(bytes:&[u8])->Option<(u32,u32,u8)>{
 let pair=|at:usize|bytes.get(at..at+2).map(|pair|u16::from_be_bytes([pair[0],pair[1]]));
 let mut at=2;
 loop{
  if *bytes.get(at)?!=0xff{return None;}
  let marker=*bytes.get(at+1)?;
  if marker==0xff{at+=1;continue;}
  if marker==0x01||(0xd0..=0xd8).contains(&marker){at+=2;continue;}
  if matches!(marker,0xc0..=0xc2){return Some((u32::from(pair(at+7)?),u32::from(pair(at+5)?),*bytes.get(at+9)?));}
  if marker==0xd9||marker==0xda{return None;}
  at+=2+usize::from(pair(at+2)?);
 }
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
