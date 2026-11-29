//! 🧰️ Native integration helpers for explicit geometry authority and funded retirement.

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedAllocationEffect, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneStep}};
use semio_os_flow::geometry::{GeometryPort, GeometryPortRetirement, GeometryStep, GeometryWorkIdentity};
use semio_s_spatial_kernel_semio_session::Session;

pub(super) const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 65536, maximum_copy_bytes: 32 << 20,
    maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 128 << 20, maximum_depth: 4096,
};

pub(super) fn caller(identity: GeometryWorkIdentity) -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(identity.operation), Generation(identity.generation), STOCK, || Some(1), 1000000, 65536)
}

pub(super) fn cold<T>(grant: RetainedCloneGrant, work: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> Result<T, ValueError> {
    neural_engine::retirement::cold_effect(grant, |effect| work(&mut effect.nested(grant)))?
}

pub(super) fn session_mesh(session: &Session, handle: &str, tolerance: f64) -> (semio_framework::MeshData, usize) {
    let identity = GeometryWorkIdentity { operation: 501, generation: 1 };
    let mut actor = caller(identity);
    for turn in 1..10000 {
        let (step, _) = actor.turn(STOCK, |cx| Ok(session.tessellate_step(identity, handle, tolerance, cx))).unwrap().unwrap();
        match step {
            GeometryStep::Ready(mesh) => {
                for _ in 0..10000 {
                    let (close, _) = actor.retirement_turn(STOCK, |cx| Ok(session.release_tessellation_step(identity, handle, tolerance, cx))).unwrap().unwrap();
                    if matches!(close, RetainedCloneStep::Complete(_)) {
                        actor.retire(STOCK);
                        return (mesh, turn);
                    }
                }
                panic!("mesh source retirement did not finish");
            }
            GeometryStep::Working { .. } => {}
            other => panic!("unexpected geometry step: {other:?}"),
        }
    }
    panic!("mesh did not finish within the test budget");
}

pub(super) fn retire_port(port: Box<dyn GeometryPort>) {
    let mut owner = GeometryPortRetirement::new(port);
    for _ in 0..100000 {
        if owner.terminal_is_empty() { return; }
        cold(STOCK, |effect| owner.close_step(effect)).unwrap();
    }
    panic!("geometry port did not retire");
}

pub(super) fn retain_port(port: &mut dyn GeometryPort, handles: Vec<String>) {
    port.begin_retain(handles).unwrap();
    for _ in 0..100000 {
        if port.retain_terminal_is_empty() { return; }
        cold(STOCK, |effect| port.retain_step(effect)).unwrap();
    }
    panic!("geometry port did not settle retained claims");
}
