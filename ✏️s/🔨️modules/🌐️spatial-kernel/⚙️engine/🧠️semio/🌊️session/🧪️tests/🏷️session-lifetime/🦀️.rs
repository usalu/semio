//! 🌐️ Explicit geometry instances, authority isolation and neutral host lifecycle laws.
use semio_s_spatial_kernel_semio_session::{Session};
use semio_os_flow::{geometry::{GeometryPort, GeometryStep, GeometryPortRetirement, GeometryWorkFailure, GeometryWorkIdentity, GeometryWorkProgress}, FlowEvalSession};
use semio_framework_job::StepContext;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

#[path = "../🧰️support/🦀️.rs"]
mod support;
use support::{STOCK, caller, cold, retain_port, retire_port, session_mesh};
use serde_json::{json,Value};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
fn transition_grant()->RetainedCloneGrant {RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1}}
fn session_grant(source:&Session)->RetainedCloneGrant {let copy=source.next_close_copy_byte_demand().unwrap();RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:source.next_close_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:source.next_close_release_byte_demand().unwrap(),maximum_depth:source.next_close_depth_demand().unwrap()}}
fn capture_grant(source:&semio_s_spatial_kernel_semio_session::SessionCapture)->RetainedCloneGrant {let copy=source.next_close_copy_byte_demand().unwrap();RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:source.next_close_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:source.next_close_release_byte_demand().unwrap(),maximum_depth:source.next_close_depth_demand().unwrap()}}
fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🏷️session-lifetime/🔣️.json")).unwrap() }
fn invoke(session: &Session, method: &str, args: Value) -> Value {
    let result: Value = serde_json::from_str(&session.brep_invoke_json(method, &args.to_string())).unwrap();
    assert!(result.get("error").is_none(), "{method}: {result}");
    result
}
#[test]
fn exact_glb_binary_admission_claims_only_its_certified_handle() {
    use parry3d::shape::{Cylinder, Shape};
    use semio_framework_mesh_engine::io::binary::stream::{GlbAttachment, GlbCursor, GlbSource};
    use semio_s_spatial_kernel_semio_session::recording_created;

    struct CylinderFixture;
    impl GlbSource for CylinderFixture {
        fn read_work(&self) -> u64 { 1 }
        fn valid_layout(&self) -> bool { true }
        fn vertices(&self) -> usize { 3 }
        fn indices(&self) -> usize { 3 }
        fn has_normals(&self) -> bool { false }
        fn position(&self, vertex: usize) -> (Option<[f32; 3]>, u64) {
            ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].get(vertex).copied(), 1)
        }
        fn normal(&self, _: usize) -> (Option<[f32; 3]>, u64) { (None, 1) }
        fn index(&self, index: usize) -> (Option<u32>, u64) { ([0, 1, 2].get(index).copied(), 1) }
        fn attachment(&self) -> Option<GlbAttachment<'_>> {
            Some(GlbAttachment { name: "SEMIO_brep", bytes: include_bytes!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json") })
        }
    }

    let source = CylinderFixture;
    let mut writer = GlbCursor::new(&source).unwrap();
    let mut normals = [[0.0; 3]; 3];
    let mut buffer = [0; 1024];
    let mut glb = Vec::new();
    loop {
        let turn = writer.advance(&source, &mut normals, &mut buffer, 1024, 1024, 1, 32768).unwrap();
        glb.extend_from_slice(&buffer[..turn.written]);
        if turn.complete { break; }
        assert!(turn.work > 0);
    }

    let session = Session::new();
    let other = Session::new();
    let (result, created) = recording_created(|| session.import_exact_glb(&glb));
    let handle = result.unwrap();
    assert_eq!(created.as_slice(), std::slice::from_ref(&handle));
    assert!(session.capture_boolean_operand(&handle).is_ok());
    assert!(other.capture_boolean_operand(&handle).is_err());
    let value = invoke(&session, "volume", json!({ "shape": handle }))["value"].as_f64().unwrap();
    assert!((value - f64::from(Cylinder::new(1.0, 1.0).mass_properties(1.0).mass())).abs() < 1e-5);
    let (invalid, created) = recording_created(|| session.import_exact_glb(&glb[..28]));
    assert!(invalid.is_err() && created.is_empty());
    session.dispose_geometry(&handle).unwrap();
    assert!(session.capture_boolean_operand(&handle).is_err());
    session.close();
    assert!(session.import_exact_glb(&glb).is_err());
}

#[test]
fn independent_geometry_instances_keep_their_own_kernel_and_match_parry_volume() {
    let fixture = fixture();
    let sessions = [Session::new(), Session::new()];
    for (session, row) in sessions.iter().zip(fixture["independentBoxes"].as_array().unwrap()) {
        let handle = invoke(session, "box", row.clone())["handle"].as_str().unwrap().to_owned();
        assert_eq!(invoke(session, "volume", json!({ "shape": handle }))["value"].as_f64(), row["volume"].as_f64());
        let mesh = session_mesh(session, &handle, 0.05).0;
        let vertices = mesh.positions.chunks_exact(3).map(|p| parry3d::na::Point3::new(p[0], p[1], p[2])).collect::<Vec<_>>();
        let triangles = mesh.indices.chunks_exact(3).map(|v| [v[0],v[1],v[2]]).collect::<Vec<_>>();
        let oracle = parry3d::mass_properties::MassProperties::from_trimesh(1.0, &vertices, &triangles);
        assert!((oracle.mass() as f64 - row["volume"].as_f64().unwrap()).abs() < 1e-5);
    }
    sessions[0].close();
    sessions[0].close();
    assert!(sessions[0].is_closed());
    assert!(serde_json::from_str::<Value>(&sessions[0].export_solid_json(&[], "step", 0.05)).unwrap().get("error").is_some());
    assert!(serde_json::from_str::<Value>(&sessions[0].import_solid_json("obj", "", 0.05)).unwrap().get("error").is_some());
    assert!(serde_json::from_str::<Value>(&sessions[0].brep_invoke_json("box", "{\"width\":1,\"depth\":1,\"height\":1}")).unwrap().get("error").is_some());
    let row = &fixture["independentBoxes"][1];
    let handle = invoke(&sessions[1], "box", row.clone())["handle"].as_str().unwrap().to_owned();
    assert_eq!(invoke(&sessions[1], "volume", json!({ "shape": handle }))["value"].as_f64(), row["volume"].as_f64());
    sessions[1].close();
}
#[test]
fn cancelling_one_authority_preserves_another_job_for_the_same_handle() {
    let source = Session::new();
    let fixture = fixture();
    let args = &fixture["sharedHandle"];
    let handle = invoke(&source, "sphere", args.clone())["handle"].as_str().unwrap().to_owned();
    let first = source.port();
    let second = source.port();
    let tolerance = args["tolerance"].as_f64().unwrap();
    let identity = GeometryWorkIdentity { operation: 503, generation: 1 };
    let mut actor = caller(identity);
    for port in [&*first, &*second] {
        let (step, _) = actor.turn(STOCK, |cx| Ok(port.tessellate_step(identity, &handle, tolerance, cx))).unwrap().unwrap();
        assert!(matches!(step, GeometryStep::Working { .. }));
    }
    let mut cancelled = false;
    for _ in 0..10000 {
        let (step, _) = actor.retirement_turn(STOCK, |cx| Ok(first.cancel_tessellation_step(identity, &handle, tolerance, cx))).unwrap().unwrap();
        if matches!(step, RetainedCloneStep::Complete(_)) { cancelled = true; break; }
    }
    assert!(cancelled);
    let (first_step, _) = actor.turn(STOCK, |cx| Ok(first.tessellate_step(identity, &handle, tolerance, cx))).unwrap().unwrap();
    let (second_step, _) = actor.turn(STOCK, |cx| Ok(second.tessellate_step(identity, &handle, tolerance, cx))).unwrap().unwrap();
    assert!(matches!(first_step, GeometryStep::Cancelled));
    assert!(matches!(second_step, GeometryStep::Working { .. }));
    first.begin_close();
    first.begin_close();
    assert!(actor.turn(STOCK, |cx| Ok(first.tessellate_step(identity, &handle, tolerance, cx))).unwrap().is_err());
    retire_port(first);
    retire_port(second);
    actor.retire(STOCK);
    source.close();
}
#[test]
fn closing_one_authority_preserves_other_live_claim_and_refuses_foreign_disposal() {
    let boundary:Value = serde_json::from_str(include_str!("../🧫️fixtures/🧹️retirement/🔣️.json")).unwrap();
    let boundary = &boundary["portBoundary"];
    let source = Session::new();
    let handle = invoke(&source, "box", json!({ "width":2,"depth":3,"height":4 }))["handle"].as_str().unwrap().to_owned();
    let mut unused = source.port();
    assert_eq!(cold(RetainedCloneGrant {maximum_items:0,..transition_grant()}, |effect| unused.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());
    assert_eq!(cold(RetainedCloneGrant {maximum_depth:0,..transition_grant()}, |effect| unused.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());
    assert_eq!(!source.is_closed(),boundary["producerRemainsOpen"].as_bool().unwrap());
    source.cancel_close();assert_eq!(cold(transition_grant(), |effect| unused.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());source.resume_close();
    assert_eq!(cold(transition_grant(), |effect| unused.close_step(effect)).unwrap().progress(),RetainedCloneProgress {copied_items:1,..Default::default()});
    retire_port(unused);
    assert_eq!(invoke(&source, "volume", json!({ "shape":handle }))["value"].as_f64(),boundary["producerVolume"].as_f64());
    let mut first = source.port();
    let mut second = source.port();
    retain_port(&mut *first, vec![handle.clone()]);
    retain_port(&mut *second, vec![handle.clone()]);
    assert!(first.dispose(&handle).is_err());
    assert!(source.dispose_geometry(&handle).is_err());
    assert!(serde_json::from_str::<Value>(&source.brep_invoke_json("dispose", &json!({ "handle":handle }).to_string())).unwrap().get("error").is_some());
    invoke(&source, "retain", json!({ "handles":[] }));
    assert_eq!(invoke(&source, "volume", json!({ "shape":handle }))["value"].as_f64(),boundary["producerVolume"].as_f64());
    retire_port(first);
    assert_eq!(invoke(&source, "volume", json!({ "shape":handle }))["value"].as_f64(),boundary["producerVolume"].as_f64());
    retire_port(second);
    invoke(&source,"retain",json!({"handles":[]}));
    assert!(serde_json::from_str::<Value>(&source.brep_invoke_json("volume", &json!({ "shape":handle }).to_string())).unwrap().get("error").is_some());
    source.close();
    let producer = Session::new();
    invoke(&producer,"box",json!({ "width":2,"depth":3,"height":4 }));
    let orphan = producer.port();
    producer.begin_close();
    drop(producer);
    let mut orphan = GeometryPortRetirement::new(orphan);
    let mut turns = 0;
    while !orphan.terminal_is_empty() {
        let copy=orphan.next_copy_byte_demand().unwrap();let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:orphan.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:orphan.next_release_byte_demand().unwrap(),maximum_depth:orphan.next_depth_demand().unwrap()};
        assert!(cold(grant, |effect| orphan.close_step(effect)).unwrap().progress().fits(grant));
        turns += 1;
        assert!(turns <= 100000);
    }
    assert!(turns > 3);
}
struct RecordingPort { calls:std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>, sealed:std::sync::atomic::AtomicBool,terminal:bool,inline:[u8;8192] }
impl GeometryPort for RecordingPort {
    fn begin_retain(&mut self, _: Vec<String>) -> Result<(), (ValueError, Vec<String>)> { self.calls.lock().unwrap().push("retain"); Ok(()) }
    fn retain_terminal_is_empty(&self) -> bool { true }
    fn next_retain_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_retain_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_retain_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_retain_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn retain_step(&mut self, _: &mut RetainedAllocationEffect) -> Result<RetainedCloneStep, ValueError> { Ok(RetainedCloneStep::Complete(Default::default())) }
    fn retain_step_progress(&self) -> RetainedCloneProgress { Default::default() }
    fn tessellation_demands(&self, _: GeometryWorkIdentity, _: &str, _: f64, _: usize) -> Result<RetirementDemand, ValueError> { Ok(Default::default()) }
    fn tessellate_step(&self, _: GeometryWorkIdentity, _: &str, _: f64, _: &mut StepContext) -> Result<(GeometryStep, GeometryWorkProgress), GeometryWorkFailure> { Ok((GeometryStep::Cancelled, Default::default())) }
    fn cancel_tessellation_demands(&self, _: GeometryWorkIdentity, _: &str, _: f64, _: usize) -> Result<RetirementDemand, ValueError> { Ok(Default::default()) }
    fn cancel_tessellation_step(&self, _: GeometryWorkIdentity, _: &str, _: f64, _: &mut StepContext) -> Result<(RetainedCloneStep, GeometryWorkProgress), GeometryWorkFailure> { Ok((RetainedCloneStep::Complete(Default::default()), Default::default())) }
    fn dispose(&self, _: &str) -> Result<(), String> { Ok(()) }
    fn begin_cancel(&mut self) -> Result<(), ValueError> { self.calls.lock().unwrap().push("cancel"); Ok(()) }
    fn cancel_terminal_is_empty(&self) -> bool { true }
    fn next_cancel_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_cancel_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_cancel_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_cancel_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn cancel_step(&mut self, _: &mut RetainedAllocationEffect) -> Result<RetainedCloneStep, ValueError> { Ok(RetainedCloneStep::Complete(Default::default())) }
    fn cancel_step_progress(&self) -> RetainedCloneProgress { Default::default() }
    fn begin_close(&self) { if !self.sealed.swap(true,std::sync::atomic::Ordering::AcqRel) { self.calls.lock().unwrap().push("close"); } }
    fn terminal_is_empty(&self) -> bool { self.terminal }
    fn next_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError> {Ok(usize::from(!self.terminal))}
    fn next_capacity_byte_demand(&self,_copy:usize)->Result<usize,semio_framework_value::ValueError> {Ok(0)}
    fn next_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError> {Ok(0)}
    fn next_depth_demand(&self)->Result<usize,semio_framework_value::ValueError> {Ok(usize::from(!self.terminal))}
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect)->Result<semio_framework_value::retained_clone::RetainedCloneStep,semio_framework_value::ValueError> {
        use semio_framework_value::retained_clone::{RetainedCloneStep as Step,RetainedCloneProgress};
        let grant = effect.grant();
        let empty=RetainedCloneProgress::default();
        if self.terminal {return Ok(Step::Complete(empty));}
        if grant.maximum_items==0||grant.maximum_copy_bytes<1||grant.maximum_depth<1||!effect.performed(1)? {return Ok(Step::Progress(empty));}
        self.terminal=true;self.calls.lock().unwrap().push("retire");
        Ok(Step::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:1,..empty}))
    }
}
impl Drop for RecordingPort { fn drop(&mut self) { self.calls.lock().unwrap().push("drop"); assert!(self.terminal); } }
#[test]
fn a_neutral_flow_session_closes_its_explicitly_supplied_geometry_authority() {
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::with_capacity(16)));
    let mut flow = FlowEvalSession::new().with_geometry_port(Box::new(RecordingPort { calls:calls.clone(),sealed:std::sync::atomic::AtomicBool::new(false),terminal:false,inline:[0;8192] }));
    flow.cancel_preview_evaluation("window", STOCK).unwrap();
    for _ in 0..1000 {
        if flow.preview_cancellation_terminal_is_empty() { break; }
        cold(STOCK, |effect| flow.preview_cancellation_step(effect)).unwrap();
    }
    assert!(flow.preview_cancellation_terminal_is_empty());
    flow.begin_close();
    assert_eq!(&*calls.lock().unwrap(), &["cancel"]);
    assert_eq!(cold(RetainedCloneGrant { maximum_items: 0, ..STOCK }, |effect| flow.close_step(effect)).unwrap().progress(), Default::default());
    assert!(cold(RetainedCloneGrant { maximum_depth: 0, ..STOCK }, |effect| flow.close_step(effect)).is_err());
    assert_eq!(&*calls.lock().unwrap(), &["cancel"]);
    flow.retire_cold();
    assert_eq!(serde_json::to_value(&*calls.lock().unwrap()).unwrap(), fixture()["lifecycle"]);
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::with_capacity(16)));
    let mut retirement = GeometryPortRetirement::new(Box::new(RecordingPort { calls:calls.clone(),sealed:std::sync::atomic::AtomicBool::new(false),terminal:false,inline:[0;8192] }));
    let fixture:Value = serde_json::from_str(include_str!("../🧫️fixtures/🧹️retirement/🔣️.json")).unwrap();
    let boundary = &fixture["portBoundary"];
    use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
    let grant=|row:&Value|RetainedCloneGrant{maximum_items:row["items"].as_u64().unwrap() as usize,maximum_copy_bytes:row["copyBytes"].as_u64().unwrap() as usize,maximum_capacity_bytes:row["capacityBytes"].as_u64().unwrap() as usize,maximum_release_bytes:row["releaseBytes"].as_u64().unwrap() as usize,maximum_depth:row["depth"].as_u64().unwrap() as usize};
    for row in boundary["zeroGrants"].as_array().unwrap() {assert_eq!(cold(grant(row), |effect| retirement.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());}
    assert_eq!(&*calls.lock().unwrap(),&["close"]);
    assert_eq!(cold(grant(&boundary["childGrant"]), |effect| retirement.close_step(effect)).unwrap(),RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}));
    let layout=retirement.next_release_byte_demand().unwrap();
    assert!(layout>=boundary["inlineBytes"].as_u64().unwrap() as usize);
    let release=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:layout/boundary["smallGrantDivisor"].as_u64().unwrap() as usize,maximum_depth:retirement.next_depth_demand().unwrap()};
    assert_eq!(cold(release, |effect| retirement.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());
    assert_eq!(&*calls.lock().unwrap(),&["close","retire"]);
    assert!(!retirement.terminal_is_empty());
    assert_eq!(cold(RetainedCloneGrant{maximum_release_bytes:layout,..release}, |effect| retirement.close_step(effect)).unwrap(),RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:layout,..Default::default()}));
    assert!(retirement.terminal_is_empty());
    assert_eq!(&*calls.lock().unwrap(),&["close","retire","drop"]);
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::with_capacity(16)));
    let host = semio_os_flow::FlowHost::default().with_geometry_port(Box::new(RecordingPort { calls:calls.clone(),sealed:std::sync::atomic::AtomicBool::new(false),terminal:false,inline:[0;8192] }));
    let mut host = semio_os_flow::FlowHostRetirement::new(host);
    assert_eq!(cold(RetainedCloneGrant { maximum_items: 0, ..STOCK }, |effect| host.close_step(effect)).unwrap().progress(), Default::default());
    assert!(cold(RetainedCloneGrant { maximum_depth: 0, ..STOCK }, |effect| host.close_step(effect)).is_err());
    assert!(calls.lock().unwrap().is_empty());
    host.close_step_cold(STOCK).unwrap();
    assert_eq!(&*calls.lock().unwrap(), &["close"]);
    while !host.terminal_is_empty() { host.close_step_cold(STOCK).unwrap(); }
    assert!(host.terminal_is_empty());
    assert_eq!(&*calls.lock().unwrap(),&["close","retire","drop"]);
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::with_capacity(16)));
    semio_os_flow::FlowHost::default().with_geometry_port(Box::new(RecordingPort { calls:calls.clone(),sealed:std::sync::atomic::AtomicBool::new(false),terminal:false,inline:[0;8192] })).retire_cold();
    assert_eq!(&*calls.lock().unwrap(),&["close","retire","drop"]);
}

#[test]
fn bounded_family_retirement_preserves_siblings_waits_readers_and_can_pause() {
    let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/🧹️retirement/🔣️.json")).unwrap();
    assert!(std::panic::catch_unwind(||drop(Session::new())).is_err());
    let shared=Session::new();let mut capture=shared.capture();
    assert_eq!(cold(RetainedCloneGrant {maximum_items:0,..transition_grant()}, |effect| capture.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());
    assert_eq!(cold(transition_grant(), |effect| capture.close_step(effect)).unwrap().progress(),RetainedCloneProgress {copied_items:1,..Default::default()});
    let layout=capture.next_close_release_byte_demand().unwrap();assert!(layout>8);
    assert_eq!(cold(RetainedCloneGrant {maximum_release_bytes:8,..transition_grant()}, |effect| capture.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());
    assert_eq!(cold(RetainedCloneGrant {maximum_release_bytes:layout,..transition_grant()}, |effect| capture.close_step(effect)).unwrap(),RetainedCloneStep::Complete(RetainedCloneProgress {copied_items:1,..Default::default()}));
    assert!(capture.terminal_is_empty());assert_eq!(!shared.is_closed(),fixture["capture"]["rootRemainsOpen"].as_bool().unwrap());
    let claimed=invoke(&shared,"box",fixture["box"].clone())["handle"].as_str().unwrap().to_owned();
    assert_eq!(invoke(&shared,"volume",json!({"shape":claimed}))["value"].as_f64(),Some(24.0));
    let mut last=shared.capture();drop(shared);
    assert_eq!(cold(transition_grant(), |effect| last.close_step(effect)).unwrap().progress(),RetainedCloneProgress {copied_items:1,..Default::default()});
    let mut turns=0;let mut shell_releases=0;
    while !last.terminal_is_empty() {
        let grant=capture_grant(&last);
        if grant.maximum_release_bytes>8 {assert_eq!(cold(RetainedCloneGrant {maximum_release_bytes:8,..grant}, |effect| last.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());assert!(!last.terminal_is_empty());}
        let native_terminal=last.native_terminal_is_empty();let step=cold(grant, |effect| last.close_step(effect)).unwrap();assert!(step.progress().fits(grant));
        if native_terminal && step.progress().released_bytes!=0 {shell_releases+=1;}
        turns+=1;assert!(turns<1000000);
    }
    assert_eq!(shell_releases,2);assert!(turns>1);
    let terminal_source=Session::new();terminal_source.close();let terminal_peer=terminal_source.clone();let mut terminal_capture=terminal_source.capture();drop(terminal_source);
    terminal_capture.retire_cold();assert!(terminal_capture.terminal_is_empty());assert!(terminal_peer.terminal_is_empty());let mut final_peer=terminal_peer.capture();drop(terminal_peer);final_peer.retire_cold();assert!(final_peer.terminal_is_empty());
    let source=Session::new();let handle=invoke(&source,"box",fixture["box"].clone())["handle"].as_str().unwrap().to_owned();let mesh=session_mesh(&source, &handle, 0.05).0;
    let vertices=mesh.positions.chunks_exact(3).map(|p|parry3d::na::Point3::new(p[0],p[1],p[2])).collect::<Vec<_>>();let indices=mesh.indices.chunks_exact(3).map(|p|[p[0],p[1],p[2]]).collect::<Vec<_>>();assert_eq!(parry3d::mass_properties::MassProperties::from_trimesh(1.0,&vertices,&indices).mass() as f64,fixture["box"]["volume"].as_f64().unwrap());
    let identity = GeometryWorkIdentity { operation: 504, generation: 1 };
    let mut actor = caller(identity);
    let (step, _) = actor.turn(STOCK, |cx| Ok(source.tessellate_step(identity, &handle, 0.01, cx))).unwrap().unwrap();
    assert!(matches!(step, GeometryStep::Working { .. }));
    let progress = source.tessellation_progress(&handle, 0.01);
    assert_eq!(cold(RetainedCloneGrant {maximum_items:0,..transition_grant()}, |effect| source.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());assert_eq!(cold(RetainedCloneGrant {maximum_depth:0,..transition_grant()}, |effect| source.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());assert!(!source.is_closed());assert_eq!(source.tessellation_progress(&handle,0.01),progress);
    let mut sibling=source.port();
    retain_port(&mut *sibling, vec![handle.clone()]);
    let (step, _) = actor.turn(STOCK, |cx| Ok(sibling.tessellate_step(identity, &handle, 0.05, cx))).unwrap().unwrap();
    assert!(matches!(step, GeometryStep::Working { .. }));
    let (entered_tx,entered_rx)=std::sync::mpsc::channel();let (release_tx,release_rx)=std::sync::mpsc::channel();let reader=source.clone();let reader_task=std::thread::spawn(move||reader.with_kernel_read(|_|{entered_tx.send(()).unwrap();release_rx.recv().unwrap();Ok(())}).unwrap());entered_rx.recv().unwrap();
    source.begin_close();source.cancel_close();assert_eq!(cold(transition_grant(), |effect| source.close_step(effect)).unwrap().progress(),RetainedCloneProgress::default());assert!(!source.terminal_is_empty());source.resume_close();
    while !cold(session_grant(&source), |effect| source.close_step(effect)).unwrap().progress().eq(&RetainedCloneProgress::default()) {}
    assert!(!source.terminal_is_empty());retire_port(sibling);assert!(!source.terminal_is_empty());
    assert!(cold(session_grant(&source), |effect| source.close_step(effect)).is_err());release_tx.send(()).unwrap();reader_task.join().unwrap();
    let mut turns=0;while !source.terminal_is_empty() {let grant=session_grant(&source);let step=cold(grant, |effect| source.close_step(effect)).unwrap();assert!(step.progress().fits(grant));turns+=1;assert!(turns<1000000);}
    assert_eq!(cold(RetainedCloneGrant {maximum_items:0,maximum_depth:0,..transition_grant()}, |effect| source.close_step(effect)).unwrap(),RetainedCloneStep::Complete(Default::default()));
    let sealed = source.port();
    assert!(actor.turn(STOCK, |cx| Ok(sealed.tessellate_step(identity, &handle, 0.05, cx))).unwrap().is_err());
    retire_port(sealed);
    actor.retire(STOCK);
}

#[test]
fn exact_box_exchange_import_is_scoped_and_rejects_v1_or_hostile_geometry() {
    let source=include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json");
    let mut doc:Value=serde_json::from_str(source).unwrap();
    let session=Session::new();
    let result:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2",source,1e-9)).unwrap();
    let handle=result["handles"][0].as_str().unwrap().to_owned();
    assert_eq!(invoke(&session,"volume",json!({"shape":handle}))["value"].as_f64(),Some(1.0));
    doc["version"]=json!(1);
    let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2",&doc.to_string(),1e-9)).unwrap();
    assert!(bad.get("error").is_some());
    doc["version"]=json!(2); doc["curves3"][0]["direction"][0]=json!(0.25);
    let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2",&doc.to_string(),1e-9)).unwrap();
    assert!(bad.get("error").is_some());
    let cylinder=include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json");
    let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2",cylinder,1e-9)).unwrap(); assert!(bad.get("error").is_some());
    let oversized=" ".repeat(262145);
    let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2",&oversized,1e-9)).unwrap(); assert!(bad.get("error").is_some());
    assert_eq!(invoke(&session,"volume",json!({"shape":handle}))["value"].as_f64(),Some(1.0));
}

fn exact_box_test_glb(payload:&[u8],transform:bool)->Vec<u8> {
    let mut node=json!({"mesh":0});if transform {node["translation"]=json!([1,0,0]);}
    let doc=json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[node],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}],"buffers":[{"byteLength":36+payload.len()}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":payload.len()}],"extensionsUsed":["SEMIO_brep"],"extensions":{"SEMIO_brep":{"bufferView":1}}});
    let mut json=serde_json::to_vec(&doc).unwrap();while json.len()%4!=0 {json.push(b' ')}let mut bin=vec![0u8;36];bin.extend_from_slice(payload);while bin.len()%4!=0 {bin.push(0)}let len=12+8+json.len()+8+bin.len();let mut out=Vec::new();out.extend_from_slice(b"glTF");out.extend_from_slice(&2u32.to_le_bytes());out.extend_from_slice(&(len as u32).to_le_bytes());out.extend_from_slice(&(json.len() as u32).to_le_bytes());out.extend_from_slice(b"JSON");out.extend_from_slice(&json);out.extend_from_slice(&(bin.len() as u32).to_le_bytes());out.extend_from_slice(b"BIN\0");out.extend_from_slice(&bin);out
}
#[test]
fn exact_box_glb_is_explicit_and_refuses_placement_or_legacy_payload() {
    let payload=include_bytes!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json");
    let session=Session::new();let encode=|bytes:&[u8]|semio_os_flow::mesh::encode_base64(bytes);
    let good=exact_box_test_glb(payload,false);let result:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2-glb",&encode(&good),1e-9)).unwrap();let handle=result["handles"][0].as_str().unwrap().to_owned();assert_eq!(invoke(&session,"volume",json!({"shape":handle}))["value"].as_f64(),Some(1.0));
    let placed=exact_box_test_glb(payload,true);let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2-glb",&encode(&placed),1e-9)).unwrap();assert!(bad.get("error").is_some());
    let mut v:Value=serde_json::from_slice(payload).unwrap();v["version"]=json!(1);let legacy=exact_box_test_glb(v.to_string().as_bytes(),false);let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2-glb",&encode(&legacy),1e-9)).unwrap();assert!(bad.get("error").is_some());
    let bad:Value=serde_json::from_str(&session.import_solid_json("semio-brep-box-v2-glb",&"A".repeat(1_398_105),1e-9)).unwrap();assert!(bad.get("error").is_some());
    assert_eq!(invoke(&session,"volume",json!({"shape":handle}))["value"].as_f64(),Some(1.0));
}
