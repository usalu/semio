//! 🎞️ Painting in row bands against painting in one piece on the fixture shared with TypeScript, and a 3840 × 2160 export
//! whose every turn gets only the grant an export step really has.
use crate::raster::*;
use std::sync::Arc;
use serde_json::Value;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect,DrawingSceneGroup,DrawingSceneShadow};

#[path="../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]mod funding;

const EXPORT_STEP:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:16_777_216,maximum_release_bytes:1_048_576,maximum_depth:4_096};

fn generous()->funding::Wallet{funding::Wallet::from_grant(RetainedCloneGrant{maximum_items:usize::MAX>>1,maximum_copy_bytes:usize::MAX>>1,maximum_capacity_bytes:usize::MAX>>1,maximum_release_bytes:usize::MAX>>1,maximum_depth:4_096},usize::MAX>>1)}
fn number(value:&Value)->f64{value.as_f64().unwrap()}
fn effect_of(value:&Value)->Option<DrawingSceneEffect>{
 value.get("effect").map(|effect|DrawingSceneEffect{blur:number(&effect["blur"]),shadow:effect.get("shadow").map(|shadow|DrawingSceneShadow{dx:number(&shadow["dx"]),dy:number(&shadow["dy"]),blur:number(&shadow["blur"]),color:serde_json::from_value(shadow["color"].clone()).unwrap()})})
}
fn input(v:&Value)->RasterSceneInput{
 let assets=v["assets"].as_array().unwrap().iter().map(|asset|{let image=&asset["image"];let bytes:Vec<u8>=serde_json::from_value(image["pixels"].clone()).unwrap();let samples=semio_framework_value_persistent::list::PagedList::try_from_iter(bytes.chunks_exact(4).map(|p|[p[0],p[1],p[2],p[3]])).unwrap();RasterSceneAsset{id:asset["id"].as_str().unwrap().into(),image:Arc::new(semio_framework_pixels::PagedRaster{width:number(&image["width"])as u32,height:number(&image["height"])as u32,samples})}}).collect();
 let nodes=v["nodes"].as_array().unwrap().iter().map(|n|{
  let c=&n["content"];let content=if c["kind"]=="path"{RasterSceneContent::Path{segments:serde_json::from_value(c["segments"].clone()).unwrap(),fill_rule:serde_json::from_value(c["fillRule"].clone()).unwrap(),fill:serde_json::from_value(c["fill"].clone()).unwrap(),stroke:serde_json::from_value(c["stroke"].clone()).unwrap()}}else{RasterSceneContent::Image{asset:c["asset"].as_str().unwrap().into(),width:number(&c["width"]),height:number(&c["height"]),crop:None}};
  let groups=n["groups"].as_array().unwrap().iter().map(|g|DrawingSceneGroup{id:g["id"].as_str().unwrap().into(),opacity:number(&g["opacity"]),blend_mode:g["blendMode"].as_str().unwrap().into(),effect:effect_of(g)}).collect();
  RasterSceneNode{id:n["id"].as_str().unwrap().into(),groups,transform:serde_json::from_value(n["transform"].clone()).unwrap(),opacity:number(&n["opacity"]),blend_mode:n["blendMode"].as_str().unwrap().into(),visible:n["visible"].as_bool().unwrap(),content}
 }).collect();
 RasterSceneInput{width:number(&v["width"])as u32,height:number(&v["height"])as u32,origin:serde_json::from_value(v["origin"].clone()).unwrap(),tolerance:number(&v["tolerance"]),max_pixels:number(&v["maxPixels"])as usize,max_source_bytes:number(&v["maxSourceBytes"])as usize,assets,nodes}
}
fn painted(value:RasterSceneInput,rows:u32)->Vec<u8>{
 let width=value.width as usize;let mut out=vec![0;width*value.height as usize*4];
 let job=if rows==value.height{RasterSceneJob::new(value)}else{RasterSceneJob::new_banded(value,rows)};
 let mut job=funding::Funded::from_parts(job,generous());
 for _ in 0..50_000_000{
  let progress=job.turn(4096,|owner,work,effect|owner.advance(4096,work,effect)).unwrap();
  if progress.phase=="band"||progress.done{
   let(top,image)=job.turn(1,|owner,_,_|owner.take_band()).unwrap();let start=top as usize*width*4;out[start..start+image.pixels.len()].copy_from_slice(&image.pixels);
   if progress.done{job.finish();return out;}
   let mut spare=image.pixels;spare.clear();job.turn(1,|owner,_,_|owner.next_band(spare));
  }
 }
 panic!("banded scene did not finish");
}
#[test]
fn bands_of_any_height_equal_one_piece(){
 let law:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🎞️bands/🔣️.json")).unwrap();
 let height=number(&law["input"]["height"])as u32;let whole=painted(input(&law["input"]),height);
 assert!(whole.chunks_exact(4).any(|pixel|pixel[3]>0));
 for rows in law["bandRows"].as_array().unwrap(){
  let banded=painted(input(&law["input"]),number(rows)as u32);
  assert_eq!(whole.iter().zip(&banded).position(|(a,b)|a!=b),None,"bands of {rows} rows differ");
 }
}
#[test]
fn a_3840_by_2160_export_paints_under_the_grants_of_an_export_step(){
 let(width,height,rows)=(3840u32,2160u32,64u32);
 let source=serde_json::json!({"width":width,"height":height,"origin":[0,0],"tolerance":0.01,"maxPixels":67108864,"maxSourceBytes":1000,"assets":[],"nodes":[{"id":"back","groups":[],"transform":[1,0,0,1,0,0],"opacity":1,"blendMode":"normal","visible":true,"content":{"kind":"path","fillRule":"nonzero","fill":{"kind":"solid","color":[1,0,0,1]},"stroke":null,"segments":[{"kind":"move","to":[0,0]},{"kind":"line","to":[width,0]},{"kind":"line","to":[width,height]},{"kind":"line","to":[0,height]},{"kind":"close"}]}}]});
 let mut job=RasterSceneJob::new_banded(input(&source),rows);let mut seen=0;let mut spare=Vec::new();let mut idle=0;
 loop{
  let mut bank=funding::Wallet::from_grant(EXPORT_STEP,1);
  let progress=bank.turn_effect(EXPORT_STEP.maximum_items,|work,effect|job.advance(EXPORT_STEP.maximum_items,work,effect)).unwrap();
  idle=if job.last_turn_work()==0{idle+1}else{0};
  assert!(idle<256,"the export grant cannot fund {:?} in phase {}",job.next_work_demand(),progress.phase);
  if progress.phase=="band"||progress.done{
   let(top,image)=job.take_band().unwrap();assert_eq!(top,seen);assert!(image.pixels.len()<=1_048_576);assert!(image.pixels.chunks_exact(4).all(|pixel|pixel==[255,0,0,255]));seen+=image.height;
   if progress.done{break;}
   spare=image.pixels;spare.clear();job.next_band(std::mem::take(&mut spare));
  }
 }
 assert_eq!(seen,height);
 funding::Funded::from_parts(job,generous()).finish();
}
