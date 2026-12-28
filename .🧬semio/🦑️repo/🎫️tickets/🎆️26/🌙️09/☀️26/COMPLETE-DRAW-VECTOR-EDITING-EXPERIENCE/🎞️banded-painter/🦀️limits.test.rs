//! 🏔️ Large pictures on the fixture shared with TypeScript: many full-width layers per band, one band of an A0 sheet at
//! 300 dpi, and the scale suggested when effects do not fit.
use crate::raster::*;
use serde_json::Value;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_draw_drawing_model::DrawingSceneGroup;
use semio_s_artifact_draw_drawing_geometry::export_runs::{effects_fit,largest_effect_scale};

#[path="../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]mod funding;

fn generous()->funding::Wallet{funding::Wallet::from_grant(RetainedCloneGrant{maximum_items:usize::MAX>>1,maximum_copy_bytes:usize::MAX>>1,maximum_capacity_bytes:usize::MAX>>1,maximum_release_bytes:usize::MAX>>1,maximum_depth:4_096},usize::MAX>>1)}
fn law()->Value{serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🏔️limits/🔣️.json")).unwrap()}
fn number(value:&Value)->f64{value.as_f64().unwrap()}
fn whole(value:&Value)->usize{value.as_u64().unwrap()as usize}
fn scopes<'a>(law:&'a Value,layer:usize)->Vec<&'a Value>{law["stack"]["groups"].as_array().unwrap().iter().filter(|group|layer>=whole(&group["from"])&&layer<whole(&group["to"])).collect()}
fn color(law:&Value,layer:usize)->[f64;4]{let colors=law["stack"]["colors"].as_array().unwrap();serde_json::from_value(colors[layer%colors.len()].clone()).unwrap()}
fn scene(law:&Value,width:u32,height:u32,layers:usize,max_pixels:usize,grouped:bool)->RasterSceneInput{
 let(w,h)=(f64::from(width)+1.0,f64::from(height)+1.0);
 let segments=serde_json::json!([{"kind":"move","to":[-1,-1]},{"kind":"line","to":[w,-1]},{"kind":"line","to":[w,h]},{"kind":"line","to":[-1,h]},{"kind":"close"}]);
 let nodes=(0..layers).map(|layer|RasterSceneNode{id:format!("layer-{layer}").into(),groups:if grouped{scopes(law,layer).iter().map(|group|DrawingSceneGroup{id:group["id"].as_str().unwrap().into(),opacity:number(&group["opacity"]),blend_mode:"normal".into(),effect:None}).collect()}else{Vec::new()},transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:RasterSceneContent::Path{segments:serde_json::from_value(segments.clone()).unwrap(),fill_rule:serde_json::from_value(serde_json::json!("nonzero")).unwrap(),fill:serde_json::from_value(serde_json::json!({"kind":"solid","color":color(law,layer)})).unwrap(),stroke:None}}).collect();
 RasterSceneInput{width,height,origin:[0.0;2],tolerance:number(&law["stack"]["tolerance"]),max_pixels,max_source_bytes:1000,assets:Vec::new(),nodes}
}
/// 🎞️ Every band a job hands out, stacked; `rows` of `None` paints in one piece.
fn painted(value:RasterSceneInput,rows:Option<u32>,only:Option<u32>)->Vec<u8>{
 let mut out=Vec::new();
 let mut job=funding::Funded::from_parts(match rows{Some(rows)=>RasterSceneJob::new_banded(value,rows),None=>RasterSceneJob::new(value)},generous());
 for _ in 0..50_000_000{
  let progress=job.turn(4096,|owner,work,effect|owner.advance(4096,work,effect)).unwrap();
  if progress.phase=="band"||progress.done{
   let(top,image)=job.turn(1,|owner,_,_|owner.take_band()).unwrap();
   if only.is_none_or(|wanted|wanted==top){out.extend_from_slice(&image.pixels);}
   if progress.done||only==Some(top){job.finish();return out;}
   let mut spare=image.pixels;spare.clear();job.turn(1,|owner,_,_|owner.next_band(spare));
  }
 }
 panic!("banded scene did not finish");
}
type Pixel=[f64;4];
fn over(back:Pixel,front:Pixel,opacity:f64)->Pixel{
 let alpha=front[3]*opacity;if alpha==0.0{return back;}let out=alpha+back[3]*(1.0-alpha);
 [(alpha*front[0]+(1.0-alpha)*back[3]*back[0])/out,(alpha*front[1]+(1.0-alpha)*back[3]*back[1])/out,(alpha*front[2]+(1.0-alpha)*back[3]*back[2])/out,out]
}
/// 🧮️ The same stack composited by hand, on the eight-bit colour each layer is painted with.
fn expected(law:&Value,layers:usize,grouped:bool)->[u8;4]{
 let mut stack:Vec<(Option<&Value>,Pixel)>=vec![(None,[0.0;4])];
 let close=|stack:&mut Vec<(Option<&Value>,Pixel)>|{let(group,pixel)=stack.pop().unwrap();let below=stack.last_mut().unwrap();below.1=over(below.1,pixel,number(&group.unwrap()["opacity"]));};
 for layer in 0..layers{
  let wanted=if grouped{scopes(law,layer)}else{Vec::new()};
  while stack.len()>1&&!wanted.contains(&stack.last().unwrap().0.unwrap()){close(&mut stack);}
  for group in wanted.iter().skip(stack.len()-1){stack.push((Some(group),[0.0;4]));}
  let top=stack.last_mut().unwrap();top.1=over(top.1,color(law,layer).map(|value|(value*255.0).round()/255.0),1.0);
 }
 while stack.len()>1{close(&mut stack);}
 stack[0].1.map(|value|(value*255.0).round()as u8)
}
fn near(pixels:&[u8],at:usize,wanted:[u8;4]){for c in 0..4{assert!(pixels[at*4+c].abs_diff(wanted[c])<=1,"pixel {at} channel {c}: {} instead of {}",pixels[at*4+c],wanted[c]);}}
fn stacked(size:&str){
 let law=law();let(stack,size)=(&law["stack"],&law[size]);let(width,height,layers)=(whole(&stack["width"])as u32,whole(&size["height"])as u32,whole(&stack["layers"]));
 let banded=painted(scene(&law,width,height,layers,whole(&size["maxPixels"]),true),Some(whole(&size["rows"])as u32),None);
 let one=painted(scene(&law,width,height,layers,67_108_864,true),None,None);
 assert_eq!(banded.len(),one.len());assert_eq!(one.iter().zip(&banded).position(|(a,b)|a!=b),None);
 for x in stack["probes"].as_array().unwrap(){near(&banded,whole(x),expected(&law,layers,true));}
}
#[test]
fn a_band_holds_one_tile_whatever_the_number_of_full_width_layers(){stacked("stack");}
#[test]
#[ignore = "benchmark over export-sized bands; run explicitly"]
fn benchmark_a_hundred_full_width_layers_over_export_sized_bands(){stacked("benchmark");}
#[test]
fn one_band_of_an_a0_sheet_at_300_dpi(){
 let law=law();let a0=&law["a0"];let(width,height,rows,top,layers)=(whole(&a0["width"])as u32,whole(&a0["height"])as u32,whole(&a0["rows"])as u32,whole(&a0["top"])as u32,whole(&a0["layers"]));
 let pixels=painted(scene(&law,width,height,layers,whole(&a0["maxPixels"]),false),Some(rows),Some(top));
 assert_eq!(pixels.len(),(width*rows*4)as usize);
 for x in a0["probes"].as_array().unwrap(){near(&pixels,(rows as usize-1)*width as usize+whole(x),expected(&law,layers,false));}
}
fn spread(list:&[Value],scale:f64)->f64{list.iter().map(|scope|(3.0*number(&scope["blur"])*scale).ceil()+scope.get("shadow").map_or(0.0,|shadow|(number(&shadow["dx"]).abs().max(number(&shadow["dy"]).abs())*scale+3.0*number(&shadow["blur"])*scale).ceil()+1.0)).sum()}
#[test]
fn the_suggested_scale_fits_with_nested_effects_too(){
 for row in law()["suggestions"].as_array().unwrap(){
  let(width,height,scale)=(whole(&row["width"])as u32,whole(&row["height"])as u32,number(&row["scale"]));let list=row["scopes"].as_array().unwrap();
  assert!(!effects_fit(width,height,spread(list,scale)));
  let smaller=largest_effect_scale(width,height,scale,spread(list,scale),list.len()as u32).unwrap();
  assert!(smaller>0.0&&smaller<scale);
  let side=|length:u32|(f64::from(length)*smaller/scale).ceil().max(1.0)as u32;
  assert!(effects_fit(side(width),side(height),spread(list,smaller)));
 }
}
