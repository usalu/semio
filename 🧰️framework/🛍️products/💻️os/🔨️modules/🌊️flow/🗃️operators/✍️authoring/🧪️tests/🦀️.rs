use super::*;
use neural_engine::{ChannelSpec, ColdOwner, OperatorImpl, OperatorInfo, Registry};
use semio_framework_value::ToValue;

crate::immediate_operator!(
    /// ✖️ Doubles a number.
    Double, |input| { let value = number(read_number(input, "x")? * 2.0)?; Ok(outputs([("double", value)])) }
);

fn json(value: &impl ToValue) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(value)).unwrap()
}

#[test]
fn readers_follow_the_shared_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in cases {
        let input: ColdOwner<Dictionary> = ColdOwner::new(semio_framework_pack_json::from_json_str(&case["input"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let read = match case["reader"].as_str().unwrap() {
            "number" => read_number(&input, "x").map(|number| serde_json::json!(number)),
            "integer" => read_integer(&input, "x").map(|integer| serde_json::json!(integer)),
            "text" => read_text(&input, "x").map(|text| serde_json::json!(text)),
            "boolean" => read_boolean(&input, "x").map(|boolean| serde_json::json!(boolean)),
            "items" => read_items(&input, "x").map(|items| items.into_iter().map(json).collect()),
            reader => panic!("unknown reader {reader}"),
        };
        match case.get("refusal") {
            Some(refusal) => assert_eq!(&serde_json::json!(read.unwrap_err().to_string()), refusal, "{case}"),
            None => assert!(read.as_ref().unwrap() == &case["output"] || read.as_ref().unwrap().as_f64() == case["output"].as_f64() && case["output"].is_number(), "{case}: {read:?}"),
        }
    }
}

#[test]
fn an_immediate_operator_registers_and_refuses_an_infinite_result() {
    let mut registry = Registry::new();
    registry.register_operator(OperatorInfo { id: "test.double".into(), inputs: vec![ChannelSpec::number("x", &["test.double"])], outputs: vec![ChannelSpec::named("D", "Dbl", "double", "Double")], ..Default::default() }, vec![OperatorImpl { schemas: vec![], operator: Box::new(Double) }], &["number"]);
    registry.finalize();
    let registry = ColdOwner::new(registry);
    let doubled = registry.dispatch_cold("test.double", outputs([("x", number(21.0).unwrap())])).unwrap();
    assert_eq!(read_number(&doubled, "double").unwrap(), 42.0);
    let refused = registry.dispatch_cold("test.double", outputs([("x", number(f64::MAX).unwrap())])).err().unwrap();
    assert_eq!(refused.to_string(), "invalid input: the result is not a finite number");
}

#[test]
fn a_list_keeps_its_order_past_ten_items() {
    let output = ColdOwner::new(outputs([("list", list((0..12).map(|index| text(index.to_string()))))]));
    let texts: Vec<_> = read_items(&output, "list").unwrap().into_iter().map(|item| atom_of(item).and_then(Atom::as_str).unwrap().to_string()).collect();
    assert_eq!(texts, (0..12).map(|index| index.to_string()).collect::<Vec<_>>());
}
