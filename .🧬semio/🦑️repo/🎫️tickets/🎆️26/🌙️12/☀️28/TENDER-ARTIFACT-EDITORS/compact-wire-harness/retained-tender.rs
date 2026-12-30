use semio_framework_value::{RetainedCloneGrant, ValueRefusalKind};
use semio_tendering::Tender;
use semio_framework_trace::observe_heap_allocations_on_this_thread;

fn grant(body: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: 4 * 1024 * 1024, maximum_release_bytes: 4 * 1024 * 1024, maximum_depth: 64 }
}

#[test]
fn actual_tender_schema_retains_optional_roles_and_round_trips() {
    let source = include_str!("../../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/retained-tender-wire.json");
    let fixtures: serde_json::Value = serde_json::from_str(source).unwrap();
    crate::warm();
    let mut actual = Vec::new();
    for case in fixtures.as_array().unwrap() {
        let model = Tender::decode(&serde_json::to_vec(&case["model"]).unwrap()).unwrap();
        let prior = serde_json::to_value(&model).unwrap();
        let reference_bytes = model.encode().unwrap();
        let mut writer = model.into_retained_json(reference_bytes.len());
        let mut written = None;
        for _ in 0..50_000 {
            let demand = writer.next_demand(128).unwrap();
            let (step, heap) = observe_heap_allocations_on_this_thread(|| crate::fx(grant(demand.copy_bytes.max(128)), |effect| writer.advance(effect)).unwrap());
            assert_eq!(heap.requested_bytes, step.progress.retained_capacity_bytes);
            assert_eq!(heap.released_bytes, step.progress.released_bytes);
            if step.output.is_some() {
                written = step.output;
                break;
            }
        }
        let written = written.expect("retained Tender reached the final handoff");
        assert!(writer.terminal_is_empty());
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&written).unwrap(), prior, "{}", case["name"]);
        assert!(Tender::decode(&written).is_ok());
        assert_eq!(written, reference_bytes, "{}", case["name"]);
        let model = Tender::decode(&written).unwrap();
        let text = receive_as_revision_pinned_edit(written, &model);
        actual.push(serde_json::json!({ "name": case["name"], "wire": text, "matchesSerdeBytes": text.as_bytes() == reference_bytes }));
        let mut small = model.into_retained_json(text.len() - 1);
        let mut refused = false;
        for _ in 0..50_000 {
            let demand = small.next_demand(128).unwrap();
            match crate::fx(grant(demand.copy_bytes.max(128)), |effect| small.advance(effect)) {
                Ok(step) => assert!(step.output.is_none()),
                Err(error) => {
                    assert_eq!(error.kind, ValueRefusalKind::OwnershipLimit);
                    refused = true;
                    break;
                }
            }
        }
        assert!(refused);
        assert!(small.wire.is_empty());
        assert_eq!(small.wire.capacity(), 0);
        small.begin_close();
        for _ in 0..50_000 {
            if small.terminal_is_empty() { break; }
            let demand = small.next_demand(128).unwrap();
            let (progress, heap) = observe_heap_allocations_on_this_thread(|| crate::fx(grant(demand.copy_bytes.max(128)), |effect| small.close_step(effect)).unwrap());
            assert_eq!(heap.requested_bytes, progress.retained_capacity_bytes);
            assert_eq!(heap.released_bytes, progress.released_bytes);
        }
        assert!(small.terminal_is_empty());
    }
    if let Some(path) = std::env::var_os("TENDER_RETAINED_WIRE_FIXTURE_ACTUAL") {
        std::fs::write(path, serde_json::to_vec(&actual).unwrap()).unwrap();
    }
}

#[test]
fn retained_owned_utf8_hands_off_or_returns_the_same_buffer() {
    use crate::wire_text::RetainedOwnedUtf8;
    use semio_framework_value::RetainedUtf8BytesCursor;

    let fixture = include_str!("../../../../../../../../🧰️framework/🔨️modules/🌱️value/📝️text/🚶️utf8/🧪️tests/🧫️fixtures/🔤️bytes.json");
    let cases: serde_json::Value = serde_json::from_str(fixture).unwrap();
    crate::warm();
    for case in cases["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = serde_json::from_value(case["bytes"].clone()).unwrap();
        let pointer = bytes.as_ptr();
        let capacity = bytes.capacity();
        let reference = String::from_utf8(bytes.clone());
        let mut owner = RetainedOwnedUtf8::new(bytes);
        assert!(owner.take_text(grant(128)).is_err());
        let mut completed = false;
        for _ in 0..64 {
            let turn = owner.advance(grant(RetainedUtf8BytesCursor::fixed_copy_bytes() + 1), 1);
            assert!(turn.work <= 1);
            match turn.result {
                Ok(step) if step.complete => { completed = true; break; }
                Ok(_) => {}
                Err(error) => { assert_eq!(error.kind, ValueRefusalKind::InvalidValue); break; }
            }
        }
        assert_eq!(completed, case["valid"].as_bool().unwrap());
        let handoff = RetainedOwnedUtf8::handoff_demand().copy_bytes;
        if let Ok(reference) = reference {
            assert!(owner.take_text(grant(handoff - 1)).unwrap().is_none());
            let (output, heap) = observe_heap_allocations_on_this_thread(|| owner.take_text(grant(handoff)).unwrap().unwrap());
            assert_eq!(heap.requested_bytes, 0);
            assert_eq!(heap.released_bytes, 0);
            assert_eq!(output.0, reference);
            assert_eq!(output.0.as_ptr(), pointer);
            assert_eq!(output.0.capacity(), capacity);
            assert_eq!(output.1.copied_bytes, handoff);
        } else {
            assert!(owner.take_text(grant(handoff)).is_err());
            assert!(owner.take_bytes(grant(handoff - 1)).is_none());
            let (returned, progress) = owner.take_bytes(grant(handoff)).unwrap();
            assert_eq!(returned.as_ptr(), pointer);
            assert_eq!(returned.capacity(), capacity);
            assert_eq!(progress.copied_bytes, handoff);
        }
        assert!(owner.terminal_is_empty());
    }
}

#[test]
fn cancellation_returns_the_partial_utf8_source_without_handoff() {
    use crate::wire_text::RetainedOwnedUtf8;
    use semio_framework_value::RetainedUtf8BytesCursor;

    let original = "🐕 Zürich".as_bytes().to_vec();
    let pointer = original.as_ptr();
    let mut owner = RetainedOwnedUtf8::new(original);
    let span = RetainedUtf8BytesCursor::fixed_copy_bytes() + 1;
    let denied = owner.advance(grant(span), 0);
    assert_eq!(denied.work, 0);
    assert!(!denied.result.unwrap().complete);
    let partial = owner.advance(grant(span), 1);
    assert_eq!(partial.work, 1);
    assert!(!partial.result.unwrap().complete);
    assert!(owner.take_text(grant(128)).is_err());

    let (returned, progress) = owner.take_bytes(grant(RetainedOwnedUtf8::handoff_demand().copy_bytes)).unwrap();
    assert_eq!(returned, "🐕 Zürich".as_bytes());
    assert_eq!(returned.as_ptr(), pointer);
    assert_eq!(progress.copied_bytes, RetainedOwnedUtf8::handoff_demand().copy_bytes);
    assert!(owner.terminal_is_empty());
}

fn receive_as_revision_pinned_edit(written: Vec<u8>, model: &Tender) -> String {
    use crate::plan::{DocumentInsertionCharge, DocumentReplacementPlan};
    use crate::wire_text::RetainedOwnedUtf8;
    use semio_framework_value::RetainedUtf8BytesCursor;

    let address = written.as_ptr();
    let mut utf8 = RetainedOwnedUtf8::new(written);
    let span = RetainedUtf8BytesCursor::fixed_copy_bytes() + 3;
    assert!((0..50_000).any(|_| utf8.advance(grant(span), 3).result.unwrap().complete));
    let (text, _) = utf8.take_text(grant(RetainedOwnedUtf8::handoff_demand().copy_bytes)).unwrap().unwrap();
    assert!(utf8.terminal_is_empty());
    assert_eq!(text.as_ptr(), address);

    let mut base_model = model.clone();
    base_model.title.push_str(" · previous revision");
    let base = String::from_utf8(base_model.encode().unwrap()).unwrap();
    let mut plan = DocumentReplacementPlan::new(&base, &text);
    let edit = (0..50_000).find_map(|_| plan.advance_paid(&base, &text, 7, |_| true).unwrap().1).unwrap();
    let mut copier = edit.insertion(String::with_capacity(edit.insertion_bytes())).map_err(|_| ()).unwrap();
    assert!((0..50_000).any(|_| {
        let mut work_left = 1;
        copier.advance(&text, 4, |cost| match cost {
            DocumentInsertionCharge::Work(n) if n <= work_left => { work_left -= n; true },
            DocumentInsertionCharge::Copy(n) => n <= 4,
            _ => false,
        }).unwrap()
    }));
    let insertion = copier.finish().map_err(|_| ()).unwrap();
    let (offset, removed) = edit.removal();
    assert_eq!(format!("{}{insertion}{}", &base[..offset], &base[offset + removed..]), text);
    text
}
