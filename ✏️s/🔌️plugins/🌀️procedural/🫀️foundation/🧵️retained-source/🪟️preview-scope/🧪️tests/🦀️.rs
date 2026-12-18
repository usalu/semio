//! 🧪️ Original scope turns preserve the language-neutral addressed bodies.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

#[test]
fn paid_scope_matches_fixture_and_closes_at_each_cut() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected_windows = fixture["windowBodies"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
    let expected_panels = fixture["panelBodies"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
    let mut cuts: Vec<Option<usize>> = fixture["cancellationCuts"].as_array().unwrap().iter().map(|value| Some(value.as_u64().unwrap() as usize)).collect();
    cuts.push(None);
    for cut in cuts {
        let stock = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 10_000_000, maximum_capacity_bytes: 10_000_000, maximum_release_bytes: 10_000_000, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(81), Generation(1), stock, || Some(1000), 1500, 100_000);
        let mut scope = PreviewScopeCopy::new();
        scope.configure([Some("preview"), Some("canvas")], [Some("inspector"), None]);
        let mut turns = 0; let mut result = None;
        while result.is_none() && cut.is_none_or(|limit| turns < limit) {
            let demand = scope.demands(4).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
            assert!(caller.turn(denied, |cx| scope.step(cx)).unwrap().is_none());
            result = caller.turn(grant, |cx| scope.step(cx)).unwrap();
            turns += 1; assert!(turns < 1000);
        }
        if cut.is_none() {
            let semio_framework::kernel::UiDirtyScope::Partial { window_bodies, panel_bodies, utilities, tools, engagements, measures, labels } = result.unwrap() else { panic!("expected the partial addressed scope") };
            assert_eq!(window_bodies.iter().map(String::as_str).collect::<Vec<_>>(), expected_windows);
            assert_eq!(panel_bodies.iter().map(String::as_str).collect::<Vec<_>>(), expected_panels);
            assert!(!utilities && !tools && !engagements && !measures && !labels);
        } else { assert!(result.is_none()); }
        scope.begin_close();
        for _ in 0..1000 {
            if scope.terminal_is_empty() { break; }
            let demand = scope.close_demands(256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(256), maximum_capacity_bytes: demand.capacity_bytes.max(4096), maximum_release_bytes: demand.release_bytes.max(4096), maximum_depth: demand.depth.max(16) };
            caller.retirement_turn(grant, |cx| scope.close_step(cx)).unwrap();
        }
        assert!(scope.terminal_is_empty());
        caller.retire(stock);
    }
}
