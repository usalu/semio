//! 🧪️ The colour fixture, whose expected pixels come from libvips, driven through bounded import turns.
use super::super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

const LAW:&str=include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🌈️colour/🧪️tests/🧫️fixtures/🔣️.json");

#[test]
fn imports_convert_profiles_to_srgb_and_refuse_other_kinds(){
 let law:serde_json::Value=serde_json::from_str(LAW).unwrap();
 for row in law["converted"].as_array().unwrap(){
  let mut source=Some(semio_framework_io_base64::base64_standard_decode(row["file"].as_str().unwrap()).unwrap());
  let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut png=PngIngress::default();
  for _ in 0..200000{if png.ready(){break}caller.work_turn(grant,4096,|cx|png.step(&mut source,cx).map(|_|())).unwrap();}
  let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();let tolerance=row["tolerance"].as_u64().unwrap() as u8;
  let actual=&png.image.as_ref().unwrap().pixels;
  assert_eq!(actual.len(),expected.len(),"{}",row["name"]);
  assert!(actual.iter().zip(&expected).all(|(actual,expected)|actual.abs_diff(*expected)<=tolerance),"{}",row["name"]);
  for _ in 0..10000{if png.empty(){break}caller.work_turn(grant,4096,|cx|{if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}
  assert!(png.empty());caller.finish();
 }
 for row in law["refused"].as_array().unwrap(){
  let mut source=Some(semio_framework_io_base64::base64_standard_decode(row["file"].as_str().unwrap()).unwrap());
  let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut png=PngIngress::default();
  caller.work_turn(grant,4096,|cx|{assert!(png.step(&mut source,cx).is_err());Ok(())}).unwrap();
  assert!(matches!(png.failure.as_ref(),Some(PngDecodeError::Invalid(message)) if refusal_code(message)==row["code"].as_str().unwrap()),"{}",row["name"]);
  assert!(source.is_some()&&png.job.is_none());
  for _ in 0..128{if png.construction.terminal_is_empty(){break}caller.work_turn(grant,4096,|cx|png.construction.close_step(cx).map(|_|())).unwrap();}
  caller.finish();
 }
}

#[test]
fn png_exif_orientation_is_applied_before_publication() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("png-orientation.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let mut source=Some(semio_framework_io_base64::base64_standard_decode(row["file"].as_str().unwrap()).unwrap());
  let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut png=PngIngress::default();
  let mut original=None;
  for _ in 0..200000 {if png.ready(){break}caller.work_turn(grant,4096,|cx|png.step(&mut source,cx).map(|_|())).unwrap();if original.is_none(){original=png.stored.as_ref().map(|image|image.pixels.as_ptr());}}
  let image=png.image.as_ref().expect("PNG output is ready");let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();
  assert_eq!((image.width,image.height),(row["width"].as_u64().unwrap() as u32,row["height"].as_u64().unwrap() as u32),"{}",row["orientation"]);assert_eq!(image.pixels,expected,"{}",row["orientation"]);
  if matches!(row["orientation"].as_u64(),Some(2|3|4)){assert_eq!(original,Some(image.pixels.as_ptr()));assert!(png.stored.is_none());assert!(png.upright.is_none());}
  let properties=png.properties.as_ref().unwrap();assert_eq!((properties.width,properties.height),(image.width,image.height));
  for _ in 0..10000 {if png.empty(){break}caller.work_turn(grant,4096,|cx|{if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}
  assert!(png.empty());caller.finish();
 }
}

#[test]
fn in_place_orientations_match_independent_png_rows() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("png-orientation.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap().iter().filter(|row|matches!(row["orientation"].as_u64(),Some(2|3|4))) {
  for chunk in 1..=4 {
   let mut image=RasterImage{width:3,height:2,pixels:vec![255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,255,0,255,255,255,255,0,255,255]};
   let pointer=image.pixels.as_ptr();let orientation=Orientation::from_exif(row["orientation"].as_u64().unwrap() as u8).unwrap();let pairs=orientation_pairs(image.width as usize,image.height as usize,orientation).unwrap();
   let mut at=0;while at<pairs{let count=chunk.min(pairs-at);orient_pairs(&mut image,orientation,at,count);at+=count;}
   assert_eq!(image.pixels.as_ptr(),pointer);let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();assert_eq!(image.pixels,expected);
  }
 }
 for width in 1..=7 {for height in 1..=7 {for orientation in [Orientation::FlipHorizontal,Orientation::Rotate180,Orientation::FlipVertical] {
  let mut image=RasterImage{width,height,pixels:(0..width*height*4).map(|i|i as u8).collect()};let mut expected=Vec::new();orient_pixels(&image,orientation,&mut expected,(width*height) as usize);let count=orientation_pairs(width as usize,height as usize,orientation).unwrap();for at in 0..count{orient_pairs(&mut image,orientation,at,1)}assert_eq!(image.pixels,expected);
 }}}
}
