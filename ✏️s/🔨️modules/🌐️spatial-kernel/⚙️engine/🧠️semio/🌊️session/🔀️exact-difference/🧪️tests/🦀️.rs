//! 🧪️ Exact difference publication and cancellation use the same neutral case.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use serde_json::{json, Value};

fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 32 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 128 << 20, maximum_depth: 4096 } }
fn cold<T>(f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> T {
    neural_engine::retirement::cold_effect(stock(), |effect| f(&mut effect.nested(stock()))).unwrap().unwrap()
}
fn invoke(session: &Session, method: &str, args: Value) -> Value {
    let value: Value = serde_json::from_str(&session.brep_invoke_json(method, &args.to_string())).unwrap();
    assert!(value.get("error").is_none(), "{method}: {value}"); value
}
fn setup(case: &Value) -> (Session, String, String) {
    let session = Session::new();
    let a = invoke(&session, "box", case["stock"].clone())["handle"].as_str().unwrap().to_owned();
    let b = invoke(&session, "box", case["tool"].clone())["handle"].as_str().unwrap().to_owned();
    (session, a, b)
}
fn retire(job: &mut ExactSolidJob, session: &Session) {
    job.begin_close();
    for _ in 0..100000 { if job.terminal_is_empty() { return; } cold(|effect| job.close_step(session, effect)); }
    panic!("exact difference retirement did not finish");
}
fn begin(session: &Session, a: &str, b: &str) -> ExactSolidJob {
    let mut slot = None;
    cold(|effect| ExactSolidJob::admit(session, a, b, &mut slot, effect));
    slot.unwrap()
}

#[test]
fn exact_difference_publishes_certified_volume_and_retires() {
    use parry3d::shape::{Cuboid, Shape};
    let case: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (session, a, b) = setup(&case);
    let mut denied = None;
    let grant = RetainedCloneGrant { maximum_items: 0, ..stock() };
    let progress = neural_engine::retirement::cold_effect(grant, |effect| ExactSolidJob::admit(&session, &a, &b, &mut denied, &mut effect.nested(grant))).unwrap().unwrap();
    assert_eq!(progress, RetainedCloneProgress::default());
    assert!(denied.is_none());
    let mut job = begin(&session, &a, &b);
    let foreign = Session::new();
    assert!(job.next_demand(&foreign, stock().maximum_copy_bytes).is_err());
    foreign.close();
    let mut handle = None;
    for _ in 0..100000 {
        match cold(|effect| job.step(&session, &mut handle, effect)) {
            ExactSolidJobStep::Working(_) => {},
            ExactSolidJobStep::Ready(_) => break,
        }
    }
    let handle = handle.expect("difference did not publish");
    retire(&mut job, &session);
    assert!(session.capture_boolean_operand(&handle).is_ok());
    let volume = invoke(&session, "volume", json!({"shape":handle}))["value"].as_f64().unwrap();
    let oracle = Cuboid::new(parry3d::na::Vector3::repeat(1.0)).mass_properties(1.0).mass()
        - Cuboid::new(parry3d::na::Vector3::repeat(0.5)).mass_properties(1.0).mass();
    assert_eq!(volume, case["volume"].as_f64().unwrap());
    assert!((volume - f64::from(oracle)).abs() < 1e-5);
    session.close();
}

#[test]
fn exact_difference_cancellation_retires_unpublished_claims() {
    let case: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for turn in case["cancelTurns"].as_array().unwrap() {
        let (session, a, b) = setup(&case);
        let mut job = begin(&session, &a, &b);
        let mut result = None;
        for _ in 0..turn.as_u64().unwrap() {
            if let ExactSolidJobStep::Ready(_) = cold(|effect| job.step(&session, &mut result, effect)) { session.dispose_geometry(result.as_deref().unwrap()).unwrap(); break; }
        }
        retire(&mut job, &session);
        assert!(session.capture_boolean_operand(&a).is_ok());
        assert!(session.capture_boolean_operand(&b).is_ok());
        session.close();
    }
}

#[test]
fn exact_difference_refuses_sibling_authority_handles() {
    let case: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (session, a, b) = setup(&case);
    let port = session.admitted_port();
    let sibling = port.authority.session().unwrap();
    assert!(sibling.capture_boolean_operand(&a).is_ok());
    let mut slot = None;
    let failure = neural_engine::retirement::cold_effect(stock(), |effect| ExactSolidJob::admit(sibling, &a, &b, &mut slot, &mut effect.nested(stock()))).unwrap();
    assert!(failure.is_err());
    assert!(slot.is_none());
    let mut retirement = semio_os_flow::geometry::GeometryPortRetirement::new(Box::new(port));
    for _ in 0..100000 { if retirement.terminal_is_empty() { break; } cold(|effect| retirement.close_step(effect)); }
    assert!(retirement.terminal_is_empty());
    session.close();
}

#[test]
fn direct_topology_import_claims_placed_separation_in_original_authority() {
    let bytes = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"));
    let session = Session::new();
    let stock = session.import_exact_topology(bytes).unwrap();
    let cutter = session.import_exact_topology(bytes).unwrap();
    assert!(!session.exact_solids_disjoint(&stock, &cutter, 4096).unwrap());
    let affine = [[1.0,0.0,0.0,3.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]];
    let mut slot = None;
    cold(|effect| ExactSolidJob::admit_placement(&session, &cutter, affine, &mut slot, effect));
    let mut job = slot.unwrap();
    let mut result = None;
    for _ in 0..100000 {
        if let ExactSolidJobStep::Ready(_) = cold(|effect| job.step(&session, &mut result, effect)) { break; }
    }
    let placed = result.expect("topology placement did not publish");
    retire(&mut job, &session);
    assert!(session.exact_solids_disjoint(&stock, &placed, 4096).unwrap());
    let port = session.admitted_port();
    let sibling = port.authority.session().unwrap();
    assert!(!sibling.exact_solids_disjoint(&stock, &placed, 4096).unwrap());
    let mut retirement = semio_os_flow::geometry::GeometryPortRetirement::new(Box::new(port));
    for _ in 0..100000 { if retirement.terminal_is_empty() { break; } cold(|effect| retirement.close_step(effect)); }
    assert!(retirement.terminal_is_empty());
    let before = session.claimed_geometry_handles();
    assert!(session.import_exact_topology(b"{}").is_err());
    assert!(session.import_exact_topology(&vec![b' '; 262_145]).is_err());
    assert_eq!(session.claimed_geometry_handles(), before);
    session.dispose_geometry(&placed).unwrap();
    assert!(!session.exact_solids_disjoint(&stock, &placed, 4096).unwrap());
    session.close();
}

#[test]
fn unverified_pack_cannot_claim_a_companion_topology_solid() {
    let topology = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"));
    let carrier = [83, 66, 82, 80, 1, 1, 1, 1, 0, 3, 0, 0, 0, 65, 1, 2, 3];
    let session = Session::new();
    assert!(session.import_exact_topology_with_source(topology, &carrier).is_err());
    assert!(session.claimed_geometry_handles().is_empty());
    let matched = semio_s_artifact_stdio_semio_brep_schema::testkit::canonical_box_carrier();
    let handle = session.import_exact_topology_with_source(topology, &matched).unwrap();
    assert_eq!(invoke(&session, "volume", json!({"shape":handle}))["value"].as_f64(), Some(1.0));
    let mut wrong_frame = matched.clone();
    wrong_frame[6] = 2;
    assert!(session.import_exact_topology_with_source(topology, &wrong_frame).is_err());
    assert_eq!(session.claimed_geometry_handles().len(), 1);
    session.close();
}

#[test]
fn matched_pack_box_is_claimed_and_supports_certified_difference() {
    use parry3d::shape::{Cuboid, Shape};
    let topology = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"));
    let carrier = semio_s_artifact_stdio_semio_brep_schema::testkit::canonical_box_carrier();
    let session = Session::new();
    let stock = session.import_exact_topology_with_source(topology, &carrier).unwrap();
    let cutter = session.import_exact_topology_with_source(topology, &carrier).unwrap();
    let mut placed_job = None;
    cold(|effect| ExactSolidJob::admit_placement(&session, &cutter, [[0.5,0.0,0.0,0.0],[0.0,0.5,0.0,0.0],[0.0,0.0,0.5,0.0]], &mut placed_job, effect));
    let mut placed_job = placed_job.unwrap();
    let mut placed = None;
    for _ in 0..100000 {
        if let ExactSolidJobStep::Ready(_) = cold(|effect| placed_job.step(&session, &mut placed, effect)) { break; }
    }
    let placed = placed.expect("paired cutter placement did not publish");
    retire(&mut placed_job, &session);
    assert!(session.claimed_geometry_handles().contains(&stock));
    assert!(session.claimed_geometry_handles().contains(&placed));
    assert!(!session.exact_solids_disjoint(&stock, &placed, 4096).unwrap());
    let mut job = begin(&session, &stock, &placed);
    let mut result = None;
    for _ in 0..100000 {
        if let ExactSolidJobStep::Ready(_) = cold(|effect| job.step(&session, &mut result, effect)) { break; }
    }
    let result = result.expect("paired box difference did not publish");
    retire(&mut job, &session);
    assert!(session.claimed_geometry_handles().contains(&result));
    let volume = invoke(&session, "volume", json!({"shape":result}))["value"].as_f64().unwrap();
    let oracle = Cuboid::new(parry3d::na::Vector3::repeat(0.5)).mass_properties(1.0).mass()
        - Cuboid::new(parry3d::na::Vector3::repeat(0.25)).mass_properties(1.0).mass();
    assert!((volume - f64::from(oracle)).abs() < 1e-6);
    assert_eq!(invoke(&session, "volume", json!({"shape":stock}))["value"].as_f64(), Some(1.0));
    session.close();
}

#[test]
fn exact_affine_placement_publishes_and_refuses_invalid_matrices() {
    let case: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (session, source, _) = setup(&case);
    let mut affine = [[0.0; 4]; 3];
    for (i, row) in affine.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() { *value = case["placement"][i][j].as_f64().unwrap(); }
    }
    for invalid in [
        [[0.0; 4]; 3],
        [[f64::NAN, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
        [[1.0, 0.5, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
    ] {
        let mut slot = None;
        let result = neural_engine::retirement::cold_effect(stock(), |effect| ExactSolidJob::admit_placement(&session, &source, invalid, &mut slot, &mut effect.nested(stock()))).unwrap();
        assert!(result.is_err() && slot.is_none());
    }
    let mut slot = None;
    cold(|effect| ExactSolidJob::admit_placement(&session, &source, affine, &mut slot, effect));
    let mut job = slot.unwrap();
    let mut result = None;
    for _ in 0..100000 {
        if let ExactSolidJobStep::Ready(_) = cold(|effect| job.step(&session, &mut result, effect)) { break; }
    }
    let result = result.expect("placement did not publish");
    retire(&mut job, &session);
    assert!(session.capture_boolean_operand(&result).is_ok());
    let center = invoke(&session, "centerOfMass", json!({"shape":result}))["value"].clone();
    let matrix = parry3d::na::Matrix4::from_row_slice(&[
        affine[0][0],affine[0][1],affine[0][2],affine[0][3],
        affine[1][0],affine[1][1],affine[1][2],affine[1][3],
        affine[2][0],affine[2][1],affine[2][2],affine[2][3],0.0,0.0,0.0,1.0,
    ]);
    let oracle = matrix * parry3d::na::Vector4::new(1.0,1.0,1.0,1.0);
    for axis in 0..3 {
        assert_eq!(center[axis].as_f64().unwrap(), case["placedCenter"][axis].as_f64().unwrap());
        assert!((center[axis].as_f64().unwrap() - oracle[axis]).abs() < 1e-10);
    }
    session.close();
}

#[test]
fn exact_separation_requires_live_claims_and_native_proof() {
    use parry3d::{na::{Isometry3, Vector3}, query::intersection_test, shape::Cuboid};
    let case: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (session, a, b) = setup(&case);
    let affine = [[1.0, 0.0, 0.0, 3.0], [0.0, 1.0, 0.0, -2.0], [0.0, 0.0, 1.0, 5.0]];
    let mut slot = None;
    cold(|effect| ExactSolidJob::admit_placement(&session, &b, affine, &mut slot, effect));
    let mut job = slot.unwrap();
    let mut placed = None;
    for _ in 0..100000 {
        if let ExactSolidJobStep::Ready(_) = cold(|effect| job.step(&session, &mut placed, effect)) { break; }
    }
    let placed = placed.expect("placement did not publish");
    retire(&mut job, &session);
    let stock = Cuboid::new(Vector3::repeat(1.0));
    let tool = Cuboid::new(Vector3::repeat(0.5));
    let stock_pose = Isometry3::translation(1.0, 1.0, 1.0);
    let tool_pose = Isometry3::translation(3.5, -1.5, 5.5);
    assert!(!intersection_test(&stock_pose, &stock, &tool_pose, &tool).unwrap());
    assert!(session.exact_solids_disjoint(&a, &placed, 4096).unwrap());
    assert!(!session.exact_solids_disjoint(&a, &b, 4096).unwrap());
    assert!(!session.exact_solids_disjoint(&a, &a, 4096).unwrap());
    assert!(!session.exact_solids_disjoint(&a, &placed, 0).unwrap());
    assert!(!session.exact_solids_disjoint(&a, "missing", 4096).unwrap());
    let port = session.admitted_port();
    let sibling = port.authority.session().unwrap();
    assert!(!sibling.exact_solids_disjoint(&a, &placed, 4096).unwrap());
    let mut retirement = semio_os_flow::geometry::GeometryPortRetirement::new(Box::new(port));
    for _ in 0..100000 { if retirement.terminal_is_empty() { break; } cold(|effect| retirement.close_step(effect)); }
    assert!(retirement.terminal_is_empty());
    session.dispose_geometry(&placed).unwrap();
    assert!(!session.exact_solids_disjoint(&a, &placed, 4096).unwrap());
    session.close();
    assert!(!session.exact_solids_disjoint(&a, &b, 4096).unwrap());
}
