use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{NativeEncodeControl, ValueRefusalKind, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, native_encoding::NativeEncodeProgress, retained_clone::{OriginalEffectReply, RetainedClone, RetainedCloneCursor, RetainedCloneGrant, RetainedCloneSource, RetainedCloneStep}, retirement::controlled::ControlledRetirement};

fn package(fixture: &serde_json::Value) -> OpcPackage {
    let payload = &fixture["payload"];
    let length = payload["length"].as_u64().expect("payload length") as usize;
    let multiplier = payload["multiplier"].as_u64().expect("payload multiplier") as usize;
    let increment = payload["increment"].as_u64().expect("payload increment") as usize;
    let pattern: Vec<u8> = (0..length).map(|ordinal| ((ordinal * multiplier + increment) & 255) as u8).collect();
    let parts = fixture["parts"].as_array().expect("parts").iter().map(|part| OpcPart {
        path: part["path"].as_str().expect("part path").into(),
        content_type: part["contentType"].as_str().expect("part content type").into(),
        bytes: if part["payload"] == "pattern" { pattern.clone() } else { Vec::new() },
    }).collect();
    let pairs = |name: &str| fixture["contentTypes"][name].as_array().expect("content type entries").iter().map(|pair| {
        let pair = pair.as_array().expect("content type pair");
        (pair[0].as_str().expect("content type name").into(), pair[1].as_str().expect("content type value").into())
    }).collect();
    let mut relationships = OpcRelationshipOwners::new();
    for owner in fixture["relationships"].as_array().expect("relationship owners") {
        let entries = owner["entries"].as_array().expect("relationships").iter().map(|relationship| OpcRelationship {
            id: relationship["id"].as_str().expect("relationship id").into(),
            rel_type: relationship["relType"].as_str().expect("relationship type").into(),
            target: relationship["target"].as_str().expect("relationship target").into(),
            target_mode: if relationship["targetMode"] == "external" { OpcTargetMode::External } else { OpcTargetMode::Internal },
        }).collect();
        relationships.replace_owner(owner["owner"].as_str().expect("relationship owner").into(), entries);
    }
    OpcPackage {
        parts,
        content_types: OpcContentTypes { defaults: pairs("defaults"), overrides: pairs("overrides") },
        relationships,
        comment: fixture["comment"].as_str().expect("comment").into(),
    }
}

fn unbounded() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX }
}

fn funded(demand: RetirementDemand, items: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
}

fn paid<E: std::fmt::Debug>(caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, action: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, E>) -> RetainedCloneStep {
    caller.turn(grant, |cx| {
        let (turn, work) = cx.with_original_effect(grant, |_, effect| action(effect))?.expect("funded original effect");
        let step = turn.result.expect("original action");
        assert!(step.progress().fits(grant));
        cx.consume_retained(step.progress())?;
        cx.consume_fuel(u64::try_from(work).unwrap());
        Ok(step)
    }).expect("original turn")
}

fn close_cursor(caller: &mut OriginalJobFixtureCaller, cursor: &mut <RetainedOpcPackage as RetainedClone>::Cursor, body: usize, items: usize) -> usize {
    let demand = cursor.begin_close_demand().unwrap();
    paid(caller, funded(demand, 1), |effect| {
        let mut answer = None;
        drop(cursor.begin_close_into(effect, OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());
        RetainedWorkOutcome { result: answer.expect("close-start reply"), work: effect.performed_work() }
    });
    let mut turns = 0;
    while !cursor.terminal_is_empty() {
        turns += 1;
        assert!(turns < 100_000, "retained OPC cursor close must terminate");
        let grant = funded(cursor.close_demands(body).unwrap(), items);
        let step = paid(caller, grant, |effect| match cursor.close_step(body, effect) {
            RetainedWorkPoll::Complete(turn) => turn,
            RetainedWorkPoll::Pending { .. } => panic!("retained OPC cursor close pending"),
        });
        if matches!(step, RetainedCloneStep::Progress(_)) { assert_ne!(step.progress(), Default::default(), "funded cursor close must advance"); }
    }
    turns
}

#[test]
fn retained_opc_copy_and_materialization_preserve_package_authority() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧬️retained/🧪️tests/🧫️fixtures/🔣️.json")).expect("retained OPC fixture");
    let expected = package(&fixture);
    let retained = RetainedOpcPackage::try_from_package(expected.clone()).expect("retained OPC owner");
    let mut progress = Vec::new();
    let mut callback = |event: NativeEncodeProgress| { progress.push(event); true };
    let mut materialization = NativeEncodeControl::new(1_000_000, &mut callback);
    assert_eq!(retained.materialize_package(&mut materialization).expect("controlled retained OPC materialization"), expected);
    assert!(progress.iter().any(|event| event.completed > 0));
    let payload_length = fixture["payload"]["length"].as_u64().expect("payload length") as usize;
    let mut reached_cancellation = false;
    let mut cancel = |event: NativeEncodeProgress| {
        if event.total == payload_length && event.completed >= 256 && event.completed < event.total {
            reached_cancellation = true;
            false
        } else {
            true
        }
    };
    let error = retained.materialize_package(&mut NativeEncodeControl::new(1_000_000, &mut cancel)).expect_err("interior retained OPC materialization cancellation");
    assert_eq!(error.kind, ValueRefusalKind::Canceled);
    assert!(reached_cancellation);
    assert_eq!(retained.parts.iter().map(|part| part.path.to_string_owner()).collect::<Vec<_>>(), expected.parts.iter().map(|part| part.path.clone()).collect::<Vec<_>>());
    assert_eq!(retained.content_types.defaults.iter().map(|entry| entry.name.to_string_owner()).collect::<Vec<_>>(), expected.content_types.defaults.iter().map(|entry| entry.0.clone()).collect::<Vec<_>>());
    assert_eq!(retained.relationships.keys().cloned().collect::<Vec<_>>(), expected.relationships.groups().map(|(owner, _)| owner.clone()).collect::<Vec<_>>());
    assert_eq!(retained.relationships_for("word/document.xml").expect("document relationships").iter().map(|relationship| relationship.id.to_string_owner()).collect::<Vec<_>>(), vec!["rId2", "rId1"]);
    assert_eq!(retained.part("/word/media/image-large.bin").expect("retained part").bytes.len(), fixture["payload"]["length"].as_u64().expect("payload length") as usize);

    let grant_fixture = &fixture["grant"];
    let grant = RetainedCloneGrant {
        maximum_items: grant_fixture["maximumItems"].as_u64().expect("maximum items") as usize,
        maximum_copy_bytes: grant_fixture["maximumCopyBytes"].as_u64().expect("maximum copy bytes") as usize,
        maximum_capacity_bytes: grant_fixture["maximumCapacityBytes"].as_u64().expect("maximum capacity bytes") as usize,
        maximum_depth: grant_fixture["maximumDepth"].as_u64().expect("maximum depth") as usize, maximum_release_bytes: grant_fixture["maximumReleaseBytes"].as_u64().expect("maximum capacity bytes") as usize };
    let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), stock, || Some(1), u64::MAX, 10_000_000);
    caller.retain_dispatch().unwrap();
    let mut admission = RetainedCloneSource::admission_owned(retained, ());
    while admission.phase() != "ready" {
        let demand = if admission.phase() == "projectionStart" { admission.owned_projection_demand().unwrap() } else { admission.next_demand().unwrap() };
        let grant = funded(demand, 1);
        paid(&mut caller, grant, |effect| if admission.phase() == "projectionStart" { admission.project_owned(effect) } else { admission.advance(effect) });
    }
    let mut source = None;
    while !admission.terminal_is_empty() {
        let grant = funded(admission.take_output_demand(), 1);
        paid(&mut caller, grant, |effect| admission.take_output(&mut source, effect));
    }
    let mut source = source.expect("retained OPC source");
    let mut cursor = RetainedOpcPackage::retained_clone_cursor();
    let mut turns = 0usize;
    while !cursor.output_ready() {
        turns += 1;
        assert!(turns < 100_000, "retained OPC copy must terminate");
        let demand = cursor.advance_demands(source.borrow(), grant.maximum_copy_bytes, 1_000_000).unwrap();
        let issued = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), maximum_depth: grant.maximum_depth.max(demand.depth), ..grant };
        paid(&mut caller, issued, |effect| {
            let mut answer = None;
            drop(cursor.advance_into(source.borrow(), grant.maximum_copy_bytes, 1_000_000, effect, OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());
            RetainedWorkOutcome { result: answer.expect("copy reply"), work: effect.performed_work() }
        });
    }
    assert!(turns > 1);
    let mut copied = None;
    let issued = funded(cursor.take_demand().unwrap(), 1);
    paid(&mut caller, issued, |effect| {
        let mut answer = None;
        drop(cursor.take(&mut copied, effect, OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());
        RetainedWorkOutcome { result: answer.expect("copy handoff reply"), work: effect.performed_work() }
    });
    let copied = copied.expect("retained OPC copy owner");
    let mut callback = |_| true;
    assert_eq!(copied.materialize_package(&mut NativeEncodeControl::new(1_000_000, &mut callback)).expect("copied retained OPC materialization"), expected);
    assert_eq!(close_cursor(&mut caller, &mut cursor, grant.maximum_copy_bytes, 1), 1, "a completed cursor already drained its child scaffolds");

    let mut interrupted = RetainedOpcPackage::retained_clone_cursor();
    let mut allocated = false;
    for _ in 0..100_000 {
        let demand = interrupted.advance_demands(source.borrow(), grant.maximum_copy_bytes, 1_000_000).unwrap();
        let issued = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), maximum_depth: grant.maximum_depth.max(demand.depth), ..grant };
        let step = paid(&mut caller, issued, |effect| {
            let mut answer = None;
            drop(interrupted.advance_into(source.borrow(), grant.maximum_copy_bytes, 1_000_000, effect, OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());
            RetainedWorkOutcome { result: answer.expect("partial copy reply"), work: effect.performed_work() }
        });
        assert!(matches!(step, RetainedCloneStep::Progress(_)), "interrupted copy must remain partial");
        if step.progress().retained_capacity_bytes > 0 { allocated = true; break; }
    }
    assert!(allocated, "interrupted copy must retain real allocation");
    assert!(close_cursor(&mut caller, &mut interrupted, grant.maximum_copy_bytes, 1) > 1);

    let mut retirement = ControlledRetirement::new(copied).unwrap_or_else(|_| panic!("retained OPC retirement owner"));
    for _ in 0..100_000 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        let issued = funded(demand, 1);
        let step = caller.turn(issued, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(grant.maximum_copy_bytes, effect)))).unwrap();
        if let semio_framework_job::InteractiveJobCloseStep::Pending { progress } = step { assert_ne!(progress, Default::default(), "funded owner retirement must advance"); }
    }
    assert!(retirement.terminal_is_empty());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let demand = source.next_close_demand(grant.maximum_copy_bytes).unwrap();
        let issued = funded(demand, 1);
        caller.turn(issued, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| source.close_step(grant.maximum_copy_bytes, effect)))).unwrap();
    }
    assert!(source.terminal_is_empty());
    caller.retire(unbounded());

}
