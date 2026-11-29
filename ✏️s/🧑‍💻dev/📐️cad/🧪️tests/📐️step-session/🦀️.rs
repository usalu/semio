//! 📐️ Portable STEP session authority laws with independent JSON and Parry volume oracles.
use semio_s_spatial_kernel_semio_session::Session;
use parry3d::shape::Shape;
use semio_s_artifact_stdio_step::geometry::session::geometry_session;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedAllocationEffect, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneStep}};
use semio_os_flow::geometry::{GeometryPort, GeometryPortRetirement, GeometryStep, GeometryWorkIdentity};
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 32 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 128 << 20, maximum_depth: 4096 };
fn cold<T>(grant: RetainedCloneGrant, work: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> Result<T, ValueError> { neural_engine::retirement::cold_effect(grant, |effect| work(&mut effect.nested(grant)))? }
fn session_mesh(session:&Session,handle:&str,tolerance:f64) -> semio_framework::MeshData {
    let identity=GeometryWorkIdentity { operation: 501, generation: 1 };
    let mut actor=OriginalJobFixtureCaller::admit(OperationId(identity.operation),Generation(identity.generation),STOCK,||Some(1),1000000,65536);
    for _ in 0..10000 {
        let (step,_)=actor.turn(STOCK,|cx|Ok(session.tessellate_step(identity,handle,tolerance,cx))).unwrap().unwrap();
        match step {
            GeometryStep::Ready(mesh)=>{
                for _ in 0..10000 {
                    let (close,_)=actor.retirement_turn(STOCK,|cx|Ok(session.release_tessellation_step(identity,handle,tolerance,cx))).unwrap().unwrap();
                    if matches!(close,RetainedCloneStep::Complete(_)) { actor.retire(STOCK); return mesh; }
                }
                panic!("mesh source retirement did not finish");
            }
            GeometryStep::Working { .. }=>{}
            other=>panic!("unexpected geometry step: {other:?}"),
        }
    }
    panic!("mesh did not finish within the test budget");
}
fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("../🧫️fixtures/📐️step-session/🔣️.json")).unwrap() }
fn invoke(session:&Session,method:&str,args:serde_json::Value) -> serde_json::Value { serde_json::from_str(&session.brep_invoke_json(method,&args.to_string())).unwrap() }
fn shape(session:&Session) -> String { invoke(session,"box",fixture()["box"].clone())["handle"].as_str().unwrap().into() }
#[test]
fn neutral_session_does_not_publish_step_operations() {
    let session=Session::new();
    for method in ["exportStep","importStep"] { assert!(invoke(&session,method,serde_json::json!({}))["error"].as_str().unwrap().contains("unknown")); }
    session.close();
}
#[test]
fn step_round_trip_preserves_prior_handles_and_import_claims() {
    let session=geometry_session();
    let prior=shape(&session);
    let exported=invoke(&session,"exportStep",serde_json::json!({"shapes":[prior]}));
    assert!(exported["value"].as_str().unwrap().contains("MANIFOLD_SOLID_BREP"));
    let imported=invoke(&session,"importStep",serde_json::json!({"data":exported["value"]}));
    let handle=imported["handles"][0].as_str().unwrap();
    for handle in [prior.as_str(),handle] {
        let value=invoke(&session,"volume",serde_json::json!({"shape":handle}))["value"].as_f64().unwrap();
        assert!((value-fixture()["expectedVolume"].as_f64().unwrap()).abs()<1e-6);
    }
    let other=session.port();
    assert!(other.dispose(handle).unwrap_err().contains("retained-by-other-authority"));
    drop_port(other);
    session.close();
}
fn drop_port(port:Box<dyn GeometryPort>) {
    let mut owner=GeometryPortRetirement::new(port);
    for _ in 0..100000 {
        if owner.terminal_is_empty() { return; }
        cold(STOCK,|effect|owner.close_step(effect)).unwrap();
    }
    panic!("geometry port did not retire");
}
#[test]
fn step_operations_obey_retirement_and_closed_authority() {
    let session=geometry_session();
    let handle=shape(&session);
    session.begin_close();
    assert!(invoke(&session,"exportStep",serde_json::json!({"shapes":[handle]}))["error"].as_str().unwrap().contains("session-closed"));
    let idle=RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 1_048_576, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
    assert!(matches!(cold(idle,|effect|session.close_step(effect)).unwrap(),RetainedCloneStep::Progress(progress) if progress==Default::default()));
    assert!(!session.terminal_is_empty());
    session.close();
    assert!(session.terminal_is_empty());
}
#[test]
fn step_mesh_volume_agrees_with_independent_parry_oracle() {
    let session=geometry_session();
    let handle=shape(&session);
    let mesh=session_mesh(&session,&handle,0.01);
    let points=mesh.positions.chunks_exact(3).map(|p|parry3d::math::Point::new(p[0],p[1],p[2])).collect();
    let indices=mesh.indices.chunks_exact(3).map(|i|[i[0],i[1],i[2]]).collect();
    let oracle=parry3d::shape::TriMesh::new(points,indices).mass_properties(1.0).mass();
    assert!((oracle as f64-fixture()["expectedVolume"].as_f64().unwrap()).abs()<1e-5);
    session.close();
}
