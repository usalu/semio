use semio_plugin_instance_jobs::{jobs_instance_root::OriginalRenderTreeIdentity, jobs_render::work::OriginalRenderWork};
use semio_plugin_testing_laws::OriginalWorkFixture;
use semio_framework_value::retained_clone::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 }
}

#[test]
fn render_work_preserves_original_owner_until_funded_retirement() {
    let mut caller = OriginalWorkFixture::new();
    let mut identity = caller.turn(grant(), |cx| OriginalRenderTreeIdentity::capture(cx).map_err(Into::into)).unwrap();
    let mut work = OriginalRenderWork::retain(String::from("original retained render query"));
    let pointer = caller.turn(grant(), |cx| Ok(work.original(&mut identity, cx)?.unwrap().as_ptr())).unwrap();
    for axis in 0..5 {
        let mut denied = grant();
        match axis { 0 => denied.maximum_items = 0, 1 => denied.maximum_copy_bytes = 0, 2 => denied.maximum_capacity_bytes = 0, 3 => denied.maximum_release_bytes = 0, _ => denied.maximum_depth = 0 }
        let before = work.demand(4096).unwrap();
        let step = caller.turn(denied, |cx| work.close(&mut identity, cx)).unwrap();
        if before.capacity_bytes > denied.maximum_capacity_bytes || before.copy_bytes > denied.maximum_copy_bytes || before.release_bytes > denied.maximum_release_bytes || denied.maximum_items == 0 || before.depth > denied.maximum_depth {
            assert_eq!(step, None);
        }
        if let Ok(actual) = caller.turn(grant(), |cx| Ok(work.original(&mut identity, cx)?.unwrap().as_ptr())) { assert_eq!(actual, pointer); }
    }
    for _ in 0..1024 {
        if caller.turn(grant(), |cx| work.close(&mut identity, cx)).unwrap() == Some(true) {
            assert!(work.terminal_is_empty());
            caller.finish();
            return;
        }
    }
    panic!("original retained render query did not retire");
}

#[test]
fn render_work_rejects_another_original_before_borrow_or_close() {
    let mut caller = OriginalWorkFixture::new();
    let mut other = OriginalWorkFixture::new();
    let mut identity = caller.turn(grant(), |cx| OriginalRenderTreeIdentity::capture(cx).map_err(Into::into)).unwrap();
    let mut work = OriginalRenderWork::retain(vec![String::from("owned exact choice")]);
    assert!(other.turn(grant(), |cx| work.original(&mut identity, cx).map(|_| ())).is_err());
    assert!(other.turn(grant(), |cx| work.close(&mut identity, cx)).is_err());
    assert_eq!(caller.turn(grant(), |cx| Ok(work.original(&mut identity, cx)?.unwrap().len())).unwrap(), 1);
    for _ in 0..1024 {
        if caller.turn(grant(), |cx| work.close(&mut identity, cx)).unwrap() == Some(true) { caller.finish(); other.finish(); return; }
    }
    panic!("unchanged original could not close after rejected substitute");
}

#[test]
fn render_snapshot_loan_obeys_neutral_original_identity_cases() {
    let cases:serde_json::Value=serde_json::from_str(include_str!("source-loan-cases.json")).unwrap();
    for case in cases["cases"].as_array().unwrap(){
        let mut caller=OriginalWorkFixture::new();
        let mut other=OriginalWorkFixture::new();
        let mut identity=caller.turn(grant(),|cx|OriginalRenderTreeIdentity::capture(cx).map_err(Into::into)).unwrap();
        let source=std::sync::Arc::new(String::from("exact original source"));
        let substitute=std::sync::Arc::new(String::from("exact original source"));
        let mut work=OriginalRenderWork::retain(semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::clone(&source)));
        if case["cancelled"].as_bool().unwrap(){caller.cancel().cancel_now();}
        let expected=if case["source"]=="original"{source.as_ref()}else{substitute.as_ref()};
        let selected=if case["caller"]=="original"{&mut caller}else{&mut other};
        let result=selected.turn(grant(),|cx|Ok(work.snapshot_loan(&mut identity,expected,cx)?.as_ptr()));
        assert_eq!(result.is_ok(),case["admitted"].as_bool().unwrap(),"{}",case["id"]);
        if let Ok(pointer)=result{assert_eq!(pointer,source.as_ptr());}
        assert_eq!(std::sync::Arc::strong_count(&source),2);
        for _ in 0..1024{if caller.turn(grant(),|cx|cx.with_original_retirement(|cx|work.close(&mut identity,cx))).unwrap()==Some(true){break;}}
        assert!(work.terminal_is_empty());
        assert!(caller.turn(grant(),|cx|work.snapshot_loan(&mut identity,source.as_ref(),cx).map(|_|())).is_err());
        assert_eq!(std::sync::Arc::strong_count(&source),1);
        caller.finish();other.finish();
    }
}

#[test]
fn superseded_render_retires_original_before_latest_snapshot() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("superseded-cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut caller = OriginalWorkFixture::new();
        let mut foreign = OriginalWorkFixture::new();
        let mut identity = caller.turn(grant(), |cx| OriginalRenderTreeIdentity::capture(cx).map_err(Into::into)).unwrap();
        let versions: Vec<_> = case["versions"].as_array().unwrap().iter().map(|value| std::sync::Arc::new(value.as_str().unwrap().to_string())).collect();
        let old = &versions[0];
        let latest = versions.last().unwrap();
        let mut work = OriginalRenderWork::retain(String::from("partially completed original work"));
        let mut source = OriginalRenderWork::retain(semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::clone(old)));
        assert!(caller.turn(grant(), |cx| source.snapshot_loan(&mut identity, old.as_ref(), cx).map(|_| ())).is_ok());
        assert!(caller.turn(grant(), |cx| source.snapshot_loan(&mut identity, latest.as_ref(), cx).map(|_| ())).is_err());
        assert!(foreign.turn(grant(), |cx| work.begin_close(&mut identity, cx)).is_err());
        assert!(!work.is_closing());
        caller.turn(grant(), |cx| { work.begin_close(&mut identity, cx)?; source.begin_close(&mut identity, cx) }).unwrap();
        assert!(work.is_closing() && source.is_closing());
        assert!(caller.turn(grant(), |cx| work.original(&mut identity, cx).map(|_| ())).is_err());
        assert!(work.query_demand(|_| Ok(Default::default())).is_err());
        assert!(caller.turn(grant(), |cx| source.snapshot_loan(&mut identity, latest.as_ref(), cx).map(|_| ())).is_err());
        for axis in 0..case["deniedCuts"].as_u64().unwrap() {
            let mut denied = grant();
            match axis { 0 => denied.maximum_items = 0, 1 => denied.maximum_copy_bytes = 0, 2 => denied.maximum_capacity_bytes = 0, 3 => denied.maximum_release_bytes = 0, _ => denied.maximum_depth = 0 }
            let demand = work.demand(4096).unwrap();
            if denied.maximum_items == 0 || demand.copy_bytes > denied.maximum_copy_bytes || demand.capacity_bytes > denied.maximum_capacity_bytes || demand.release_bytes > denied.maximum_release_bytes || demand.depth > denied.maximum_depth {
                assert_eq!(caller.turn(denied, |cx| work.close(&mut identity, cx)).unwrap(), None);
                assert!(!work.terminal_is_empty());
            }
        }
        for _ in 0..1024 { if caller.turn(grant(), |cx| work.close(&mut identity, cx)).unwrap() == Some(true) { break; } }
        assert!(work.terminal_is_empty());
        assert_eq!(std::sync::Arc::strong_count(old), 2);
        for _ in 0..1024 { if caller.turn(grant(), |cx| source.close(&mut identity, cx)).unwrap() == Some(true) { break; } }
        assert!(source.terminal_is_empty());
        assert_eq!(std::sync::Arc::strong_count(old), 1);
        let mut next_identity = caller.turn(grant(), |cx| OriginalRenderTreeIdentity::capture(cx).map_err(Into::into)).unwrap();
        let mut next = OriginalRenderWork::retain(semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::clone(latest)));
        assert!(caller.turn(grant(), |cx| next.snapshot_loan(&mut next_identity, latest.as_ref(), cx).map(|_| ())).is_ok());
        assert_eq!(latest.as_str(), case["expected"].as_str().unwrap());
        assert_eq!(versions.len() - 1, case["expectedIndex"].as_u64().unwrap() as usize);
        for _ in 0..1024 { if caller.turn(grant(), |cx| next.close(&mut next_identity, cx)).unwrap() == Some(true) { break; } }
        assert!(next.terminal_is_empty());
        caller.finish(); foreign.finish();
    }
}
