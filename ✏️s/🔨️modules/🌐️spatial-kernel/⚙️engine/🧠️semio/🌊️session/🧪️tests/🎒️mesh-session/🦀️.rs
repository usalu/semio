//! 🎒️ Concrete Semio tessellation cost and cache laws.
use semio_os_flow::mesh::*;
use semio_framework_3d_brep_engine::SolidPrimitive;
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_os_flow::geometry::{GeometryStep, GeometryWorkIdentity};
use semio_s_spatial_kernel_semio_session::Session;

#[path = "../🧰️support/🦀️.rs"]
mod support;
use support::{STOCK, caller, cold, session_mesh};

#[test]
fn original_session_cold_validation_remains_inside_each_granted_turn() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧊️validation/🔣️.json")).unwrap();
    let session = Session::new();
    let dimensions = ["width", "depth", "height"].map(|axis| fixture["box"][axis].as_f64().unwrap());
    let points = std::array::from_fn::<_, 8, _>(|i| [
        dimensions[0] * f64::from((i & 1) as u8),
        dimensions[1] * f64::from(((i >> 1) & 1) as u8),
        dimensions[2] * f64::from(((i >> 2) & 1) as u8),
    ]);
    let shape = session.with_kernel(|kernel| kernel.convex_hull_sync(&points).map_err(|error| semio_s_spatial_kernel_semio_session::map_kernel_error(&error))).unwrap();
    let handle = shape.as_str();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    let identity = GeometryWorkIdentity { operation: 502, generation: 1 };
    let mut actor = caller(identity);
    let mut advance = |units| actor.turn(STOCK, |cx| {
        let mut result = None;
        cx.with_original_work_loan(units, cx.deadline_us(), |cx| {
            result = Some(session.tessellate_step(identity, handle, tolerance, cx));
            Ok(())
        })?;
        Ok(result.unwrap())
    }).unwrap().unwrap();
    let (probe, work) = advance(fixture["probeUnits"].as_u64().unwrap());
    assert!(matches!(probe, GeometryStep::Working { .. }));
    assert_eq!(work.consumed_units, 0);
    let turn_units = fixture["turnUnits"].as_u64().unwrap();
    let initial_turns = fixture["initialTurns"].as_u64().unwrap();
    let phase = fixture["phase"].as_str().unwrap();
    let mut observed = 0;
    let mut previous = None;
    for _ in 0..10000 {
        let (step, work) = advance(turn_units);
        assert!(work.consumed_units <= turn_units as usize);
        let GeometryStep::Working { units_done, units_total, phase: found } = step else { panic!("cold tessellation escaped its funded turn"); };
        if found != phase { continue; }
        assert!(units_done <= units_total);
        if let Some(done) = previous { assert!(units_done >= done && units_done <= done + turn_units as usize); }
        previous = Some(units_done);
        observed += 1;
        if observed == initial_turns { break; }
    }
    assert_eq!(observed, initial_turns);
    let mut cancelled = false;
    for _ in 0..10000 {
        let (step, _) = actor.retirement_turn(STOCK, |cx| Ok(session.cancel_tessellation_step(identity, handle, tolerance, cx))).unwrap().unwrap();
        if matches!(step, RetainedCloneStep::Complete(_)) { cancelled = true; break; }
    }
    assert!(cancelled);
    assert!(session.tessellation_progress(handle, tolerance).is_none());
    actor.retire(STOCK);
    let (mesh, _) = session_mesh(&session, handle, tolerance);
    let point = |id: u32| { let i = id as usize * 3; [mesh.positions[i] as f64, mesh.positions[i + 1] as f64, mesh.positions[i + 2] as f64] };
    let mut area = 0.0;
    let mut volume = 0.0;
    for ids in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [point(ids[0]), point(ids[1]), point(ids[2])];
        let u = std::array::from_fn::<_, 3, _>(|i| b[i] - a[i]);
        let v = std::array::from_fn::<_, 3, _>(|i| c[i] - a[i]);
        let cross = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
        area += cross.iter().map(|value| value*value).sum::<f64>().sqrt()/2.0;
        volume += (a[0]*(b[1]*c[2]-b[2]*c[1]) + a[1]*(b[2]*c[0]-b[0]*c[2]) + a[2]*(b[0]*c[1]-b[1]*c[0]))/6.0;
    }
    let triangles = mesh.indices.len()/3;
    session.evict_mesh_cache_for_handle(handle);
    session.close();
    assert_eq!(triangles, fixture["expected"]["triangles"].as_u64().unwrap() as usize);
    assert!((area - fixture["expected"]["area"].as_f64().unwrap()).abs() < 1e-8);
    assert!((volume - fixture["expected"]["volume"].as_f64().unwrap()).abs() < 1e-8);
}
// #region 📏️RealMeshCost
/// ⚖️ LAW: on a REAL tessellated solid (not a toy triangle) the binary body is at least twice as
/// small as the JSON number-array string. Prints the measured bytes per LOD under `--nocapture` —
/// where this ticket's transport numbers come from.
#[test]
fn a_real_tessellated_sphere_halves_the_wire_at_every_lod() {
    let session = Session::new();
    let mut sphere = session.plan_solid_primitive(SolidPrimitive::sphere(1.0)).unwrap();
    for _ in 0..4096 {
        if sphere.topology_ready() { break; }
        cold(STOCK, |effect| session.step_solid_primitive_topology(&mut sphere, effect)).unwrap();
    }
    assert!(sphere.topology_ready());
    let handle = sphere.handle().to_owned();
    let (mut live_key, mut claim_key, mut claim_staged) = (handle.clone(), handle.clone(), false);
    let mut published = false;
    for _ in 0..64 {
        if cold(STOCK, |effect| session.step_solid_primitive(&mut sphere, &mut live_key, &mut claim_key, &mut claim_staged, effect)).unwrap().0 {
            published = true;
            break;
        }
    }
    assert!(published);
    let mut payloads = Vec::new();
    for (lod, tolerance) in [("coarse", 0.15_f64), ("default", 0.05), ("fine", 0.02)] {
        let (mesh, steps) = session_mesh(&session, &handle, tolerance);
        let json_bytes = semio_framework_pack_json::to_json_string(&mesh).len();
        let body = encode_mesh_pack(&mesh).expect("encode");
        let base64 = encode_base64(&body);
        let chunks = chunk_mesh_base64(&base64);
        eprintln!(
            "sphere/{lod} (deflection {tolerance}): {} triangles, {steps} budgeted round trips, json={json_bytes} B, pack={} B, base64={} B, chunks={}",
            mesh.indices.len() / 3,
            body.len(),
            base64.len(),
            chunks.len()
        );
        payloads.push((lod, body.len(), json_bytes));
        assert_eq!(decode_mesh_pack(&body).expect("decode"), mesh, "a real mesh must round-trip too");
    }
    session.close();
    assert!(payloads.iter().all(|&(_, binary, json)| binary * 2 <= json), "pack body must at least halve JSON for every LOD: {payloads:?}");
}
// #endregion 📏️RealMeshCost
