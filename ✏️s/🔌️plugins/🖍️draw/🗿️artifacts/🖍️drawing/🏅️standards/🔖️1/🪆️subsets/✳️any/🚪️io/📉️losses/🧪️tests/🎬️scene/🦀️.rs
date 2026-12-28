//! 🎬️ What the export producer counts of a resolved scene: the shared cases, built as real scene nodes and held by `report_scene`.
use super::*;
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect,DrawingSceneGroup,DrawingSceneShadow,FillStyle,StrokeStyle,fill_rule::FillRule};
use serde_json::Value;
use std::collections::BTreeMap;

/// 🔢️ A number field.
fn number(value:&Value)->f64{value.as_f64().unwrap()}
/// 🔤️ A text field.
fn text(value:&Value)->String{value.as_str().unwrap().into()}
/// 🌫️ The blur and shadow of one scope; `null` is no effect.
fn effect(value:&Value)->Option<DrawingSceneEffect>{
 (!value.is_null()).then(||DrawingSceneEffect{blur:number(&value["blur"]),shadow:(!value["shadow"].is_null()).then(||{let shadow=&value["shadow"];DrawingSceneShadow{dx:number(&shadow["dx"]),dy:number(&shadow["dy"]),blur:number(&shadow["blur"]),color:serde_json::from_value(shadow["color"].clone()).unwrap()}})})
}
/// 🧩️ One scene node of a case.
fn node(value:&Value)->DocumentSceneNode{
 let fill:Option<FillStyle>=serde_json::from_value(value["fill"].clone()).unwrap();
 let stroke:Option<StrokeStyle>=serde_json::from_value(value["stroke"].clone()).unwrap();
 let content=match value["content"].as_str().unwrap(){
  "image"=>DocumentSceneContent::Image{asset:"asset".into(),width:1.0,height:1.0,crop:None},
  "glyphs"=>DocumentSceneContent::Glyphs{content:"a".into(),x:0.0,y:0.0,size:1.0,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta,typography:None,lines:Vec::new(),path:None,segments:Vec::new(),fill_rule:FillRule::Nonzero,fill,stroke},
  _=>DocumentSceneContent::Path{segments:Vec::new(),fill_rule:FillRule::Nonzero,fill,stroke},
 };
 let groups=value["groups"].as_array().unwrap().iter().map(|group|DrawingSceneGroup{id:text(&group["id"]),opacity:number(&group["opacity"]),blend_mode:text(&group["blendMode"]),effect:effect(&group["effect"])}).collect();
 DocumentSceneNode{source_path:Vec::new(),locked_ancestors:0,id:"node".into(),groups,transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:number(&value["opacity"]),blend_mode:text(&value["blendMode"]),visible:value["visible"].as_bool().unwrap(),content}
}

#[test]
fn a_resolved_scene_is_counted_as_the_shared_cases_say(){
 let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 for case in fixture["scenes"].as_array().unwrap(){
  let mut plan=DocumentScenePlan::default();
  plan.nodes=case["nodes"].as_array().unwrap().iter().map(node).collect();
  let mut raw=OwnedSerializerOutput::empty();
  report_scene(&mut raw,case["format"].as_str().unwrap(),&plan);
  let said:BTreeMap<String,u64>=raw.notices.iter().map(|notice|(notice.code.0.clone(),notice.params.0.iter().find(|(name,_)|name=="count").unwrap().1.parse().unwrap())).collect();
  let expected:BTreeMap<String,u64>=serde_json::from_value(case["said"].clone()).unwrap();
  assert_eq!(said,expected,"{}",case["name"]);
 }
}
