//! 🧪️ Mounted raster ownership through its public crate boundary.
use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, SharedUtf8, effect_fixture::{settled, with_effect}};
use semio_ui_wgpu_raster_index::{JsonReadLimits, MountedRasterRoster, SharedRasterUri};

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }
fn run<T>(grant: RetainedCloneGrant, body: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T { with_effect(grant, 1_000_000, &mut None, body) }
fn limits() -> JsonReadLimits { JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 } }

#[test]
fn exact_source_survives_birth_parse_and_paid_close() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️mounted-roster.json")).unwrap();
    let source = SharedUtf8::from(fixture["wire"].as_str().unwrap());
    let replacement = SharedUtf8::from(fixture["replacement"].as_str().unwrap());
    let mut roster = MountedRasterRoster::default();
    assert!(matches!(run(RetainedCloneGrant::default(), |effect| roster.birth_step(&source, 3, limits(), effect)).unwrap().step, RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()));
    for _ in 0..8 { if roster.is_born() { break; } run(grant(), |effect| roster.birth_step(&source, 3, limits(), effect)).unwrap(); }
    assert!(roster.is_born());
    assert!(!roster.matches(&replacement, 3));
    assert!(!roster.matches(&source, 4));
    let mut callback = |_| true;
    let mut control = NativeDecodeControl::new_retained(&mut callback);
    assert!(run(grant(), |effect| roster.step(&replacement, 3, &mut control, effect)).is_err());
    for _ in 0..20000 { if roster.complete(&source, 3) { break; } run(grant(), |effect| roster.step(&source, 3, &mut control, effect)).unwrap(); }
    let expected = fixture["rows"].as_array().unwrap();
    assert_eq!(roster.len(&source, 3), Some(expected.len()));
    for (index, row) in expected.iter().enumerate() {
        let (demand, work) = roster.row_demand(&source, 3, index).unwrap();
        let (id, uri) = with_effect(grant(), work, &mut None, |effect| { assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)); assert!(effect.performed(work).unwrap()); roster.row(&source, 3, index).unwrap() });
        assert_eq!(id, row[0].as_str().unwrap());
        match uri {
            SharedRasterUri::Range { source, range } => assert_eq!(&source[range], row[1].as_str().unwrap()),
            SharedRasterUri::Escaped { start, end, decoded_bytes } => { let decoded: String = semio_framework_value::serde_json::from_str(&source[start..end]).unwrap(); assert_eq!(decoded.len(), decoded_bytes); assert_eq!(decoded, row[1].as_str().unwrap()); }
        }
    }
    roster.cancel();
    for _ in 0..10000 { if roster.terminal_is_empty() { break; } let work = roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap(); }
    assert!(roster.terminal_is_empty());
}

#[test]
fn interrupted_birth_retires_its_actual_backing() {
    let source = SharedUtf8::from("[]");
    for turns in 1..=2 {
        let mut roster = MountedRasterRoster::default();
        for _ in 0..turns { run(grant(), |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap(); }
        assert!(!roster.is_born());
        assert!(!roster.terminal_is_empty());
        roster.cancel();
        let work = roster.close_work_demand(4096).unwrap();
        settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap();
        assert!(roster.terminal_is_empty());
    }
}

#[test]
fn partial_birth_checks_original_source_and_generation() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️mounted-roster.json")).unwrap();
    let source = SharedUtf8::from(fixture["wire"].as_str().unwrap());
    let replacement = SharedUtf8::from(fixture["replacement"].as_str().unwrap());
    let mut roster = MountedRasterRoster::default();
    assert!(roster.accepts_birth(&replacement, 4, limits()));
    for _ in 0..3 { run(grant(), |effect| roster.birth_step(&source, 3, limits(), effect)).unwrap(); }
    assert!(roster.accepts_birth(&source, 3, limits()));
    assert!(!roster.accepts_birth(&replacement, 3, limits()));
    assert!(!roster.accepts_birth(&source, 4, limits()));
    let mut other_limits = limits(); other_limits.maximum_bytes -= 1;
    assert!(!roster.accepts_birth(&source, 3, other_limits));
    roster.cancel();
    for _ in 0..10000 { if roster.terminal_is_empty() { break; } let work = roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap(); }
    assert!(roster.terminal_is_empty());
}

#[test]
fn one_item_birth_and_interrupted_lease_close() {
    let source = SharedUtf8::from("[]");
    let one = RetainedCloneGrant { maximum_items: 1, ..grant() };
    for turns in 0..=4 {
        let mut roster = MountedRasterRoster::default();
        for _ in 0..turns { run(one, |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap(); }
        assert_eq!(roster.is_born(), turns == 4);
        roster.cancel();
        for _ in 0..10000 { if roster.terminal_is_empty() { break; } let work = roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap(); }
        assert!(roster.terminal_is_empty());
    }
}

#[test]
fn denied_birth_quotes_exact_retry_for_each_phase() {
    let cases: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("birth-credit.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let source = SharedUtf8::from("[]");
        let mut roster = MountedRasterRoster::default();
        for _ in 0..row["turns"].as_u64().unwrap() { run(grant(), |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap(); }
        let demand = roster.birth_demand();
        let limited = RetainedCloneGrant { maximum_items: row["items"].as_u64().unwrap() as usize, ..grant() };
        let denied = with_effect(limited, row["work"].as_u64().unwrap(), &mut None, |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap();
        assert!(matches!(denied.step, RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()), "{}", row["name"]);
        assert_eq!(denied.needed_items, row["neededItems"].as_u64().unwrap() as usize);
        let expected_work = row["neededWork"].as_u64().unwrap_or_else(|| { assert_eq!(row["neededWork"].as_str(), Some("slot-bytes-plus-one")); 1 + demand.capacity_bytes as u64 });
        assert_eq!(denied.needed_work, expected_work);
        assert_eq!(denied.needed_copy, demand.copy_bytes);
        assert_eq!(denied.needed_depth, demand.depth);
        let exact = RetainedCloneGrant { maximum_items: denied.needed_items, maximum_copy_bytes: denied.needed_copy, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: denied.needed_depth };
        let retry = with_effect(exact, denied.needed_work, &mut None, |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap();
        assert!(retry.step.progress().copied_items > 0, "{}", row["name"]);
        roster.cancel();
        for _ in 0..10000 { if roster.terminal_is_empty() { break; } let work = roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap(); }
        assert!(roster.terminal_is_empty());
    }
}

#[test]
fn invalid_escape_preserves_original_error_and_partial_token_receipt() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("resumability.json")).unwrap();
    let wire = fixture["cases"][0]["wire"].as_str().unwrap();
    assert!(semio_framework_value::serde_json::from_str::<semio_framework_value::serde_json::Value>(wire).is_err());
    let source = SharedUtf8::from(wire);
    let mut roster = MountedRasterRoster::default();
    for _ in 0..4 { run(grant(), |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap(); }
    let mut callback = |_| true;
    let mut control = NativeDecodeControl::new_retained(&mut callback);
    let mut failure = None;
    for _ in 0..1000 {
        match run(grant(), |effect| roster.step(&source, 1, &mut control, effect)) {
            Ok(_) => {}, Err(error) => { failure = Some(error); break; }
        }
    }
    let receipt = roster.last_failure_progress();
    roster.cancel();
    for _ in 0..10000 { if roster.terminal_is_empty() { break; } let work = roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap(); }
    assert!(roster.terminal_is_empty());
    assert!(matches!(failure, Some(semio_ui_wgpu_raster_index::JsonError::InvalidEscape(_))));
    assert!(receipt.copied_items > 0 && receipt.copied_bytes > 0);
}

#[test]
fn each_birth_work_quote_denies_short_and_admits_exact() {
    let source = SharedUtf8::from("[]");
    let mut roster = MountedRasterRoster::default();
    for _ in 0..4 {
        let work = roster.next_work(&source, 1).unwrap();
        let denied = with_effect(grant(), work - 1, &mut None, |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap();
        assert_eq!(denied.step.progress(), RetainedCloneProgress::default());
        assert_eq!(denied.needed_work, work);
        let admitted = with_effect(grant(), work, &mut None, |effect| roster.birth_step(&source, 1, limits(), effect)).unwrap();
        assert!(admitted.step.progress().copied_items > 0);
    }
    roster.cancel();
    for _ in 0..10000 { if roster.terminal_is_empty() { break; } let work = roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(), work, &mut None, |effect| roster.close_step(4096, effect))).result.unwrap(); }
    assert!(roster.terminal_is_empty());
}
