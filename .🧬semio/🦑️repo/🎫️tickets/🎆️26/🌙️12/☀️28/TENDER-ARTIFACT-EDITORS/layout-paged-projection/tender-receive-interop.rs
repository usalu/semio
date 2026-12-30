//! 🧪️ Compares retained Tender decoding and retirement against serde_json.
use super::product_natural_json::{NaturalJsonAdvance, NaturalJsonOwner, NoValidation};
use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_tendering::Tender;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 4 << 20, maximum_release_bytes: 4 << 20, maximum_depth: 128 } }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 } }

#[test]
fn actual_tender_receiving_matches_serde_and_retires() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("✏️s").is_dir()).unwrap();
    let fixture = std::fs::read(root.join("✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-tender-wire.json")).unwrap();
    let law: serde_json::Value = serde_json::from_slice(&fixture).unwrap();
    let base = serde_json::to_string(&law["base"]).unwrap();
    assert!(base.contains("\"tax\":8.1"));
    let mut group = law["base"].clone();
    group["items"][0]["group"] = serde_json::json!("1");
    group["items"][0]["variant"] = serde_json::json!(0);
    let grouped = serde_json::to_string(&group).unwrap();
    assert!(grouped.contains("\"variant\":0"));
    let mut cases: Vec<(String, String, Option<bool>)> = [
        ("base", base.clone(), true),
        ("decimal zero", base.replace("\"tax\":8.1", "\"tax\":0.0"), true),
        ("exponent zero", base.replace("\"tax\":8.1", "\"tax\":0e0"), true),
        ("variant integer zero", grouped.clone(), true),
        ("variant decimal zero", grouped.replace("\"variant\":0", "\"variant\":0.0"), false),
        ("variant exponent zero", grouped.replace("\"variant\":0", "\"variant\":0e0"), false),
        ("variant negative zero", grouped.replace("\"variant\":0", "\"variant\":-0"), false),
        ("variant 99", grouped.replace("\"variant\":0", "\"variant\":99"), true),
        ("variant 100", grouped.replace("\"variant\":0", "\"variant\":100"), true),
        ("variant 255", grouped.replace("\"variant\":0", "\"variant\":255"), true),
        ("variant 256", grouped.replace("\"variant\":0", "\"variant\":256"), false),
        ("variant negative one", grouped.replace("\"variant\":0", "\"variant\":-1"), false),
        ("variant decimal one", grouped.replace("\"variant\":0", "\"variant\":1.0"), false),
        ("variant exponent one", grouped.replace("\"variant\":0", "\"variant\":1e0"), false),
        ("duplicate title", format!("{{\"title\":\"Duplicate\",{}", &base[1..]), false),
    ].into_iter().map(|(name, json, expected)| (name.to_owned(), json, Some(expected))).collect();
    let mut semantic_mismatches = Vec::new();
    for case in law["cases"].as_array().unwrap() {
        let name = case["id"].as_str().unwrap();
        let mut document = law["base"].clone();
        if let Some(fields) = case.get("document").and_then(serde_json::Value::as_object) { for (key, value) in fields { document[key] = value.clone(); } }
        if let Some(fields) = case.get("item").and_then(serde_json::Value::as_object) { for (key, value) in fields { document["items"][0][key] = value.clone(); } }
        if let Some(key) = case.get("omitDocument").and_then(serde_json::Value::as_str) { document.as_object_mut().unwrap().remove(key); }
        if let Some(key) = case.get("omitItem").and_then(serde_json::Value::as_str) { document["items"][0].as_object_mut().unwrap().remove(key); }
        let json = serde_json::to_string(&document).unwrap();
        let accepted = Tender::decode(json.as_bytes()).is_ok();
        if accepted != case["accept"].as_bool().unwrap() { semantic_mismatches.push(name.to_owned()); }
        cases.push((format!("fixture: {name}"), json, None));
    }
    let mut mismatches = Vec::new();
    for (index, (name, json, expected)) in cases.into_iter().enumerate() {
        let reference = serde_json::from_str::<Tender>(&json);
        if name == "variant 100" || name == "variant 255" { assert!(Tender::decode(json.as_bytes()).is_err(), "domain must refuse {name}"); }
        if let Some(expected) = expected { assert_eq!(reference.is_ok(), expected, "serde case {name}"); }
        let expected = reference.is_ok();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1012 + index as u64), Generation(1), stock(), default_now_us, u64::MAX, u64::MAX);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.receipted_decoder(grant());
        let mut owner = NaturalJsonOwner::<Tender>::with_owned_bytes_and_budget(json.into_bytes(), 2 << 20, 32 << 20, |value| value as &dyn ArtifactCanonicalJsonTree, NoValidation);
        caller.turn(grant(), |cx| { cx.admit_supply(NaturalJsonOwner::<Tender>::original_binding_demand())?; assert!(owner.bind_original_source(cx)?); Ok(()) }).unwrap();
        let mut failure = None;
        let mut ready = false;
        for _ in 0..100000 {
            match caller.turn_with_decoder(grant(), &mut decoder, |cx| {
                owner.check_original_source(cx)?;
                if let Some(demand) = owner.next_work_demand()? { cx.admit_supply(demand)?; if !cx.retained_work_can_enter(demand) { return Ok(NaturalJsonAdvance::Yield); } }
                owner.advance_measured(cx)
            }) {
                Ok(NaturalJsonAdvance::Ready(_)) => { ready = true; break; },
                Ok(_) => {},
                Err(error) => { failure = Some(error); break; },
            }
        }
        if expected && (!ready || failure.is_some() || owner.output() != reference.as_ref().ok()) { mismatches.push(format!("{name}: serde accepts; retained ready={ready} failure={failure:?}")); }
        if !expected && (ready || failure.is_none()) { mismatches.push(format!("{name}: serde refuses; retained ready={ready} failure={failure:?}")); }
        owner.begin_close();
        for _ in 0..100000 { if owner.terminal_is_empty() { break; } caller.retirement_turn_with_decoder(grant(), &mut decoder, |cx| owner.close_measured(cx)).unwrap(); }
        assert!(owner.terminal_is_empty(), "owner retirement: {name}");
        caller.close_decoder(&mut decoder, grant());
        if let Some(error) = failure {
            let mut error = ControlledRetirement::new(error).unwrap_or_else(|_| panic!("error retirement"));
            for _ in 0..100000 { if error.terminal_is_empty() { break; } caller.retirement_turn(grant(), |cx| { let body = cx.retained_grant().maximum_copy_bytes; semio_framework_job::close_original_effect_step(cx, error.next_demand(body)?, |effect| error.step(body, effect))?; Ok(()) }).unwrap(); }
            assert!(error.terminal_is_empty(), "error retirement: {name}");
        }
        caller.retire(stock());
    }
    assert!(semantic_mismatches.is_empty(), "fixture domain expectations: {semantic_mismatches:?}");
    assert!(mismatches.is_empty(), "structural parity failures: {mismatches:#?}");
}

#[test]
fn actual_tender_unfunded_turn_and_cancellation_close() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("✏️s").is_dir()).unwrap();
    let fixture = std::fs::read(root.join("✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-tender-wire.json")).unwrap();
    let law: serde_json::Value = serde_json::from_slice(&fixture).unwrap();
    let json = serde_json::to_vec(&law["base"]).unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1099), Generation(1), stock(), default_now_us, u64::MAX, u64::MAX);
    caller.retain_dispatch().unwrap();
    let mut decoder = caller.receipted_decoder(grant());
    let mut owner = NaturalJsonOwner::<Tender>::with_owned_bytes_and_budget(json, 2 << 20, 32 << 20, |value| value as &dyn ArtifactCanonicalJsonTree, NoValidation);
    caller.turn(grant(), |cx| { cx.admit_supply(NaturalJsonOwner::<Tender>::original_binding_demand())?; assert!(owner.bind_original_source(cx)?); Ok(()) }).unwrap();
    let zero = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
    assert!(matches!(caller.turn_with_decoder(zero, &mut decoder, |cx| owner.advance_measured(cx)).unwrap(), NaturalJsonAdvance::Yield));
    for _ in 0..15 { caller.turn_with_decoder(grant(), &mut decoder, |cx| { if let Some(d) = owner.next_work_demand()? { cx.admit_supply(d)?; } owner.advance_measured(cx) }).unwrap(); }
    assert!(owner.output().is_none());
    caller.cancel().cancel_now();
    owner.begin_close();
    for _ in 0..100000 { if owner.terminal_is_empty() { break; } caller.retirement_turn_with_decoder(grant(), &mut decoder, |cx| owner.close_measured(cx)).unwrap(); }
    assert!(owner.terminal_is_empty());
    caller.close_decoder(&mut decoder, grant());
    caller.retire(stock());
}
