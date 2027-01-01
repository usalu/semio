#[path="../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod scene_funding;
#[allow(unused_imports)] use {semio_s_artifact_draw_drawing_scene::{booleans::*,identity::*,preparation::*,raster::*,retirement::*,text::*,trace::*,view::*},semio_s_artifact_draw_drawing_scene_paint::{*,picking::*,placement::*}};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_framework_value::paged::Utf8Text;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, StrokeStyle, PathSegment};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::retirement::ScenePlanCloseJob;
#[allow(unused_imports)] use std::{collections::VecDeque,sync::Arc};
#[allow(unused_imports)] use semio_framework_value::retirement::{RetireOwned,RetirementCursor,controlled::ControlledRetirement};
#[allow(unused_imports)] use semio_framework_value::{ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneStep}};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::preparation::*;
use serde_json::{json,Value};
use std::collections::BTreeSet;
use semio_s_artifact_draw_drawing_scene::preparation::testkit;

macro_rules! scene_turn {
    ($job:expr, $grant:expr, $wallet:expr) => {{
        $wallet.turn_effect($grant, |work, effect| $job.advance($grant, work, effect))
    }};
}
macro_rules! scene_failure {
    ($job:expr, $grant:expr, $wallet:expr) => {{
        let mut failure = None;
        for _ in 0..100000 {
            match scene_turn!($job, $grant, $wallet) {
                Err(error) => { failure = Some(error); break; }
                Ok(progress) => assert!(!progress.done, "Refused scene work published a result"),
            }
        }
        failure.expect("Scene did not reach its expected failure")
    }};
}

fn close_store(
    store: &mut store::ArtifactStore<DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation>,
    witness: store::os_store::snapshot_read::SnapshotReadReturn,
) {
    drop(store.detach_backbone().expect("release the fixture Store backbone before close"));
    let mut witness = Some(witness);
    let mut wallet = scene_test_work();
    let mut stalled = 0;
    for _ in 0..100000 {
        if witness.as_ref().is_some_and(|returned| returned.terminal_is_empty()) {
            wallet.close_owned(witness.take().unwrap());
        }
        if store.close_owned_terminal_is_empty() { break; }
        let body = wallet.remaining().maximum_copy_bytes.min(4096);
        let mut demand = store.close_owned_demands(body).unwrap();
        demand.copy_bytes = demand.copy_bytes.max(body);
        let progress = wallet.close_turn(demand, |effect| store.close_owned_step(effect)).unwrap().progress();
        stalled = if progress == Default::default() { stalled + 1 } else { 0 };
        assert!(stalled < 4096, "fixture Store close stalled at {demand:?}, phase {}", store.close_owned_phase_witness());
    }
    assert!(store.close_owned_terminal_is_empty());
    assert!(witness.is_none());
}

pub fn close_plan(plan:DocumentScenePlan){let mut owner=ScenePlanCloseJob::new(plan);semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(owner,1);}
fn close_vector(job:DocumentVectorJob<'_>){let(mut owner,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(owner,1);if let Some(plan)=plan{close_plan(plan);}}
pub fn close_raster(job:DocumentRasterJob<'_>){let(mut owner,image)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(owner,1);if let Some(image)=image{close_owned(image);}}
pub fn close_owned<T:RetireOwned>(value:T){scene_test_work().close_owned(value);}
fn limits(v:&Value)->DocumentSceneLimits{DocumentSceneLimits{max_nodes:v["maxNodes"].as_u64().unwrap()as usize,max_depth:v["maxDepth"].as_u64().unwrap()as usize,max_segments:v["maxSegments"].as_u64().unwrap()as usize,max_references:v["maxReferences"].as_u64().unwrap()as usize,max_source_bytes:v["maxSourceBytes"].as_u64().unwrap()as usize,pictures:semio_s_artifact_draw_drawing_scene::picture::PicturePixels::Whole}}
fn resolution_limits()->DocumentAlgorithmLimits{DocumentAlgorithmLimits{max_work:10000000,trace:DocumentTraceLimits{max_pixels:100000,max_admitted_pixels:100000,max_source_bytes:100000,max_edges:65536,max_segments:65536,max_retained_segments:65536,max_work:10000000},booleans:DocumentBooleanLimits{tolerance:0.005,epsilon:1e-8,max_depth:32,max_references:256,max_edges:65536,max_parameters:262144,max_atomic_edges:65536,max_segments:65536,max_retained_segments:262144,max_work:10000000}}}
fn content(v:&DocumentSceneContent)->Value{match v{
 DocumentSceneContent::Path{segments,fill_rule,fill,stroke}=>json!({"kind":"path","segments":segments,"fillRule":fill_rule,"fill":fill,"stroke":stroke}),
 DocumentSceneContent::Image{asset,width,height,..}=>json!({"kind":"image","asset":asset,"width":width,"height":height}),
 DocumentSceneContent::Group{children,isolation}=>json!({"kind":"group","children":children,"isolation":isolation}),
 DocumentSceneContent::Glyphs{content,x,y,size,font_family,segments,fill_rule,fill,stroke,..}=>json!({"kind":"text","content":content,"x":x,"y":y,"size":size,"fontFamily":font_family,"fillRule":fill_rule,"fill":fill,"stroke":stroke}),
 DocumentSceneContent::Text{content,x,y,size,font_family,fill_rule,fill,stroke,..}=>json!({"kind":"text","content":content,"x":x,"y":y,"size":size,"fontFamily":font_family,"fillRule":fill_rule,"fill":fill,"stroke":stroke}),
 DocumentSceneContent::Boolean{operation,children,reference_transform,fill_rule,fill,stroke}=>json!({"kind":"boolean","operation":operation,"children":children,"referenceTransform":reference_transform,"fillRule":fill_rule,"fill":fill,"stroke":stroke}),
 DocumentSceneContent::Trace{source,threshold,simplify_epsilon,fill_rule,fill,stroke}=>json!({"kind":"trace","source":source,"threshold":threshold,"simplifyEpsilon":simplify_epsilon,"fillRule":fill_rule,"fill":fill,"stroke":stroke}),
}}
fn output(v:&DocumentScenePlan)->Value{neutral_value(&json!({"assets":v.assets.iter().map(|a|json!({"id":a.id,"image":{"width":a.image.width,"height":a.image.height,"pixels":(0..a.image.samples.len()).flat_map(|i|*a.image.samples.get(i).unwrap()).collect::<Vec<u8>>()}})).collect::<Vec<_>>(),"nodes":v.nodes.iter().map(|n|json!({"sourcePath":n.source_path,"lockedAncestors":n.locked_ancestors,"id":n.id,"groups":n.groups.iter().map(|g|json!({"id":g.id,"opacity":g.opacity,"blendMode":g.blend_mode})).collect::<Vec<_>>(),"transform":n.transform,"opacity":n.opacity,"blendMode":n.blend_mode,"visible":n.visible,"content":content(&n.content)})).collect::<Vec<_>>()}))}
fn scene_test_work()->scene_funding::Wallet{let v:Value=serde_json::from_str(include_str!("../../../🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&v["stock"];scene_funding::Wallet::from_grant(RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize,maximum_release_bytes:v["release"].as_u64().unwrap()as usize,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}
fn finish(job:&mut DocumentSceneJob<'_>,grant:usize,wallet:&mut scene_funding::Wallet)->DocumentScenePlan{let mut work=0;for _ in 0..100000{let p=wallet.turn_effect(grant,|ledger,effect|job.advance(grant,ledger,effect)).unwrap();assert!(p.work-work<=grant as u64);work=p.work;if p.done{return job.result().unwrap();}}panic!("Preparation did not terminate")}
#[test]
fn painted_scenes_document_preparation_preserves_every_neutral_layer(){
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 for row in cases.as_array().unwrap(){let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();for grant in [1,7,4096]{let mut job=DocumentSceneJob::new(&doc,limits(&row["limits"])).unwrap();assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));let mut wallet=scene_test_work();let plan=finish(&mut job,grant,&mut wallet);assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));assert_eq!(output(&plan),neutral_value(&row["expected"]),"{} grant {grant}",row["name"]);let(mut close,extra)=job.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,grant);wallet.close_owned(plan);}}
}
#[test]
fn positional_document_preparation_preserves_neutral_output_and_retires_interruption(){
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let saved=document.clone();
  let mut job=DocumentScenePreparation::new(&document,limits(&row["limits"])).unwrap();let mut wallet=scene_test_work();let mut work=0;assert!(job.result().is_err());
  for _ in 0..100000{let progress=wallet.turn_effect(1,|ledger,effect|job.advance(&document,1,ledger,effect)).unwrap();assert!(progress.done||job.last_turn_work()>0,"Finite preparation stock blocked: {:?}",job.next_work_demand());assert!(progress.work-work<=1);work=progress.work;if progress.done{break;}assert!(job.result().is_err());}
  let(mut close,plan)=job.into_retirement();let plan=plan.unwrap();assert_eq!(output(&plan),neutral_value(&row["expected"]));wallet.close_owned(plan);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,1);assert!(close.terminal_is_empty());assert_eq!(document,saved);
  let mut cancelled=DocumentScenePreparation::new(&document,limits(&row["limits"])).unwrap();let mut cancelled_wallet=scene_test_work();cancelled_wallet.turn_effect(1,|ledger,effect|cancelled.advance(&document,1,ledger,effect)).unwrap();cancelled.cancel();assert!(matches!(cancelled.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(cancelled_wallet.turn_effect(1,|ledger,effect|cancelled.advance(&document,1,ledger,effect)),Err(DocumentSceneError::Cancelled)));
  let(mut close,plan)=cancelled.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,cancelled_wallet,1);assert_eq!(document,saved);
 }
}
#[test]
fn a_prepared_scene_cannot_reuse_pixels_for_changed_original_bytes() {
    let rows: Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
    let row = rows.as_array().unwrap().iter().find(|row| row["name"] == "shared asset geometry").unwrap();
    let originals: Value = serde_json::from_str(include_str!("../../../../✅️validation/🧪️asset-hash.json")).unwrap();
    let mut input = row["document"].clone();
    let asset = &originals["cases"][0];
    input["assets"]["shared"] = json!({"width":1,"height":1,"mediaType":"image/png","source":{"kind":"inline","hash":asset["hash"],"data":asset["data"]}});
    let good: DrawingSnapshot = serde_json::from_value(input.clone()).unwrap();
    let mut wallet = scene_test_work();
    let mut warm = DocumentSceneJob::new(&good, limits(&row["limits"])).unwrap();
    let plan = finish(&mut warm, 128, &mut wallet);
    assert_eq!(plan.assets[0].image.samples.len(), 1);
    let (mut close, extra) = warm.into_retirement();
    assert!(extra.is_none());
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close, wallet, 128);

    input["assets"]["shared"]["source"]["data"] = originals["cases"][1]["data"].clone();
    let changed: DrawingSnapshot = serde_json::from_value(input.clone()).unwrap();
    let mut scene = DocumentSceneJob::new(&changed, limits(&row["limits"])).unwrap();
    let fault = scene_failure!(scene, 1, wallet);
    assert!(fault.to_string().contains("Drawing image content hash does not match"));
    let (mut close, output) = scene.into_retirement();
    assert!(output.is_none());
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close, wallet, 128);
    let replacement = originals["cases"].as_array().unwrap().iter().find(|row| row["name"] == "different valid original").unwrap();
    input["assets"]["shared"]["source"]["data"] = replacement["data"].clone();
    input["assets"]["shared"]["source"]["hash"] = replacement["hash"].clone();
    let changed: DrawingSnapshot = serde_json::from_value(input).unwrap();
    use semio_s_artifact_draw_drawing_scene::picture::PicturePixels;
    let mut raster_limits = limits(&row["limits"]);
    raster_limits.pictures = PicturePixels::Screen;
    let mut refinement = DocumentSceneCursor::new_rasters(&changed, raster_limits, false, PicturePixels::Screen).unwrap();
    let budget = RasterRefinementBudget { baseline: &plan.assets, additional_bytes: 4096, selection: None };
    let mut rejected = false;
    for _ in 0..1024 {
        match wallet.turn_effect(1, |ledger, effect| refinement.advance_refining(&changed, 1, ledger, effect, Some(budget))) {
            Ok(progress) => assert!(!progress.done),
            Err(fault) => {
                assert!(fault.to_string().contains("Raster baseline asset changed"));
                rejected = true;
                break;
            }
        }
    }
    assert!(rejected);
    let (mut close, output) = refinement.into_retirement();
    assert!(output.is_none());
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close, wallet, 128);
    wallet.close_owned(plan);
}

#[test]
fn painted_scenes_document_preparation_refuses_invalid_shared_cases(){
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/⚠️invalid/🔣️.json")).unwrap();
 for row in cases.as_array().unwrap(){let doc=match serde_json::from_value::<DrawingSnapshot>(row["document"].clone()){Ok(doc)=>doc,Err(_)=>{assert!(semio_framework_pack_json::from_json_str::<DrawingSnapshot>(&row["document"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).is_err(),"{}",row["name"]);continue;}};if let Ok(mut job)=DocumentSceneJob::new(&doc,limits(&row["limits"])){let mut wallet=scene_test_work();let mut failed=false;for _ in 0..100000{match wallet.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)){Err(_)=>{failed=true;break},Ok(p)=>if p.done{break}}}assert!(failed,"{}",row["name"]);assert!(job.result().is_err());assert!(wallet.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)).is_err());let(mut close,plan)=job.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,1);}}
}
#[test]
fn mounted_vector_source_ancestry_preserves_ordinary_groups_and_resolved_algorithms(){
 let samples:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🧭️ancestry/🔣️.json")).unwrap();let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();
 fn locks(layers:&mut semio_framework_value_persistent::list::PagedList<DrawingLayerNode,{usize::MAX}>,ids:&[Value]){for layer in layers{let base=semio_s_artifact_draw_drawing_model::layer_base_mut(layer);base.locked=ids.iter().any(|id|id.as_str().is_some_and(|id|base.id.eq_str(id)));if let DrawingLayerNode::Group(group)=layer{locks(&mut group.children,ids);}}}
 for sample in &samples{let row=rows.iter().find(|row|row["name"]==sample["source"]).unwrap();let mut document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();locks(&mut document.layers,sample["locks"].as_array().unwrap());for grant in [1,7,4096]{let before=document.clone();let mut turns_wallet=scene_test_work();let mut job=DocumentVectorJob::new(&document,limits(&row["limits"]),resolution_limits()).unwrap();while !scene_turn!(job,grant,turns_wallet).unwrap().done{}let plan=job.result().unwrap();let actual:Vec<Value>=plan.nodes.iter().map(|node|json!({"id":node.id,"sourcePath":node.source_path,"lockedAncestors":node.locked_ancestors})).collect();assert_eq!(actual,sample["expected"].as_array().unwrap().clone(),"{} grant {grant}",sample["name"]);assert_eq!(document,before);close_vector(job);close_plan(plan);}}
}
#[test]
fn mounted_vector_source_addresses_admit_unsigned_deep_locks_and_refuse_invalid_ancestry(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🧭️ancestry/🛂️addresses/🔣️.json")).unwrap();
 for row in rows{let path=serde_json::from_value::<Vec<u16>>(row["sourcePath"].clone());let locks=serde_json::from_value::<u32>(row["lockedAncestors"].clone());let admitted=match(path,locks){(Ok(path),Ok(locks))=>validate_scene_source_address(&path,locks).is_ok(),_=>false};assert_eq!(admitted,row["valid"].as_bool().unwrap(),"{}",row["name"]);}
}
#[test]
fn painted_scenes_document_preparation_cancels_private_phases(){
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 for index in [1,7,11,13]{let row=&cases[index];let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();for steps in [0,1,5,15]{let mut job=DocumentSceneJob::new(&doc,limits(&row["limits"])).unwrap();let mut wallet=scene_test_work();let mut semantic=0;for _ in 0..100000{if semantic>=steps{break;}let p=wallet.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)).unwrap();semantic=p.work;if p.done{break;}}job.cancel();assert!(matches!(job.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(wallet.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)),Err(DocumentSceneError::Cancelled)));let(mut close,plan)=job.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,1);}}
}
fn finish_resolved(plan:DocumentScenePlan,viewport:DocumentSceneViewport,wallet:&mut scene_funding::Wallet)->Result<RasterSceneInput,DocumentSceneError>{let mut job=ResolvedSceneInputJob::new(plan,viewport);let mut result=None;for _ in 0..100000{match wallet.turn_effect(1,|ledger,effect|job.advance(1,ledger,effect)){Ok(true)=>{result=Some(job.result());break;},Ok(false)=>{},Err(error)=>{result=Some(Err(error));break;}}}wallet.close_owned(job);result.expect("Resolved preparation did not terminate")}
#[test]
fn painted_scenes_document_preparation_hands_real_paths_to_raster_and_refuses_unresolved(){
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let viewport=||DocumentSceneViewport{width:2,height:1,origin:[0.0,0.0],tolerance:0.01,max_pixels:100,max_source_bytes:10000};
 let doc:DrawingSnapshot=serde_json::from_value(cases[0]["document"].clone()).unwrap();let mut preparation=DocumentSceneJob::new(&doc,limits(&cases[0]["limits"])).unwrap();let mut wallet=scene_test_work();let input=finish_resolved(finish(&mut preparation,7,&mut wallet),viewport(),&mut wallet).unwrap();let(mut source_close,extra)=preparation.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(source_close,wallet,1);let mut raster=semio_s_artifact_draw_drawing_scene::raster::RasterSceneJob::new(input);while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(raster,4096,wallet).done{}assert_eq!(raster.result().unwrap().pixels,vec![255,0,0,255,255,0,0,255]);let(mut close,output)=raster.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,1);wallet.close_owned(output.expect("completed raster image"));
 for index in [8,9,10]{let row=&cases[index];let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut job=DocumentSceneJob::new(&doc,limits(&row["limits"])).unwrap();let mut wallet=scene_test_work();let error=finish_resolved(finish(&mut job,1,&mut wallet),viewport(),&mut wallet).unwrap_err();wallet.close_owned(error);let(mut close,extra)=job.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,1);}
}
#[test]
fn painted_scenes_document_raster_renders_shared_assets_privately_and_cancels_every_phase(){
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let viewport=||DocumentSceneViewport{width:2,height:1,origin:[0.0,0.0],tolerance:0.01,max_pixels:100,max_source_bytes:10000};
 for index in [0,7]{let row=&cases[index];let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();for grant in [1,7,4096]{let mut turns_wallet=scene_test_work();let mut job=DocumentRasterJob::new(&doc,limits(&row["limits"]),viewport(),resolution_limits()).unwrap();let mut work=0;let mut done=false;let mut phases=BTreeSet::new();for _ in 0..100000{let p=scene_turn!(job,grant,turns_wallet).unwrap();assert!(p.work-work<=grant as u64);work=p.work;phases.insert(p.phase);if p.done{done=true;break;}assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));}assert!(done);assert_eq!(job.result().unwrap().pixels,vec![255,0,0,255,255,0,0,255]);if grant==1{assert_eq!(phases,BTreeSet::from(["preparing","tracing","text","algorithms","resolving","raster","complete"]));}close_raster(job);}}
 let row=&cases[7];let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();for phase in ["preparing","tracing","text","algorithms","resolving","raster","complete"]{let mut turns_wallet=scene_test_work();let mut job=DocumentRasterJob::new(&doc,limits(&row["limits"]),viewport(),resolution_limits()).unwrap();let mut seen=false;for _ in 0..100000{if scene_turn!(job,1,turns_wallet).unwrap().phase==phase{seen=true;break;}}assert!(seen);let pixels=if phase=="complete"{Some(job.result().unwrap().pixels)}else{None};job.cancel();assert!(matches!(job.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(scene_turn!(job,1,turns_wallet),Err(DocumentSceneError::Cancelled)));if let Some(pixels)=pixels{assert_eq!(pixels,vec![255,0,0,255,255,0,0,255]);}close_raster(job);}
 let row=&cases[8];
 let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();
 let outside=DocumentSceneViewport{origin:[-100.0,-100.0],..viewport()};
 let mut turns_wallet=scene_test_work();
 let mut text=DocumentRasterJob::new(&doc,limits(&row["limits"]),outside,resolution_limits()).unwrap();
 let mut saw_text=false;
 for _ in 0..100000{
  let progress=scene_turn!(text,1,turns_wallet).unwrap();
  saw_text|=progress.phase=="text";
  if progress.done{break}
 }
 assert!(saw_text);
 assert_eq!(text.result().unwrap().pixels,vec![0;8]);
 close_raster(text);
 let mut limited=resolution_limits();
 limited.max_work=1;
 let mut turns_wallet=scene_test_work();
 let mut job=DocumentRasterJob::new(&doc,limits(&row["limits"]),viewport(),limited).unwrap();
 let error=scene_failure!(job,1,turns_wallet);
 assert_eq!(scene_turn!(job,1,turns_wallet).unwrap_err(),error);
 assert_eq!(job.result().unwrap_err(),error);
 close_raster(job);
}
#[test]
fn painted_scenes_vector_plans_preserve_neutral_text_image_and_group_records(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();
 for row in &rows{let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut previous=None;for grant in [1,7,4096]{let mut turns_wallet=scene_test_work();let mut job=DocumentVectorJob::new(&document,limits(&row["limits"]),resolution_limits()).unwrap();assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));let mut work=0;loop{let p=scene_turn!(job,grant,turns_wallet).unwrap();assert!(p.work-work<=grant as u64);work=p.work;if p.done{break;}assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));}let plan=job.result().unwrap();assert!(plan.nodes.iter().all(|n|!matches!(n.content,DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..})));if let Some(expected)=row.get("expectedGeometry"){let node=plan.nodes.iter().find(|n|n.id==expected["id"].as_str().unwrap()).unwrap();let DocumentSceneContent::Path{segments,..}=&node.content else{panic!("Unresolved neutral vector result")};assert_eq!(segments.iter().filter(|s|matches!(s,PathSegment::Move{..})).count(),expected["contours"].as_u64().unwrap()as usize);assert!((vector_area(segments)-expected["area"].as_f64().unwrap()).abs()<1e-8);}
 let actual=output(&plan);if let Some(expected)=row.get("expected"){assert_eq!(actual,neutral_value(expected),"{}",row["name"]);}if let Some(before)=previous{assert_eq!(actual,before);}previous=Some(actual);close_vector(job);close_plan(plan);}}
}
#[test]
fn painted_scenes_vector_plans_cancel_every_phase_and_bound_total_work(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();let row=rows.last().unwrap();let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut turns_wallet=scene_test_work();let mut probe=DocumentVectorJob::new(&document,limits(&row["limits"]),resolution_limits()).unwrap();let work=loop{let p=scene_turn!(probe,1,turns_wallet).unwrap();if p.done{break p.work;}};let plan=probe.result().unwrap();let expected=output(&plan);close_vector(probe);close_plan(plan);
 let mut exact=resolution_limits();exact.max_work=work;let mut turns_wallet=scene_test_work();let mut job=DocumentVectorJob::new(&document,limits(&row["limits"]),exact).unwrap();while !scene_turn!(job,7,turns_wallet).unwrap().done{}let plan=job.result().unwrap();assert_eq!(output(&plan),expected);close_vector(job);close_plan(plan);
 for cap in [1,work-1]{let mut admitted=resolution_limits();admitted.max_work=cap;let mut turns_wallet=scene_test_work();let mut job=DocumentVectorJob::new(&document,limits(&row["limits"]),admitted).unwrap();let error=scene_failure!(job,10000000,turns_wallet);assert_eq!(scene_turn!(job,1,turns_wallet).unwrap_err(),error);assert_eq!(job.result().unwrap_err(),error);close_vector(job);}
 for phase in ["preparing","tracing","text","algorithms","complete"]{let mut turns_wallet=scene_test_work();let mut job=DocumentVectorJob::new(&document,limits(&row["limits"]),resolution_limits()).unwrap();let mut seen=false;for _ in 0..100000{if scene_turn!(job,1,turns_wallet).unwrap().phase==phase{seen=true;break;}}assert!(seen);let published=if phase=="complete"{Some(job.result().unwrap())}else{None};job.cancel();assert!(matches!(job.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(scene_turn!(job,1,turns_wallet),Err(DocumentSceneError::Cancelled)));if let Some(plan)=published{assert_eq!(output(&plan),expected);close_plan(plan);}close_vector(job);}
}

fn vector_area(segments:&[PathSegment])->f64{let(mut origin,mut previous,mut sum)=([0.0;2],[0.0;2],0.0);for s in segments{match s{PathSegment::Move{to}=>{origin=*to;previous=*to},PathSegment::Line{to}=>{sum+=((previous[0]-origin[0])*(to[1]-origin[1])-(previous[1]-origin[1])*(to[0]-origin[0]))/2.0;previous=*to},PathSegment::Close=>{},_=>panic!("Unexpected neutral curve")}}sum.abs()}

/// 🔢️ Compares schema numbers as binary64 values while retaining every object field and array entry.
fn neutral_value(value:&Value)->Value{match value{Value::Number(n)=>json!(n.as_f64().unwrap()),Value::Array(items)=>Value::Array(items.iter().map(neutral_value).collect()),Value::Object(fields)=>Value::Object(fields.iter().map(|(key,value)|(key.clone(),neutral_value(value))).collect()),_=>value.clone()}}
#[semio_framework_async_macros::async_test]
async fn painted_scenes_vector_source_owns_and_returns_the_real_store_snapshot_read(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();let row=rows.last().unwrap();let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();
 let mut store=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","vector-owned-snapshot",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
 store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));
 let generation=store.generation();let revision=store.content_revision();let read=store.snapshot_read().unwrap();let pointer=read.get()as*const DrawingSnapshot;
 let mut job=DocumentVectorJob::from_snapshot_read(read,limits(&row["limits"]),resolution_limits());
 assert_eq!(testkit::vector_source_address(&job),Some(pointer),"the producer holds the genuine leased root without cloning it");
 assert!(job.snapshot_authority_matches(generation,revision));assert!(!job.snapshot_authority_matches(generation.wrapping_add(1),revision));let mut other_revision=revision;other_revision[0]^=1;assert!(!job.snapshot_authority_matches(generation,other_revision));
 let mut turns_wallet=scene_test_work();
 loop{let p=scene_turn!(job,1,turns_wallet).unwrap();if p.done{break;}assert!(matches!(job.result(),Err(DocumentSceneError::Incomplete)));}
 let plan=job.result().unwrap();let node=plan.nodes.iter().find(|n|n.id=="result").unwrap();let DocumentSceneContent::Path{segments,..}=&node.content else{panic!("Unresolved owned vector result")};assert!((vector_area(&segments)-5.0).abs()<1e-8);
 let(mut close,output)=job.into_retirement();assert!(output.is_none());assert!(close.take_snapshot_read().is_none());while !close.private_is_empty(){semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,1);}assert!(close.snapshot_authority_matches(generation,revision));let returned=close.take_snapshot_read().unwrap().try_return_to_registry_witness().ok().expect("queue the exact original snapshot read for the Store");assert!(!returned.terminal_is_empty());assert!(!close.snapshot_authority_matches(generation,revision));assert!(close.terminal_is_empty());drop(close);close_plan(plan);
 close_store(&mut store, returned);
 assert!(store::SpaceMember::close_owned_terminal_is_empty(&store));
}

#[semio_framework_async_macros::async_test]
async fn painted_scenes_vector_source_returns_the_real_read_after_cancellation_and_failure(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();let row=rows.last().unwrap();
 for phase in ["preparing","tracing","text","algorithms","complete","failure"]{
  let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut store=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","vector-cancelled-snapshot",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));
  let read=store.snapshot_read().unwrap();let mut algorithms=resolution_limits();if phase=="failure"{algorithms.max_work=1;}let mut job=DocumentVectorJob::from_snapshot_read(read,limits(&row["limits"]),algorithms);
 let mut turns_wallet=scene_test_work();
  if phase=="failure"{let error=scene_failure!(job,2,turns_wallet);assert_eq!(job.result().unwrap_err(),error);assert_eq!(scene_turn!(job,1,turns_wallet).unwrap_err(),error);}else{let mut reached=false;for _ in 0..100000{if scene_turn!(job,1,turns_wallet).unwrap().phase==phase{reached=true;break;}}assert!(reached,"phase {phase} must be exercised");job.cancel();assert!(matches!(job.result(),Err(DocumentSceneError::Cancelled)));assert!(matches!(scene_turn!(job,1,turns_wallet),Err(DocumentSceneError::Cancelled)));}
  let(mut close,output)=job.into_retirement();assert!(output.is_none());assert!(close.take_snapshot_read().is_none());while !close.private_is_empty(){semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,1);}assert!(!close.terminal_is_empty());let returned=close.take_snapshot_read().unwrap().return_to_registry_witness().unwrap();assert!(close.take_snapshot_read().is_none());assert!(close.terminal_is_empty());drop(close);
  close_store(&mut store, returned);
  assert!(store::SpaceMember::close_owned_terminal_is_empty(&store));
 }
}

#[test]
fn preparation_retirement_drains_partial_nodes_frames_and_source_indexes(){
 let fixtures:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🧹️retirement/🔣️.json")).unwrap();let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 for sample in fixtures["preparation"].as_array().unwrap(){for grant in [1,7,4096]{let row=rows.iter().find(|r|r["name"]==sample["source"]).unwrap();let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let before=serde_json::to_value(&document).unwrap();let mut caps=limits(&row["limits"]);if let Some(n)=sample["maxDepth"].as_u64(){caps.max_depth=n as usize;}if let Some(n)=sample["maxSegments"].as_u64(){caps.max_segments=n as usize;}let mut job=DocumentSceneJob::new(&document,caps).unwrap();let phase=sample["phase"].as_str().unwrap();
 let mut turns_wallet=scene_test_work();
  if phase=="failure"{scene_failure!(job,1,turns_wallet);assert!(testkit::has_unpublished_nodes(&job));}else if phase!="fresh"{if phase!="cancelled"{let mut reached=false;for _ in 0..100000{if scene_turn!(job,1,turns_wallet).unwrap().phase==phase{reached=true;break;}}assert!(reached);}for _ in 0..sample["offset"].as_u64().unwrap(){scene_turn!(job,1,turns_wallet).unwrap();}}
  if phase=="cancelled"{job.cancel();}let pointer=if phase=="complete"{Some(testkit::prepared_node_address(&job))}else{None};let(mut close,plan)=job.into_retirement();if let Some(pointer)=pointer{assert_eq!(plan.as_ref().unwrap().nodes.as_ptr(),pointer);assert_eq!(neutral_value(&output(plan.as_ref().unwrap())),neutral_value(&row["expected"]));}else{assert!(plan.is_none());}assert_eq!(semio_s_artifact_draw_drawing_scene::preparation::testkit::physical_turn(RetainedCloneGrant::default(), |effect| close.close_step(0, effect)).progress(),Default::default());let work=semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(close,grant);assert!(close.terminal_is_empty());assert_eq!(semio_s_artifact_draw_drawing_scene::preparation::testkit::physical_turn(RetainedCloneGrant::default(), |effect| close.close_step(0, effect)).progress(),Default::default());if let Some(plan)=plan{close_plan(plan);}assert_eq!(serde_json::to_value(&document).unwrap(),before);
 }}
}

#[semio_framework_async_macros::async_test]
async fn vector_retirement_retains_genuine_read_until_all_child_owners_are_empty(){
 let fixtures:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🧹️retirement/🔣️.json")).unwrap();let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();
 for sample in fixtures["vector"].as_array().unwrap(){for grant in [1,7,4096]{let row=rows.iter().find(|r|r["name"]==sample["source"]).unwrap();let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let before=serde_json::to_value(&document).unwrap();let mut store=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","vector-retirement-snapshot",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));let read=store.snapshot_read().unwrap();let pointer=read.get()as*const DrawingSnapshot;let mut algorithms=resolution_limits();if let Some(n)=sample["maxWork"].as_u64(){algorithms.max_work=n;}if let Some(n)=sample["maxEdges"].as_u64(){algorithms.booleans.max_edges=n as usize;}let mut job=DocumentVectorJob::from_snapshot_read(read,limits(&row["limits"]),algorithms);let phase=sample["phase"].as_str().unwrap();
 let mut turns_wallet=scene_test_work();
  if phase=="failure"{scene_failure!(job,1,turns_wallet);assert!(testkit::vector_has_private_work(&job));}else if phase!="fresh"{if phase!="cancelled"{let mut reached=false;for _ in 0..100000{if scene_turn!(job,1,turns_wallet).unwrap().phase==phase&&(sample.get("checkpoint").is_none()||testkit::vector_child_retirement_pending(&job)){reached=true;break;}}assert!(reached);}for _ in 0..sample["offset"].as_u64().unwrap(){scene_turn!(job,1,turns_wallet).unwrap();}}
  if phase=="cancelled"{job.cancel();}let published=if phase=="complete"{Some(job.output.as_ref().unwrap().nodes.as_ptr())}else{None};let(mut close,plan)=job.into_retirement();assert_eq!(testkit::vector_retirement_source_address(&close),Some(pointer));if let Some(published)=published{assert_eq!(plan.as_ref().unwrap().nodes.as_ptr(),published);}else{assert!(plan.is_none());}assert!(close.take_snapshot_read().is_none());assert_eq!(semio_s_artifact_draw_drawing_scene::preparation::testkit::physical_turn(RetainedCloneGrant::default(), |effect| close.close_step(0, effect)).progress(),Default::default());let mut work=0;while !close.private_is_empty(){assert!(close.take_snapshot_read().is_none());semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,grant);work+=1;assert!(work<2_000_000);}assert!(!close.terminal_is_empty());let read=close.take_snapshot_read().unwrap();assert_eq!(read.get()as*const DrawingSnapshot,pointer);assert_eq!(serde_json::to_value(read.get()).unwrap(),before);let returned=read.return_to_registry_witness().unwrap();assert!(close.terminal_is_empty());assert!(close.take_snapshot_read().is_none());if let Some(plan)=plan{close_plan(plan);}close_store(&mut store, returned);assert!(store::SpaceMember::close_owned_terminal_is_empty(&store));
 }}
}

#[semio_framework_async_macros::async_test]
async fn vector_retirement_releases_the_read_early_only_through_the_scoped_mounted_hand_back(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap();let row=rows.last().unwrap();
 let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let before=serde_json::to_value(&document).unwrap();
 let mut store=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","vector-early-release",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
 store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));
 let read=store.snapshot_read().unwrap();let pointer=read.get()as*const DrawingSnapshot;let mut job=DocumentVectorJob::from_snapshot_read(read,limits(&row["limits"]),resolution_limits());
 let mut turns_wallet=scene_test_work();let mut reached=false;for _ in 0..100000{if scene_turn!(job,1,turns_wallet).unwrap().phase=="algorithms"{reached=true;break;}}assert!(reached);job.cancel();
 let(mut close,plan)=job.into_retirement();assert!(plan.is_none());assert!(!close.private_is_empty(),"the scenario must hold private owners");
 assert!(close.take_snapshot_read().is_none(),"the strict hand-back used by export waits for the private owners");assert!(close.source_pending());
 let read=close.release_snapshot_read().unwrap();assert_eq!(read.get()as*const DrawingSnapshot,pointer);assert_eq!(serde_json::to_value(read.get()).unwrap(),before);assert!(!close.private_is_empty(),"the private owners are still draining after the read left");assert!(!close.source_pending());assert!(close.release_snapshot_read().is_none());
 let mut turns=0;while !close.private_is_empty(){semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,1);turns+=1;assert!(turns<2_000_000);}assert!(close.terminal_is_empty());
 let returned=read.return_to_registry_witness().unwrap();drop(close);close_store(&mut store,returned);assert!(store::SpaceMember::close_owned_terminal_is_empty(&store));
}

#[test]
fn mounted_vector_selection_relations_preserve_group_handles_without_unlocking_children(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🧭️selection/🔣️.json")).unwrap();
 for row in rows{let path:Vec<u16>=serde_json::from_value(row["sourcePath"].clone()).unwrap();let selected:Vec<Vec<u16>>=serde_json::from_value(row["selectedPaths"].clone()).unwrap();let locks=serde_json::from_value(row["lockedAncestors"].clone()).unwrap();let result=scene_selection_relation(&path,locks,&selected).unwrap();assert_eq!(json!({"pickable":result.pickable,"boundsSelection":result.bounds_selection}),row["expected"],"{}",row["name"]);}
}

#[test]
fn mounted_vector_selection_relations_refuse_invalid_unused_addresses(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🧭️selection/⚠️invalid/🔣️.json")).unwrap();
 for row in rows{let path=serde_json::from_value::<Vec<u16>>(row["sourcePath"].clone());let selected=serde_json::from_value::<Vec<Vec<u16>>>(row["selectedPaths"].clone());let locks=serde_json::from_value::<u32>(row["lockedAncestors"].clone());let admitted=match(path,locks,selected){(Ok(path),Ok(locks),Ok(selected))=>scene_selection_relation(&path,locks,&selected).is_ok(),_=>false};assert!(!admitted,"{}",row["name"]);}
}

#[semio_framework_async_macros::async_test]
async fn png_export_neutral_documents_hold_real_source_through_encoding_and_physical_close(){
 let rows:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();let mut cases:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let styles:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🎨️styles/🔣️.json")).unwrap();for style in styles{cases.push(json!({"name":style["name"],"source":"rectangle","width":2,"height":1,"transparent":true,"expected":style["expected"],"layers":style["layers"],"channelTolerance":style["channelTolerance"]}));}
 for sample in cases{let row=rows.iter().find(|row|row["name"]==sample["source"]).unwrap();for grant in [1,7,4096]{
  let mut authored=row["document"].clone();if let Some(layers)=sample.get("layers"){authored["layers"]=layers.clone();}let document:DrawingSnapshot=serde_json::from_value(authored).unwrap();let before=serde_json::to_value(&document).unwrap();let mut store=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","png-owned-snapshot",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer),protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));let generation=store.generation();let revision=store.content_revision();let read=store.snapshot_read().unwrap();let pointer=read.get()as*const DrawingSnapshot;
  let(width,height)=(sample["width"].as_u64().unwrap()as u32,sample["height"].as_u64().unwrap()as u32);let mut turns_wallet=scene_test_work();let mut job=DocumentRasterJob::from_snapshot_read(read,limits(&row["limits"]),DocumentSceneViewport{width,height,origin:[0.0;2],tolerance:0.01,max_pixels:100,max_source_bytes:10000},resolution_limits());assert!(job.snapshot_authority_matches(generation,revision));let mut completed=false;for _ in 0..1_000_000{if scene_turn!(job,grant,turns_wallet).unwrap().done{completed=true;break;}}assert!(completed);let(mut close,image)=job.into_retirement();assert!(close.take_snapshot_read().is_none());assert!(close.snapshot_authority_matches(generation,revision));let image=image.unwrap();let expected:Vec<u8>=serde_json::from_value(sample["expected"].clone()).unwrap();let tolerance=sample["channelTolerance"].as_u64().unwrap_or(0)as u8;assert_eq!(image.pixels.len(),expected.len());for(actual,expected)in image.pixels.iter().zip(expected.iter()){assert!(actual.abs_diff(*expected)<=tolerance);}
  let mut encoder=semio_framework_pixels::png_encoding::PngEncodeJob::with_maximum_bytes(image,1_000_000).unwrap();let mut complete=false;for _ in 0..1_000_000{if encoder.advance().unwrap().done{complete=true;break;}}assert!(complete);let encoded=encoder.take_result().unwrap();let decoder=png::Decoder::new(std::io::Cursor::new(&encoded.data));let mut decoder=decoder.read_info().unwrap();let mut pixels=vec![0;decoder.output_buffer_size()];let info=decoder.next_frame(&mut pixels).unwrap();assert_eq!((info.width,info.height),(width,height));assert_eq!(info.buffer_size(),expected.len());for(actual,expected)in pixels[..info.buffer_size()].iter().zip(expected.iter()){assert!(actual.abs_diff(*expected)<=tolerance);}assert!(close.snapshot_authority_matches(generation,revision));drop(decoder);close_owned(encoder);close_owned(encoded);
  let mut turns=0;let returned=loop{turns+=1;assert!(turns<2_000_000);if let Some(read)=close.take_snapshot_read(){assert_eq!(read.get()as*const DrawingSnapshot,pointer);assert_eq!(serde_json::to_value(read.get()).unwrap(),before);break read.return_to_registry_witness().unwrap();}semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,1);};assert!(close.terminal_is_empty());drop(close);close_store(&mut store, returned);assert!(store::SpaceMember::close_owned_terminal_is_empty(&store));
 }}
}
#[semio_framework_async_macros::async_test]
async fn png_export_owned_admission_refusal_keeps_original_read_until_physical_close(){
 let cases:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🛂️admission/🔣️.json")).unwrap();let sources:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 for case in cases{
  let row=sources.iter().find(|row|row["name"]==case["source"]).unwrap();let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let before=serde_json::to_value(&document).unwrap();let mut store=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","refused-owned-source",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer),protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));let generation=store.generation();let revision=store.content_revision();let read=store.snapshot_read().unwrap();let pointer=read.get()as*const DrawingSnapshot;let mut scene=limits(&row["limits"]);let mut algorithms=resolution_limits();let mut view=DocumentSceneViewport{width:2,height:1,origin:[0.0;2],tolerance:0.01,max_pixels:100,max_source_bytes:10000};match case["limit"].as_str().unwrap(){"maxNodes"=>scene.max_nodes=0,"maxWork"=>algorithms.max_work=0,"maxEdges"=>algorithms.booleans.max_edges=0,"width"=>view.width=0,"maxPixels"=>view.max_pixels=0,_=>unreachable!()};
  let read=if case["producer"]=="vector"{
   let mut turns_wallet=scene_test_work();let mut job=DocumentVectorJob::from_snapshot_read(read,scene,algorithms);assert!(job.snapshot_authority_matches(generation,revision));scene_failure!(job,1,turns_wallet);assert!(job.result().is_err());let(mut close,output)=job.into_retirement();assert!(output.is_none());assert!(close.take_snapshot_read().is_none());let mut turns=0;while !close.private_is_empty(){semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,1);turns+=1;assert!(turns<2_000_000);}let read=close.take_snapshot_read().unwrap();assert!(close.terminal_is_empty());read
  }else{
   let mut turns_wallet=scene_test_work();let mut job=DocumentRasterJob::from_snapshot_read(read,scene,view,algorithms);assert!(job.snapshot_authority_matches(generation,revision));scene_failure!(job,1,turns_wallet);assert!(job.result().is_err());let(mut close,output)=job.into_retirement();assert!(output.is_none());let mut turns=0;loop{if let Some(read)=close.take_snapshot_read(){assert!(close.terminal_is_empty());break read;}semio_s_artifact_draw_drawing_scene::draw_scene_physical_turn!(close,1);turns+=1;assert!(turns<2_000_000);}
  };
  assert_eq!(read.get()as*const DrawingSnapshot,pointer);assert_eq!(serde_json::to_value(read.get()).unwrap(),before);let returned=read.return_to_registry_witness().unwrap();close_store(&mut store, returned);assert!(store::SpaceMember::close_owned_terminal_is_empty(&store));
 }
}

#[test]
fn raster_original_turn_batches_units_into_far_fewer_effects_and_clock_reads(){
 use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
 use std::sync::atomic::{AtomicU64,Ordering};
 static READS:AtomicU64=AtomicU64::new(0);static DEADLINE_AT:AtomicU64=AtomicU64::new(u64::MAX);
 fn clock()->Option<u64>{Some(if READS.fetch_add(1,Ordering::Relaxed)>=DEADLINE_AT.load(Ordering::Relaxed){100}else{0})}
 let law:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/📷️batch/🔣️.json")).unwrap();
 let width=law["width"].as_u64().unwrap()as u32;let height=law["height"].as_u64().unwrap()as u32;let limit=law["batchLimit"].as_u64().unwrap();
 let grant=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:128};
 let document=DrawingSnapshot::default();let view=DocumentSceneViewport{width,height,origin:[0.0;2],tolerance:0.01,max_pixels:10000,max_source_bytes:10000};
 let mut observations=Vec::new();
 for batch in [false,true]{
  let mut job=DocumentRasterJob::new(&document,DocumentSceneLimits::default(),view.clone(),resolution_limits()).unwrap();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91+u64::from(batch)),Generation(1),stock,clock,u64::MAX,1<<24);let before=READS.load(Ordering::Relaxed);let mut turns=0;let mut max_work=0;
  loop{let progress=caller.bare_turn(grant,|cx|{let before=cx.fuel_remaining();let p=if batch{job.advance_original(cx).unwrap()}else{let mut single=None;cx.with_original_work_loan(1,100,|cx|{single=Some(job.advance_original(cx).unwrap());Ok(())}).unwrap();single.unwrap()};let spent=before-cx.fuel_remaining();max_work=max_work.max(spent);assert_eq!(spent,job.last_turn_work());Ok(p)}).unwrap();turns+=1;assert!(turns<100000);if progress.done{break;}}
  let reads=READS.load(Ordering::Relaxed)-before;let image=job.result().unwrap();let oracle=tiny_skia::Pixmap::new(width,height).unwrap();assert_eq!(image.pixels,oracle.data());let expected:Vec<u8>=serde_json::from_value(law["expectedRgba"].clone()).unwrap();assert!(image.pixels.chunks_exact(4).all(|pixel|pixel==expected));observations.push((turns,reads,max_work));close_owned(image);close_raster(job);caller.retire_exact();
 }
 assert_eq!(observations[0].2,1);assert!(observations[1].2>1);assert!(observations[1].0*8<=observations[0].0,"batched turns {} must be far below single-unit turns {}",observations[1].0,observations[0].0);assert!(observations[1].1<observations[0].1);
 let mut job=DocumentRasterJob::new(&document,DocumentSceneLimits::default(),view,resolution_limits()).unwrap();let mut caller=OriginalJobFixtureCaller::admit(OperationId(93),Generation(1),stock,clock,100,1<<24);
 let mut reached=false;for _ in 0..100000{let progress=caller.bare_turn(grant,|cx|Ok(job.advance_original(cx).unwrap())).unwrap();if progress.raster.as_ref().is_some_and(|r|r.phase=="compositing"&&r.work>0){reached=true;break;}}assert!(reached);
 caller.bare_turn(grant,|cx|{cx.with_original_work_loan(1,100,|cx|{let before=cx.fuel_remaining();job.advance_original(cx).unwrap();assert!(before-cx.fuel_remaining()<=1);Ok(())})}).unwrap();
 caller.bare_turn(grant,|cx|{cx.restore_clock_stride(semio_framework_job::ClockStride::new());DEADLINE_AT.store(READS.load(Ordering::Relaxed)+4,Ordering::Relaxed);let before=cx.fuel_remaining();job.advance_original(cx).unwrap();let spent=before-cx.fuel_remaining();assert!(spent>0&&spent<limit);assert!(cx.deadline_exceeded());Ok(())}).unwrap();
 DEADLINE_AT.store(u64::MAX,Ordering::Relaxed);job.cancel();caller.bare_turn(grant,|cx|{let before=cx.fuel_remaining();assert!(job.advance_original(cx).is_err());assert_eq!(before,cx.fuel_remaining());Ok(())}).unwrap();close_raster(job);caller.retire_exact();
}

/// 🔍️ Averaging two by two premultiplied pixels of the larger export.
fn halved(image:&semio_framework_pixels::RasterImage)->Vec<u8>{
 let(width,height)=((image.width/2)as usize,(image.height/2)as usize);let mut out=vec![0;width*height*4];
 for y in 0..height{for x in 0..width{
  let mut sum=[0.0;4];for(dx,dy)in[(0,0),(1,0),(0,1),(1,1)]{let at=((y*2+dy)*image.width as usize+x*2+dx)*4;let alpha=f64::from(image.pixels[at+3]);for c in 0..3{sum[c]+=f64::from(image.pixels[at+c])*alpha;}sum[3]+=alpha;}
  let at=(y*width+x)*4;for c in 0..3{out[at+c]=if sum[3]>0.0{(sum[c]/sum[3]).round()as u8}else{0};}out[at+3]=(sum[3]/4.0).round()as u8;
 }}
 out
}
#[test]
fn exports_at_other_scales_are_the_same_drawing(){
 let law:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔍️scale/🔣️.json")).unwrap();
 let(width,height)=(law["width"].as_f64().unwrap(),law["height"].as_f64().unwrap());
 for case in law["cases"].as_array().unwrap(){
  let doc:DrawingSnapshot=serde_json::from_value(case["document"].clone()).unwrap();
  let exported=|scale:f64|{
   let viewport=DocumentSceneViewport{width:(width*scale)as u32,height:(height*scale)as u32,origin:[0.0,0.0],tolerance:0.01,max_pixels:1_000_000,max_source_bytes:100_000};
   let mut wallet=scene_test_work();let mut job=DocumentRasterJob::new(&doc,limits(&law["limits"]),viewport,resolution_limits()).unwrap();job.set_pixel_scale(scale,scale).unwrap();
   for _ in 0..2_000_000{if scene_turn!(job,4096,wallet).unwrap().done{break;}}
   job.result().unwrap().clone()
  };
  let(one,two,half)=(exported(1.0),exported(2.0),exported(0.5));
  assert!(one.pixels.chunks_exact(4).any(|pixel|pixel[3]>0),"{}",case["name"]);
  for(larger,smaller)in[(&two,&one),(&one,&half)]{
   let reduced=halved(larger);let mut total=0.0;let mut largest=0.0_f64;
   for(a,b)in reduced.chunks_exact(4).zip(smaller.pixels.chunks_exact(4)){
    let mut worst=(f64::from(a[3])-f64::from(b[3])).abs();for c in 0..3{worst=worst.max((f64::from(a[c])*f64::from(a[3])-f64::from(b[c])*f64::from(b[3])).abs()/255.0);}
    total+=worst;largest=largest.max(worst);
   }
   let mean=total/(reduced.len()/4)as f64;
   assert!(mean<=case["mean"].as_f64().unwrap()&&largest<=case["largest"].as_f64().unwrap(),"{}: mean {mean}, largest {largest}",case["name"]);
  }
 }
}

#[test]
fn preparation_reuses_natural_picture_pages_across_screen_tiers_and_whole(){
 use semio_s_artifact_draw_drawing_scene::picture::PicturePixels;
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let row=cases.as_array().unwrap().iter().find(|row|row["name"]=="shared asset geometry").unwrap();
 let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut wallet=scene_test_work();let mut plans=Vec::new();
 for pictures in [PicturePixels::Screen,PicturePixels::ScreenSide(3072),PicturePixels::Whole]{
  let mut requested=limits(&row["limits"]);requested.pictures=pictures;let mut job=DocumentSceneJob::new(&doc,requested).unwrap();
  let plan=finish(&mut job,4096,&mut wallet);let(mut close,extra)=job.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);plans.push(plan);
 }
 assert!(Arc::ptr_eq(&plans[0].assets[0].image,&plans[1].assets[0].image));
 assert!(Arc::ptr_eq(&plans[0].assets[0].image,&plans[2].assets[0].image));
 let mut constrained=limits(&row["limits"]);constrained.pictures=PicturePixels::ScreenSide(3072);constrained.max_source_bytes=3;
 let mut refused=DocumentSceneJob::new(&doc,constrained).unwrap();let _=scene_failure!(refused,4096,wallet);
 let(mut close,extra)=refused.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 for plan in plans{wallet.close_owned(plan);}
}

#[test]
fn refinement_budget_credits_only_the_same_ordinal_id_and_page(){
 use semio_s_artifact_draw_drawing_scene::picture::PicturePixels;
 let cases:Value=serde_json::from_str(include_str!("../🔣️refinement.json")).unwrap();
 let input:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let row=input.as_array().unwrap().iter().find(|row|row["name"]=="shared asset geometry").unwrap();
 let doc:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut wallet=scene_test_work();
 let mut baseline_job=DocumentSceneJob::new(&doc,limits(&row["limits"])).unwrap();let baseline=finish(&mut baseline_job,4096,&mut wallet);
 let(mut closed,extra)=baseline_job.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(closed,wallet,4096);
 for case in cases.as_array().unwrap(){
  let mut borrowed=baseline.assets.clone();match case["mode"].as_str().unwrap(){
   "id"=>borrowed[0].id.push('!'),
   "page"=>{let old=&borrowed[0].image;let copy=semio_framework_pixels::PagedRaster{width:old.width,height:old.height,samples:(0..old.samples.len()).map(|i|*old.samples.get(i).unwrap()).collect()};borrowed[0].image=Arc::new(copy);},
   "ordinal"=>borrowed.clear(),_=>{}
  }
  let mut requested=limits(&row["limits"]);requested.pictures=PicturePixels::ScreenSide(3072);requested.max_source_bytes=case["absolute"].as_u64().unwrap() as usize;
  let additional=case["additional"].as_u64().unwrap() as usize;let mut job=DocumentSceneJob::new(&doc,requested).unwrap();let mut success=false;let mut failure=false;
  for _ in 0..100000{let result=wallet.turn_effect(4096,|work,effect|job.cursor.advance_refining(&doc,4096,work,effect,Some(RasterRefinementBudget{baseline:&borrowed,additional_bytes:additional,selection:None})));match result{Ok(progress) if progress.done=>{success=true;break},Err(_)=>{failure=true;break},_=>{}}}
  assert_eq!(success,case["passes"].as_bool().unwrap(),"{}",case["name"]);assert_ne!(success,failure);
  let(mut close,plan)=job.into_retirement();if let Some(plan)=plan{wallet.close_owned(plan)}semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);drop(borrowed);
 }
 let mut changed=DocumentSceneJob::new(&doc,limits(&row["limits"])).unwrap();
 let first=baseline.assets.clone();let second=baseline.assets.clone();
 wallet.turn_effect(1,|work,effect|changed.cursor.advance_refining(&doc,1,work,effect,Some(RasterRefinementBudget{baseline:&first,additional_bytes:4,selection:None}))).unwrap();
 assert!(wallet.turn_effect(1,|work,effect|changed.cursor.advance_refining(&doc,1,work,effect,Some(RasterRefinementBudget{baseline:&second,additional_bytes:4,selection:None}))).is_err());
 assert_eq!(changed.cursor.last_turn_work(),0);assert_eq!(changed.cursor.last_turn_semantic_work(),0);
 let(mut close,plan)=changed.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 drop(first);drop(second);wallet.close_owned(baseline);
}

#[test]
fn selected_ordinals_refine_only_their_actual_scene_assets(){
 use semio_s_artifact_draw_drawing_scene::picture::PicturePixels;
 let fixture:Value=serde_json::from_str(include_str!("../🔣️selection.json")).unwrap();
 let rows:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let row=rows.as_array().unwrap().iter().find(|row|row["name"]=="shared asset geometry").unwrap();let mut input=row["document"].clone();
 input["assets"]["shared"]=fixture["image"].clone();input["assets"]["other"]=fixture["image"].clone();input["layers"][1]["imageKey"]=json!("other");
 let doc:DrawingSnapshot=serde_json::from_value(input).unwrap();let mut limits=limits(&row["limits"]);limits.max_source_bytes=1_000_000;limits.pictures=PicturePixels::Screen;
 let mut wallet=scene_test_work();let mut job=DocumentSceneJob::new(&doc,limits).unwrap();let baseline=finish(&mut job,4096,&mut wallet);
 let(mut close,extra)=job.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 assert_eq!(baseline.assets.len(),2);assert!(baseline.assets.iter().all(|asset|asset.image.width==2048));
 for case in fixture["cases"].as_array().unwrap(){
  let selection=case["selection"].as_array().map(|ordinals|{let mut result=RasterDetailSelection::empty();for ordinal in ordinals{assert!(result.insert(ordinal.as_u64().unwrap() as usize));}result});
  limits.pictures=PicturePixels::ScreenSide(2050);let mut job=DocumentSceneJob::new(&doc,limits).unwrap();let mut done=false;
  for _ in 0..100000{let p=wallet.turn_effect(4096,|work,effect|job.cursor.advance_refining(&doc,4096,work,effect,Some(RasterRefinementBudget{baseline:&baseline.assets,additional_bytes:1_000_000,selection}))).unwrap();if p.done{done=true;break;}}assert!(done);
  let(mut close,plan)=job.into_retirement();let plan=plan.unwrap();let expected:Vec<u32>=serde_json::from_value(case["expected"].clone()).unwrap();assert_eq!(plan.assets.iter().map(|asset|asset.image.width).collect::<Vec<_>>(),expected,"{}",case["name"]);
  for (index,asset) in plan.assets.iter().enumerate(){assert!(Arc::ptr_eq(asset.picture.as_ref().unwrap(),source_plan.assets[index].picture.as_ref().unwrap()));if traced||!selection.contains(index){assert!(Arc::ptr_eq(&asset.image,&source_plan.assets[index].image));}}
  wallet.close_owned(plan);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 }
 limits.pictures=PicturePixels::Whole;let mut whole=DocumentSceneJob::new(&doc,limits).unwrap();let none=RasterDetailSelection::empty();let mut done=false;
 for _ in 0..100000{let p=wallet.turn_effect(4096,|work,effect|whole.cursor.advance_refining(&doc,4096,work,effect,Some(RasterRefinementBudget{baseline:&baseline.assets,additional_bytes:1_000_000,selection:Some(none)}))).unwrap();if p.done{done=true;break;}}assert!(done);
 let(mut close,plan)=whole.into_retirement();let plan=plan.unwrap();assert!(plan.assets.iter().all(|asset|asset.image.width==2050));wallet.close_owned(plan);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 let mut selection=RasterDetailSelection::empty();for ordinal in fixture["ordinals"].as_array().unwrap(){let index=ordinal.as_u64().unwrap() as usize;assert!(selection.insert(index));assert!(selection.contains(index));}
 for ordinal in fixture["outside"].as_array().unwrap(){let index=ordinal.as_u64().unwrap() as usize;assert!(!selection.insert(index));assert!(!selection.contains(index));}
 let mut other=RasterDetailSelection::empty();assert!(other.insert(2));assert!(!selection.covers(other));let both=selection.union(other);assert!(both.covers(selection)&&both.covers(other));
 let mut changed=DocumentSceneJob::new(&doc,limits).unwrap();let none=RasterDetailSelection::empty();
 wallet.turn_effect(1,|work,effect|changed.cursor.advance_refining(&doc,1,work,effect,Some(RasterRefinementBudget{baseline:&baseline.assets,additional_bytes:1_000_000,selection:Some(none)}))).unwrap();
 assert!(wallet.turn_effect(1,|work,effect|changed.cursor.advance_refining(&doc,1,work,effect,Some(RasterRefinementBudget{baseline:&baseline.assets,additional_bytes:1_000_000,selection:Some(other)}))).is_err());
 let(mut close,plan)=changed.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 wallet.close_owned(baseline);
}

#[test]
fn raster_only_preparation_borrows_the_exact_catalogue_without_visiting_roots(){
 use semio_s_artifact_draw_drawing_scene::picture::{PicturePixels,ScenePicture};
 let tiers:Value=serde_json::from_str(include_str!("../🔣️raster-reuse.json")).unwrap();
 for row in tiers.as_array().unwrap(){
  let picture=ScenePicture::new(row["width"].as_u64().unwrap() as u32,row["height"].as_u64().unwrap() as u32,"image/png",semio_framework_pixels::Orientation::NoTransforms,Arc::new(Vec::new()));
  let traced=row["traced"].as_bool().unwrap();let side=|name:&str|if traced{None}else{PicturePixels::ScreenSide(row[name].as_u64().unwrap() as u32).side_for(&picture)};
  assert_eq!(side("baseline")==side("requested"),row["same"].as_bool().unwrap(),"{}",row["name"]);
 }
 struct Assets<'a>(&'a DrawingSnapshot);
 impl DrawingSceneSource for Assets<'_>{
  fn root_count(&self)->usize{panic!("raster-only preparation counted roots")}
  fn root(&self,_:usize)->Option<&DrawingLayerNode>{panic!("raster-only preparation visited a root")}
  fn asset_count(&self)->usize{self.0.asset_count()}
  fn asset_at(&self,index:usize)->Option<(&dyn Utf8Text,&semio_s_artifact_draw_drawing_model::DrawingImageAsset)>{self.0.asset_at(index)}
  fn asset(&self,key:&str)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>{self.0.asset(key)}
 }
 let fixture:Value=serde_json::from_str(include_str!("../🔣️selection.json")).unwrap();let cases:Value=serde_json::from_str(include_str!("../🔣️raster-only.json")).unwrap();
 let rows:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let row=rows.as_array().unwrap().iter().find(|row|row["name"]=="shared asset geometry").unwrap();let mut input=row["document"].clone();
 input["assets"]["shared"]=fixture["image"].clone();input["assets"]["other"]=fixture["image"].clone();input["layers"][1]["imageKey"]=json!("other");
 let doc:DrawingSnapshot=serde_json::from_value(input).unwrap();let source=Assets(&doc);let mut requested=limits(&row["limits"]);requested.max_source_bytes=1_000_000;requested.pictures=PicturePixels::Screen;
 let mut wallet=scene_test_work();let mut normal=DocumentSceneJob::new(&doc,requested).unwrap();let baseline=finish(&mut normal,4096,&mut wallet);
 let(mut closed,extra)=normal.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(closed,wallet,4096);
 requested.pictures=PicturePixels::Whole;let mut whole=DocumentSceneJob::new(&doc,requested).unwrap();let baseline_full=finish(&mut whole,4096,&mut wallet);
 let(mut closed,extra)=whole.into_retirement();assert!(extra.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(closed,wallet,4096);
 for case in cases.as_array().unwrap(){
  requested.pictures=PicturePixels::ScreenSide(2050);let mut selection=RasterDetailSelection::empty();for ordinal in case["selection"].as_array().unwrap(){assert!(selection.insert(ordinal.as_u64().unwrap() as usize));}
  let traced=case["traced"].as_bool().unwrap();let source_plan=if traced{&baseline_full}else{&baseline};let additional=if traced||case["selection"].as_array().unwrap().is_empty(){0}else{1_000_000};
  let mut cursor=DocumentSceneCursor::new_rasters(&source,requested,traced,PicturePixels::Screen).unwrap();let mut done=false;
  for _ in 0..100000{let p=wallet.turn_effect(4096,|work,effect|cursor.advance_refining(&source,4096,work,effect,Some(RasterRefinementBudget{baseline:&source_plan.assets,additional_bytes:additional,selection:Some(selection)}))).unwrap();assert_eq!(p.layers,0);if p.done{done=true;break;}}assert!(done);
  let(mut close,plan)=cursor.into_retirement();let plan=plan.unwrap();let expected:Vec<u32>=serde_json::from_value(case["expected"].clone()).unwrap();assert!(plan.nodes.is_empty());assert_eq!(plan.assets.iter().map(|asset|asset.image.width).collect::<Vec<_>>(),expected,"{}",case["name"]);
  wallet.close_owned(plan);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 }
 let mut missing=DocumentSceneCursor::new_rasters(&source,requested,false,PicturePixels::Screen).unwrap();
 assert!(wallet.turn_effect(1,|work,effect|missing.advance(&source,1,work,effect)).is_err());
 let(mut close,plan)=missing.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);
 let mut wrong=baseline.assets.clone();wrong[0].id.push('!');let mut cursor=DocumentSceneCursor::new_rasters(&source,requested,false,PicturePixels::Screen).unwrap();let mut refused=false;
 for _ in 0..100000{if wallet.turn_effect(4096,|work,effect|cursor.advance_refining(&source,4096,work,effect,Some(RasterRefinementBudget{baseline:&wrong,additional_bytes:1_000_000,selection:None}))).is_err(){refused=true;break;}}assert!(refused);
 let(mut close,plan)=cursor.into_retirement();assert!(plan.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,wallet,4096);drop(wrong);wallet.close_owned(baseline_full);wallet.close_owned(baseline);
}

#[test]
fn authored_inactive_matte_remains_a_mask_through_vector_preparation(){
 let fixture:Value=serde_json::from_str(include_str!("authored-inactive-matte.json")).unwrap();
 let cases:Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
 let source=cases.as_array().unwrap().iter().find(|row|row["name"]==fixture["source"]).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let mut raw=source["document"].clone();
  let group=&mut raw["layers"][0];
  group["children"][0]["visible"]=row["visible"].clone();group["children"][0]["opacity"]=row["opacity"].clone();group["children"][0]["attributes"]["fill"]["color"]=json!([1,1,1,1]);
  group["attributes"]["compositing"]["mask"]=if row["explicit"]==true{json!({"mode":row["mode"],"source":"mask"})}else{json!({"mode":row["mode"]})};
  if row["explicit"]==true{group["children"].as_array_mut().unwrap().reverse();}
  let document:DrawingSnapshot=serde_json::from_value(raw).unwrap();
  for grant in [1,7,4096]{let mut job=DocumentVectorJob::new(&document,limits(&source["limits"]),resolution_limits()).unwrap();let mut wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(job,grant,wallet).done{}let(mut cleanup,plan)=job.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,wallet,grant);let plan=plan.unwrap();
   let mask=plan.nodes.iter().find(|node|node.id=="mask").unwrap();assert_eq!(mask.groups.last().map(|group|group.id.as_str()),Some("group#mask"),"{}",row["name"]);assert_eq!(mask.visible,row["visible"].as_bool().unwrap());assert_eq!(mask.opacity,if row["mode"]=="clip"{1.0}else{row["opacity"].as_f64().unwrap()});
   let bounds=semio_s_artifact_draw_drawing_scene::view::selection_bounds(&plan,&["content".into()]).unwrap();assert_eq!(bounds,if row["alpha"]==255{Some([0.0,0.0,1.0,1.0])}else{None},"{}",row["name"]);wallet.close_owned(plan);
  }
 }
}
