//! ⛽️ Stepping laws over the language-neutral fixture: a turn never spends more than its budget, the result equals the synchronous
//! operation at every budget, and dropping at the first, middle or last turn releases the source without a result.

use super::{decimate, decimate_stepped, join, join_stepped, subdivide, subdivide_stepped, DecimateParams, MeshSelection, Placement, SubdivideParams};
use super::{Stepped, FUEL_CHUNK};
use semio_framework_3d_mesh_document::HalfedgeMesh;
use std::sync::Arc;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("stepping fixture")
}

fn number(value: &serde_json::Value) -> usize {
    usize::try_from(value.as_u64().expect("fixture count")).expect("fixture count fits")
}

fn source() -> Arc<HalfedgeMesh> {
    let fixture = fixture();
    let positions: Vec<[f32; 3]> = serde_json::from_value(fixture["cube"]["positions"].clone()).expect("positions");
    let faces: Vec<Vec<u32>> = serde_json::from_value(fixture["cube"]["faces"].clone()).expect("faces");
    let cube = HalfedgeMesh::from_faces(&positions, &faces).expect("cube");
    let levels = u32::try_from(number(&fixture["cube"]["levels"])).expect("levels");
    let mesh = subdivide(&cube, &MeshSelection::All, &SubdivideParams { levels, smooth: false }).expect("source").mesh;
    assert_eq!(mesh.face_count(), number(&fixture["cube"]["expectedFaces"]));
    Arc::new(mesh)
}

/// 🪜️ Runs `job` in turns of `budget`, asserting the budget law, and returns its result with the number of turns.
fn drive<T: 'static>(mut job: Stepped<T>, budget: u64) -> (T, u64, u64) {
    let mut turns = 0;
    loop {
        let before = job.spent();
        let done = job.step(budget);
        assert!(job.spent() - before <= budget, "a turn spent more than its budget");
        turns += 1;
        if done {
            return (job.take().expect("result"), turns, job.spent());
        }
        assert!(job.spent() > before, "a turn with budget must make progress");
    }
}

fn law<T: 'static>(start: impl Fn() -> Stepped<T>, source: &Arc<HalfedgeMesh>, faces: usize, same: impl Fn(&T)) {
    let fixture = fixture();
    let mut units = None;
    for budget in fixture["budgets"].as_array().expect("budgets").iter().map(|budget| budget.as_u64().expect("budget")) {
        let (result, _, spent) = drive(start(), budget);
        same(&result);
        assert_eq!(*units.get_or_insert(spent), spent, "the work does not depend on how it is split");
    }
    let units = units.expect("at least one budget");
    assert!(units >= (faces / FUEL_CHUNK) as u64, "the work is chunked by elements");
    assert!(units >= 3, "a cancel can fall on a first, middle and last turn");
    for turns in [1, units / 2, units - 1] {
        let mut job = start();
        for _ in 0..turns {
            assert!(!job.step(1), "no result before the last unit");
        }
        assert!(job.take().is_none());
        drop(job);
        assert_eq!(Arc::strong_count(source), 1, "cancel releases the source");
    }
}

#[test]
fn stepped_subdivide_equals_the_synchronous_operation() {
    let source = source();
    let params = SubdivideParams { levels: 1, smooth: true };
    let expected = subdivide(&source, &MeshSelection::All, &params).expect("subdivide").mesh;
    assert_eq!(expected.face_count(), number(&fixture()["operations"]["subdivide"]["expectedFaces"]));
    law(|| subdivide_stepped(source.clone(), MeshSelection::All, params), &source, source.face_count(), |result| {
        assert_eq!(result.as_ref().expect("subdivide").mesh.positions(), expected.positions());
        assert_eq!(result.as_ref().expect("subdivide").mesh.polygons(), expected.polygons());
    });
}

#[test]
fn stepped_decimate_equals_the_synchronous_operation() {
    let source = source();
    let params = DecimateParams { ratio: 0.5 };
    let expected = decimate(&source, &MeshSelection::All, &params).expect("decimate").mesh;
    assert!(expected.face_count() <= number(&fixture()["operations"]["decimate"]["maximumFaces"]));
    law(|| decimate_stepped(source.clone(), MeshSelection::All, params), &source, source.face_count(), |result| {
        assert_eq!(result.as_ref().expect("decimate").mesh.positions(), expected.positions());
        assert_eq!(result.as_ref().expect("decimate").mesh.polygons(), expected.polygons());
    });
}

#[test]
fn stepped_join_equals_the_synchronous_operation() {
    let source = source();
    let offset: [f32; 3] = serde_json::from_value(fixture()["operations"]["join"]["offset"].clone()).expect("offset");
    let moved = Placement { position: offset, ..Placement::default() };
    let expected = join(&[(&source, Placement::default()), (&source, moved)], &Placement::default()).expect("join");
    assert_eq!(expected.face_count(), number(&fixture()["operations"]["join"]["expectedFaces"]));
    law(|| join_stepped(vec![(source.clone(), Placement::default()), (source.clone(), moved)], Placement::default()), &source, 2 * source.face_count(), |result| {
        assert_eq!(result.as_ref().expect("join").positions(), expected.positions());
        assert_eq!(result.as_ref().expect("join").polygons(), expected.polygons());
    });
}
