//! 🧪️ Differential law: the owned JSON parser accepts and rejects exactly what serde_json does and yields the same value tree.
use semio_framework_pack_json::{parse, to_dsl_value, to_json_string, JsonMemberPolicy};

#[test]
fn owned_parser_agrees_with_serde_json_on_the_portable_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    for text in corpus["valid"].as_array().expect("valid") {
        let text = text.as_str().expect("text");
        let oracle: serde_json::Value = serde_json::from_str(text).expect("oracle accepts");
        let value = parse(text, JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("owned parser refused {text:?}: {error:?}"));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&to_json_string(&to_dsl_value(&value))).expect("project"), oracle, "{text:?}");
    }
    for text in corpus["invalid"].as_array().expect("invalid") {
        let text = text.as_str().expect("text");
        assert!(serde_json::from_str::<serde_json::Value>(text).is_err(), "oracle must refuse {text:?}");
        assert!(parse(text, JsonMemberPolicy::Reject).is_err(), "owned parser accepted {text:?}");
    }
}

#[test]
fn ordered_catalogue_keys_have_bounded_work_and_preserve_duplicate_semantics() {
    use semio_framework_pack_json::JsonParseCursor;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};
    use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("catalogue.json")).unwrap();
    let count = fixture["members"].as_u64().unwrap() as usize;
    let prefix = fixture["keyPrefix"].as_str().unwrap();
    let keys: Vec<_> = (0..count).map(|id| format!("{prefix}{id:04}")).collect();
    let members: Vec<_> = keys.iter().enumerate().map(|(index,key)| format!("\"{key}\":{index}")).collect();
    let text = format!("{{{}}}", members.join(","));
    let expected: serde_json::Value = serde_json::from_str(&text).unwrap();
    let limit = fixture["maximumWork"].as_u64().unwrap();
    let units = fixture["turnUnits"].as_u64().unwrap();
    let stock = RetainedCloneGrant {maximum_items:1<<22, maximum_copy_bytes:1<<26, maximum_capacity_bytes:1<<26, maximum_release_bytes:1<<26, maximum_depth:128};
    let mut wallet = AuthoringWallet::new(stock, u128::from(limit));
    let mut cursor = JsonParseCursor::new(JsonMemberPolicy::Reject);
    let mut accept = |_| true;
    let mut control = NativeDecodeControl::new(1<<26, &mut accept);
    let value = loop {
        let work = units.min(wallet.remaining_work() as u64);
        assert!(work > 0, "ordered catalogue exceeded {limit} work units");
        let turn = wallet.run(wallet.remaining(),work,|effect|cursor.step(&text,work as usize,&mut control,effect)).unwrap().unwrap();
        wallet.post(cursor.normal_step_progress()).unwrap();
        if let Some(value) = turn.output.unwrap() { break value; }
    };
    assert_eq!(value.as_object().unwrap().len(),expected.as_object().unwrap().len());
    for pivot in fixture["duplicatePositions"].as_array().unwrap() {
        let index = pivot.as_u64().unwrap() as usize;
        let duplicate = format!("{{{},\"out-of-order\":0,\"{}\":999}}",members.join(","),keys[index]);
        assert!(parse(&duplicate,JsonMemberPolicy::Reject).is_err());
        let oracle: serde_json::Value = serde_json::from_str(&duplicate).unwrap();
        let actual = parse(&duplicate,JsonMemberPolicy::Replace).unwrap();
        assert_eq!(actual[&keys[index][..]].as_u64(),oracle[&keys[index]].as_u64());
    }
}
