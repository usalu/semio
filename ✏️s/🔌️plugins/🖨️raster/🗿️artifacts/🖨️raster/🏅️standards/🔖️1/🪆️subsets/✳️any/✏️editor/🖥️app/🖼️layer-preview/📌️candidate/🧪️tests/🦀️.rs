//! 🧪️ The visible-row request keeps its original owner through refusal and close.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn candidate_requires_exact_source_and_funded_retirement() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut short = grant;
    short.maximum_copy_bytes = 0;
    let mut owner = RasterInstanceOwner::default();
    let candidate = VisibleCandidate { snapshot: 7, row: 11, generation: 4, revision: [5; 32], incarnation: 6 };
    assert!(!caller.turn(short, |cx| owner.offer(candidate, cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.offer(candidate, cx)).unwrap());
    assert!(caller.turn(short, |cx| owner.peek(cx)).unwrap().is_none());
    assert_eq!(caller.turn(grant, |cx| owner.peek(cx)).unwrap(), Some(candidate));
    let other = VisibleCandidate { row: 12, ..candidate };
    assert!(!caller.turn(short, |cx| owner.offer(other, cx)).unwrap());
    assert_eq!(caller.turn(grant, |cx| owner.peek(cx)).unwrap(), Some(candidate));
    assert!(caller.turn(grant, |cx| owner.offer(other, cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.take(candidate, cx)).unwrap().is_none());
    assert_eq!(caller.turn(grant, |cx| owner.peek(cx)).unwrap(), Some(other));
    assert!(caller.turn(grant, |cx| owner.offer(candidate, cx)).unwrap());
    let stale = VisibleCandidate { incarnation: 7, ..candidate };
    assert!(caller.turn(grant, |cx| owner.take(stale, cx)).unwrap().is_none());
    assert!(caller.turn(short, |cx| owner.take(candidate, cx)).unwrap().is_none());
    assert_eq!(caller.turn(grant, |cx| owner.take(candidate, cx)).unwrap(), Some(candidate));
    assert!(caller.turn(grant, |cx| owner.offer(candidate, cx)).unwrap());
    assert!(!caller.turn(short, |cx| owner.discard(candidate, cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.discard(candidate, cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.offer(candidate, cx)).unwrap());
    caller.turn(short, |cx| { assert!(matches!(owner.close_step(cx, short).unwrap(), PluginLifecycleStep::AwaitingInput { .. })); Ok(()) }).unwrap();
    assert!(!owner.terminal_is_empty());
    caller.turn(grant, |cx| { assert!(matches!(owner.close_step(cx, grant).unwrap(), PluginLifecycleStep::Complete(_))); Ok(()) }).unwrap();
    assert!(owner.terminal_is_empty());
    assert!(!caller.turn(grant, |cx| owner.offer(candidate, cx)).unwrap());
}

#[test]
fn cache_allocation_and_owner_close_keep_their_original_grants() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let short = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
    let mut owner = RasterInstanceOwner::default();
    assert!(!caller.turn(short, |cx| owner.admit_cache(cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.admit_cache(cx)).unwrap());
    assert!(owner.cache_mut().is_some());
    caller.turn(grant, |cx| { assert!(matches!(owner.close_step(cx, grant).unwrap(), PluginLifecycleStep::Progress(_))); Ok(()) }).unwrap();
    let no_release = RetainedCloneGrant { maximum_release_bytes: 0, ..grant };
    caller.turn(no_release, |cx| { assert!(matches!(owner.close_step(cx, no_release).unwrap(), PluginLifecycleStep::AwaitingInput { .. })); Ok(()) }).unwrap();
    assert!(!owner.terminal_is_empty());
    caller.turn(grant, |cx| { assert!(matches!(owner.close_step(cx, grant).unwrap(), PluginLifecycleStep::Complete(_))); Ok(()) }).unwrap();
    assert!(owner.terminal_is_empty());
}

#[test]
fn refresh_debt_is_scoped_and_acknowledged_once() {
    let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock();
    let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let mut owner = RasterInstanceOwner::default();
    assert!(!caller.turn(short, |cx| owner.request_refresh(17, cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.request_refresh(17, cx)).unwrap());
    assert!(owner.refresh_pending(17)); assert!(!owner.refresh_pending(18));
    assert!(!owner.take_refresh(18)); assert!(owner.take_refresh(17)); assert!(!owner.take_refresh(17));
    caller.turn(grant, |cx| { owner.close_step(cx, grant).unwrap(); Ok(()) }).unwrap();
    assert!(owner.terminal_is_empty()); caller.finish();
}
