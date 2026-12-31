//! 🧪️ Mounted scene contracts through the registered reactor.
use semio_s_artifact_draw_drawing_scene_mounted::*;
use semio_os_kernel as store;
use store as protocol;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent,testkit::{effect_turn,physical_turn}};
use semio_framework::{kernel::Effect};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin::{AppRenderOperationContext,reactor::jobs::{JobStep,registry_driver::RegistryJobDriver}};
use semio_framework_test_fixtures::fixture_text;
use serde_json::Value;
const TEST_GRANT:RetainedCloneGrant=semio_plugin::reactor::jobs::registry_driver::GENEROUS_GRANT;
const COUNTER_MAX:u64=u32::MAX as u64;
fn rows()->Vec<Value>{serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap()}
fn install(render:AppRenderOperationContext,read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)->(Vec<u8>,u64){let effects=reconcile(Some(render),||Ok(read));match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(input.clone(),*job),_=>panic!("the production reconciliation must spawn the prepared geometry job")}}
struct MountedFixture(RegistryJobDriver);
fn factory(job:u64,bytes:&[u8],checkpoint:Option<&[u8]>)->Result<MountedFixture,semio_framework_job::OriginalTurnFailure>{initialize();let mut driver=RegistryJobDriver::generous(job);driver.start("semio.draw.mounted-vector",bytes.to_vec(),checkpoint.map(<[u8]>::to_vec))?;Ok(MountedFixture(driver))}
impl MountedFixture{fn cancel(&mut self){assert!(self.0.cancel().unwrap());}fn finish(self){drop(self);}}
fn step_bounded(job:&mut MountedFixture)->JobStep{job.0.step_with_fuel(16).unwrap()}
fn drive(job:&mut MountedFixture)->bool{for _ in 0..1_000_000{match step_bounded(job){JobStep::Running(_)=>{},JobStep::Done(_)=>return true,JobStep::Failed(_)=>return false}}panic!("mounted geometry did not settle")}
async fn source(row:&Value)->store::ArtifactStore<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>{let document:DrawingSnapshot=serde_json::from_value(row["document"].clone()).unwrap();let mut source=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","mounted-vector",document,None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();source.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));source}
fn return_reads(source: &mut store::ArtifactStore<DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation>) {
    let (mut returned, _) = effect_turn(TEST_GRANT, |effect| source.take_returned_snapshot_read_retirement(effect)).unwrap();
    for _ in 0..100_000 {
        if returned.is_none() {
            return;
        }
        physical_turn(TEST_GRANT, |effect| store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut returned, TEST_GRANT.maximum_copy_bytes, effect));
    }
    panic!("source return did not settle");
}

fn maintenance_exact(instance: u32) {
    let mut owner = GeometryOwner::new(instance);
    let body = TEST_GRANT.maximum_copy_bytes;
    let copy=owner.next_copy_byte_demand().unwrap();
    let capacity=owner.next_capacity_byte_demand(body).unwrap();
    let release=owner.next_release_byte_demand().unwrap();
    let depth=owner.next_depth_demand().unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity,
        maximum_release_bytes: release, maximum_depth: depth,
    };
    effect_turn(grant, |effect| owner.close_step(body, effect)).expect("mounted cleanup");
}

fn finish(instance: u32, source: &mut store::ArtifactStore<DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation>) {
    GeometryOwner::new(instance).begin_close().unwrap();
    for _ in 0..1_000_000 {
        maintenance_exact(instance);
        return_reads(source);
        if terminal_is_empty(instance) {
            break;
        }
    }
    assert!(terminal_is_empty(instance));
    for _ in 0..100_000 {
        if store::SpaceMember::close_owned_terminal_is_empty(source) {
            break;
        }
        physical_turn(TEST_GRANT, |effect| store::SpaceMember::close_owned_step(source, effect));
    }
    assert!(store::SpaceMember::close_owned_terminal_is_empty(source));
}
fn render(source:&store::ArtifactStore<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>,instance:u32,base:u64)->AppRenderOperationContext{AppRenderOperationContext{app_instance_id:instance,base_revision:semio_framework_job::RevisionId(base),generation:semio_framework_job::Generation(source.generation()),canonical_base_revision:source.content_revision(),mounted_policy:semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT}}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_drives_real_source_and_exact_complete_canvas(){
 for row in rows(){let mut source=source(&row).await;let render=render(&source,700007,11);let read=source.snapshot_read().unwrap();assert!(prepare(render,read.get()));let(bytes,job)=install(render,read);assert!(with_visual(Some(render),|plan,_,_|plan.is_none()));let mut worker=factory(job,&bytes,None).unwrap();assert!(drive(&mut worker));
 with_visual_raster(Some(render),|plan,revision,fresh,raster,frame|{let plan=plan.unwrap();assert!(fresh);assert_eq!(u64::from(revision),job&COUNTER_MAX);assert!(plan.plan.nodes.iter().all(|n|!matches!(n.content,DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..})));let views=semio_s_artifact_draw_drawing_scene::view::nodes(&plan.plan,None).unwrap();for view in &views{if let Some(node)=plan.plan.nodes.iter().find(|node|node.id==view.id){if let DocumentSceneContent::Path{segments,..}=&node.content{assert_eq!(view.segments.as_ptr(),segments.as_ptr(),"canvas borrows the actual completed geometry");}}}let mut view=semio_plugin::ViewModel::new(semio_plugin::Locale::En,semio_plugin::Terminology::Native);view.window_id=Some("editor".into());view.tree_windows.push(semio_framework::TreeWindowRequest{body_key:semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::DRAWING_PLAY_BODY_COMPOSITE.into(),node_key:semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(),open:None,offset:0,rows:0});let has_raster=raster.is_some();if plan.plan.nodes.iter().any(|node|matches!(&node.content,DocumentSceneContent::Image{..})){assert!(semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::render::<LaneSegment>(Some(plan),revision,&serde_json::from_value(row["document"].clone()).unwrap(),&Default::default(),&Default::default(),"selectDirect",&[],&[],None,None,&view).is_err());}let tree=semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::render(Some(plan),revision,&serde_json::from_value(row["document"].clone()).unwrap(),&Default::default(),&Default::default(),"selectDirect",&[],&[],raster.map(|lane|(lane.lane,lane.digest,lane.segments)),frame.map(|frame|(frame.dimensions,frame.bounds)),&view).unwrap();let projection=semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();let scene=semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&projection).unwrap();if has_raster{let sources:Value=serde_json::from_str(scene.raster_sources_json.as_deref().expect("mounted editor publishes raster sources")).unwrap();let expected:Vec<_>=plan.plan.assets.iter().enumerate().filter(|(index,asset)|!plan.plan.assets[..*index].iter().any(|prior|prior.id==asset.id)&&plan.plan.nodes.iter().any(|node|node.visible&&matches!(&node.content,DocumentSceneContent::Image{asset:reference,..} if reference==&asset.id))).map(|(_,asset)|asset).collect();assert_eq!(sources.as_array().unwrap().len(),expected.len());for(index,asset)in expected.iter().enumerate(){assert_eq!(sources[index][0],asset.id);assert!(sources[index][1].as_str().unwrap().starts_with("data:image/png;base64,"));}}});worker.finish();finish(render.app_instance_id,&mut source);
 }
}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_cancellation_owns_partial_children_until_return(){let row=rows().pop().unwrap();for steps in [0,1,12,80]{let mut source=source(&row).await;let render=render(&source,700009,11);let read=source.snapshot_read().unwrap();assert!(prepare(render,read.get()));let(bytes,job)=install(render,read);let mut worker=factory(job,&bytes,None).unwrap();for _ in 0..steps{step_bounded(&mut worker);}worker.cancel();assert!(!drive(&mut worker));assert!(with_visual(Some(render),|plan,_,_|plan.is_none()));worker.finish();finish(render.app_instance_id,&mut source);}}

#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_real_edit_replaces_only_complete_live_geometry(){
 let row=rows().remove(0);let mut source=source(&row).await;let first=render(&source,700013,11);let read=source.snapshot_read().unwrap();let layer=semio_s_artifact_draw_drawing_model::layer_base(&read.get().layers[0]).id.clone();assert!(prepare(first,read.get()));let(bytes,job)=install(first,read);let mut worker=factory(job,&bytes,None).unwrap();assert!(drive(&mut worker));worker.finish();
 let (original_digest,original_frame)=with_visual_raster(Some(first),|plan,_,fresh,lane,frame|{assert!(fresh);assert!(!plan.unwrap().plan.assets.is_empty());(lane.expect("completed raster scene publishes its source lane").digest,frame.expect("raster frame is published with the scene"))});assert_ne!(original_frame.dimensions,[1024.0,1024.0]);
 let pending=render(&source,first.app_instance_id,12);let read=source.snapshot_read().unwrap();assert!(prepare(pending,read.get()));let(bytes,pending_job)=install(pending,read);let mut outdated=factory(pending_job,&bytes,None).unwrap();
 semio_plugin::with_authoring_identity!(|identity|source.apply_one(source.generation(),semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(layer.clone()),store::os_store::store_schema::HistoryLane::Document,&mut identity).await).unwrap();let live=render(&source,first.app_instance_id,13);assert_ne!(live.generation,first.generation);assert_ne!(live.canonical_base_revision,first.canonical_base_revision);assert!(!drive(&mut outdated),"an actual document edit invalidates the captured source authority");outdated.finish();
 with_visual(Some(live),|plan,revision,fresh|{assert!(!fresh);assert_eq!(u64::from(revision),job&COUNTER_MAX);assert!(plan.unwrap().plan.nodes.iter().any(|node|node.id==layer),"the last complete picture remains until its replacement is ready");});
 with_visual_raster(Some(live),|plan,revision,fresh,lane,frame|{assert!(!fresh);assert_eq!(u64::from(revision),job&COUNTER_MAX);assert!(plan.is_some());assert_eq!(lane.expect("old raster source remains with old scene").digest,original_digest);assert_eq!(frame,Some(original_frame));});
 let read=source.snapshot_read().unwrap();assert!(read.get().layers.is_empty());assert!(prepare(live,read.get()));let(bytes,new_job)=install(live,read);let mut replacement=factory(new_job,&bytes,None).unwrap();assert!(drive(&mut replacement));replacement.finish();
 with_visual(Some(live),|plan,revision,fresh|{assert!(fresh);assert_eq!(u64::from(revision),new_job&COUNTER_MAX);assert!(plan.unwrap().plan.nodes.is_empty());});finish(first.app_instance_id,&mut source);
}
