use super::*;
use semio_framework_pixels::RasterImage;

#[test]
fn every_orientation_turns_the_stored_file_upright_like_the_pixel_library(){
 for exif in 1..=8u16{
  let orientation=Orientation::from_exif(exif).unwrap();
  let picture=ScenePicture::new(0,0,"image/jpeg",orientation,Arc::from(&[][..]));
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
 picture_pixels::keep_pages([7;32],Some(SCREEN_PICTURE_SIDE),&raster);
 assert!(Arc::ptr_eq(&picture_pixels::cached_pages(&[7;32],Some(SCREEN_PICTURE_SIDE)).unwrap(),&raster));
 assert!(picture_pixels::cached_pages(&[7;32],None).is_none());
 assert!(picture_pixels::cached(&[7;32],Some(SCREEN_PICTURE_SIDE)).is_none());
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
