use semio_s_artifact_bim_model_bim::editor::bim::fixture::room;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::matching::matched;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::set_element_property::SetElementProperty;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::{apply_model_mutation, ModelMutation};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::PropertyValue;

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn a_matched_element_takes_what_the_source_has() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("the fixture is JSON");
    for case in fixture["matches"].as_array().expect("cases") {
        let (source, target) = (case["source"].as_str().expect("source"), case["target"].as_str().expect("target"));
        let mut model = room();
        if let Some(value) = case["property"].as_str() {
            let set = ModelMutation::SetElementProperty(SetElementProperty { id: source.into(), pset: "Pset_WallCommon".into(), property: "FireRating".into(), value: PropertyValue::Text { value: value.into() } });
            model = apply_model_mutation(&model, &set).expect("the source takes its property");
        }
        match case["code"].as_str() {
            Some(code) => assert_eq!(matched(&model, source, target).err(), Some(code), "{case}"),
            None => {
                let writes = matched(&model, source, target).expect("something to copy");
                assert_eq!(writes.len() as u64, case["writes"].as_u64().expect("writes"), "{case}");
                let after = writes.iter().fold(model, |model, mutation| apply_model_mutation(&model, mutation).expect("a match applies"));
                assert_eq!(after.properties.get(target), after.properties.get(source), "{case}");
            }
        }
    }
}
