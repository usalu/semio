//! ♻️ Checks physical mesh retirement and reuse of a fully released tessellation source.

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_s_spatial_kernel_semio_session::{Session, map_kernel_error};

/// 🧹️ Original analytic metadata keeps its exact typed owner until independently admitted release.
#[test]
fn retired_analytic_mesh_metadata_obeys_exact_byte_grants() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🧫️fixtures/🎯️component-picking/🔣️.json")).unwrap();
    let grants = &fixture["retirement"];
    let count = grants["labels"].as_u64().unwrap() as usize;
    let label_bytes = grants["labelBytes"].as_u64().unwrap() as usize;
    let mesh = semio_framework::MeshData { component_references: semio_framework_mesh_engine::ComponentReferenceTable::from_entries(vec![(String::from("face"), vec!["x".repeat(label_bytes); count])]), ..Default::default() };
    let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97147), Generation(1), stock, || Some(1), 1000000, 65536);
    let mut owner = ControlledRetirement::new(mesh).ok().unwrap();
    let mut released = 0;
    for _ in 0..1000000 {
        if owner.terminal_is_empty() {
            break;
        }
        let demand = owner.next_demand(stock.maximum_copy_bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        if demand.release_bytes > 8 {
            caller.retirement_turn(RetainedCloneGrant { maximum_release_bytes: 8, ..grant }, |cx| close_original_effect_step(cx, demand, |effect| owner.step(stock.maximum_copy_bytes, effect))).unwrap();
            assert_eq!(caller.receipt(), Default::default());
        }
        caller.retirement_turn(grant, |cx| close_original_effect_step(cx, demand, |effect| owner.step(stock.maximum_copy_bytes, effect))).unwrap();
        let progress = caller.receipt();
        assert!(progress.fits(grant));
        released += progress.released_bytes;
    }
    assert!(owner.terminal_is_empty());
    assert!(released >= count * label_bytes);
    caller.retire(stock);
}

#[test]
fn releasing_a_tessellation_source_permits_the_same_storage_to_be_admitted_again() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️tessellation/🎟️owners.json")).unwrap();
    let scenario = &fixture["releasedSourceReuse"];
    let session = Session::new();
    let identity = semio_os_flow::geometry::GeometryWorkIdentity { operation: scenario["operation"].as_u64().unwrap(), generation: scenario["generation"].as_u64().unwrap() };
    let original = &fixture["originalCaller"];
    let read_grant = |field: &str| {
        let value = |i: usize| original[field][i].as_u64().unwrap() as usize;
        RetainedCloneGrant { maximum_items: value(0), maximum_copy_bytes: value(1), maximum_capacity_bytes: value(2), maximum_release_bytes: value(3), maximum_depth: value(4) }
    };
    let grant = read_grant("sourceGrant");
    let lifetime_fuel = original["lifetimeFuel"].as_u64().unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(identity.operation), Generation(identity.generation), read_grant("lifetimeGrant"), || Some(1), original["deadlineUs"].as_u64().unwrap(), lifetime_fuel);
    caller.renew_each_turn(original["fuel"].as_u64().unwrap(), lifetime_fuel);
    let handle =
        session.with_kernel(|kernel| kernel.box_prim_sync(fixture["source"]["width"].as_f64().unwrap(), fixture["source"]["depth"].as_f64().unwrap(), fixture["source"]["height"].as_f64().unwrap()).map_err(|error| map_kernel_error(&error))).unwrap();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    let (first, admission) = caller.turn(grant, |cx| Ok(session.tessellate_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap();
    assert!(matches!(first, semio_os_flow::geometry::GeometryStep::Working { .. }));
    assert_eq!(admission.consumed_units, 1);
    let mut closed = false;
    let mut last = None;
    for _ in 0..1000 {
        let demand = session.cancel_tessellation_demands(identity, handle.as_str(), tolerance, grant.maximum_copy_bytes).unwrap();
        let funded = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes),
            maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes),
            maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes),
            maximum_depth: grant.maximum_depth.max(demand.depth),
        };
        let (step, work) = caller.turn(funded, |cx| Ok(session.release_tessellation_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap();
        last = Some((demand, work));
        if matches!(step, RetainedCloneStep::Complete(_)) {
            closed = true;
            break;
        }
    }
    assert!(closed, "tessellation release stalled at {last:?}");
    let (next, readmission) = caller.turn(grant, |cx| Ok(session.tessellate_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap();
    assert_eq!(readmission.consumed_units, 1);
    let state = match next {
        semio_os_flow::geometry::GeometryStep::Working { .. } => "working",
        _ => "terminal",
    };
    assert_eq!(state, scenario["next"].as_str().unwrap());
    session.close();
    caller.retire(grant);
}
