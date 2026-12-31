#[path="../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod scene_funding;
#[allow(unused_imports)] use {semio_s_artifact_draw_drawing_scene::{booleans::*,identity::*,preparation::*,raster::*,retirement::*,text::*,trace::*,view::*},semio_s_artifact_draw_drawing_scene_paint::{*,picking::*,placement::*}};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedScene,PreparedPaint};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene_paint::scene::query::*;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentVectorJob, DocumentSceneLimits, DocumentAlgorithmLimits};
fn rows()->serde_json::Value{serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/📋️prepare/🎯️query/🔣️.json")).unwrap()}
fn scene(name:&str)->scene_funding::Funded<PreparedScene>{
 let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();let row=rows.as_array().unwrap().iter().find(|r|r["name"]==name).unwrap();scene_document(row["document"].clone())
}
fn scene_document(source:serde_json::Value)->scene_funding::Funded<PreparedScene>{
 let document=serde_json::from_value(source).unwrap();
 let algorithms=DocumentAlgorithmLimits{max_work:1000000000,trace:semio_s_artifact_draw_drawing_scene::trace::DocumentTraceLimits{max_pixels:16777216,max_admitted_pixels:67108864,max_source_bytes:268439552,max_edges:65536,max_segments:65536,max_retained_segments:65536,max_work:1000000000},booleans:semio_s_artifact_draw_drawing_scene::booleans::DocumentBooleanLimits{tolerance:0.005,epsilon:1e-8,max_depth:32,max_references:32768,max_edges:65536,max_parameters:262144,max_atomic_edges:65536,max_segments:65536,max_retained_segments:262144,max_work:1000000000}};
 let mut producer=DocumentVectorJob::new(&document,DocumentSceneLimits{max_nodes:1024,max_depth:32,max_segments:65536,max_references:32768,max_source_bytes:268439552,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole},algorithms).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(producer,4096,scene_wallet).done{}let(mut close,plan)=producer.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);
 let mut producer=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_paint::scene::PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000});while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(producer,4096,scene_wallet).done{}let(mut close,scene)=producer.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);scene_funding::Funded::from_parts(scene.unwrap(),scene_wallet)
}
fn identity()->PreparedSceneIdentity{PreparedSceneIdentity{source:SceneIdentity{instance:710034,base:9007199254740993,generation:u64::MAX,revision:[3;32]},build:9007199254740993,flatness:0.001}}
fn query(row:&serde_json::Value)->PreparedScenePick{let q=&row["query"];match q["kind"].as_str().unwrap(){"point"=>PreparedScenePick::Point{point:serde_json::from_value(q["point"].clone()).unwrap(),tolerance:q["tolerance"].as_f64().unwrap(),required_flatness:q["requiredFlatness"].as_f64().unwrap()},"rectangle"=>PreparedScenePick::Rectangle{start:serde_json::from_value(q["start"].clone()).unwrap(),end:serde_json::from_value(q["end"].clone()).unwrap(),crossing:q["crossing"].as_bool().unwrap()},_=>PreparedScenePick::Lasso{points:serde_json::from_value(q["points"].clone()).unwrap()}}}
fn close(scene:scene_funding::Funded<PreparedScene>){let(scene,mut scene_wallet)=scene.into_parts();let mut close=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(scene);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);assert!(close.terminal_is_empty());}
#[test]
fn prepared_scene_picking_uses_actual_resolved_paint_front_to_back_under_every_grant(){for row in rows().as_array().unwrap(){for grant in [1,7,4096]{let scene=scene(row["source"].as_str().unwrap());let pointer=scene.geometry.as_ptr();let mut job=PreparedScenePickJob::new(identity(),query(row),256).unwrap();let(mut work,mut done)=(0,false);assert!(job.result(identity()).is_err());for _ in 0..2000000{let p=job.advance(&scene,identity(),grant).unwrap();assert!(p.work>work&&p.work-work<=grant as u64);work=p.work;if p.done{done=true;break;}}assert!(done);let ids=job.result(identity()).unwrap().iter().map(|index|scene.plan.nodes[*index].id.as_str()).collect::<Vec<_>>();assert_eq!(serde_json::to_value(ids).unwrap(),row["expected"],"{}",row["source"]);assert_eq!(scene.geometry.as_ptr(),pointer);close(scene);}}}
#[test]
fn prepared_scene_query_refuses_pending_stale_cancelled_capacity_and_precision(){let scene=scene("shared asset geometry");let query=PreparedScenePick::Rectangle{start:[-1.0,-1.0],end:[3.0,2.0],crossing:false};let mut job=PreparedScenePickJob::new(identity(),query.clone(),1).unwrap();assert!(query_error_contains(&job.advance(&scene,identity(),4096).unwrap_err(),"capacity"));assert!(job.result(identity()).is_err());for grant in [0,9007199254740992]{assert!(PreparedScenePickJob::new(identity(),query.clone(),256).unwrap().advance(&scene,identity(),grant).is_err());}let mut job=PreparedScenePickJob::new(identity(),query.clone(),256).unwrap();job.advance(&scene,identity(),1).unwrap();job.cancel();assert!(job.advance(&scene,identity(),1).is_err());assert!(job.result(identity()).is_err());let mut job=PreparedScenePickJob::new(identity(),query,256).unwrap();job.advance(&scene,identity(),1).unwrap();assert!(query_error_contains(&job.advance(&scene,PreparedSceneIdentity{build:identity().build-1,..identity()},1).unwrap_err(),"authority"));assert!(job.result(identity()).is_err());assert!(PreparedScenePickJob::new(identity(),PreparedScenePick::Point{point:[0.0,0.0],tolerance:0.0,required_flatness:0.0005},256).is_err());close(scene);}
#[test]
fn cached_selection_bounds_share_unlocked_selected_group_prefix(){
 let mut ready=scene("group full affine");
 let expected=Some([22.0,34.0,27.0,37.0]);
 for id in ["group","child"] {
  assert_eq!(prepared_selection_bounds(&ready,&[id.into()]).unwrap(),expected);
  assert_eq!(prepared_selection_extents(&ready,&[id.into()]).unwrap(),(expected,expected));
 }
 ready.plan.nodes[1].locked_ancestors=2;
 assert_eq!(prepared_selection_bounds(&ready,&["group".into()]).unwrap(),expected);
 assert!(prepared_selection_bounds(&ready,&["child".into()]).unwrap().is_none());
 assert_eq!(prepared_selection_extents(&ready,&["child".into()]).unwrap(),(None,expected));
 ready.plan.nodes[1].visible=false;
 assert_eq!(prepared_selection_extents(&ready,&["group".into()]).unwrap(),(None,None));
 close(ready);
}
#[test]
fn prepared_scene_crossing_query_refuses_interrupted_boundary_work(){let rows=rows();let row=rows.as_array().unwrap().iter().find(|r|r["query"]["kind"]=="rectangle"&&r["query"]["crossing"]==true&&r["expected"].as_array().unwrap().is_empty()).unwrap();let mut scene=scene(row["source"].as_str().unwrap());let pointer=scene.geometry.as_ptr();for action in ["cancel","build","precision"]{let mut job=PreparedScenePickJob::new(identity(),query(row),256).unwrap();while job.advance(&scene,identity(),1).unwrap().phase!="paint"{}assert!(!job.advance(&scene,identity(),20).unwrap().done);assert!(job.result(identity()).is_err());if action=="cancel"{job.cancel();}let live=if action=="build"{PreparedSceneIdentity{build:identity().build-1,..identity()}}else{identity()};if action=="precision"{scene.flatness=0.002;}let error=job.advance(&scene,live,1).unwrap_err();assert!(query_error_contains(&error,action)||action=="build"&&query_error_contains(&error,"authority"));scene.flatness=0.001;assert!(job.result(identity()).is_err());assert_eq!(scene.geometry.as_ptr(),pointer);}close(scene);}
#[test]
fn prepared_scene_lasso_query_refuses_interrupted_segment_work(){let rows=rows();let row=rows.as_array().unwrap().iter().find(|r|r["source"]=="group full affine"&&r["query"]["kind"]=="lasso"&&!r["expected"].as_array().unwrap().is_empty()).unwrap();let mut scene=scene(row["source"].as_str().unwrap());let pointer=scene.geometry.as_ptr();for action in ["cancel","build","precision"]{let mut job=PreparedScenePickJob::new(identity(),query(row),256).unwrap();while job.advance(&scene,identity(),1).unwrap().phase!="paint"{}assert!(!job.advance(&scene,identity(),20).unwrap().done);assert!(job.result(identity()).is_err());if action=="cancel"{job.cancel();}let live=if action=="build"{PreparedSceneIdentity{build:identity().build-1,..identity()}}else{identity()};if action=="precision"{if let PreparedPaint::Path(regions)=&mut scene.geometry[1].paint{regions.flatness=0.002;}}let error=job.advance(&scene,live,1).unwrap_err();assert!(query_error_contains(&error,action)||action=="build"&&query_error_contains(&error,"authority"));if let PreparedPaint::Path(regions)=&mut scene.geometry[1].paint{regions.flatness=0.001;}assert!(job.result(identity()).is_err());assert_eq!(scene.geometry.as_ptr(),pointer);}close(scene);}
#[test]
fn prepared_scene_lasso_interior_refuses_late_cancelled_stale_and_imprecise_queries(){
 let rows=rows();let row=rows.as_array().unwrap().iter().find(|r|r["name"]=="twice traced island cancels").unwrap();let mut scene=scene(row["source"].as_str().unwrap());let pointer=scene.geometry.as_ptr();let mut complete=PreparedScenePickJob::new(identity(),query(row),256).unwrap();let work=loop{let progress=complete.advance(&scene,identity(),1).unwrap();if progress.done{break progress.work;}};assert_eq!(complete.result(identity()).unwrap(),&[1]);assert!(work>32);
 for action in ["cancel","build","precision"]{let mut job=PreparedScenePickJob::new(identity(),query(row),256).unwrap();let progress=job.advance(&scene,identity(),(work-16)as usize).unwrap();assert_eq!(progress.phase,"paint");assert!(!progress.done);assert!(job.result(identity()).is_err());if action=="cancel"{job.cancel();}let live=if action=="build"{PreparedSceneIdentity{build:identity().build-1,..identity()}}else{identity()};if action=="precision"{let PreparedPaint::Path(regions)=&mut scene.geometry[1].paint else{panic!("path required")};regions.flatness=0.002;}let error=job.advance(&scene,live,1).unwrap_err();assert!(query_error_contains(&error,if action=="build"{"authority"}else{action}));if let PreparedPaint::Path(regions)=&mut scene.geometry[1].paint{regions.flatness=0.001;}assert!(job.result(identity()).is_err());assert_eq!(scene.geometry.as_ptr(),pointer);}
 close(scene);
}

fn scene_test_work()->scene_funding::Wallet{let v:serde_json::Value=serde_json::from_str(include_str!("../../../../../🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&v["stock"];scene_funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize,maximum_release_bytes:v["release"].as_u64().unwrap()as usize,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}

fn query_error_contains(error:&semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneError,text:&str)->bool{matches!(error,semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneError::Invalid(message)if message.as_ref().contains(text))}
/// 📦️ A point outside a node's painted bounds costs that node exactly one unit and never changes what is picked.
#[test]
fn prepared_scene_point_query_skips_nodes_its_point_cannot_reach(){let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/📋️prepare/🎯️query/📦️cull/🔣️.json")).unwrap();for case in fixture["cases"].as_array().unwrap(){let scene=scene(case["source"].as_str().unwrap());let mut job=PreparedScenePickJob::new(identity(),PreparedScenePick::Point{point:serde_json::from_value(case["point"].clone()).unwrap(),tolerance:case["tolerance"].as_f64().unwrap(),required_flatness:0.001},256).unwrap();let work=loop{let progress=job.advance(&scene,identity(),1).unwrap();if progress.done{break progress.work;}};let ids=job.result(identity()).unwrap().iter().map(|index|scene.plan.nodes[*index].id.as_str()).collect::<Vec<_>>();assert_eq!(serde_json::to_value(ids).unwrap(),case["expected"],"{}",case["name"]);if case["culled"]==true{assert_eq!(work,scene.plan.nodes.len() as u64+2,"{}",case["name"]);}close(scene);}}

#[test]
fn inactive_mattes_exclude_picks_and_selection_bounds(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/inactive-matte.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let mut ready=scene("group full affine");
  let group=semio_s_artifact_draw_drawing_model::DrawingSceneGroup{id:"g".into(),opacity:1.0,blend_mode:"normal".into(),effect:None};
  let mask=semio_s_artifact_draw_drawing_model::DrawingSceneGroup{id:"g#mask".into(),opacity:1.0,blend_mode:"maskAlpha".into(),effect:None};
  let mut body=ready.plan.nodes[1].clone();body.id="body".into();body.source_path=vec![0];body.groups=vec![group.clone()];
  let mut matte=body.clone();matte.id="matte".into();matte.source_path=vec![1];matte.groups=vec![group.clone(),mask.clone()];matte.visible=row["visible"].as_bool().unwrap();matte.opacity=row["opacity"].as_f64().unwrap();
  ready.plan.nodes[0]=body;ready.plan.nodes[1]=matte.clone();
  let shape=||semio_s_artifact_draw_drawing_scene_paint::scene::PreparedGeometry{geometry_bounds:Some([22.0,34.0,27.0,37.0]),bounds:Some([22.0,34.0,27.0,37.0]),paint:PreparedPaint::Image([[22.0,34.0],[27.0,34.0],[27.0,37.0],[22.0,37.0]])};
  let geometry=std::mem::replace(&mut ready.geometry[1],shape());ready.geometry[0]=geometry;
  let extra=row["extraVisible"].as_bool().unwrap_or(false);if extra{matte.id="matte2".into();matte.source_path=vec![2];matte.visible=true;matte.opacity=1.0;ready.plan.nodes.push(matte);ready.geometry.push(shape());}
  let queries=[PreparedScenePick::Point{point:[24.0,35.0],tolerance:0.0,required_flatness:0.001},PreparedScenePick::Rectangle{start:[21.0,33.0],end:[28.0,38.0],crossing:false},PreparedScenePick::Rectangle{start:[21.0,33.0],end:[28.0,38.0],crossing:true},PreparedScenePick::Lasso{points:vec![[21.0,33.0],[28.0,33.0],[28.0,38.0],[21.0,38.0]]}];
  for grant in [1,7,4096]{for query in queries.clone(){let mut job=PreparedScenePickJob::new(identity(),query,256).unwrap();while !job.advance(&ready,identity(),grant).unwrap().done{}assert_eq!(job.result(identity()).unwrap(),if extra{&[0][..]}else{&[][..]},"{}",row["name"]);}}
  let expected=if extra{Some([22.0,34.0,27.0,37.0])}else{None};
  assert_eq!(prepared_selection_bounds(&ready,&["body".into()]).unwrap(),expected,"{}",row["name"]);
  assert_eq!(semio_s_artifact_draw_drawing_scene::view::selection_bounds(&ready.plan,&["body".into()]).unwrap(),expected,"{}",row["name"]);
  let views=semio_s_artifact_draw_drawing_scene::view::nodes(&ready.plan,None).unwrap();
  assert_eq!(semio_s_artifact_draw_drawing_scene::view::bounds(None,&views),expected.unwrap_or([0.0,0.0,1024.0,1024.0]));
  drop(views);close(ready);
 }
}

#[test]
fn nested_matte_clips_prepared_point_picks_and_selection_bounds(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("nested-matte.json")).unwrap();
 let ready=scene_document(serde_json::json!({"schema":"drawing.document","id":"document","layers":fixture["layers"].clone(),"assets":{}}));
 for sample in fixture["points"].as_array().unwrap(){
  let point=serde_json::from_value(sample["point"].clone()).unwrap();
  let hit=sample["hit"].as_bool().unwrap();
  for grant in [1,7,4096]{
   let mut pick=PreparedScenePickJob::new(identity(),PreparedScenePick::Point{point,tolerance:0.0,required_flatness:0.001},256).unwrap();
   while !pick.advance(&ready,identity(),grant).unwrap().done{}
   let ids=pick.result(identity()).unwrap().iter().map(|&index|ready.plan.nodes[index].id.as_str()).collect::<Vec<_>>();
   assert_eq!(ids,if hit{vec!["content"]}else{vec![]});
  }
 }
 let bounds=serde_json::from_value::<[f64;4]>(fixture["bounds"].clone()).unwrap();
 assert_eq!(prepared_selection_bounds(&ready,&["content".into()]).unwrap(),Some(bounds));
 assert_eq!(prepared_selection_extents(&ready,&["content".into()]).unwrap(),(Some(bounds),Some(bounds)));
 assert_eq!(semio_s_artifact_draw_drawing_scene::view::selection_bounds(&ready.plan,&["content".into()]).unwrap(),Some(bounds));
 close(ready);
}

fn masked_crossing_scene(row:&serde_json::Value)->scene_funding::Funded<PreparedScene>{
 let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();let template=rows.as_array().unwrap().iter().find(|r|r["name"]=="group full affine").unwrap();let mut raw=template["document"].clone();raw["layers"]=row["layers"].clone();let document=serde_json::from_value(raw).unwrap();
 let mut producer=DocumentVectorJob::new(&document,DocumentSceneLimits{max_nodes:1024,max_depth:32,max_segments:65536,max_references:32768,max_source_bytes:268439552,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole},Default::default()).unwrap();let mut wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(producer,4096,wallet).done{}let(mut cleanup,plan)=producer.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,wallet,4096);
 let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_paint::scene::PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000});while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,4096,wallet).done{}let(mut cleanup,scene)=paint.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,wallet,4096);scene_funding::Funded::from_parts(scene.unwrap(),wallet)
}
#[test]
fn masked_crossing_queries_require_a_shared_painted_region(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("masked-crossing.json")).unwrap();
 for row in fixture.as_array().unwrap(){let ready=masked_crossing_scene(row);for rectangle in row["rectangles"].as_array().unwrap(){for grant in [1,7,4096]{let mut job=PreparedScenePickJob::new(identity(),PreparedScenePick::Rectangle{start:serde_json::from_value(rectangle["start"].clone()).unwrap(),end:serde_json::from_value(rectangle["end"].clone()).unwrap(),crossing:true},256).unwrap();while !job.advance(&ready,identity(),grant).unwrap().done{}let hit=job.result(identity()).unwrap().iter().any(|&i|ready.plan.nodes[i].id=="content");assert_eq!(hit,rectangle["hit"].as_bool().unwrap(),"{}",row["name"]);}}close(ready);}
}

#[test]
fn masked_enclosing_queries_require_all_visible_paint(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("masked-enclosing.json")).unwrap();
 for row in fixture.as_array().unwrap(){let ready=masked_crossing_scene(row);for rectangle in row["rectangles"].as_array().unwrap(){for grant in [1,7,4096]{let mut job=PreparedScenePickJob::new(identity(),PreparedScenePick::Rectangle{start:serde_json::from_value(rectangle["start"].clone()).unwrap(),end:serde_json::from_value(rectangle["end"].clone()).unwrap(),crossing:false},256).unwrap();while !job.advance(&ready,identity(),grant).unwrap().done{}let hit=job.result(identity()).unwrap().iter().any(|&i|ready.plan.nodes[i].id=="content");assert_eq!(hit,rectangle["hit"].as_bool().unwrap(),"{}",row["name"]);}}close(ready);}
}
#[test]
fn masked_crossing_cancels_without_publishing_partial_hits(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("masked-crossing.json")).unwrap();let row=&fixture[0];let ready=masked_crossing_scene(row);let r=&row["rectangles"][0];
 let mut job=PreparedScenePickJob::new(identity(),PreparedScenePick::Rectangle{start:serde_json::from_value(r["start"].clone()).unwrap(),end:serde_json::from_value(r["end"].clone()).unwrap(),crossing:true},256).unwrap();
 while job.advance(&ready,identity(),1).unwrap().phase!="paint"{}assert!(!job.advance(&ready,identity(),1).unwrap().done);assert!(job.result(identity()).is_err());job.cancel();assert!(job.advance(&ready,identity(),1).is_err());assert!(job.result(identity()).is_err());close(ready);
}

#[test]
fn solid_matte_channels_govern_prepared_picks_and_visible_extents(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("matte-paint.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let mut layers=fixture["layers"].clone();
  layers[0]["attributes"]["compositing"]["mask"]["mode"]=row["mode"].clone();
  layers[0]["children"][1]["attributes"]["fill"]["color"]=row["color"].clone();
  let ready=scene_document(serde_json::json!({"schema":"drawing.document","id":"document","layers":layers,"assets":{}}));
  let hit=row["hit"].as_bool().unwrap();
  let selected=["content".into()];
  let queries=[PreparedScenePick::Point{point:[4.0,4.0],tolerance:0.0,required_flatness:0.001},
   PreparedScenePick::Rectangle{start:[-1.0,-1.0],end:[10.0,10.0],crossing:true},
   PreparedScenePick::Rectangle{start:[-1.0,-1.0],end:[10.0,10.0],crossing:false}];
  for query in queries{
   let mut pick=PreparedScenePickJob::new(identity(),query,256).unwrap();
   while !pick.advance(&ready,identity(),7).unwrap().done{}
   let ids=pick.result(identity()).unwrap().iter().map(|&index|ready.plan.nodes[index].id.as_str()).collect::<Vec<_>>();
   assert_eq!(ids,if hit{vec!["content"]}else{vec![]}, "{}",row["name"]);
  }
  let expected=hit.then_some([2.0,2.0,8.0,8.0]);
  assert_eq!(prepared_selection_bounds(&ready,&selected).unwrap(),expected);
  assert_eq!(semio_s_artifact_draw_drawing_scene::view::selection_bounds(&ready.plan,&selected).unwrap(),expected);
  let views=semio_s_artifact_draw_drawing_scene::view::nodes(&ready.plan,None).unwrap();
  assert_eq!(semio_s_artifact_draw_drawing_scene::view::bounds(None,&views),expected.unwrap_or([0.0,0.0,1024.0,1024.0]));
  drop(views);close(ready);
 }
}

#[test]
fn masked_lasso_tests_visible_arrangement_cells(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("masked-lasso.json")).unwrap();let enclosing:serde_json::Value=serde_json::from_str(include_str!("masked-enclosing.json")).unwrap();let nested:serde_json::Value=serde_json::from_str(include_str!("nested-matte.json")).unwrap();
 for row in fixture.as_array().unwrap(){let source=if row["source"]=="nested"{&nested}else{enclosing.as_array().unwrap().iter().find(|source|source["name"]==row["source"]).unwrap()};let ready=masked_crossing_scene(source);for grant in [1,7,4096]{let mut job=PreparedScenePickJob::new(identity(),PreparedScenePick::Lasso{points:serde_json::from_value(row["points"].clone()).unwrap()},256).unwrap();while !job.advance(&ready,identity(),grant).unwrap().done{}let hit=job.result(identity()).unwrap().iter().any(|&i|ready.plan.nodes[i].id=="content");assert_eq!(hit,row["hit"].as_bool().unwrap(),"{}",row["name"]);}close(ready);}
}
#[test]
fn masked_lasso_cancels_without_publishing_partial_hits(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("masked-lasso.json")).unwrap();let sources:serde_json::Value=serde_json::from_str(include_str!("masked-enclosing.json")).unwrap();let row=&rows[0];let source=sources.as_array().unwrap().iter().find(|source|source["name"]==row["source"]).unwrap();let ready=masked_crossing_scene(source);let mut job=PreparedScenePickJob::new(identity(),PreparedScenePick::Lasso{points:serde_json::from_value(row["points"].clone()).unwrap()},256).unwrap();while job.advance(&ready,identity(),1).unwrap().phase!="paint"{}assert!(!job.advance(&ready,identity(),1).unwrap().done);assert!(job.result(identity()).is_err());job.cancel();assert!(job.advance(&ready,identity(),1).is_err());assert!(job.result(identity()).is_err());close(ready);
}
