//! 🧪️ Compare the paid staged projection with the standard request codec and original allocations.
use super::*;
use semio_framework_value::{AuthoringWallet, DslValue, FromValue, RetainedCloneGrant};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 }
}

fn read(source: &impl FieldProjectionSource, path: &mut Vec<usize>, effect: &mut RetainedAllocationEffect<'_>) -> DslValue {
    match source.projection_view_funded(path, effect).unwrap().unwrap() {
        View::IntrinsicNull => DslValue::Null,
        View::IntrinsicBool(value) => DslValue::Bool(value),
        View::IntrinsicNumber(value) => DslValue::Number(value),
        View::IntrinsicText(value) => DslValue::String(value.to_owned()),
        View::IntrinsicArray(length) => DslValue::Array((0..length).map(|index| {
            path.push(index);
            let value = read(source, path, effect);
            path.pop();
            value
        }).collect()),
        View::IntrinsicObject(length) => DslValue::Object((0..length).map(|index| {
            let key = source.projection_key_view_funded(path, index, effect).unwrap().unwrap().contiguous().unwrap().to_owned();
            path.push(index);
            let value = read(source, path, effect);
            path.pop();
            (key, value)
        }).collect()),
        _ => panic!("unexpected staged request fixture value"),
    }
}

#[test]
fn staged_seed_filters_only_the_transport_entry_and_retains_its_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-seed.json")).unwrap();
    let action = ActionDescriptor { controller_id: "controller".into(), action: "open".into(), args: Some(DslValue::from(&fixture["args"])) };
    let token = StagedFormToken { action: "open".into(), generation: "3".into(), revision: "revision".into(), window: "w".into() };
    let transport = action.args.as_ref().unwrap().as_object().unwrap().iter().position(|(key, _)| key == "windowId");
    let source = NativeStagedSeed { action, token, locale: "en".into(), transport };
    let original = source.action.args.as_ref().unwrap() as *const DslValue;
    let mut wallet = AuthoringWallet::new(grant(), 16_384);
    let result = wallet.run(grant(), 4096, |effect| read(&source, &mut Vec::new(), effect)).unwrap().unwrap();
    let request = StagedFormRequest::from_value(result.output).unwrap();
    assert_eq!(serde_json::to_value(&request).unwrap(), fixture["request"]);
    assert_eq!(original, source.action.args.as_ref().unwrap() as *const DslValue);
    let (action, _, _) = source.into_parts();
    assert_eq!(serde_json::to_value(action.args.unwrap()).unwrap(), fixture["args"]);
}

#[test]
fn staged_pack_projection_matches_the_existing_request_codec() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-pack.json")).unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 16_384);
    for row in fixture["cases"].as_array().unwrap() {
        let request = StagedFormRequest::from_value(DslValue::from(&row["request"])).unwrap();
        let source = StagedRequestPack { request };
        assert!(source.projection_view(&[]).is_err());
        assert!(source.projection_key(&[], 0).is_err());
        let read = wallet.run(grant(), 4096, |effect| read(&source, &mut Vec::new(), effect)).unwrap().unwrap();
        let projected = StagedFormRequest::from_value(read.output).unwrap();
        assert_eq!(&projected, source.request(), "{}", row["id"]);
        assert!(read.performed > 0);
    }
}

#[test]
fn staged_pack_reads_wait_for_paid_work_and_borrow_the_exact_authored_text() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-pack.json")).unwrap();
    let request = StagedFormRequest::from_value(DslValue::from(&fixture["cases"][1]["request"])).unwrap();
    let source = StagedRequestPack { request };
    let DslValue::Object(args) = &source.request.args else { panic!("staged args object expected") };
    let name = args.iter().position(|(key, _)| key == "name").unwrap();
    let expected = args[name].1.as_str().unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 16);
    let read = wallet.run(grant(), 2, |effect| source.projection_view_funded(&[1, name], effect).unwrap().is_none()).unwrap().unwrap();
    assert!(read.output);
    assert_eq!(read.performed, 0);
    let read = wallet.run(grant(), 3, |effect| {
        let Some(View::IntrinsicText(value)) = source.projection_view_funded(&[1, name], effect).unwrap() else { panic!("expected borrowed draft text") };
        assert!(std::ptr::eq(value, expected));
    }).unwrap().unwrap();
    assert_eq!(read.performed, 3);
}
