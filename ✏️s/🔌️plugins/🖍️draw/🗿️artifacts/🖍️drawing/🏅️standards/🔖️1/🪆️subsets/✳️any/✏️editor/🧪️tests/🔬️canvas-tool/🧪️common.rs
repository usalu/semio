//! 🧪️ Shared public-session fixtures used by both canvas test owners.
use super::*;

/// 🖱️ A press of `utility` at `world` without modifiers.
/// 🪪️ A session whose identity admission is cancellable, built on this crate's own `DrawingSession`.
pub(super) fn admitted_session(utility:&str,seed:&str)->DrawingSession{let mut session=DrawingSession::new(utility,seed);session.identity_cancel=Some(semio_framework_job::CancelToken::root_now());session}

pub(super) fn pointer(utility: &str, world: [f64;2]) -> DrawingPointer {
    DrawingPointer { utility: utility.into(), world, shift: false, alt: false, ctrl: false, meta: false }
}

/// 🧱️ The committed base a test release yields against, under the explicit admitted operation draft identities require.
pub(super) fn base(document: &DrawingSnapshot) -> DrawingToolBase {
    DrawingToolBase { document: Arc::new(document.clone()), operation: Some(AppOperationContext { app_instance_id: 7, parent_document_id: "drawing-test-document".into(), operation_id: 11, generation: 13, canonical_base_revision: [17; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "drawing-test-author".into() }) }
}

/// 🖊️ One unsnapped pen press at `from`, dragged to `to` when they differ, then released.
pub(super) fn pen_stroke(session: &mut DrawingSession, document: &DrawingSnapshot, from: [f64;2], to: [f64;2]) -> Emit<DrawingMutation, NoConfigMutation> {
    let unsnapped=|world| DrawingPointer { ctrl: true, ..pointer("pen",world) };
    session.press(unsnapped(from)).unwrap();
    if from!=to { session.sample(to,false,false).unwrap(); }
    session.release("canvasPointerUp",unsnapped(to),base(document)).unwrap().expect("a pen release settles at once")
}

pub(super) fn prepare_drag(session: &mut DrawingSession, document: &DrawingSnapshot, start: [f64;2]) {
    prepare_drag_from(session,document,start,&[]);
}

/// ✋️ A press at `start` with the layers `selected`: a selected leaf inside a group keeps the pick inside that group.
pub(super) fn prepare_drag_from(session: &mut DrawingSession, document: &DrawingSnapshot, start: [f64;2], selected: &[String]) {
    session.press(pointer(&session.active_utility_id.clone(),start)).unwrap();
    let mut query=DrawingPointQuery::new("canvasPointerDown",TracePointerJob::new_query(document,start,0.0,false),false,"replace".into(),false);
    finish_cached(&mut query.cursor,document);
    query.drag_start=Some(start);
    session.point_query=Some(query);
    for _ in 0..1000 {
        if session.prepare_grab(document,selected,&[]).unwrap() { session.point_query=None; return; }
    }
    panic!("Grab preparation did not complete");
}

pub(super) fn stroked_path(name:&str,segments:Vec<PathSegment>)->DrawingLayerNode{let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((name)).to_string().into()).expect("nonempty authored identity"), name,segments.into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.stroke=Some(semio_s_artifact_draw_drawing_model::StrokeStyle{color:[0.0,0.0,0.0,1.0],width:1.0,cap:semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Butt,join:semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Miter,dash:None,paint:None,miter_limit:None,dash_offset:None,align:None,start_arrow:None,end_arrow:None});layer}

pub(super) fn filled_path(name:&str,segments:Vec<PathSegment>)->DrawingLayerNode{let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((name)).to_string().into()).expect("nonempty authored identity"), name,segments.into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid{color:[0.0,0.0,0.0,1.0]});layer}

/// 🗂️ Query continuations borrow one genuinely prepared immutable scene until its owner closes.
pub(super) fn finish_cached(job:&mut TracePointerJob,document:&DrawingSnapshot){finish_cached_with(job,document,|_,_|{});}

pub(super) fn finish_cached_with(job:&mut TracePointerJob,document:&DrawingSnapshot,mut observe:impl FnMut(&TracePointerJob,bool)){
 let scene=prepared(document);let borrowed=MountedSceneQuery{scene:&scene,source:semio_s_artifact_draw_drawing_scene::identity::SceneIdentity{instance:710034,base:11,generation:1,revision:[1;32]},build:1};loop{let done=job.advance(document,&borrowed);observe(job,done);if done{break;}}let(scene,mut scene_wallet)=scene.into_parts();let mut close=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(scene);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);assert!(close.terminal_is_empty());
}

pub(super) fn prepared(document:&DrawingSnapshot)->scene_funding::Funded<semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>{
 let mut vector=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(document,semio_s_artifact_draw_drawing_scene_mounted::limits(),semio_s_artifact_draw_drawing_scene_mounted::algorithms()).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(vector,4096,scene_wallet).done{}let(mut close,plan)=vector.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);
 let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_mounted::paint_limits());while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,4096,scene_wallet).done{}let(mut close,scene)=paint.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);scene_funding::Funded::from_parts(scene.unwrap(),scene_wallet)
}

pub(super) fn scene_test_work()->scene_funding::Wallet{let v:serde_json::Value=serde_json::from_str(include_str!("../../../🧬️schema/🎬️scene/🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&v["stock"];scene_funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize*8,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize*8,maximum_release_bytes:v["release"].as_u64().unwrap()as usize*8,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}

pub(super) fn admitted_shape_key(utility:&str,geometry:[f64;4],ordinal:usize,operation:Option<&AppOperationContext>)->String{let mut observer=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1024*1024,&mut observer);semio_s_artifact_draw_drawing_io::text::identity::creation::shape_identity(utility,geometry,ordinal,operation.expect("explicit fixture operation"),&mut control).unwrap().into_key().to_string_owner()}

/// 🖱️ One whole drag of `utility` with the release modifiers `shift` and `alt`.
pub(super) fn drag(session: &mut DrawingSession, document: &DrawingSnapshot, utility: &str, start: [f64; 2], end: [f64; 2], shift: bool, alt: bool) -> Option<Emit<DrawingMutation, NoConfigMutation>> {
    session.press(pointer(utility, start)).unwrap();
    session.sample(end, shift, alt).unwrap();
    session.release("canvasPointerUp", DrawingPointer { shift, alt, ..pointer(utility, end) }, base(document)).unwrap()
}

/// 🆕️ The one layer a committed gesture created.
pub(super) fn created_layer(emit: Option<Emit<DrawingMutation, NoConfigMutation>>) -> DrawingLayerNode {
    let emit = emit.expect("the gesture commits");
    let [DrawingMutation::CreateLayer(created)] = &emit.artifact_mutations[..] else { panic!("one gesture is one create-layer") };
    (*created.layer).clone()
}

pub(super) fn path_segments(layer: &DrawingLayerNode) -> Vec<PathSegment> {
    let DrawingLayerNode::Path(path) = layer else { panic!("a path layer") };
    path.segments.iter().cloned().collect()
}

/// ✍️ One pencil stroke from `start` over `samples` to `end`, with Ctrl held when `ctrl`.
pub(super) fn stroke(session: &mut DrawingSession, document: &DrawingSnapshot, start: [f64; 2], samples: Vec<[f64; 2]>, end: [f64; 2], ctrl: bool) -> Option<Emit<DrawingMutation, NoConfigMutation>> {
    session.press(DrawingPointer { ctrl, ..pointer("pencil", start) }).unwrap();
    session.sketch(samples).unwrap();
    session.release("canvasPointerUp", DrawingPointer { ctrl, ..pointer("pencil", end) }, base(document)).unwrap()
}
