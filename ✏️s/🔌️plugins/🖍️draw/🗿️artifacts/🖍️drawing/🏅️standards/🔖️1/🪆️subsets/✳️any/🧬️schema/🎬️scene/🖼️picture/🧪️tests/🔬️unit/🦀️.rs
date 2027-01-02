use super::*;
use semio_framework_pixels::RasterImage;
use semio_s_artifact_draw_drawing_model::{DrawingImageAsset, DrawingImageSource};

fn original_asset(bytes: Vec<u8>) -> DrawingImageAsset {
    DrawingImageAsset { width: 1, height: 1, media_type: "image/png".into(), source: DrawingImageSource::Inline { hash: picture_pixels::content_hash(&bytes).into(), data: bytes } }
}

fn verify(asset: &DrawingImageAsset) -> VerifiedPicture<'_> {
    let mut cursor = picture_pixels::AssetIntegrityCursor::default();
    while cursor.step(asset).is_none() {}
    cursor.verified(asset).unwrap()
}

#[test]
fn every_orientation_turns_the_stored_file_upright_like_the_pixel_library(){
 for exif in 1..=8u16{
  let orientation=Orientation::from_exif(exif).unwrap();
  let picture=ScenePicture::new(0,0,"image/jpeg",orientation,Arc::new(Vec::new()));
  let stored=RasterImage{width:3,height:2,pixels:(0..6u8).flat_map(|at|[at,0,0,255]).collect()};
  let upright=semio_framework_pixels::apply_orientation(&stored,orientation);
  let matrix=picture.upright().unwrap_or([1.0,0.0,0.0,1.0,0.0,0.0]);
  for row in 0..2u32{for column in 0..3u32{
   let(u,v)=((f64::from(column)+0.5)/3.0,(f64::from(row)+0.5)/2.0);
   let[a,b,c,d,e,f]=matrix;let(x,y)=(a*u+c*v+e,b*u+d*v+f);
   let at=((y*f64::from(upright.height)) as u32*upright.width+(x*f64::from(upright.width)) as u32) as usize*4;
   assert_eq!(upright.pixels[at],(row*3+column) as u8,"orientation {exif}");
  }}
 }
}

#[test]
fn a_kept_raster_is_shared_by_content_and_size_and_never_copied(){
 let raster=Arc::new(semio_framework_pixels::PagedRaster{width:1,height:1,samples:[[1,2,3,4]].into_iter().collect()});
 let asset=original_asset(vec![7;32]);let verified=verify(&asset);
 picture_pixels::keep_pages(&verified,Some(SCREEN_PICTURE_SIDE),&raster);
 assert!(Arc::ptr_eq(&picture_pixels::cached_pages(&verified,Some(SCREEN_PICTURE_SIDE)).unwrap(),&raster));
 assert!(picture_pixels::cached_pages(&verified,None).is_none());
 assert!(picture_pixels::cached(&verified.digest(),Some(SCREEN_PICTURE_SIDE)).is_none());
}

#[test]
fn only_a_grey_or_colour_jpeg_frame_goes_into_a_page_unchanged(){
 for count in [1u8,3,4]{
  let bytes=vec![0xff,0xd8,0xff,0xe0,0,4,0,0,0xff,0xc2,0,11,8,0,2,0,3,count];
  let page=PageImage::of("image/jpeg",&bytes);
  assert_eq!(page.as_ref().map(|page|(page.width,page.height,page.colors,page.length())),(count!=4).then_some((3,2,count,bytes.len())));
 }
 assert!(PageImage::of("image/jpeg",&[0xff,0xd8,0xff,0xd9]).is_none());
}

#[test]
fn an_opaque_png_hands_a_page_its_own_compressed_rows(){
 let file=semio_framework_pixels::encode_png(&RasterImage{width:2,height:1,pixels:vec![1,2,3,255,4,5,6,255]}).unwrap();
 assert!(PageImage::of("image/png",&file).is_none(),"an alpha channel needs its own mask");
}

#[test]
fn intrinsic_screen_tiers_share_the_natural_cache_key(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let width=row["width"].as_u64().unwrap() as u32;let height=row["height"].as_u64().unwrap() as u32;let side=row["side"].as_u64().map(|n|n as u32);
  let expected=row["expected"].as_u64().map(|n|n as u32);
  for exif in 1..=8{let picture=ScenePicture::new(width,height,"image/png",Orientation::from_exif(exif).unwrap(),Arc::new(Vec::new()));
   let requested=side.map_or(PicturePixels::Whole,PicturePixels::ScreenSide);assert_eq!(requested.side_for(&picture),expected);}

 }
 let raster=Arc::new(semio_framework_pixels::PagedRaster{width:1,height:1,samples:[[5,6,7,255]].into_iter().collect()});
 let small=ScenePicture::new(1024,512,"image/png",Orientation::NoTransforms,Arc::new(Vec::new()));
 let baseline=PicturePixels::Screen.side_for(&small);let detail=PicturePixels::ScreenSide(3072).side_for(&small);
 let asset=original_asset(vec![113;32]);let verified=verify(&asset);
 picture_pixels::keep_pages(&verified,baseline,&raster);
 assert!(Arc::ptr_eq(&picture_pixels::cached_pages(&verified,detail).unwrap(),&raster));
 assert!(Arc::ptr_eq(&picture_pixels::cached_pages(&verified,PicturePixels::Whole.side_for(&small)).unwrap(),&raster));
 assert!(picture_pixels::cached_pages(&verify(&original_asset(vec![114;32])),detail).is_none());
}

#[test]
fn svg_picture_reuses_original_bytes_without_indexing_page_rows() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🧹️retire/📏️physical/🔣️.json")).unwrap();
 let source=&fixture["originalIndexedPng"];
 let hex=source["originalHex"].as_str().unwrap();
 let bytes:Vec<u8>=(0..hex.len()).step_by(2).map(|from|u8::from_str_radix(&hex[from..from+2],16).unwrap()).collect();
 let asset:DrawingImageAsset=serde_json::from_value(serde_json::json!({
  "width":source["width"],"height":source["height"],"mediaType":"image/png",
  "source":{"kind":"inline","hash":picture_pixels::content_hash(&bytes),"data":semio_framework_value::bytes::encode_base64(&bytes)},
 })).unwrap();
 let svg=ScenePicture::of(&verify(&asset),PicturePixels::SvgFiles).unwrap();
 let page=ScenePicture::of(&verify(&asset),PicturePixels::PageFiles).unwrap();
 let svg_file=svg.file.as_ref().unwrap();
 let page_file=page.file.as_ref().unwrap();
 assert!(svg_file.page.is_none());
 assert!(page_file.page.is_some());
 assert!(Arc::ptr_eq(&svg_file.bytes,&page_file.bytes));
 assert_eq!(svg_file.bytes.as_slice(),bytes.as_slice());
}

#[test]
fn svg_requests_pixels_for_webp_and_oriented_files(){
 let make=|media,orientation|ScenePicture::new(1,1,media,orientation,Arc::new(vec![1]));
 assert!(!PicturePixels::SvgFiles.passes(&make("image/webp",Orientation::NoTransforms)));
 assert!(!PicturePixels::SvgFiles.passes(&make("image/webp",Orientation::Rotate90)));
 assert!(!PicturePixels::SvgFiles.passes(&make("image/jpeg",Orientation::Rotate90)));
 assert!(PicturePixels::SvgFiles.passes(&make("image/jpeg",Orientation::NoTransforms)));
}
