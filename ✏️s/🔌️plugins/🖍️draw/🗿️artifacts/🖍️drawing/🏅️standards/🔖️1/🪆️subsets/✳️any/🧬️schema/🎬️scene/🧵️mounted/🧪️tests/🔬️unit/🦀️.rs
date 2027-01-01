use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent;
use serde_json::Value;
fn rows()->Vec<Value>{serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")).unwrap()}
fn install(render:AppRenderOperationContext,read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)->(usize,u64){let effects=reconcile(Some(render),||Ok(read));match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("the production reconciliation must spawn the prepared geometry job")}}

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_s_artifact_draw_drawing_scene::preparation::testkit::{effect_turn, physical_turn};
use store as protocol;

/// ⏱️ Work fuel renewed for every crossing, so one step never outruns the scenario regardless of machine speed.
const STEP_FUEL: u64 = 16;
const TEST_GRANT: RetainedCloneGrant = semio_plugin::reactor::jobs::registry_driver::GENEROUS_GRANT;

struct MountedFixture {
    worker: Box<dyn BoundedJob>,
    caller: OriginalJobFixtureCaller,
}

fn factory(job: u64, bytes: &[u8], checkpoint: Option<&[u8]>) -> Result<MountedFixture, OriginalTurnFailure> {
    factory_for(job, bytes, checkpoint, geometry_admit)
}

fn factory_for(job: u64, bytes: &[u8], checkpoint: Option<&[u8]>, admit: fn(u64, &mut Option<Vec<u8>>, &mut Option<Vec<u8>>, &mut StepContext<'_>) -> Result<Option<Box<dyn BoundedJob>>, ValueError>) -> Result<MountedFixture, OriginalTurnFailure> {
    let stock = RetainedCloneGrant {
        maximum_items: 1 << 24,
        maximum_copy_bytes: 1 << 30,
        maximum_capacity_bytes: 1 << 30,
        maximum_release_bytes: 1 << 30,
        ..TEST_GRANT
    };
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(job), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
    );
    let mut input = Some(bytes.to_vec());
    let mut restored = checkpoint.map(<[u8]>::to_vec);
    let result = caller.turn(TEST_GRANT, |cx| {
        admit(job, &mut input, &mut restored, cx)?
            .ok_or_else(|| ValueError::invariant("mounted geometry fixture admission refused").into())
    });
    match result {
        Ok(worker) => {
            caller.renew_each_turn(STEP_FUEL, 1 << 24);
            Ok(MountedFixture { worker, caller })
        }
        Err(error) => {
            caller.retire_exact();
            Err(error)
        }
    }
}

impl MountedFixture {
    fn cancel(&mut self) {
        self.worker.cancel();
    }

    fn finish(mut self) {
        for _ in 0..1000 {
            if self.caller.turn(TEST_GRANT, |cx| self.worker.close_step(cx)).expect("job close") {
                self.caller.retire_exact();
                return;
            }
        }
        panic!("mounted geometry job did not close");
    }
}

fn step_bounded(job: &mut MountedFixture) -> JobStep {
    let mut decode_available = |_| true;
    let mut encode_available = |_| true;
    let mut sqlite_available = |_| true;
    let mut decode = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(TEST_GRANT.maximum_capacity_bytes, &mut decode_available);
    let mut encode = semio_framework_value::NativeEncodeControl::new(TEST_GRANT.maximum_capacity_bytes, &mut encode_available);
    let mut original = IoRunControl::new(&mut decode, &mut encode, TEST_GRANT);
    let mut snapshot = SqliteSnapshotControl::new(&mut sqlite_available, Default::default());
    job.caller.turn(TEST_GRANT, |cx| job.worker.step(&mut original, &mut snapshot, cx)).expect("mounted geometry steps")
}

fn drive(job: &mut MountedFixture) -> bool {
    for _ in 0..1_000_000 {
        match step_bounded(job) {
            JobStep::Running(_) => {}
            JobStep::Done(_) => return true,
            JobStep::Failed(_) => return false,
        }
    }
    panic!("mounted geometry did not settle");
}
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
    let [copy, capacity, release, depth] = owner.demands(body).unwrap();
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
async fn mounted_painted_query_borrows_resolved_source_and_retires_after_real_replacement(){
 use semio_s_artifact_draw_drawing_scene_paint::picking::PaintedPathHitJob;
 let checks:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎯️picking/🎨️paint/🎬️resolved/🔣️.json")).unwrap();
 for check in checks{for grant in [1,7,4096]{
  let row=rows().into_iter().find(|row|row["name"]==check["source"]).unwrap();let mut source=source(&row).await;let first=render(&source,710021,u64::from_le_bytes(source.content_revision()[..8].try_into().unwrap()));let captured=identity(first);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,id)=install(first,read);let mut worker=factory(id,&input(slot,captured,id),None).unwrap();
  let mut pending=0;loop{let status=with_query(captured,|status,plan|{assert!(plan.is_none(),"waiting must not borrow unfinished producer geometry");status});assert_eq!(status,SceneAdmissionStatus::Pending);pending+=1;match step_bounded(&mut worker){JobStep::Running(_)=>{},JobStep::Done(_)=>break,JobStep::Failed(error)=>panic!("real geometry producer failed: {}",String::from_utf8_lossy(&error))}assert!(pending<1000000);}
  worker.finish();let point=serde_json::from_value(check["point"].clone()).unwrap();let mut query=with_query(captured,|status,plan|{assert_eq!(status,SceneAdmissionStatus::Ready);PaintedPathHitJob::from_prepared(plan.unwrap().scene.plan.nodes.iter().find(|node|node.id=="result").unwrap(),point,0.0,0.001).unwrap()});
  let pointer=with_query(captured,|_,plan|{let DocumentSceneContent::Path{segments,..}=&plan.unwrap().scene.plan.nodes.iter().find(|node|node.id=="result").unwrap().content else{panic!("actual completed paths required")};segments.as_ptr()});
  let mut done=false;for _ in 0..2000000{let p=with_query(captured,|status,plan|{assert_eq!(status,SceneAdmissionStatus::Ready);let DocumentSceneContent::Path{segments,..}=&plan.unwrap().scene.plan.nodes.iter().find(|node|node.id=="result").unwrap().content else{panic!("actual completed paths required")};assert_eq!(segments.as_ptr(),pointer,"every step borrows the genuine completed source");painted_turn(grant,|work,effect|query.advance(grant,work,effect,|index|segments.get(index).cloned())).unwrap()});if p.done{done=true;break;}}
  assert!(done);assert_eq!(query.result().unwrap().contains,check["expected"].as_bool().unwrap());let(mut retired,output)=query.into_retirement();assert!(output.is_some());while !painted_turn(grant,|work,effect|retired.advance(grant,work,effect)).unwrap().done{}assert!(retired.terminal_is_empty());
  let mut interrupted=with_query(captured,|_,plan|PaintedPathHitJob::from_prepared(plan.unwrap().scene.plan.nodes.iter().find(|node|node.id=="result").unwrap(),point,0.0,0.001).unwrap());let mut child_admitted=false;for _ in 0..65538{let p=with_query(captured,|_,plan|{let DocumentSceneContent::Path{segments,..}=&plan.unwrap().scene.plan.nodes.iter().find(|node|node.id=="result").unwrap().content else{unreachable!()};painted_turn(1,|work,effect|interrupted.advance(1,work,effect,|index|segments.get(index).cloned())).unwrap()});assert!(!p.done);if p.phase=="flattening"{child_admitted=true;break;}}assert!(child_admitted,"the interrupted query owns the actual flatten child");
  semio_plugin::with_authoring_identity!(|identity|source.apply_one(source.generation(),semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer("result".into()),store::os_store::store_schema::HistoryLane::Document,&mut identity).await).unwrap();let live=render(&source,first.app_instance_id,u64::from_le_bytes(source.content_revision()[..8].try_into().unwrap()));let read=source.snapshot_read().unwrap();assert!(prepare(live,read.get()));assert_eq!(with_query(captured,|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Stale);interrupted.cancel();let(mut retired,output)=interrupted.into_retirement();assert!(output.is_none());let mut child_cleanup_work=0;loop{let p=painted_turn(grant,|work,effect|retired.advance(grant,work,effect)).unwrap();child_cleanup_work=p.work;if p.done{break;}}assert!(child_cleanup_work>8,"real child cleanup must advance beyond the parent headers");assert!(retired.terminal_is_empty());let(next,new_id)=install(live,read);let mut replacement=factory(new_id,&input(next,identity(live),new_id),None).unwrap();assert!(drive(&mut replacement));replacement.finish();finish(first.app_instance_id,&mut source);
 }}
}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_query_borrows_only_exact_complete_geometry_and_refuses_superseded_source(){
 let row=rows().remove(0);let mut source=source(&row).await;let first=render(&source,710011,9007199254740993);let captured=identity(first);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));
 assert_eq!(with_query(captured,|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Pending);let(slot,job)=install(first,read);let mut worker=factory(job,&input(slot,captured,job),None).unwrap();assert!(drive(&mut worker));worker.finish();
 let pointer=with_visual(Some(first),|plan,_,_|plan.unwrap().plan.nodes.as_ptr());with_query(captured,|status,plan|{assert_eq!(status,SceneAdmissionStatus::Ready);assert_eq!(plan.unwrap().scene.plan.nodes.as_ptr(),pointer,"queries borrow the actual complete visual without a plan clone");});
 let shell=MOUNTED.with(|r|r.borrow().shells[slot].clone());let checked_out=shell.borrow_mut();assert_eq!(with_query(captured,|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Pending);drop(checked_out);
 let replacement=render(&source,first.app_instance_id,9007199254740992);let read=source.snapshot_read().unwrap();assert!(prepare(replacement,read.get()));assert_eq!(with_query(captured,|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Stale);assert_eq!(with_query(identity(replacement),|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Pending);
 let(next,new_job)=install(replacement,read);let mut worker=factory(new_job,&input(next,identity(replacement),new_job),None).unwrap();assert!(drive(&mut worker));worker.finish();with_query(identity(replacement),|status,plan|{assert_eq!(status,SceneAdmissionStatus::Ready);assert!(plan.is_some());});finish(first.app_instance_id,&mut source);assert_eq!(with_query(identity(replacement),|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Stale);
}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_query_preserves_real_failure_after_candidate_retirement_and_recovers_on_new_source(){
 let row=rows().remove(0);let mut source=source(&row).await;let mut failed=render(&source,710012,11);failed.generation.0+=1;let read=source.snapshot_read().unwrap();assert!(prepare(failed,read.get()));let(slot,job)=install(failed,read);let mut worker=factory(job,&input(slot,identity(failed),job),None).unwrap();assert!(!drive(&mut worker));worker.finish();
 assert_eq!(with_query(identity(failed),|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Failed);
 assert!(take_properties_refresh(failed.app_instance_id));
 assert!(!take_properties_refresh(failed.app_instance_id));
 with_picker_preview(Some(failed),0,|id| id == "shared",|preview|assert!(matches!(preview,PickerPreview::Unavailable)));
 for _ in 0..100000{maintenance_exact(failed.app_instance_id);return_reads(&mut source);if MOUNTED.with(|r|r.borrow().shells[slot].borrow().is_none()){break;}}
 assert!(MOUNTED.with(|r|r.borrow().shells[slot].borrow().is_none()));assert_eq!(with_query(identity(failed),|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Failed,"cleanup must not turn a failed source into an endless pending query");
 let live=render(&source,failed.app_instance_id,12);let read=source.snapshot_read().unwrap();assert!(prepare(live,read.get()));assert_eq!(with_query(identity(live),|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Pending);let(slot,job)=install(live,read);let mut worker=factory(job,&input(slot,identity(live),job),None).unwrap();assert!(drive(&mut worker));worker.finish();with_query(identity(live),|status,plan|{assert_eq!(status,SceneAdmissionStatus::Ready);assert!(plan.is_some());});finish(live.app_instance_id,&mut source);
}
#[semio_framework_async_macros::async_test]
async fn preparation_notice_follows_only_the_exact_mount() {
    fn label(notice: Option<excess::SceneExcess>) -> Value {
        match notice {
            Some(excess::SceneExcess::Points) => "points".into(),
            Some(excess::SceneExcess::Segments) => "segments".into(),
            Some(other) => panic!("unexpected notice {other:?}"),
            None => Value::Null,
        }
    }

    let cases: Vec<Value> = serde_json::from_str(include_str!("../🔣️preparation-notice.json")).unwrap();
    let row = rows().remove(0);
    let mut store = source(&row).await;
    let other = render(&store, 710278, 11);
    publish(&mut store, other);
    for (index, case) in cases.iter().enumerate() {
        let first = render(&store, 710279, 2 * index as u64 + 11);
        let read = store.snapshot_read().unwrap();
        assert!(prepare(first, read.get()));
        let (slot, _) = install(first, read);
        fail_current(identity(first), slot, None, case["reason"].as_str());
        assert_eq!(label(preparation_excess(Some(first))), case["current"]);
        assert_eq!(label(preparation_excess(Some(other))), case["other"]);
        let same = store.snapshot_read().unwrap();
        assert!(!prepare(first, same.get()));
        drop(same);
        assert_eq!(label(preparation_excess(Some(first))), case["current"]);

        let newer = render(&store, first.app_instance_id, 2 * index as u64 + 12);
        let read = store.snapshot_read().unwrap();
        assert!(prepare(newer, read.get()));
        assert_eq!(label(preparation_excess(Some(newer))), case["replacement"]);
        assert_eq!(preparation_excess(Some(first)), None);
        drop(read);
        finish(first.app_instance_id, &mut store);
        assert_eq!(preparation_excess(Some(first)), None);
    }
    finish(other.app_instance_id, &mut store);
}

#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_drives_real_source_and_exact_complete_canvas(){
 for row in rows(){let mut source=source(&row).await;let render=render(&source,700007,11);let read=source.snapshot_read().unwrap();assert!(prepare(render,read.get()));let(slot,job)=install(render,read);assert!(with_visual(Some(render),|plan,_,_|plan.is_none()));let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();assert!(drive(&mut worker));
 with_visual_raster(Some(render),|plan,revision,fresh,raster,frame|{let plan=plan.unwrap();assert!(fresh);assert_eq!(u64::from(revision),job&COUNTER_MAX);assert!(plan.plan.nodes.iter().all(|n|!matches!(n.content,DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..})));let views=semio_s_artifact_draw_drawing_scene::view::nodes(&plan.plan,None).unwrap();for view in &views{if let Some(node)=plan.plan.nodes.iter().find(|node|node.id==view.id){if let DocumentSceneContent::Path{segments,..}=&node.content{assert_eq!(view.segments.as_ptr(),segments.as_ptr(),"canvas borrows the actual completed geometry");}}}let mut view=semio_plugin::ViewModel::new(semio_plugin::Locale::En,semio_plugin::Terminology::Native);view.window_id=Some("editor".into());view.tree_windows.push(semio_framework::TreeWindowRequest{body_key:semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::DRAWING_PLAY_BODY_COMPOSITE.into(),node_key:semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(),open:None,offset:0,rows:0});let has_raster=raster.is_some();if plan.plan.nodes.iter().any(|node|matches!(&node.content,DocumentSceneContent::Image{..})){assert!(semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::render::<LaneSegment>(Some(plan),revision,&serde_json::from_value(row["document"].clone()).unwrap(),&Default::default(),&Default::default(),"selectDirect",&[],&[],&[],None,None,&view,Some((identity(render),fresh))).is_err());}let tree=semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::render(Some(plan),revision,&serde_json::from_value(row["document"].clone()).unwrap(),&Default::default(),&Default::default(),"selectDirect",&[],&[],&[],raster.map(|lane|(lane.lane,lane.digest,lane.segments)),frame.map(|frame|(frame.dimensions,frame.bounds)),&view,Some((identity(render),fresh))).unwrap();let projection=semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();let scene=semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&projection).unwrap();if has_raster{let sources:Value=serde_json::from_str(scene.raster_sources_json.as_deref().expect("mounted editor publishes raster sources")).unwrap();let expected:Vec<_>=plan.plan.assets.iter().enumerate().filter(|(index,asset)|!plan.plan.assets[..*index].iter().any(|prior|prior.id==asset.id)&&plan.plan.nodes.iter().any(|node|node.visible&&matches!(&node.content,DocumentSceneContent::Image{asset:reference,..} if reference==&asset.id))).map(|(_,asset)|asset).collect();assert_eq!(sources.as_array().unwrap().len(),expected.len());for(index,asset)in expected.iter().enumerate(){assert_eq!(sources[index][0],asset.id);assert!(sources[index][1].as_str().unwrap().starts_with("data:image/png;base64,"));}}});worker.finish();finish(render.app_instance_id,&mut source);
 }
}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_retains_complete_picture_and_refuses_superseded_factory(){
 let row=rows().remove(0);let mut source=source(&row).await;let first=render(&source,700008,11);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,job)=install(first,read);let bytes=input(slot,identity(first),job);let mut worker=factory(job,&bytes,None).unwrap();assert!(drive(&mut worker));worker.finish();
 let mut replacement=first;replacement.base_revision.0+=1;replacement.generation.0+=1;let read=source.snapshot_read().unwrap();assert!(prepare(replacement,read.get()));let(next,new_job)=install(replacement,read);assert_eq!(with_visual(Some(replacement),|_,revision,_|revision), (job&COUNTER_MAX)as u32,"the completed picture survives replacement preparation");let mut worker=factory(new_job,&input(next,identity(replacement),new_job),None).unwrap();assert!(!drive(&mut worker),"genuine store authority refuses a forged generation");assert_eq!(with_visual(Some(replacement),|_,revision,_|revision), (job&COUNTER_MAX)as u32);worker.finish();
 assert!(factory(job+1,&bytes,None).is_err());assert!(factory(job,&bytes[..62],None).is_err());finish(first.app_instance_id,&mut source);assert!(factory(job,&bytes,None).is_err());
}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_cancellation_owns_partial_children_until_return(){let row=rows().pop().unwrap();for steps in [0,1,12,80]{let mut source=source(&row).await;let render=render(&source,700009,11);let read=source.snapshot_read().unwrap();assert!(prepare(render,read.get()));let(slot,job)=install(render,read);let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();for _ in 0..steps{step_bounded(&mut worker);}worker.cancel();assert!(!drive(&mut worker));assert!(with_visual(Some(render),|plan,_,_|plan.is_none()));worker.finish();finish(render.app_instance_id,&mut source);}}

#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_failed_slot_is_not_owned_by_its_previous_instance(){let row=rows().remove(0);let mut source=source(&row).await;let mut first=render(&source,700010,11);first.generation.0+=1;let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,job)=install(first,read);let mut worker=factory(job,&input(slot,identity(first),job),None).unwrap();assert!(!drive(&mut worker));worker.finish();for _ in 0..100000{maintenance_exact(first.app_instance_id);return_reads(&mut source);let empty=MOUNTED.with(|r|r.borrow().shells[slot].borrow().is_none());if empty{break;}}MOUNTED.with(|r|{let r=r.borrow();assert!(r.shells[slot].borrow().is_none());assert!(r.instance(first.app_instance_id).unwrap().candidate.is_none(),"a retired failed candidate cannot retain authority over a reusable shell");});let second=render(&source,700011,12);let read=source.snapshot_read().unwrap();assert!(prepare(second,read.get()));let(next,new_job)=install(second,read);assert_eq!(slot,next,"the fixed arena really reused the retired slot");GeometryOwner::new(first.app_instance_id).begin_close().unwrap();let mut worker=factory(new_job,&input(next,identity(second),new_job),None).unwrap();assert!(drive(&mut worker),"closing the first instance cannot cancel the reused slot");worker.finish();finish(second.app_instance_id,&mut source);assert!(terminal_is_empty(first.app_instance_id));}
#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_reconciliation_cancels_the_actual_superseded_private_owner(){let row=rows().pop().unwrap();let mut source=source(&row).await;let first=render(&source,700012,11);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,job)=install(first,read);let mut old=factory(job,&input(slot,identity(first),job),None).unwrap();step_bounded(&mut old);let second=render(&source,first.app_instance_id,12);let read=source.snapshot_read().unwrap();assert!(prepare(second,read.get()));let effects=reconcile(Some(second),||Ok(read));assert!(matches!(effects.first(),Some(Effect::CancelJob{job:old_job})if *old_job==job));let Some(Effect::SpawnJob{job,input,..})=effects.last()else{panic!("replacement must spawn after cancellation")};let mut replacement=factory(*job,input,None).unwrap();assert!(!drive(&mut old));assert!(drive(&mut replacement));old.finish();replacement.finish();finish(first.app_instance_id,&mut source);}

#[semio_framework_async_macros::async_test]
async fn mounted_vector_geometry_real_edit_replaces_only_complete_live_geometry(){
 let row=rows().remove(0);let mut source=source(&row).await;let first=render(&source,700013,11);let read=source.snapshot_read().unwrap();let layer=semio_s_artifact_draw_drawing_model::layer_base(&read.get().layers[0]).id.clone();assert!(prepare(first,read.get()));let(slot,job)=install(first,read);let mut worker=factory(job,&input(slot,identity(first),job),None).unwrap();assert!(drive(&mut worker));worker.finish();
 let (original_digest,original_frame)=with_visual_raster(Some(first),|plan,_,fresh,lane,frame|{assert!(fresh);assert!(!plan.unwrap().plan.assets.is_empty());(lane.expect("completed raster scene publishes its source lane").digest,frame.expect("raster frame is published with the scene"))});assert_ne!(original_frame.dimensions,[1024.0,1024.0]);
 let pending=render(&source,first.app_instance_id,12);let read=source.snapshot_read().unwrap();assert!(prepare(pending,read.get()));let(slot,pending_job)=install(pending,read);let mut outdated=factory(pending_job,&input(slot,identity(pending),pending_job),None).unwrap();
 semio_plugin::with_authoring_identity!(|identity|source.apply_one(source.generation(),semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(layer.clone()),store::os_store::store_schema::HistoryLane::Document,&mut identity).await).unwrap();let live=render(&source,first.app_instance_id,13);assert_ne!(live.generation,first.generation);assert_ne!(live.canonical_base_revision,first.canonical_base_revision);assert!(!drive(&mut outdated),"an actual document edit invalidates the captured source authority");outdated.finish();
 with_visual(Some(live),|plan,revision,fresh|{assert!(!fresh);assert_eq!(u64::from(revision),job&COUNTER_MAX);assert!(plan.unwrap().plan.nodes.iter().any(|node|node.id==layer),"the last complete picture remains until its replacement is ready");});
 with_visual_raster(Some(live),|plan,revision,fresh,lane,frame|{assert!(!fresh);assert_eq!(u64::from(revision),job&COUNTER_MAX);assert!(plan.is_some());assert_eq!(lane.expect("old raster source remains with old scene").digest,original_digest);assert_eq!(frame,Some(original_frame));});
 let read=source.snapshot_read().unwrap();assert!(read.get().layers.is_empty());assert!(prepare(live,read.get()));let(slot,new_job)=install(live,read);let mut replacement=factory(new_job,&input(slot,identity(live),new_job),None).unwrap();assert!(drive(&mut replacement));replacement.finish();
 with_visual(Some(live),|plan,revision,fresh|{assert!(fresh);assert_eq!(u64::from(revision),new_job&COUNTER_MAX);assert!(plan.unwrap().plan.nodes.is_empty());});finish(first.app_instance_id,&mut source);
}
#[semio_framework_async_macros::async_test]
async fn mounted_painted_scene_holds_actual_source_until_complete_cache_publication(){
 use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedPaint;
 use semio_s_artifact_draw_drawing_scene_paint::PreparedRegionQueryJob;
 let checks:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎯️picking/🎨️paint/🎬️resolved/🔣️.json")).unwrap();
 for check in checks{for grant in [1,7,4096]{let row=rows().into_iter().find(|r|r["name"]==check["source"]).unwrap();let mut source=source(&row).await;let first=render(&source,710031,u64::from_le_bytes(source.content_revision()[..8].try_into().unwrap()));let captured=identity(first);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,id)=install(first,read);let shell=MOUNTED.with(|r|r.borrow().shells[slot].clone());let mut worker=factory(id,&input(slot,captured,id),None).unwrap();let(mut cache_units,mut done)=(0,false);for _ in 0..2000000{let cache_active=shell.borrow().as_ref().unwrap().cache.is_some();if cache_active{cache_units+=1;let owner=shell.borrow();let state=owner.as_ref().unwrap();assert!(state.visual.is_none());assert!(state.cleanup.is_none());assert!(state.producer.as_ref().unwrap().snapshot_authority_matches(captured.generation,captured.revision));with_query(captured,|status,scene|{assert_eq!(status,SceneAdmissionStatus::Pending);assert!(scene.is_none());});}match step_bounded(&mut worker){JobStep::Running(_)=>{},JobStep::Done(_)=>{done=true;break;},JobStep::Failed(e)=>panic!("{}",String::from_utf8_lossy(&e))}}assert!(done&&cache_units>1);worker.finish();with_query(captured,|status,scene|{assert_eq!(status,SceneAdmissionStatus::Ready);let borrowed=scene.unwrap();let scene=borrowed.scene;assert_eq!(scene.plan.nodes.len(),scene.geometry.len());let index=scene.plan.nodes.iter().position(|n|n.id=="result").unwrap();let PreparedPaint::Path(regions)=&scene.geometry[index].paint else{panic!("actual cached path required")};let stamp=borrowed.stamp(index).unwrap();let point=serde_json::from_value(check["point"].clone()).unwrap();let mut query=PreparedRegionQueryJob::new(stamp,point,0.0,scene.flatness).unwrap();while !query.advance(regions,stamp,grant).unwrap().done{}assert_eq!(query.result(stamp).unwrap(),check["expected"].as_bool().unwrap());});finish(first.app_instance_id,&mut source);}}
}
#[semio_framework_async_macros::async_test]
async fn mounted_painted_scene_refuses_real_edit_during_cache_and_returns_the_source_before_retiring(){
 let row=rows().into_iter().find(|r|r["name"]=="complete referenced difference").unwrap();
 for cancel in [false,true]{let mut source=source(&row).await;let first=render(&source,710032,u64::from_le_bytes(source.content_revision()[..8].try_into().unwrap()));let captured=identity(first);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,id)=install(first,read);let shell=MOUNTED.with(|r|r.borrow().shells[slot].clone());let mut worker=factory(id,&input(slot,captured,id),None).unwrap();let mut seen=false;for _ in 0..1000000{if shell.borrow().as_ref().unwrap().cache.is_some(){seen=true;break;}assert!(matches!(step_bounded(&mut worker),JobStep::Running(_)));}assert!(seen);for _ in 0..10{assert!(matches!(step_bounded(&mut worker),JobStep::Running(_)));}if cancel{worker.cancel();}else{semio_plugin::with_authoring_identity!(|identity|source.apply_one(source.generation(),semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer("result".into()),store::os_store::store_schema::HistoryLane::Document,&mut identity).await).unwrap();}assert!(!drive(&mut worker));worker.finish();assert!(with_visual(Some(first),|plan,_,_|plan.is_none()));assert_eq!(with_query(captured,|status,scene|{assert!(scene.is_none());status}),SceneAdmissionStatus::Failed);let mut cleanup_units=0;for _ in 0..1000000{let painting=shell.borrow().as_ref().is_some_and(|s|s.paint_cleanup.is_some());if !painting{break;}let owner=shell.borrow();let state=owner.as_ref().unwrap();assert!(state.cleanup.is_some());drop(owner);maintenance_exact(first.app_instance_id);return_reads(&mut source);cleanup_units+=1;if cleanup_units==2{assert!(!lease_pending(first.app_instance_id),"the source read is handed back before the painted cleanup drains");}}assert!(cleanup_units>1);finish(first.app_instance_id,&mut source);}
}

#[semio_framework_async_macros::async_test]
async fn mounted_cache_cursor_survives_short_borrows_and_refuses_same_source_replacement_build(){
 use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedPaint;
 use semio_s_artifact_draw_drawing_scene_paint::PreparedRegionQueryJob;
 let checks:Vec<serde_json::Value>=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎯️picking/🎨️paint/🎬️resolved/🔣️.json")).unwrap();
 for check in checks{for grant in [1,7,4096]{
  let row=rows().into_iter().find(|r|r["name"]==check["source"]).unwrap();let mut source=source(&row).await;let first=render(&source,710033,u64::from_le_bytes(source.content_revision()[..8].try_into().unwrap()));let captured=identity(first);let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,id)=install(first,read);let mut worker=factory(id,&input(slot,captured,id),None).unwrap();assert!(drive(&mut worker));worker.finish();
  let (stamp,pointer)=with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);let borrowed=borrowed.unwrap();let index=borrowed.scene.plan.nodes.iter().position(|n|n.id=="result").unwrap();let PreparedPaint::Path(regions)=&borrowed.scene.geometry[index].paint else{panic!("real cache path required")};(borrowed.stamp(index).unwrap(),regions.fill.as_ptr())});
  let point=serde_json::from_value(check["point"].clone()).unwrap();let mut cursor=PreparedRegionQueryJob::new(stamp,point,0.0,stamp.flatness).unwrap();let mut done=false;let mut calls=0;
  for _ in 0..1000000{let progress=with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);let borrowed=borrowed.unwrap();let live=borrowed.stamp(stamp.entry).unwrap();let PreparedPaint::Path(regions)=&borrowed.scene.geometry[stamp.entry].paint else{panic!("real cache path required")};assert_eq!(regions.fill.as_ptr(),pointer);cursor.advance(regions,live,grant).unwrap()});calls+=1;if progress.done{done=true;break;}}
  assert!(done);if grant==1{assert!(calls>1);}with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);assert_eq!(cursor.result(borrowed.unwrap().stamp(stamp.entry).unwrap()).unwrap(),check["expected"].as_bool().unwrap());});
  let mut interrupted=PreparedRegionQueryJob::new(stamp,point,0.0,stamp.flatness).unwrap();with_query(captured,|_,borrowed|{let borrowed=borrowed.unwrap();let PreparedPaint::Path(regions)=&borrowed.scene.geometry[stamp.entry].paint else{unreachable!()};assert!(!interrupted.advance(regions,borrowed.stamp(stamp.entry).unwrap(),1).unwrap().done);});
  let read=source.snapshot_read().unwrap();MOUNTED.with(|r|{let mut r=r.borrow_mut();let next=r.shells.iter().position(|shell|shell.borrow().is_none()).unwrap();r.instance_mut(captured.instance).unwrap().pending=Some(next);});
  let(next,replacement_id)=install(first,read);let mut worker=factory(replacement_id,&input(next,captured,replacement_id),None).unwrap();assert!(drive(&mut worker));worker.finish();
  with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);let borrowed=borrowed.unwrap();assert_eq!(borrowed.source,captured);let live=borrowed.stamp(stamp.entry).unwrap();assert_ne!(live.build,stamp.build);let PreparedPaint::Path(regions)=&borrowed.scene.geometry[stamp.entry].paint else{unreachable!()};assert!(interrupted.advance(regions,live,grant).unwrap_err().to_string().contains("authority"));assert!(cursor.result(live).unwrap_err().to_string().contains("authority"));});
  finish(first.app_instance_id,&mut source);
 }}
}

#[semio_framework_async_macros::async_test]
async fn mounted_pointer_gestures_borrow_real_cache_and_refuse_rebuilt_scene_before_publication(){
 use semio_s_artifact_draw_drawing_editor_tool::TracePointerJob;
 let checks:Vec<Value>=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/📋️prepare/🎯️query/🔣️.json")).unwrap();
 for check in checks.iter().filter(|check|check["query"]["kind"]=="point"){
  let row=rows().into_iter().find(|row|row["name"]==check["source"]).unwrap();let mut source=source(&row).await;let first=render(&source,710035,u64::from_le_bytes(source.content_revision()[..8].try_into().unwrap()));let captured=identity(first);
  let read=source.snapshot_read().unwrap();assert!(prepare(first,read.get()));let(slot,id)=install(first,read);let mut worker=factory(id,&input(slot,captured,id),None).unwrap();assert!(drive(&mut worker));worker.finish();
  let read=source.snapshot_read().unwrap();let document=read.get();let point=serde_json::from_value(check["query"]["point"].clone()).unwrap();let mut pointer=TracePointerJob::new_query(document,point,0.0,false);
  let address=with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);borrowed.unwrap().scene.geometry.as_ptr()});
  let(mut calls,mut done)=(0,false);for _ in 0..1000000{done=with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);let borrowed=borrowed.unwrap();assert_eq!(borrowed.scene.geometry.as_ptr(),address);pointer.testkit_advance(document,borrowed.scene,borrowed.source,borrowed.build)});calls+=1;if done{break;}}
  assert!(done&&!pointer.overflowed,"{:?}",pointer.failure);let ids=pointer.best.as_ref().map(|best|vec![best.layer_id.clone()]).unwrap_or_default();assert_eq!(serde_json::to_value(ids).unwrap(),check["expected"]);
  with_query(captured,|_,borrowed|{let borrowed=borrowed.unwrap();pointer.testkit_validate(borrowed.scene,borrowed.source,borrowed.build).unwrap()});
  let mut interrupted=TracePointerJob::new_query(document,point,0.0,false);with_query(captured,|_,borrowed|{{let borrowed=borrowed.unwrap();interrupted.testkit_advance(document,borrowed.scene,borrowed.source,borrowed.build);}});
  let replacement_read=source.snapshot_read().unwrap();MOUNTED.with(|r|{let mut r=r.borrow_mut();let next=r.shells.iter().position(|shell|shell.borrow().is_none()).unwrap();r.instance_mut(captured.instance).unwrap().pending=Some(next);});
  let(next,replacement_id)=install(first,replacement_read);let mut worker=factory(replacement_id,&input(next,captured,replacement_id),None).unwrap();assert!(drive(&mut worker));worker.finish();
  with_query(captured,|status,borrowed|{assert_eq!(status,SceneAdmissionStatus::Ready);let borrowed=borrowed.unwrap();assert!(pointer.testkit_validate(borrowed.scene,borrowed.source,borrowed.build).is_err());assert!(interrupted.testkit_advance(document,borrowed.scene,borrowed.source,borrowed.build));assert!(interrupted.overflowed);assert!(interrupted.failure.as_ref().unwrap().contains("changed"));});
  drop(read);finish(first.app_instance_id,&mut source);
 }
}
fn painted_turn<T>(items:usize, run:impl FnOnce(&mut semio_framework_value::work::RetainedWorkLedger,&mut RetainedAllocationEffect<'_>)->T)->T {
    let grant=RetainedCloneGrant{maximum_items:items.max(1),..TEST_GRANT};
    let mut ledger=semio_framework_value::work::RetainedWorkLedger::new(grant);
    effect_turn(grant,|effect|run(&mut ledger,effect))
}
type Source=store::ArtifactStore<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>;
fn publish(source:&mut Source,render:AppRenderOperationContext)->usize{let read=source.snapshot_read().unwrap();assert!(prepare(render,read.get()));let(slot,job)=install(render,read);let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();assert!(drive(&mut worker));worker.finish();slot}
fn settle(instance:u32,source:&mut Source){let mut settled=false;for _ in 0..100000{if !maintenance_pending(instance){settled=true;break;}maintenance_exact(instance);return_reads(source);}assert!(settled,"cleanup must report progress to terminal");}
fn alive(render:AppRenderOperationContext){with_visual(Some(render),|plan,_,fresh|{assert!(plan.is_some(),"the current picture must survive its own cleanup");assert!(fresh);});with_query(identity(render),|status,plan|{assert_eq!(status,SceneAdmissionStatus::Ready);assert!(plan.is_some());});}
fn occupied(instance:u32)->usize{MOUNTED.with(|r|r.borrow().shells.iter().filter(|shell|shell.borrow().as_ref().is_some_and(|state|state.identity.instance==instance)).count())}
#[semio_framework_async_macros::async_test]
async fn mounted_publication_closes_the_previous_picture_so_only_the_last_visual_stays(){
 let row=rows().remove(0);let mut source=source(&row).await;let instance=710031;
 let first=render(&source,instance,31);assert_eq!(occupied(instance),0);publish(&mut source,first);settle(instance,&mut source);alive(first);assert_eq!(occupied(instance),1,"the first publication has no previous picture and keeps its own");
 for base in 32..35u64{let next=render(&source,instance,base);publish(&mut source,next);settle(instance,&mut source);alive(next);assert_eq!(occupied(instance),1);assert_ne!(with_query(identity(first),|status,plan|{assert!(plan.is_none());status}),SceneAdmissionStatus::Ready,"the previous picture is gone");}
 let superseded=render(&source,instance,40);let read=source.snapshot_read().unwrap();assert!(prepare(superseded,read.get()));let(slot,job)=install(superseded,read);let mut stale=factory(job,&input(slot,identity(superseded),job),None).unwrap();
 let winner=render(&source,instance,41);let read=source.snapshot_read().unwrap();assert!(prepare(winner,read.get()));let(next,next_job)=install(winner,read);
 assert!(!drive(&mut stale),"the superseded candidate must end cancelled");stale.finish();
 let mut worker=factory(next_job,&input(next,identity(winner),next_job),None).unwrap();assert!(drive(&mut worker));worker.finish();settle(instance,&mut source);alive(winner);assert_eq!(occupied(instance),1);
 finish(instance,&mut source);
}
fn private_pending(instance:u32)->bool{MOUNTED.with(|r|r.borrow().shells.iter().any(|shell|shell.borrow().as_ref().is_some_and(|state|state.identity.instance==instance&&state.cleanup.as_ref().is_some_and(|cleanup|!cleanup.private_is_empty()))))}
fn lease_pending(instance:u32)->bool{MOUNTED.with(|r|r.borrow().shells.iter().any(|shell|shell.borrow().as_ref().is_some_and(|state|state.identity.instance==instance&&state.cleanup.as_ref().is_some_and(DocumentVectorRetirement::source_pending))))}
#[semio_framework_async_macros::async_test]
async fn mounted_cleanup_hands_the_source_read_back_within_bounded_steps_regardless_of_private_owner_count(){
 let row=rows().pop().unwrap();let mut counts=Vec::new();let mut private_seen=false;
 for steps in [1,12,80,400]{
  let mut source=source(&row).await;let instance=710100+steps as u32;let render=render(&source,instance,11);let read=source.snapshot_read().unwrap();assert!(prepare(render,read.get()));let(slot,job)=install(render,read);let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();
  for _ in 0..steps{step_bounded(&mut worker);}worker.cancel();assert!(!drive(&mut worker));worker.finish();
  GeometryOwner::new(instance).begin_close().unwrap();let private=private_pending(instance);private_seen|=private;
  let mut taken=0;while lease_pending(instance){maintenance_exact(instance);taken+=1;assert!(taken<=2,"the source read must not wait for the private owners (steps={steps})");}
  assert!(!private||private_pending(instance),"the read left while private owners were still draining");
  counts.push(taken);
  finish(instance,&mut source);
 }
 assert!(private_seen,"at least one scenario must hold private owners when the read is handed back");
 assert!(counts.iter().all(|taken|*taken==counts[0]),"the hand-back step count must not depend on the private owner count: {counts:?}");
}

#[test]
fn mounted_raster_publication_matches_neutral_lifecycle() {
    let fixture: Value = serde_json::from_str(include_str!("📋️publication.json")).unwrap();
    let document: DrawingSnapshot = serde_json::from_value(rows().remove(0)["document"].clone()).unwrap();
    let scene = PreparedScene {
        plan: DocumentScenePlan::default(),
        geometry: Vec::new(),
        flatness: CANVAS_FLATNESS,
        counts: Default::default(),
    };
    let stale = DocumentScenePlan::default();
    let deny = |publication: &mut publication::Publication, caller: &mut OriginalJobFixtureCaller| {
        let grant = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, ..TEST_GRANT };
        caller.turn(TEST_GRANT, |cx| {
            cx.with_retained_loan(grant, |cx| publication.advance(&scene.plan, &scene, &document, cx))
        }).unwrap();
        assert!(!publication.ready());
    };
    let close = |publication: &mut publication::Publication, caller: &mut OriginalJobFixtureCaller| {
        let body = TEST_GRANT.maximum_copy_bytes;
        for _ in 0..4096 {
            if publication.terminal_is_empty() {
                return;
            }
            caller.turn(TEST_GRANT, |cx| {
                let demand = publication.close_demand(body)?;
                let loan = cx.retained_grant();
                original_lifecycle_effect_step(cx, loan, demand, |_, effect| {
                    let step = publication.close_step(body, effect)?;
                    let done = publication.terminal_is_empty();
                    Ok((PluginLifecycleStep::retained(step, done), done))
                }).map_err(OriginalTurnFailure::from)?;
                Ok(())
            }).unwrap();
        }
        panic!("publication did not retire within its bounded fixture");
    };
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let job = index as u64 + 1;
        let identity = SceneIdentity { instance: 1, base: 1, generation: 1, revision: [0; 32] };
        let mut publication = publication::Publication::new(identity, job, &scene.plan, &document);
        let stock = RetainedCloneGrant {
            maximum_items: 1 << 24,
            maximum_copy_bytes: 1 << 30,
            maximum_capacity_bytes: 1 << 30,
            maximum_release_bytes: 1 << 30,
            ..TEST_GRANT
        };
        let mut caller = OriginalJobFixtureCaller::admit(
            OperationId(job), Generation(1), stock,
            semio_framework_job::default_now_us, u64::MAX, 1 << 20,
        );
        let mut observed = Vec::new();
        let mut expected = Vec::new();
        let mut retiring = false;
        for step in case["steps"].as_array().unwrap() {
            match step["action"].as_str().unwrap() {
                "poll" => caller.turn(TEST_GRANT, |cx| publication.advance(&scene.plan, &scene, &document, cx)).unwrap(),
                "complete" => {
                    for _ in 0..4096 {
                        if publication.ready() {
                            break;
                        }
                        deny(&mut publication, &mut caller);
                        caller.turn(TEST_GRANT, |cx| publication.advance(&scene.plan, &scene, &document, cx)).unwrap();
                    }
                }
                "deny" => deny(&mut publication, &mut caller),
                "stale" => assert!(caller.turn(TEST_GRANT, |cx| publication.advance(&stale, &scene, &document, cx)).is_err()),
                "cancel" => {
                    publication.cancel();
                    retiring = true;
                }
                "retire" => close(&mut publication, &mut caller),
                action => panic!("unexpected publication action {action}"),
            }
            let actual = if publication.terminal_is_empty() {
                "closed"
            } else if retiring {
                "retiring"
            } else if publication.ready() {
                "ready"
            } else {
                "pending"
            };
            observed.push((actual, actual != "retiring" && publication.view().is_some(), publication.frame().is_some()));
            let state = step["state"].as_str().unwrap();
            expected.push((state, state == "ready", state == "ready"));
        }
        publication.cancel();
        close(&mut publication, &mut caller);
        caller.retire(TEST_GRANT);
        assert_eq!(observed, expected, "{}", case["id"].as_str().unwrap());
    }
}


#[test]
fn quality_decisions_follow_the_neutral_fixture() {
 let rows:serde_json::Value=serde_json::from_str(include_str!("../🔣️quality.json")).unwrap();
 for row in rows.as_array().unwrap(){
  let decision=super::quality_decision(row["visible"].as_u64().unwrap() as u32,row["want"].as_u64().unwrap() as u32,row["pending"].as_bool().unwrap(),row["running"].as_bool().unwrap(),row["blocked"].as_bool().unwrap());
  assert_eq!(decision,row["decision"].as_str().unwrap(),"{row}");
 }
}


fn detail_source_row(name:&str,key:&str)->Value{let mut row=rows().into_iter().find(|row|row["name"]==name).unwrap();row["document"]["assets"][key]=serde_json::from_str(include_str!("../🔣️quality-source.json")).unwrap();row}

#[semio_framework_async_macros::async_test]
async fn mounted_detail_reversal_keeps_semantic_visual_and_retries_after_cancellation(){
 let row=detail_source_row("affine image selection","shared");let mut source=source(&row).await;let render=render(&source,710199,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);alive(render);
 let old=with_visual(Some(render),|_,revision,_|revision);
 let old_build=with_query(identity(render),|status,query|{assert_eq!(status,SceneAdmissionStatus::Ready);query.unwrap().build});
 let query_read=source.snapshot_read().unwrap();let document=query_read.get();let mut pointer=semio_s_artifact_draw_drawing_editor_tool::TracePointerJob::new_query(document,[0.0,0.0],0.0,false);
 with_query(identity(render),|_,query|{let query=query.unwrap();pointer.testkit_advance(document,query.scene,query.source,query.build);});
 let read=source.snapshot_read().unwrap();assert!(prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));let(slot,job)=install(render,read);
 let mut detail=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut detail);
 assert_eq!(with_visual(Some(render),|_,revision,fresh|{assert!(fresh);revision}),old);alive(render);
 let read=source.snapshot_read().unwrap();assert!(!prepare_quality(render,read.get(),BASE_RASTER_SIDE));drop(read);
 let effects=reconcile(Some(render),||panic!("reversal requires no snapshot"));assert!(matches!(effects.as_slice(),[Effect::CancelJob{job:cancelled}] if *cancelled==job));
 assert!(!drive(&mut detail));detail.finish();settle(render.app_instance_id,&mut source);alive(render);
 let read=source.snapshot_read().unwrap();assert!(prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));let(next,next_job)=install(render,read);
 let mut retry=factory(next_job,&input(next,identity(render),next_job),None).unwrap();assert!(drive(&mut retry));retry.finish();settle(render.app_instance_id,&mut source);
 assert_eq!(with_visual(Some(render),|_,revision,fresh|{assert!(fresh);revision}),old);
 assert_eq!(with_query(identity(render),|status,query|{assert_eq!(status,SceneAdmissionStatus::Ready);query.unwrap().build}),old_build);
 with_query(identity(render),|_,query|{let query=query.unwrap();pointer.testkit_validate(query.scene,query.source,query.build).unwrap();});
 let lane=MOUNTED.with(|registry|{let registry=registry.borrow();let detail=registry.instance(render.app_instance_id).unwrap().detail.expect("detail retained separately");let owner=registry.shells[detail].borrow();let state=owner.as_ref().unwrap();assert_eq!(state.side,DETAIL_RASTER_SIDE);assert!(state.visual.is_none()&&state.discard.is_none());state.publication.as_ref().unwrap().view().unwrap().lane as *const _ as usize});
 assert_eq!(with_visual_raster(Some(render),|_,_,_,lane,_|lane.unwrap().lane as *const _ as usize),lane);
 let read=source.snapshot_read().unwrap();assert!(!prepare_quality(render,read.get(),BASE_RASTER_SIDE));drop(read);
 assert_eq!(with_visual(Some(render),|_,revision,_|revision),old);alive(render);
 drop(query_read);finish(render.app_instance_id,&mut source);
}


#[semio_framework_async_macros::async_test]
async fn mounted_picker_renders_a_paid_thumbnail_without_another_snapshot_read() {
    use semio_framework_value::paged::Utf8Text;
    let mut row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    let unused = rows().into_iter().find(|row| row["name"] == "native pixel cell hole").unwrap();
    row["document"]["assets"]["unused"] = unused["document"]["assets"]["source"].clone();
    let mut store = source(&row).await;
    let first = render(&store, 710173, 12);
    publish(&mut store, first);
    assert!(take_properties_refresh(first.app_instance_id));
    with_picker_preview(Some(first), 0, |id| id == "unused", |preview| assert!(matches!(preview, PickerPreview::Unavailable)));
    assert!(!take_picker_retry(first.app_instance_id));
    with_picker_preview(Some(first), 0, |id| id == "shared", |preview| assert!(matches!(preview, PickerPreview::Pending)));
    with_picker_preview(Some(first), 1, |id| id == "unused", |preview| assert!(matches!(preview, PickerPreview::Pending)));
    let interest = PickerInterest::default();
    interest.insert(0);
    interest.insert(1);
    set_picker_interest(first, interest);
    assert!(take_picker_retry(first.app_instance_id));
    assert!(!take_picker_retry(first.app_instance_id));
    let effects = reconcile(Some(first), || panic!("a thumbnail uses the already mounted visual"));
    let [Effect::SpawnJob { job, input, .. }] = effects.as_slice() else { panic!("exactly one preview job is required") };
    assert!(reconcile(Some(first), || panic!("duplicate request must not read")).is_empty());
    let mut preview = factory_for(*job, input, None, picker_jobs::admit).unwrap();
    for _ in 0..10_000 {
        assert!(matches!(step_bounded(&mut preview), JobStep::Running(_)));
        if take_properties_refresh(first.app_instance_id) { break; }
    }
    let png = |render, ordinal, key: &str| with_picker_preview(Some(render), ordinal, |id| id == key, |preview| {
        let PickerPreview::Ready { build, source } = preview else { panic!("the completed thumbnail is visible") };
        (build, (0..source.text_chunk_count()).filter_map(|index| source.text_chunk(index)).collect::<String>())
    });
    let (build, shared) = png(first, 0, "shared");
    assert!(shared.starts_with("data:image/png;base64,"));
    with_picker_preview(Some(first), 1, |id| id == "unused", |preview| assert!(matches!(preview, PickerPreview::Pending)));
    assert!(drive(&mut preview));
    preview.finish();
    assert!(take_properties_refresh(first.app_instance_id));
    let (_, unused) = png(first, 1, "unused");
    assert!(unused.starts_with("data:image/png;base64,"));
    assert_ne!(unused, shared);
    assert!(!take_picker_retry(first.app_instance_id));
    let replacement = render(&store, first.app_instance_id, 13);
    publish(&mut store, replacement);
    assert!(take_properties_refresh(replacement.app_instance_id));
    let (replacement_build, reused) = png(replacement, 0, "shared");
    assert_ne!(replacement_build, build);
    assert_eq!(reused, shared);
    assert_eq!(png(replacement, 1, "unused"), (replacement_build, unused));
    assert!(reconcile(Some(replacement), || panic!("ready previews must not open another read")).is_empty());
    finish(first.app_instance_id, &mut store);
}

#[semio_framework_async_macros::async_test]
async fn baseline_indexing_finishes_while_detail_is_the_candidate() {
    let row = detail_source_row("affine image selection", "shared");
    let mut store = source(&row).await;
    let render = render(&store, 710172, 12);
    let slot = publish(&mut store, render);
    let job = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let mut shell = registry.shells[slot].borrow_mut();
        let state = shell.as_mut().unwrap();
        state.candidates = SceneCandidates::default();
        state.indexing = true;
        state.job_id
    });
    let bytes = input(slot, identity(render), job);
    let mut baseline = factory(job, &bytes, Some(&bytes)).unwrap();
    let read = store.snapshot_read().unwrap();
    assert!(prepare_quality(render, read.get(), DETAIL_RASTER_SIDE));
    let (detail_slot, detail_job) = install(render, read);
    assert_ne!(detail_slot, slot);
    assert!(drive(&mut baseline));
    baseline.finish();
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let current = registry.instance(render.app_instance_id).unwrap();
        assert_eq!(current.visual, Some(slot));
        assert_eq!(current.candidate, Some(detail_slot));
        assert!(!registry.shells[slot].borrow().as_ref().unwrap().indexing);
    });
    let mut detail = factory(detail_job, &input(detail_slot, identity(render), detail_job), None).unwrap();
    detail.cancel();
    detail.finish();
    finish(render.app_instance_id, &mut store);
}

#[semio_framework_async_macros::async_test]
async fn mounted_detail_budget_refusal_preserves_baseline_and_does_not_retry_until_demand_changes(){
 let row=detail_source_row("affine image selection","shared");let mut source=source(&row).await;let render=render(&source,710198,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);let old=with_visual(Some(render),|_,revision,_|revision);
 let read=source.snapshot_read().unwrap();assert!(prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));
 MOUNTED.with(|registry|registry.borrow_mut().instance_mut(render.app_instance_id).unwrap().pending_budget.as_mut().unwrap().additional_bytes=0);
 let(slot,job)=install(render,read);let mut detail=factory(job,&input(slot,identity(render),job),None).unwrap();assert!(!drive(&mut detail));detail.finish();settle(render.app_instance_id,&mut source);
 alive(render);assert_eq!(with_visual(Some(render),|_,revision,_|revision),old);
 let read=source.snapshot_read().unwrap();assert!(!prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));assert!(!prepare_quality(render,read.get(),BASE_RASTER_SIDE));assert!(prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));drop(read);
 finish(render.app_instance_id,&mut source);
}



fn read_raster_lane(lane:LaneView<'_>)->std::collections::BTreeMap<String,String>{
 let retained=lane.lane.retained_bytes();
 let mut bytes=Vec::new();
 while bytes.len()<lane.lane.len(){bytes.extend_from_slice(retained.contiguous_at(bytes.len()).unwrap());}
 serde_json::from_slice::<Vec<(String,String)>>(&bytes).unwrap().into_iter().collect()
}
fn mounted_sources(render:AppRenderOperationContext)->std::collections::BTreeMap<String,String>{
 with_visual_raster(Some(render),|_,_,fresh,raster,_|{assert!(fresh);read_raster_lane(raster.unwrap())})
}

#[semio_framework_async_macros::async_test]
async fn mounted_detail_only_charges_new_rasters_against_the_baseline_allowance(){
 let mut row=detail_source_row("affine image selection","shared");
 let detail=row["document"]["assets"]["shared"].clone();
 row["document"]["assets"]["other"]=detail.clone();
 let mut other=row["document"]["layers"][0].clone();
 other["id"]="other".into();other["imageKey"]="other".into();other["transform"]["x"]=100.into();
 row["document"]["layers"].as_array_mut().unwrap().push(other);
 let allowance=(detail["width"].as_u64().unwrap()*detail["height"].as_u64().unwrap()*4)as usize;
 let mut source=source(&row).await;let render=render(&source,710196,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);
 let old=with_visual(Some(render),|scene,revision,fresh|{assert!(fresh);assert_eq!(scene.unwrap().plan.assets.len(),2);revision});
 let base=mounted_sources(render);assert_eq!(base.len(),2);
 let baseline=with_visual_raster(Some(render),|scene,_,fresh,_,frame|{
  assert!(fresh);let scene=scene.unwrap();
  (std::ptr::from_ref(scene) as usize,scene.geometry.as_ptr() as usize,frame.unwrap())
 });
 let build=with_query(identity(render),|status,query|{assert_eq!(status,SceneAdmissionStatus::Ready);query.unwrap().build});
 for (selected,unselected) in [("shared","other"),("other","shared")]{
  let ordinal=with_visual(Some(render),|scene,_,_|scene.unwrap().plan.assets.iter().position(|asset|asset.id==selected).unwrap());
  let mut request=RasterDetailSelection::empty();assert!(request.insert(ordinal));
  let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),request));
  MOUNTED.with(|registry|registry.borrow_mut().instance_mut(render.app_instance_id).unwrap().pending_budget.as_mut().unwrap().additional_bytes=allowance);
  let(slot,job)=install(render,read);
  MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();let state=owner.as_ref().unwrap();assert!(state.scan.is_none()&&state.keys.is_none());});
  let mut detail=factory(job,&input(slot,identity(render),job),None).unwrap();
  let mut done=false;
  for _ in 0..1_000_000 {
   MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();let state=owner.as_ref().unwrap();assert!(state.scan.is_none()&&state.keys.is_none()&&state.cache.is_none()&&state.visual.is_none()&&state.staged.as_ref().is_none_or(|plan|plan.nodes.is_empty()),"raster refinement must not own candidate vector or paint geometry");assert!(state.producer.as_ref().is_some_and(|producer|producer.is_raster_only()));});
   assert_eq!(with_visual_raster(Some(render),|scene,_,fresh,_,frame|{assert!(fresh);let scene=scene.unwrap();(std::ptr::from_ref(scene) as usize,scene.geometry.as_ptr() as usize,frame.unwrap())}),baseline);
   assert_eq!(with_query(identity(render),|status,query|{assert_eq!(status,SceneAdmissionStatus::Ready);query.unwrap().build}),build);
   match step_bounded(&mut detail) { JobStep::Running(_)=>{}, JobStep::Done(_)=>{done=true;break}, JobStep::Failed(error)=>panic!("raster refinement failed: {}",String::from_utf8_lossy(&error)) }
  }
  assert!(done,"raster-only refinement must settle");
  detail.finish();settle(render.app_instance_id,&mut source);
  assert_eq!(with_visual(Some(render),|_,revision,fresh|{assert!(fresh);revision}),old);
  assert_eq!(with_visual_raster(Some(render),|scene,_,fresh,_,frame|{assert!(fresh);let scene=scene.unwrap();(std::ptr::from_ref(scene) as usize,scene.geometry.as_ptr() as usize,frame.unwrap())}),baseline);
  assert_eq!(with_query(identity(render),|status,query|{assert_eq!(status,SceneAdmissionStatus::Ready);query.unwrap().build}),build);
  let shown=mounted_sources(render);assert_eq!(shown.len(),2);
  assert_ne!(shown[selected],base[selected]);assert_eq!(shown[unselected],base[unselected]);
  MOUNTED.with(|registry|{
   let registry=registry.borrow();
   let instance=registry.instance(render.app_instance_id).unwrap();
   let baseline=registry.shells[instance.visual.unwrap()].borrow();
   let ordinary=baseline.as_ref().unwrap().publication.as_ref().unwrap();
   assert_eq!(read_raster_lane(ordinary.view().unwrap()),base);
   let detail=registry.shells[instance.detail.unwrap()].borrow();
   let refined=detail.as_ref().unwrap().publication.as_ref().unwrap();
   assert_eq!(ordinary.borrowed_raster_count(),0);
   assert_eq!(refined.borrowed_raster_count(),1);
  });
  let read=source.snapshot_read().unwrap();assert!(!prepare_asset_quality(render,read.get(),request));
 }
 finish(render.app_instance_id,&mut source);
}

#[semio_framework_async_macros::async_test]
async fn mounted_detail_rejects_a_budget_from_a_different_baseline_build(){
 let row=detail_source_row("affine image selection","shared");let mut source=source(&row).await;let render=render(&source,710195,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);
 let old=with_visual(Some(render),|_,revision,_|revision);
 let read=source.snapshot_read().unwrap();assert!(prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));
 MOUNTED.with(|registry|registry.borrow_mut().instance_mut(render.app_instance_id).unwrap().pending_budget.as_mut().unwrap().baseline_job=0);
 let(slot,job)=install(render,read);let mut detail=factory(job,&input(slot,identity(render),job),None).unwrap();
 assert!(!drive(&mut detail));detail.finish();settle(render.app_instance_id,&mut source);
 assert_eq!(with_visual(Some(render),|_,revision,fresh|{assert!(fresh);revision}),old);
 assert!(MOUNTED.with(|registry|registry.borrow().instance(render.app_instance_id).unwrap().detail.is_none()));
 finish(render.app_instance_id,&mut source);
}

#[semio_framework_async_macros::async_test]
async fn mounted_detail_refuses_an_already_full_trace_source(){
 let row=detail_source_row("actual traced geometry is a Boolean operand","source");let mut source=source(&row).await;let render=render(&source,710197,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);
 with_visual(Some(render),|scene,_,fresh|{assert!(fresh);let asset=scene.unwrap().plan.assets.iter().find(|asset|asset.id=="source").unwrap();assert_eq!([asset.image.width,asset.image.height],asset.extent());assert_eq!(asset.extent()[0],3072);});
 let read=source.snapshot_read().unwrap();assert!(!prepare_quality(render,read.get(),DETAIL_RASTER_SIDE));drop(read);alive(render);
 assert!(MOUNTED.with(|registry|registry.borrow().instance(render.app_instance_id).unwrap().pending.is_none()));
 finish(render.app_instance_id,&mut source);
}


/// 🧱️ Masks empty shells to reproduce bounded admission pressure without fabricating retained owners.
fn mask_free_raster_shells() -> ([bool; SHELLS], usize) {
 MOUNTED.with(|registry| {
  let mut registry = registry.borrow_mut();
  let previous = registry.retiring;
  let mut released = None;
  for slot in 0..SHELLS {
   if !previous[slot] && registry.shells[slot].borrow().is_none() {
    released.get_or_insert(slot);
    registry.retiring[slot] = true;
   }
  }
  (previous, released.expect("fixture has a free shell to release"))
 })
}

fn expect_raster_retry(instance:u32,name:&str) {
 let rows:Vec<Value>=serde_json::from_str(include_str!("../🔣️raster-retry.json")).unwrap();
 let row=rows.iter().find(|row|row["name"]==name).unwrap();
 let expected=row["ready"].as_bool().unwrap();
 assert_eq!(raster_preparation_retry_ready(instance),expected,"{name}");
 assert_eq!(take_raster_preparation_retry(instance),expected,"{name}");
}

/// 🔄️ A deferred uncovered asset request wakes once after capacity returns, without another input.
#[semio_framework_async_macros::async_test]
async fn mounted_saturated_raster_retries_once_when_shell_is_released() {
 let row=detail_source_row("affine image selection","shared");
 let mut source=source(&row).await;
 let render=render(&source,710194,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);
 let ordinal=with_visual(Some(render),|scene,_,_|scene.unwrap().plan.assets.iter().position(|asset|asset.id=="shared").unwrap());
 let mut selection=RasterDetailSelection::empty();assert!(selection.insert(ordinal));
 let(previous,released)=mask_free_raster_shells();
 let read=source.snapshot_read().unwrap();
 assert!(!prepare_asset_quality(render,read.get(),selection));
 assert!(!maintenance_pending(render.app_instance_id));
 expect_raster_retry(render.app_instance_id,"still saturated");
 MOUNTED.with(|registry|registry.borrow_mut().retiring[released]=previous[released]);
 assert!(maintenance_pending(render.app_instance_id));
 expect_raster_retry(render.app_instance_id,"capacity returned");
 expect_raster_retry(render.app_instance_id,"already consumed");
 assert!(!maintenance_pending(render.app_instance_id));
 assert!(prepare_asset_quality(render,read.get(),selection));
 let(slot,job)=install(render,read);
 MOUNTED.with(|registry|registry.borrow_mut().retiring=previous);
 let mut detail=factory(job,&input(slot,identity(render),job),None).unwrap();
 assert!(drive(&mut detail));detail.finish();settle(render.app_instance_id,&mut source);
 alive(render);finish(render.app_instance_id,&mut source);
}

/// 🛑️ A removed demand and a closed instance cannot revive a deferred raster request.
#[semio_framework_async_macros::async_test]
async fn mounted_saturated_raster_cleared_closed_or_stale_demand_does_not_retry() {
 for case in 0..3 {
  let row=detail_source_row("affine image selection","shared");
  let mut source=source(&row).await;
  let render=render(&source,710190+case,11);
  publish(&mut source,render);settle(render.app_instance_id,&mut source);
  let ordinal=with_visual(Some(render),|scene,_,_|scene.unwrap().plan.assets.iter().position(|asset|asset.id=="shared").unwrap());
  let mut selection=RasterDetailSelection::empty();assert!(selection.insert(ordinal));
  let(previous,released)=mask_free_raster_shells();
  let read=source.snapshot_read().unwrap();
  assert!(!prepare_asset_quality(render,read.get(),selection));
  assert!(!take_raster_preparation_retry(render.app_instance_id));
  match case {
   0 => assert!(!prepare_asset_quality(render,read.get(),RasterDetailSelection::empty())),
   1 => GeometryOwner::new(render.app_instance_id).begin_close().unwrap(),
   _ => {
    let replacement=AppRenderOperationContext { base_revision: semio_framework_job::RevisionId(12), ..render };
    assert!(!prepare(replacement,read.get()));
   }
  }
  MOUNTED.with(|registry|registry.borrow_mut().retiring[released]=previous[released]);
  expect_raster_retry(render.app_instance_id,["selection cleared","instance closed","revision superseded"][case as usize]);
  MOUNTED.with(|registry|registry.borrow_mut().retiring=previous);
  drop(read);finish(render.app_instance_id,&mut source);
 }
}


#[semio_framework_async_macros::async_test]
async fn mounted_running_raster_tracks_the_latest_asset_demand() {
 let cases:Vec<Value>=serde_json::from_str(include_str!("../🔣️raster-supersession.json")).unwrap();
 for (case,row) in cases.iter().enumerate(){
  let mut document=detail_source_row("affine image selection","shared");
  document["document"]["assets"]["other"]=document["document"]["assets"]["shared"].clone();
  let mut other=document["document"]["layers"][0].clone();other["id"]="other".into();other["imageKey"]="other".into();other["transform"]["x"]=100.into();document["document"]["layers"].as_array_mut().unwrap().push(other);
  let mut source=source(&document).await;let render=render(&source,710220+case as u32,11);
  publish(&mut source,render);settle(render.app_instance_id,&mut source);let base=mounted_sources(render);
  let selection=|key:&str|with_visual(Some(render),|scene,_,_|{let scene=scene.unwrap();let mut result=RasterDetailSelection::empty();for name in row[key].as_array().unwrap(){let ordinal=scene.plan.assets.iter().position(|asset|asset.id==name.as_str().unwrap()).unwrap();assert!(result.insert(ordinal));}result});
  let running=selection("running");let wanted=selection("wanted");let cancel=row["cancel"].as_bool().unwrap();
  let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),running));let(slot,job)=install(render,read);let mut old=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut old);
  let read=source.snapshot_read().unwrap();assert_eq!(prepare_asset_quality(render,read.get(),wanted),cancel,"{}",row["name"]);
  let effects=reconcile(Some(render),||Ok(read));
  if cancel{
   assert!(matches!(effects.first(),Some(Effect::CancelJob{job:cancelled})if *cancelled==job));
   let Some(Effect::SpawnJob{job:replacement,input,..})=effects.last()else{panic!("latest demand must spawn")};
   let replacement_slot=usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap()));let mut next=factory(*replacement,input,None).unwrap();
   assert!(!drive(&mut old));old.finish();assert_eq!(mounted_sources(render),base);assert!(drive(&mut next));next.finish();settle(render.app_instance_id,&mut source);
   let shown=mounted_sources(render);for name in row["wanted"].as_array().unwrap(){let name=name.as_str().unwrap();assert_ne!(shown[name],base[name]);}
   assert!(replacement_slot!=slot);
  }else{
   assert!(effects.is_empty());assert!(drive(&mut old));old.finish();settle(render.app_instance_id,&mut source);
   let shown=mounted_sources(render);for name in row["wanted"].as_array().unwrap(){let name=name.as_str().unwrap();assert_ne!(shown[name],base[name]);}
  }
  finish(render.app_instance_id,&mut source);
 }
}


fn two_raster_sources()->Value{
 let mut row=detail_source_row("affine image selection","shared");row["document"]["assets"]["other"]=row["document"]["assets"]["shared"].clone();
 let mut other=row["document"]["layers"][0].clone();other["id"]="other".into();other["imageKey"]="other".into();other["transform"]["x"]=100.into();row["document"]["layers"].as_array_mut().unwrap().push(other);row
}
fn raster_assets(render:AppRenderOperationContext,ids:&[&str])->RasterDetailSelection{
 with_visual(Some(render),|scene,_,_|{let scene=scene.unwrap();let mut selection=RasterDetailSelection::empty();for id in ids{let ordinal=scene.plan.assets.iter().position(|asset|asset.id==*id).unwrap();assert!(selection.insert(ordinal));}selection})
}

#[semio_framework_async_macros::async_test]
async fn mounted_superseded_raster_retries_after_capacity_returns(){
 let row=two_raster_sources();let mut source=source(&row).await;let render=render(&source,710229,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);let base=mounted_sources(render);
 let a=raster_assets(render,&["shared"]);let b=raster_assets(render,&["other"]);
 let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),a));let(slot,job)=install(render,read);let mut old=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut old);
 let(previous,released)=mask_free_raster_shells();
 let read=source.snapshot_read().unwrap();assert!(!prepare_asset_quality(render,read.get(),b));
 let effects=reconcile(Some(render),||panic!("no shell may start a replacement"));assert!(matches!(effects.as_slice(),[Effect::CancelJob{job:cancelled}]if *cancelled==job));
 assert!(!drive(&mut old));old.finish();assert!(!raster_preparation_retry_ready(render.app_instance_id));
 MOUNTED.with(|registry|registry.borrow_mut().retiring[released]=previous[released]);
 assert!(take_raster_preparation_retry(render.app_instance_id));assert!(prepare_asset_quality(render,read.get(),b));
 let(next,next_job)=install(render,read);MOUNTED.with(|registry|registry.borrow_mut().retiring=previous);
 let mut replacement=factory(next_job,&input(next,identity(render),next_job),None).unwrap();assert!(drive(&mut replacement));replacement.finish();settle(render.app_instance_id,&mut source);
 let shown=mounted_sources(render);assert_eq!(shown["shared"],base["shared"]);assert_ne!(shown["other"],base["other"]);finish(render.app_instance_id,&mut source);
}

#[semio_framework_async_macros::async_test]
async fn mounted_busy_obsolete_raster_cannot_publish_and_wakes_latest_demand(){
 let row=two_raster_sources();let mut source=source(&row).await;let render=render(&source,710230,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);let base=mounted_sources(render);
 let a=raster_assets(render,&["shared"]);let b=raster_assets(render,&["other"]);
 let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),a));let(slot,job)=install(render,read);let mut old=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut old);
 let shell=MOUNTED.with(|registry|registry.borrow().shells[slot].clone());let checked_out=shell.borrow();
 let read=source.snapshot_read().unwrap();assert!(!prepare_asset_quality(render,read.get(),b));drop(checked_out);
 assert!(!drive(&mut old));old.finish();assert_eq!(mounted_sources(render),base);
 assert!(take_raster_preparation_retry(render.app_instance_id));assert!(prepare_asset_quality(render,read.get(),b));
 let(next,next_job)=install(render,read);let mut replacement=factory(next_job,&input(next,identity(render),next_job),None).unwrap();
 assert!(drive(&mut replacement));replacement.finish();settle(render.app_instance_id,&mut source);let shown=mounted_sources(render);
 assert_eq!(shown["shared"],base["shared"]);assert_ne!(shown["other"],base["other"]);finish(render.app_instance_id,&mut source);
}


#[semio_framework_async_macros::async_test]
async fn mounted_pending_raster_retargets_a_rapid_reversal(){
 let row=two_raster_sources();let mut source=source(&row).await;let render=render(&source,710231,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);let base=mounted_sources(render);
 let a=raster_assets(render,&["shared"]);let b=raster_assets(render,&["other"]);
 let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),a));let(slot,job)=install(render,read);let mut old=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut old);
 let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),b));assert!(prepare_asset_quality(render,read.get(),a));
 let effects=reconcile(Some(render),||Ok(read));assert!(matches!(effects.first(),Some(Effect::CancelJob{job:cancelled})if *cancelled==job));
 let Some(Effect::SpawnJob{job:next,input,..})=effects.last()else{panic!("latest reversal must spawn")};
 let mut replacement=factory(*next,input,None).unwrap();assert!(!drive(&mut old));old.finish();assert!(drive(&mut replacement));replacement.finish();settle(render.app_instance_id,&mut source);
 let shown=mounted_sources(render);assert_ne!(shown["shared"],base["shared"]);assert_eq!(shown["other"],base["other"]);finish(render.app_instance_id,&mut source);
}

#[semio_framework_async_macros::async_test]
async fn mounted_superseded_raster_close_and_revision_refuse_late_publication(){
 for close_instance in [true,false]{
  let row=two_raster_sources();let mut source=source(&row).await;let render=render(&source,if close_instance{710232}else{710233},11);
  publish(&mut source,render);settle(render.app_instance_id,&mut source);
  let a=raster_assets(render,&["shared"]);let b=raster_assets(render,&["other"]);
  let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),a));let(slot,job)=install(render,read);let mut old=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut old);
  let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),b));
  if close_instance{
   drop(read);GeometryOwner::new(render.app_instance_id).begin_close().unwrap();assert!(reconcile(Some(render),||panic!("closed instance")).is_empty());
  }else{
   let changed=AppRenderOperationContext{base_revision:semio_framework_job::RevisionId(12),..render};
   assert!(prepare(changed,read.get()));let effects=reconcile(Some(changed),||Ok(read));
   assert!(effects.iter().any(|effect|matches!(effect,Effect::CancelJob{job:cancelled}if *cancelled==job)));
  }
  assert!(!drive(&mut old));old.finish();assert!(!raster_preparation_retry_ready(render.app_instance_id));
  finish(render.app_instance_id,&mut source);
 }
}


#[semio_framework_async_macros::async_test]
async fn mounted_busy_raster_reversal_does_not_revive_cleared_demand(){
 let row=two_raster_sources();let mut source=source(&row).await;let render=render(&source,710234,11);
 publish(&mut source,render);settle(render.app_instance_id,&mut source);let base=mounted_sources(render);
 let a=raster_assets(render,&["shared"]);let read=source.snapshot_read().unwrap();assert!(prepare_asset_quality(render,read.get(),a));
 let(slot,job)=install(render,read);let mut old=factory(job,&input(slot,identity(render),job),None).unwrap();step_bounded(&mut old);
 let shell=MOUNTED.with(|registry|registry.borrow().shells[slot].clone());let checked_out=shell.borrow();
 let read=source.snapshot_read().unwrap();assert!(!prepare_asset_quality(render,read.get(),RasterDetailSelection::empty()));drop(read);drop(checked_out);
 assert!(!drive(&mut old));old.finish();assert_eq!(mounted_sources(render),base);assert!(!raster_preparation_retry_ready(render.app_instance_id));
 finish(render.app_instance_id,&mut source);
}

fn collision_alive(render:AppRenderOperationContext){alive(render);with_visual_raster(Some(render),|scene,_,fresh,_,_|{assert!(scene.is_some());assert!(fresh);});with_candidates(identity(render),|candidates|assert!(candidates.is_some()));}

#[semio_framework_async_macros::async_test]
async fn mounted_colliding_instances_publish_close_and_reuse_independently(){
 let law:Value=serde_json::from_str(include_str!("../🔣️instance-collisions.json")).unwrap();let ids:Vec<u32>=serde_json::from_value(law["colliding"].clone()).unwrap();let row=rows().remove(0);let(mut first,mut second,mut third)=(source(&row).await,source(&row).await,source(&row).await);
 let a=render(&first,ids[0],1);let b=render(&second,ids[1],1);publish(&mut first,a);publish(&mut second,b);settle(ids[0],&mut first);settle(ids[1],&mut second);collision_alive(a);collision_alive(b);
 finish(ids[0],&mut first);collision_alive(b);let c=render(&third,ids[2],1);publish(&mut third,c);settle(ids[2],&mut third);collision_alive(b);collision_alive(c);finish(ids[2],&mut third);collision_alive(b);finish(ids[1],&mut second);
}

#[semio_framework_async_macros::async_test]
async fn mounted_full_registry_refuses_without_disturbing_owners_and_reuses_vacancy(){
 let law:Value=serde_json::from_str(include_str!("../🔣️instance-collisions.json")).unwrap();let full=&law["full"];let(start,stride,count)=(full["start"].as_u64().unwrap() as u32,full["stride"].as_u64().unwrap() as u32,full["count"].as_u64().unwrap() as u32);let row=rows().remove(0);let mut source=source(&row).await;let read=source.snapshot_read().unwrap();
 for at in 0..count{assert!(prepare(render(&source,start+at*stride,1),read.get()));}let extra=render(&source,start+count*stride,1);assert!(!prepare(extra,read.get()));assert!(prepare(render(&source,start+(count-1)*stride,1),read.get()));
 GeometryOwner::new(start).begin_close().unwrap();assert!(prepare(extra,read.get()));for at in 1..count{assert!(prepare(render(&source,start+at*stride,1),read.get()));GeometryOwner::new(start+at*stride).begin_close().unwrap();}drop(read);finish(extra.app_instance_id,&mut source);
}

#[test]
fn mounted_slot_table_matches_independent_json_map_through_collisions(){
 let law:Value=serde_json::from_str(include_str!("../🔣️instance-collisions.json")).unwrap();let full=&law["full"];let(start,stride,count)=(full["start"].as_u64().unwrap() as u32,full["stride"].as_u64().unwrap() as u32,full["count"].as_u64().unwrap() as u32);let mut registry=Registry::new();let mut oracle=serde_json::Map::new();
 let entry=|instance|Instance{identity:SceneIdentity{instance,base:0,generation:0,revision:[0;32]},candidate:None,visual:None,detail:None,pending:None,pending_side:BASE_RASTER_SIDE,pending_budget:None,wanted:None,blocked_demand:None,raster_retry:false,cancel_job:None,failure:None,properties_refresh:false};
 for at in 0..count{let id=start+at*stride;let slot=registry.instance_slot(id).unwrap();registry.instances[slot]=Some(entry(id));oracle.insert(id.to_string(),Value::from(id));}
 let extra=start+count*stride;assert!(registry.instance_slot(extra).is_none());let removed=start;let removed_slot=registry.instance_index(removed).unwrap();registry.instances[removed_slot]=None;oracle.remove(&removed.to_string());
 for at in 0..=count{let id=start+at*stride;assert_eq!(registry.instance(id).map(|instance|instance.identity.instance),oracle.get(&id.to_string()).and_then(Value::as_u64).map(|id|id as u32));}
 let slot=registry.instance_slot(extra).unwrap();registry.instances[slot]=Some(entry(extra));oracle.insert(extra.to_string(),Value::from(extra));assert!(registry.instance_slot(extra+stride).is_none());
 for at in 0..=count{let id=start+at*stride;assert_eq!(registry.instance(id).map(|instance|instance.identity.instance),oracle.get(&id.to_string()).and_then(Value::as_u64).map(|id|id as u32));}
}

/// 🖼️ A relevant scene wakes its own properties panel once, and stale generations and close discard the wake.
#[semio_framework_async_macros::async_test]
async fn properties_refresh_follows_relevant_scene_publication() {
 let fixture:Value=serde_json::from_str(include_str!("../🔣️properties-refresh.json")).unwrap();
 let row=detail_source_row("affine image selection","shared");
 let mut source=source(&row).await;
 let first=render(&source,710245,11);
 let other=710246;
 assert_eq!(properties_refresh_pending(first.app_instance_id),fixture["before"].as_bool().unwrap());
 publish(&mut source,first);settle(first.app_instance_id,&mut source);
 assert_eq!(properties_refresh_pending(other),fixture["other"].as_bool().unwrap());
 assert_eq!(properties_refresh_pending(first.app_instance_id),fixture["published"].as_bool().unwrap());
 assert!(take_properties_refresh(first.app_instance_id));
 assert_eq!(take_properties_refresh(first.app_instance_id),fixture["consumed"].as_bool().unwrap());
 let read=source.snapshot_read().unwrap();assert!(prepare_quality(first,read.get(),DETAIL_RASTER_SIDE));
 let(slot,job)=install(first,read);let mut detail=factory(job,&input(slot,identity(first),job),None).unwrap();
 assert!(drive(&mut detail));detail.finish();settle(first.app_instance_id,&mut source);
 assert_eq!(properties_refresh_pending(first.app_instance_id),fixture["refined"].as_bool().unwrap());
 let mut next=first;next.base_revision=semio_framework_job::RevisionId(12);
 let read=source.snapshot_read().unwrap();assert!(prepare(next,read.get()));
 assert_eq!(properties_refresh_pending(first.app_instance_id),fixture["superseded"].as_bool().unwrap());
 let(slot,job)=install(next,read);let mut replacement=factory(job,&input(slot,identity(next),job),None).unwrap();
 assert!(drive(&mut replacement));replacement.finish();
 assert!(properties_refresh_pending(first.app_instance_id));
 let mut newest=next;newest.base_revision=semio_framework_job::RevisionId(13);
 let read=source.snapshot_read().unwrap();assert!(prepare(newest,read.get()));
 assert!(!properties_refresh_pending(first.app_instance_id));
 let(slot,job)=install(newest,read);let mut latest=factory(job,&input(slot,identity(newest),job),None).unwrap();
 assert!(drive(&mut latest));latest.finish();
 assert!(properties_refresh_pending(first.app_instance_id));
 let mut generation=newest;generation.generation=semio_framework_job::Generation(newest.generation.0+1);
 let read=source.snapshot_read().unwrap();assert!(prepare(generation,read.get()));drop(read);
 assert!(!properties_refresh_pending(first.app_instance_id));
 MOUNTED.with(|registry|registry.borrow_mut().instance_mut(first.app_instance_id).unwrap().properties_refresh=true);
 GeometryOwner::new(first.app_instance_id).begin_close().unwrap();
 assert_eq!(properties_refresh_pending(first.app_instance_id),fixture["closed"].as_bool().unwrap());
 finish(first.app_instance_id,&mut source);
}

/// 🗂️ Assets without image layers still become preview-ready through scene preparation.
#[semio_framework_async_macros::async_test]
async fn properties_refresh_after_asset_only_scene() {
 let mut row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();
 row["document"]["layers"]=serde_json::json!([]);
 let mut source=source(&row).await;let render=render(&source,710247,11);
 assert!(!properties_refresh_pending(render.app_instance_id));
 publish(&mut source,render);
 with_visual(Some(render),|scene,_,fresh|{assert!(fresh);assert_eq!(scene.unwrap().plan.assets.len(),1);});
 assert!(take_properties_refresh(render.app_instance_id));
 assert!(!take_properties_refresh(render.app_instance_id));
 finish(render.app_instance_id,&mut source);
}
