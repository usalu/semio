//! 🧪️ Shared vectors for relinking duplicated and pasted form content.

use super::{Clipboard, FormMutation, FormStep, bulk_options, duplication, insertion_point, pasting, removal, resolve_selection, step_insert_index};
use serde_json::Value;

fn decode_items<T: semio_framework_value::FromValue>(items: &Value) -> Vec<T> {
    items.as_array().into_iter().flatten().map(|value| {
        semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
    }).collect()
}

#[test]
fn shared_reference_copy_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row.get("steps").is_some()) {
        let steps: Vec<FormStep> = decode_items(&row["steps"]);
        let selection = resolve_selection(&steps, &decode_items(&row["selected"]));
        let mut id = 0;
        let mut next_id = |_: &str| { id += 1; format!("n{id}") };
        let events = match row["op"].as_str().unwrap() {
            "duplicate" => duplication(&steps, &selection, &mut next_id),
            "paste" => pasting(&steps, &selection, &Clipboard {
                steps: decode_items(&row["clipboard"]["steps"]),
                questions: decode_items(&row["clipboard"]["questions"]),
            }, &mut next_id),
            op => panic!("unsupported copy vector: {op}"),
        };
        assert_eq!(events, decode_items::<FormMutation>(&row["events"]), "{}", row["name"]);
    }
}

#[test]
fn shared_bulk_placement() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let row = &fixture["placementScale"];
    let number = |name: &str| row[name].as_u64().unwrap() as usize;
    let sample: Vec<FormStep> = decode_items(&fixture["steps"]);
    let steps: Vec<_> = (0..number("stepCount")).map(|page| {
        let blocks = (0..number("questionsPerStep")).map(|index| {
            let mut question = sample[0].blocks[0].clone();
            question.id = format!("{page}-{index}");
            question
        }).collect();
        FormStep { id: format!("page-{page}"), title: String::new(), description: None, condition: None, blocks }
    }).collect();
    let selected: Vec<_> = steps.iter().flat_map(|step| step.blocks.iter().map(|question| question.id.clone())).collect();
    let selection = resolve_selection(&steps, &selected);
    assert_eq!(insertion_point(&steps, &selection, row["target"].as_str()), (row["stepId"].as_str().map(str::to_string), Some(number("index"))));
    assert_eq!(step_insert_index(&steps, &selection), Some(number("stepIndex")));
    let deletions = removal(&steps, &selection);
    assert_eq!(deletions.len(), selected.len());
    for (event, question) in deletions.iter().zip(&selected) {
        let FormMutation::DeleteBlock(block) = event else { panic!("expected question deletion"); };
        assert_eq!(&block.id, question);
    }
}

#[test]
fn shared_bulk_entry() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let options = decode_items(&fixture["options"]);
    for row in fixture["bulk"].as_array().unwrap() {
        let result = bulk_options(&options, row["text"].as_str().unwrap());
        match row["error"].as_str() {
            Some(error) => assert_eq!(result.unwrap_err(), error, "{}", row["name"]),
            None => assert_eq!(result.unwrap(), decode_items(&row["expected"]), "{}", row["name"]),
        }
    }
}
