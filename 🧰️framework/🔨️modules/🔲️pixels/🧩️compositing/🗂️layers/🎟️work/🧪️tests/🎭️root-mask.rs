//! 🎭️ Independent root mask allocation and pixel oracle.
use crate::{RasterImage,compositing::{CompositeBlend,layers::{RasterStackContent,RasterStackInput,RasterStackJob,RasterStackLayer,RasterStackMask,RasterStackTransform}},retirement::RasterLease};
use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
use std::sync::Arc;
#[path="../../../../../◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"] mod stack_wallet;
#[test]
fn independent_root_mask_prepares_one_allocation_per_turn_and_matches_tiny_skia(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎭️root-mask.json")).unwrap();let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
 let stock=RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<25,maximum_release_bytes:1<<26,maximum_depth:256};
 let transform=RasterStackTransform{x:0.,y:0.,a:1.,b:0.,c:0.,d:1.};
 let mask=RasterStackMask{enabled:true,linked:true,invert:false,transform,width:Some(width),height:Some(height),image_key:Some("mask".into())};
 let layer=RasterStackLayer{clipping:false,id:"root".into(),visible:true,opacity:1.,blend_mode:CompositeBlend::Normal,transform,mask:Some(mask),content:RasterStackContent::Pixel{width:Some(width),height:Some(height),image_key:Some("source".into())}};
 let image=|pixels|RasterLease(Arc::new(RasterImage{width:1,height:1,pixels}));
 let mut job=RasterStackJob::new(RasterStackInput{layers:vec![layer],images:vec![("source".into(),image(serde_json::from_value(fixture["source"].clone()).unwrap())),("mask".into(),image(serde_json::from_value(fixture["mask"].clone()).unwrap()))]});let mut done=false;
 for _ in 0..10000{let mut work=RetainedWorkLedger::new(stock);let mut actual=None;let result=job.advance(1024,&mut work,&mut actual).expect("one physical allocation per turn");if result.done{done=true;break;}}
 assert!(done);let output=job.result().unwrap();let mut reference=tiny_skia::Pixmap::new(width,height).unwrap();let mut path=tiny_skia::PathBuilder::new();path.push_rect(tiny_skia::Rect::from_xywh(0.,0.,width as f32,height as f32).unwrap());let mut paint=tiny_skia::Paint::default();paint.set_color_rgba8(255,0,0,255);reference.fill_path(&path.finish().unwrap(),&paint,tiny_skia::FillRule::Winding,tiny_skia::Transform::identity(),None);assert_eq!(output.image.pixels,reference.data());let expected:Vec<u8>=serde_json::from_value(fixture["expected"].clone()).unwrap();assert!(output.image.pixels.chunks_exact(4).all(|pixel|pixel==expected.as_slice()));
 let(owner,output)=job.into_retirement();let mut wallet=stack_wallet::Wallet::from_grant(stock,10000);wallet.close_owned(owner);wallet.close_owned(output.unwrap());
}

#[test]
fn keyless_identity_preserves_bounds_and_matches_reference_without_render_step(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/keyless-identity.json")).unwrap();
 let stock=RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<25,maximum_release_bytes:1<<26,maximum_depth:256};
 let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
 let transform=RasterStackTransform{x:0.,y:0.,a:1.,b:0.,c:0.,d:1.};
 for budget in fixture["grants"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize){
  let pixel=RasterStackLayer{clipping:false,id:"pixel".into(),visible:true,opacity:1.,blend_mode:CompositeBlend::Normal,transform:RasterStackTransform{x:0.5,y:0.5,..transform},mask:None,content:RasterStackContent::Pixel{width:Some(1),height:Some(1),image_key:Some("source".into())}};
  let blank=RasterStackLayer{clipping:false,id:"blank".into(),visible:true,opacity:1.,blend_mode:CompositeBlend::Normal,transform:RasterStackTransform{x:1.5,y:0.5,..transform},mask:None,content:RasterStackContent::Pixel{width:Some(width),height:Some(height),image_key:None}};
  let adjustment=RasterStackLayer{clipping:false,id:"reference".into(),visible:true,opacity:1.,blend_mode:CompositeBlend::Normal,transform,mask:None,content:RasterStackContent::BrightnessContrast{brightness:0.,contrast:0.}};
  let mut totals=Vec::new();let mut outputs=Vec::new();
  for reference in [false,true]{
   let mut layers=vec![pixel.clone(),blank.clone()];if reference{layers.push(adjustment.clone())}
   let image=RasterLease(Arc::new(RasterImage{width:1,height:1,pixels:serde_json::from_value(fixture["source"].clone()).unwrap()}));
   let mut job=RasterStackJob::new(RasterStackInput{layers,images:vec![("source".into(),image)]});let mut wallet=stack_wallet::Wallet::from_grant(stock,10000);let mut done=false;
   for _ in 0..10000{let progress=wallet.turn(budget,|work|job.advance(budget,work,&mut None)).unwrap();if progress.done{totals.push(progress.total);done=true;break}}
   assert!(done);let output=job.result().unwrap();assert_eq!([output.image.width,output.image.height],[width,height]);assert_eq!(output.origin,serde_json::from_value::<[f64;2]>(fixture["origin"].clone()).unwrap());outputs.push(output.image.pixels.clone());
   let(owner,output)=job.into_retirement();wallet.close_owned(owner);wallet.close_owned(output.unwrap());
  }
  let expected:Vec<u8>=serde_json::from_value(fixture["rgba"].clone()).unwrap();assert_eq!(outputs[0],expected);assert_eq!(outputs[0],outputs[1]);assert_eq!(totals[0],2+2*width as usize*height as usize);assert_eq!(totals[1]-totals[0],1+width as usize*height as usize);
  let mut oracle=tiny_skia::Pixmap::new(width,height).unwrap();let mut shape=tiny_skia::PathBuilder::new();shape.push_rect(tiny_skia::Rect::from_xywh(0.,0.,1.,1.).unwrap());let mut paint=tiny_skia::Paint::default();paint.set_color_rgba8(255,0,0,255);oracle.fill_path(&shape.finish().unwrap(),&paint,tiny_skia::FillRule::Winding,tiny_skia::Transform::identity(),None);assert_eq!(outputs[0],oracle.data());
 }
}
