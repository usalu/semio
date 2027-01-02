use super::*;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent,DocumentSceneNode,DocumentScenePlan};
use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedGeometry,PreparedPaint,PreparedScene};
#[test]
fn crop_projection_emits_handles_and_hint_for_the_live_image() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/crop-overlay.json")).unwrap();
 let id=law["id"].as_str().unwrap();
 let transform=serde_json::from_value(law["transform"].clone()).unwrap();
 let size:[f64;2]=serde_json::from_value(law["size"].clone()).unwrap();
 let source=serde_json::from_value(law["source"].clone()).unwrap();
 let crop=crate::DrawingCropPreview{layer_id:id.into(),transform,size,crop:None,source};
 let points=crop_handles(&crop,1.0);
 for (i,p) in [0,2,4,6].into_iter().zip(law["corners"].as_array().unwrap()) {assert_eq!(points[i],serde_json::from_value::<[f64;2]>(p.clone()).unwrap());}
 let image=semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width:1,height:1,pixels:vec![255;4]});
 let mut document=DrawingSnapshot::default();
 document.layers.push(semio_s_artifact_draw_drawing_model::create_layer_by_kind(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_owned().into()).unwrap(),"image"));
 let scene=PreparedScene{plan:DocumentScenePlan{assets:vec![RasterSceneAsset{id:"asset".into(),image,picture:None}],nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:id.into(),groups:Vec::new(),transform,opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Image{asset:"asset".into(),width:size[0],height:size[1],crop:None}}]},geometry:vec![PreparedGeometry{geometry_bounds:Some([0.0,0.0,size[0],size[1]]),bounds:Some([0.0,0.0,size[0],size[1]]),paint:PreparedPaint::Empty}],flatness:0.001,counts:Default::default()};
 let mut preview=DrawingGesturePreview::default();preview.crop=Some(crop);
 let output=project(Some(&scene),7,&document,&config::DrawingCanvasWindowConfig::default(),&preview,"selectDirect",&[id.to_owned()],&[],&[],&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,None,&mut window_picture::WindowPicture::default(),true,None).unwrap();
 let records:Vec<serde_json::Value>=serde_json::from_str(output.overlay_layers_json.as_deref().unwrap()).unwrap();
 for id in law["records"].as_array().unwrap() {assert!(records.iter().any(|r|r["id"]==*id),"missing {id}");}
 assert!(records.iter().any(|r|r["id"]=="meta:utility" && r["cursors"].as_array().map_or(false,|zones|zones.len()==8)));
}
