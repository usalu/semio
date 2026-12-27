#[path="../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod scene_funding;
#[allow(unused_imports)] use {semio_s_artifact_draw_drawing_scene::{booleans::*,identity::*,preparation::*,raster::*,retirement::*,text::*,trace::*,view::*},semio_s_artifact_draw_drawing_scene_paint::{*,picking::*,placement::*}};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::{PathSegment, FillStyle, StrokeStyle};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::preparation::{DocumentScenePlan, DocumentSceneNode, DocumentSceneContent, DocumentSceneError};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
#[allow(unused_imports)] use std::borrow::Cow;
#[allow(unused_imports)] use semio_framework_value::{DslValue,ToValue};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::view::*;
use serde_json::{Value,json};
fn neutral(value:Value)->Value{match value{Value::Number(n)=>json!(n.as_f64().unwrap()),Value::Array(items)=>Value::Array(items.into_iter().map(neutral).collect()),Value::Object(fields)=>Value::Object(fields.into_iter().map(|(key,value)|(key,neutral(value))).collect()),other=>other}}
#[test]
fn mounted_vector_view_preserves_shared_records_and_borrows_paths(){let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/👁️view/🔣️.json")).unwrap();let rows:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();for sample in cases.as_array().unwrap(){let row=rows.as_array().unwrap().iter().find(|row|row["name"]==sample["name"]).unwrap();let doc=serde_json::from_value(row["document"].clone()).unwrap();let mut job=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&doc,Default::default(),Default::default()).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,7,scene_wallet).done{}let(mut vector_close,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(vector_close,scene_wallet,1);let plan=plan.unwrap();let views=nodes(&plan,None).unwrap();let records:Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&views)).unwrap();assert_eq!(neutral(records),neutral(sample["expected"].clone()),"{}",sample["name"]);for view in &views{let node=plan.nodes.iter().find(|node|node.id==view.id).unwrap();if let DocumentSceneContent::Path{segments,..}=&node.content{assert_eq!(view.segments.as_ptr(),segments.as_ptr());}}drop(views);scene_wallet.close_owned(plan);}}

#[test]
fn mounted_vector_view_refuses_missing_assets_and_unresolved_algorithms(){let invalids:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/👁️view/⚠️invalid/🔣️.json")).unwrap();let rows:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();for row in invalids.as_array().unwrap(){let source=rows.as_array().unwrap().iter().find(|source|source["name"]==row["source"]).unwrap();let document=serde_json::from_value(source["document"].clone()).unwrap();let mut plan=if row["action"]=="prepare-only"{let mut job=semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneJob::new(&document,Default::default()).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,7,scene_wallet).done{}let(mut preparation_close,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(preparation_close,scene_wallet,1);scene_funding::Funded::from_parts(plan.unwrap(),scene_wallet)}else{let mut job=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&document,Default::default(),Default::default()).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,7,scene_wallet).done{}let(mut vector_close,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(vector_close,scene_wallet,1);scene_funding::Funded::from_parts(plan.unwrap(),scene_wallet)};if row["action"]=="remove-assets"{plan.assets.clear();}let error=nodes(&plan,None).err().expect("invalid completed scene must be refused");assert!(error.to_string().contains(row["error"].as_str().unwrap()));plan.finish();}}

#[test]
fn mounted_vector_view_bounds_share_affine_stroke_image_text_and_curve_cases(){
 let rows:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/👁️view/📐️bounds/🔣️.json")).unwrap();
 for row in rows.as_array().unwrap(){let record=&row["record"];let segments:Vec<PathSegment>=serde_json::from_value(record["segments"].clone()).unwrap();let transform=serde_json::from_value(record["transform"].clone()).unwrap();let stroke:Option<StrokeStyle>=record.get("stroke").map(|value|serde_json::from_value(value.clone()).unwrap());let asset=RasterSceneAsset{picture:None,id:"bounds-asset".into(),image:semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::RasterImage{width:1,height:1,pixels:vec![0,0,0,0]})};let image=record.get("image").map(|value|(&asset,value["width"].as_f64().unwrap(),value["height"].as_f64().unwrap()));
 let node=PreparedSceneNode{id:"bounds",groups:&[],transform,segments:Cow::Borrowed(&segments),fill:None,stroke:stroke.as_ref(),opacity:1.0,blend_mode:"normal",visible:true,fill_rule:None,image,crop:None};
 let actual=node.bounds();if row["bounds"].is_null(){assert!(actual.is_none());}else{for (index,value) in actual.unwrap().iter().enumerate(){assert!((*value-row["bounds"][index].as_f64().unwrap()).abs()<1e-10,"{}",row["name"]);}}
 }
 let node=PreparedSceneNode{id:"hidden",groups:&[],transform:[1.0,0.0,0.0,1.0,0.0,0.0],segments:Cow::Borrowed(&[]),fill:None,stroke:None,opacity:1.0,blend_mode:"normal",visible:false,fill_rule:None,image:None,crop:None};
 assert_eq!(bounds(None,&[node]),[0.0,0.0,1024.0,1024.0]);
}

#[test]
fn mounted_vector_selection_bounds_respect_visible_paint_and_actual_authored_lock_ancestry(){
 let cases:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/👁️view/📐️selection/🔣️.json")).unwrap();let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();
 fn configure(layer:&mut semio_s_artifact_draw_drawing_model::DrawingLayerNode,row:&Value){let id=semio_s_artifact_draw_drawing_model::layer_id(layer).to_string();let base=semio_s_artifact_draw_drawing_model::layer_base_mut(layer);if row["locked"].as_array().unwrap().iter().any(|value|value==&id){base.locked=true;}if row["hidden"].as_array().unwrap().iter().any(|value|value==&id){base.visible=false;}if row["zeroOpacity"].as_array().unwrap().iter().any(|value|value==&id){base.opacity=0.0;}if let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)=layer{if row["ordinary"]==true{group.isolation=false;group.base.opacity=1.0;group.base.blend_mode="normal".into();}for child in &mut group.children{configure(child,row);}}}
 for row in cases{let source=rows.iter().find(|source|source["name"]==row["source"]).unwrap();let mut document:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot=serde_json::from_value(source["document"].clone()).unwrap();for layer in &mut document.layers{configure(layer,&row);}let selected:Vec<String>=serde_json::from_value(row["selected"].clone()).unwrap();for grant in [1,7,4096]{let mut job=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&document,Default::default(),Default::default()).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,grant,scene_wallet).done{}let(mut vector_close,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(vector_close,scene_wallet,1);let plan=plan.unwrap();let before=plan.nodes.iter().map(|node|node.source_path.as_ptr()).collect::<Vec<_>>();let actual=selection_bounds(&plan,&selected).unwrap();assert_eq!(neutral(json!(actual)),neutral(row["expected"].clone()),"{}",row["name"]);assert_eq!(before,plan.nodes.iter().map(|node|node.source_path.as_ptr()).collect::<Vec<_>>());let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan,0.001,semio_s_artifact_draw_drawing_scene_paint::scene::PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000});while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,grant,scene_wallet).done{}let(mut cleanup,prepared)=paint.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,scene_wallet,grant);let prepared=prepared.unwrap();let cached=semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(&prepared,&selected).unwrap();assert_eq!(neutral(json!(cached)),neutral(row["expected"].clone()),"cached selection bounds for {}",row["name"]);let scene=semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::project_scene(Some(&prepared),1,&document,&Default::default(),&Default::default(),"selectDirect",&selected,&[],&[],&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,None).unwrap();let records:Vec<Value>=serde_json::from_str(&scene.folded_layers_json()).unwrap();let mut many=selected.clone();many.extend((0..300).map(|index|format!("absent-{index}")));assert_eq!(semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(&prepared,&many).unwrap(),cached,"a selection of any size for {}",row["name"]);semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::project_scene(Some(&prepared),1,&document,&Default::default(),&Default::default(),"selectDirect",&many,&[],&[],&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,None).unwrap();assert_incremental_preview(&prepared,&document,&selected,&scene);for image in records.iter().filter_map(|record|record.get("image")){assert!(image["assetId"].is_string());assert!(image.get("src").is_none());}let ids:Vec<_>=records.iter().filter_map(|record|record["id"].as_str()).collect();assert_eq!(ids.iter().filter(|id|id.starts_with("overlay:transform-handle:")).count(),if actual.is_some(){9}else{0},"{} scene records {ids:?}",row["name"]);assert_eq!(records.iter().filter(|record|record["id"]=="overlay:selection-bounds").count(),usize::from(actual.is_some()));let mut cleanup=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(prepared);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,scene_wallet,grant);}}
}

fn scene_test_work()->scene_funding::Wallet{let v:serde_json::Value=serde_json::from_str(include_str!("../../../🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&v["stock"];scene_funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize,maximum_release_bytes:v["release"].as_u64().unwrap()as usize,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}

fn assert_incremental_preview(prepared:&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene,document:&semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot,selected:&[String],still:&semio_plugin::Canvas2dScene){
 let movement=(selected.to_vec(),[1.0,0.0,0.0,1.0,5.0,7.0]);let mut preview=semio_s_artifact_draw_drawing_editor_tool::DrawingGesturePreview::default();preview.transformation=Some(movement.clone());
 let dragged=semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::project_scene(Some(prepared),1,document,&Default::default(),&preview,"selectDirect",selected,&[],&[],&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,None).unwrap();
 assert_eq!(dragged.layers_json,still.layers_json,"a drag leaves the document picture untouched");
 let full=nodes(&prepared.plan,Some(&movement)).unwrap();
 let folded:Vec<Value>=serde_json::from_str::<Vec<Value>>(&dragged.folded_layers_json()).unwrap().into_iter().filter(|record|full.iter().any(|node|record["id"]==node.id)).collect();
 assert_eq!(folded.len(),full.len(),"the incremental picture has every node once");
 assert_records_are_reused(prepared);
 for(record,node)in folded.iter().zip(&full){assert_eq!(record["id"],node.id,"paint order is kept");assert_eq!(neutral(record["transform"].clone()),neutral(json!(node.transform)),"the incremental picture equals the full one");}
}

fn assert_records_are_reused(prepared:&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene){
 let roots=prepared.plan.nodes.iter().filter_map(|node|node.source_path.first()).map(|root|usize::from(*root)+1).max().unwrap_or(0);
 let mut picture=semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::window_picture::WindowPicture::default();
 picture.update(Some(prepared),Some((1,None,Vec::new())),roots,&[],&[]).unwrap();
 let (full,census)=(picture.manifest.inline(),picture.manifest.census());
 picture.update(Some(prepared),Some((1,None,Vec::new())),roots,&[],&[]).unwrap();
 assert_eq!(picture.manifest.census(),census,"a camera move takes in nothing");
 if roots>0{
  picture.update(Some(prepared),Some((2,Some(1),vec![0])),roots,&[],&[]).unwrap();
  let spent=picture.manifest.census();
  assert_eq!(spent.groups-census.groups,1,"one changed layer is one group");
  assert!(spent.chunks-census.chunks<=2);
  assert_eq!(picture.manifest.inline(),full);
 }
}

/// ⏱️ Frame cost of the real canvas projection over generated documents, up to the scene preparation limit.
#[test]
#[ignore = "latency bench: run in release with --ignored --nocapture"]
fn project_scene_frame_bench(){
 use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::{config::DrawingCanvasWindowConfig,project_scene};
 for layers in [100usize,1000,1023]{
  let mut document=semio_s_artifact_draw_drawing_model::default_drawing_document("bench",None);
  document.layers=(0..layers).map(|index|{let name=format!("layer-{index}");let segments=vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[8.0,0.0]},PathSegment::Line{to:[8.0,8.0]},PathSegment::Close];let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.clone().into()).unwrap(),&name,segments.into());let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);base.transform.x=(index%100)as f64*12.0;base.transform.y=(index/100)as f64*12.0;base.attributes.fill=Some(FillStyle::Solid{color:[0.0,0.0,0.0,1.0]});layer}).collect::<Vec<_>>().into();
  let mut job=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&document,Default::default(),Default::default()).unwrap();let mut wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,4096,wallet).done{}let(mut vector_close,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(vector_close,wallet,1);
  let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_paint::scene::PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000});while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,4096,wallet).done{}let(mut cleanup,prepared)=paint.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,wallet,4096);let prepared=prepared.unwrap();
  let all=(0..layers).map(|index|format!("layer-{index}")).collect::<Vec<_>>();let one=vec![all[layers/2].clone()];
  for(gesture,selected,dragged,pan,zoom)in[("pan",Vec::new(),false,1.0,0.0),("zoom",Vec::new(),false,0.0,0.01),("dragOne",one,true,0.0,0.0),("dragAll",all.clone(),true,0.0,0.0),("selectAll",all.clone(),false,0.0,0.0)]{
   let mut spent=(0..20).map(|frame|{let mut config=DrawingCanvasWindowConfig::default();config.framed=true;config.viewport.x+=pan*frame as f64;config.viewport.zoom+=zoom*frame as f64;let mut preview=semio_s_artifact_draw_drawing_editor_tool::DrawingGesturePreview::default();if dragged{preview.transformation=Some((selected.clone(),[1.0,0.0,0.0,1.0,frame as f64,0.0]));}let start=std::time::Instant::now();let scene=project_scene(Some(&prepared),1,&document,&config,&preview,"selectDirect",&selected,&[],&[],&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,None).unwrap();std::hint::black_box(&scene);start.elapsed().as_secs_f64()*1000.0}).collect::<Vec<_>>();
   spent.sort_by(f64::total_cmp);println!("{layers} {gesture} {:.3} ms",spent[18]);
  }
 }
}

#[test]
fn a_document_change_walks_and_measures_only_the_changed_roots_and_a_selection_is_one_record(){
 use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::window_picture::{PictureMemo,WindowPicture};
 let mut document=semio_s_artifact_draw_drawing_model::default_drawing_document("changed",None);
 document.layers=(0..50).map(|index|{let name=format!("layer-{index}");semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.clone().into()).unwrap(),&name,vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[index as f64+1.0,8.0]}].into())}).collect::<Vec<_>>().into();
 document.artboard=None;
 let mut picture=WindowPicture::default();
 picture.derive(None,Some(&(1,None,Vec::new())),&document);picture.update(None,Some((1,None,Vec::new())),50,&[],&[]).unwrap();
 assert_eq!((picture.index.walked,picture.measured),(50,50));
 assert_eq!(picture.artboard(&document),[50.0,8.0]);
 picture.derive(None,Some(&(2,Some(1),vec![49])),&document);picture.update(None,Some((2,Some(1),vec![49])),50,&[],&[]).unwrap();
 assert_eq!((picture.index.walked,picture.measured),(51,51),"one changed root is one walk and one measurement");
 let census=picture.manifest.census();
 let all=(0..50).map(|index|format!("layer-{index}")).collect::<Vec<_>>();
 picture.update(None,Some((2,Some(1),Vec::new())),50,&[],&all).unwrap();
 assert_eq!(picture.manifest.census().groups-census.groups,1,"a selection change is one group");
 assert!(picture.manifest.inline().contains("meta:selection"));
 let census=picture.manifest.census();
 picture.update(None,Some((2,Some(1),Vec::new())),50,&[],&all).unwrap();
 assert_eq!(picture.manifest.census(),census,"an unchanged selection is not serialised again");
 let mut memo=PictureMemo::default();
 for _ in 0..3{memo.outline(Some((1,1)),["a","b"],&[],&[],||DslValue::Null);}
 assert_eq!(memo.computed,1,"a camera move computes no outline");
}

/// ⏱️ Frame cost of the manifest path: the projection of a scene build plus the picture update one moved layer costs.
#[test]
#[ignore = "latency bench: run in release with --ignored --nocapture"]
fn window_picture_frame_bench(){
 use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::window_picture::WindowPicture;
 for layers in [100usize,1000,1023]{
  let mut document=semio_s_artifact_draw_drawing_model::default_drawing_document("bench",None);
  document.layers=(0..layers).map(|index|{let name=format!("layer-{index}");let segments=vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[8.0,0.0]},PathSegment::Line{to:[8.0,8.0]},PathSegment::Close];let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.clone().into()).unwrap(),&name,segments.into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).transform.x=index as f64*12.0;layer}).collect::<Vec<_>>().into();
  let mut job=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&document,Default::default(),Default::default()).unwrap();let mut wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,4096,wallet).done{}let(mut vector_close,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(vector_close,wallet,1);
  let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_paint::scene::PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000});while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,4096,wallet).done{}let(mut cleanup,prepared)=paint.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,wallet,4096);let prepared=prepared.unwrap();
  let mut picture=WindowPicture::default();let start=std::time::Instant::now();picture.update(Some(&prepared),Some((1,None,Vec::new())),layers,&[],&[]).unwrap();println!("{layers} build {:.3} ms",start.elapsed().as_secs_f64()*1000.0);
  let mut held=1u64;
  for(gesture,roots)in[("pan",Vec::new()),("dragOne",vec![layers/2]),("dragAll",(0..layers).collect::<Vec<_>>())]{
   let mut spent=(0..20).map(|_|{let basis=held;if gesture!="pan"{held+=1;}let start=std::time::Instant::now();picture.update(Some(&prepared),Some((held,Some(basis),roots.clone())),layers,&[],&[]).unwrap();std::hint::black_box(picture.manifest.lane().len());start.elapsed().as_secs_f64()*1000.0}).collect::<Vec<_>>();
   spent.sort_by(f64::total_cmp);println!("{layers} {gesture} {:.3} ms",spent[18]);
  }
 }
}

