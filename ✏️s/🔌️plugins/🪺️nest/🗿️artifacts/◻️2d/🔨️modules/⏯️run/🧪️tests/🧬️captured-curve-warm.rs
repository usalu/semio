//! 🧪️ A paid typed capture seeds the same incremental warm solver and preserves its owners.
use super::*;
use crate::inferences::linear::{LinearSolve, LinearSolvePreparation};
use crate::schema::snapshot::{Nest2dLinearElement, Nest2dLinearSnapshot};
use semio_framework_tool_run::ToolRunId;
use semio_framework_value::RetainedCloneGrant;

fn paid<T>(grant: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T {
    semio_framework_job::OriginalRetirementPump::new().turn(1 << 20, u64::MAX, || Some(0), grant).unwrap().with_effect(f).unwrap().unwrap().0
}
fn close<T: semio_framework_value::retirement::RetireOwned>(owner: T, grant: RetainedCloneGrant) {
    let mut original = Some(owner);
    let (cursor, _) = paid(grant, |effect| semio_framework_value::admit_owned_retirement(&mut original, effect)).result.unwrap().unwrap();
    let mut cursor = Some(cursor);
    for _ in 0..100_000 { if cursor.is_none() { return; } if let semio_framework_value::RetainedWorkPoll::Complete(turn) = paid(grant, |effect| semio_framework_value::close_factory_ticket(&mut cursor, grant.maximum_copy_bytes, effect)) { turn.result.unwrap(); } }
    panic!("source did not retire")
}
#[test]
fn typed_capture_is_fenced_and_warm_preparation_preserves_rows() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/captured-curve-warm.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let mut plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0., 0.], [law["oldLength"].as_f64().unwrap(), 0.]], elements: law["sizes"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Nest2dLinearElement { part_id: "beam".into(), copy: copy as u32, start: [0., 0.], end: [size.as_f64().unwrap(), 0.], pinned_distance: None }).collect(), gap: 0. };
    let mut previous = LinearSolve::new(&plan).unwrap(); while !previous.advance(1) {}
    let expected: Vec<f64> = law["warmDistances"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(previous.result().placements.iter().map(|p| p.distance).collect::<Vec<_>>(), expected);
    plan.curve[1][0] = law["newLength"].as_f64().unwrap();
    let mut snapshot = Nest2dSnapshot::default(); snapshot.rules.linear = Some(plan);
    let snapshot = Arc::new(snapshot);
    let revision = [law["revisionByte"].as_u64().unwrap() as u8; 32];
    let mut identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: law["run"].as_u64().unwrap() }, revision); identity.generation = law["generation"].as_u64().unwrap() as u32;
    let mut stale = Some(CapturedCurveSeed { identity, publication: 0, result: previous.result().clone() });
    let stale_revision = [law["staleRevisionByte"].as_u64().unwrap() as u8; 32];
    assert!(paid(grant, |effect| CapturedCurveFillSource::admit(&snapshot, identity, stale_revision, &mut stale, effect)).result.is_err());
    assert!(stale.is_some()); close(stale.take().unwrap(), grant);
    let mut wrong = identity; wrong.id.run += 1;
    let mut stale = Some(CapturedCurveSeed { identity, publication: 0, result: previous.result().clone() });
    assert!(paid(grant, |effect| CapturedCurveFillSource::admit(&snapshot, wrong, revision, &mut stale, effect)).result.is_err());
    assert!(stale.is_some()); close(stale.take().unwrap(), grant);
    let empty = Arc::new(Nest2dSnapshot::default());
    let mut stale = Some(CapturedCurveSeed { identity, publication: 0, result: previous.result().clone() });
    assert!(paid(grant, |effect| CapturedCurveFillSource::admit(&empty, identity, revision, &mut stale, effect)).result.is_err());
    assert!(stale.is_some()); close(stale.take().unwrap(), grant);
    let close_laws: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/curve-source-close.json")).unwrap();
    for case in close_laws.as_array().unwrap() {
        let mut original_snapshot = Some(Arc::new((*snapshot).clone()));
        let mut source_seed = Some(CapturedCurveSeed { identity, publication: 0, result: previous.result().clone() });
        let source = paid(grant, |effect| CapturedCurveFillSource::admit(original_snapshot.as_ref().unwrap(), identity, revision, &mut source_seed, effect)).result.unwrap().unwrap().0;
        assert!(source_seed.is_none());
        if case["lastLease"].as_bool().unwrap() { drop(original_snapshot.take()); }
        assert_eq!(Arc::strong_count(source.snapshot.0.as_ref().unwrap()), case["strongBeforeClose"].as_u64().unwrap() as usize);
        close(source, grant);
        drop(original_snapshot);
    }
    let mut cancelled = Some(CapturedCurveSeed { identity, publication: 0, result: previous.result().clone() });
    let source = paid(grant, |effect| CapturedCurveFillSource::admit(&snapshot, identity, revision, &mut cancelled, effect)).result.unwrap().unwrap().0;
    let mut prep = source.into_preparation();
    assert!(prep.advance(1).unwrap().is_none());
    let mut prep = match prep.into_retired_source() { Err(prep) => prep, Ok(_) => panic!("cancelled preparation released its source early") };
    while !prep.retire(1) {}
    let source = match prep.into_retired_source() { Ok(source) => source, Err(_) => panic!("cancelled preparation still owns rows") };
    let (lease, seed) = source.into_parts(); assert_eq!(seed.identity, identity);
    close(seed, grant); close(lease, grant);
    for credit in law["credits"].as_array().unwrap() {
        let mut seed = Some(CapturedCurveSeed { identity, publication: 0, result: previous.result().clone() });
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert!(paid(denied, |effect| CapturedCurveFillSource::admit(&snapshot, identity, revision, &mut seed, effect)).result.unwrap().is_none());
        assert!(seed.is_some());
        let source = paid(grant, |effect| CapturedCurveFillSource::admit(&snapshot, identity, revision, &mut seed, effect)).result.unwrap().unwrap().0;
        assert!(seed.is_none()); assert!(source.matches_parent(identity, revision));
        let prep = LinearSolvePreparation::new(source);
        let mut prep = match prep.into_retired_source() { Err(prep) => prep, Ok(_) => panic!("active preparation released its source") };
        assert!(prep.advance(0).unwrap().is_none());
        let mut solve = loop { if let Some(solve) = prep.advance(credit.as_u64().unwrap() as usize).unwrap() { break solve; } };
        assert_eq!(solve.display_result().placements.iter().map(|p| p.distance).collect::<Vec<_>>(), expected);
        while !solve.advance(1) {}
        let filled: Vec<f64> = law["filledDistances"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(solve.result().placements.iter().map(|p| p.distance).collect::<Vec<_>>(), filled);
        while !prep.retire(1) {}
        let source = match prep.into_retired_source() { Ok(source) => source, Err(_) => panic!("preparation still owns rows") };
        let (lease, seed) = source.into_parts(); assert_eq!(seed.identity, identity); assert_eq!(lease.get().unwrap().rules.linear.as_ref().unwrap().curve[1][0], 20.);
        close(seed, grant); close(lease, grant);
    }
}
