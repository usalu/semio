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
