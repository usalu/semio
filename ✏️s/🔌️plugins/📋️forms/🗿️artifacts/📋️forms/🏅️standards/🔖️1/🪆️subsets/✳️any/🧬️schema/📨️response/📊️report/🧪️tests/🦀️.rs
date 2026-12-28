use super::*;
use semio_framework_test_fixtures::fixture_text;
const _: &[u8] = include_bytes!("🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../📨️response/📊️report/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn shared_piped_column_labels_preserve_first_match() {
    let fixture = fixture();
    let case = &fixture["previewColumns"];
    let definition: FormsDefinition = decode(&case["definition"]);
    let columns = definition_columns(&definition);
    let actual: Vec<_> = columns.iter().map(|column| serde_json::json!({ "id": column.id.as_str(), "label": column.label.as_str() })).collect();
    assert_eq!(actual, case["expected"].as_array().unwrap().clone());
}

/// 🧮️ The shared report fixture, also run by the TypeScript twin, holds step by step and at once.
#[test]
fn shared_report_fixture_matches_incrementally_and_at_once() {
    let fixture = fixture();
    let definition: FormsDefinition = decode(&fixture["definition"]);
    let responses: Vec<FormsResponse> = fixture["responses"].as_array().unwrap().iter().map(decode).collect();
    for case in fixture["cases"].as_array().unwrap() {
        let words = ReportWords { yes: case["words"]["yes"].as_str().unwrap(), no: case["words"]["no"].as_str().unwrap(), signature: case["words"]["signature"].as_str().unwrap(), day_first: case["words"]["dayFirst"].as_bool().unwrap() };
        let query = ReportQuery { search: case["query"]["search"].as_str().unwrap().into(), sort: case["query"]["sort"].as_str().unwrap().into(), descending: case["query"]["descending"].as_bool().unwrap() };
        let whole = report(&definition, &responses, query.clone(), &words);
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&whole)).unwrap();
        assert_eq!(actual["matched"], case["matched"], "{}", case["name"]);
        for expected in case["questions"].as_array().unwrap() {
            let question = actual["questions"].as_array().unwrap().iter().find(|question| question["id"] == expected["id"]).unwrap();
            for (member, value) in expected.as_object().unwrap() {
                match value.as_object().filter(|_| member == "number") {
                    Some(numbers) => numbers.iter().for_each(|(name, number)| assert_eq!(question["number"][name].as_f64(), number.as_f64(), "{} {name}", case["name"])),
                    None if member == "bars" => assert_eq!(question["bars"].as_array().unwrap().iter().map(|bar| (bar["label"].as_str().unwrap().to_string(), bar["count"].as_u64().unwrap())).collect::<Vec<_>>(), value.as_array().unwrap().iter().map(|bar| (bar["label"].as_str().unwrap().to_string(), bar["count"].as_u64().unwrap())).collect::<Vec<_>>(), "{}", case["name"]),
                    None => assert_eq!(&question[member], value, "{} {member}", case["name"]),
                }
            }
        }
        let mut builder = ReportBuilder::new(&definition, query, &words);
        while !builder.advance(&responses, &words, 1) {}
        assert_eq!(builder.finish(), whole, "{}", case["name"]);
    }
    for case in fixture["timestamps"].as_array().unwrap() {
        let at = case["milliseconds"].as_u64().unwrap();
        assert_eq!(iso_timestamp(at), case["iso"].as_str().unwrap());
        assert_eq!(readable_timestamp(at, false), case["en"].as_str().unwrap());
        assert_eq!(readable_timestamp(at, true), case["de"].as_str().unwrap());
    }
}

#[test]
fn shared_ordered_prefixes_preserve_stable_ties() {
    let fixture = fixture();
    let case = &fixture["orderedPrefixes"];
    let definition: FormsDefinition = decode(&serde_json::json!({ "steps": [] }));
    let responses: Vec<FormsResponse> = case["timestamps"].as_array().unwrap().iter().enumerate()
        .map(|(index, at)| decode(&serde_json::json!({ "id": index.to_string(), "submittedAt": at, "definitionVersion": "v", "answers": [] })))
        .collect();
    let words = ReportWords { yes: "Yes", no: "No", signature: "Signed", day_first: false };
    for (descending, name) in [(false, "ascending"), (true, "descending")] {
        for (index, expected) in case[name].as_array().unwrap().iter().enumerate() {
            let positions: Vec<u32> = expected.as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
            let query = ReportQuery { descending, ..Default::default() };
            assert_eq!(report(&definition, &responses[..=index], query, &words).matched, positions);
        }
    }
}

#[test]
fn many_distinct_numbers_fall_into_equal_width_bins() {
    let fixture = fixture();
    let definition: FormsDefinition = semio_framework_pack_json::from_json_str(r#"{"steps":[{"id":"s","title":"S","blocks":[{"id":"n","label":"N","kind":"number"}]}]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let responses: Vec<FormsResponse> = fixture["histogram"]["values"].as_array().unwrap().iter().enumerate()
        .map(|(index, value)| decode(&serde_json::json!({ "id": format!("h{index}"), "submittedAt": index, "definitionVersion": "v", "answers": [{ "questionId": "n", "label": "N", "kind": "number", "value": value }] })))
        .collect();
    let words = ReportWords { yes: "Yes", no: "No", signature: "Signed", day_first: false };
    let summary = report(&definition, &responses, ReportQuery::default(), &words);
    let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&summary.questions[0].bars)).unwrap();
    assert_eq!(actual, fixture["histogram"]["bars"]);
}

#[test]
fn finite_extreme_statistics_and_histograms() {
    let fixture = fixture();
    let definition: FormsDefinition = semio_framework_pack_json::from_json_str(r#"{"steps":[{"id":"s","title":"S","blocks":[{"id":"n","label":"N","kind":"number"}]}]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let words = ReportWords { yes: "Yes", no: "No", signature: "Signed", day_first: false };
    for case in fixture["extremeNumbers"].as_array().unwrap() {
        let responses: Vec<FormsResponse> = case["values"].as_array().unwrap().iter().enumerate()
            .map(|(index, value)| decode(&serde_json::json!({ "id": format!("h{index}"), "submittedAt": index, "definitionVersion": "v", "answers": [{ "questionId": "n", "label": "N", "kind": "number", "value": value }] })))
            .collect();
        let summary = report(&definition, &responses, ReportQuery::default(), &words);
        let question = &summary.questions[0];
        let number = question.number.as_ref().unwrap();
        assert_eq!(number.average, case["average"].as_f64().unwrap(), "{}", case["name"]);
        assert_eq!(number.median, case["median"].as_f64().unwrap(), "{}", case["name"]);
        assert_eq!(question.bars.iter().map(|bar| bar.count).collect::<Vec<_>>(), case["counts"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap() as u32).collect::<Vec<_>>(), "{}", case["name"]);
        assert!(question.bars.iter().all(|bar| !bar.label.contains("inf") && !bar.label.contains("NaN")));
        assert!(question.bars.iter().all(|bar| bar.label.len() < 80));
        assert_eq!(question.bars.iter().map(|bar| &bar.label).collect::<std::collections::HashSet<_>>().len(), question.bars.len());
        if let Some(labels) = case["labels"].as_array() {
            assert_eq!(question.bars.iter().map(|bar| bar.label.as_str()).collect::<Vec<_>>(), labels.iter().map(|label| label.as_str().unwrap()).collect::<Vec<_>>());
        }
    }
}

#[test]
fn exact_integer_answers_display_and_sort_with_mixed_numbers() {
    use semio_framework_value::Number;
    let fixture = fixture();
    let case = &fixture["exactAnswerOrder"];
    let definition: FormsDefinition = semio_framework_pack_json::from_json_str(r#"{"steps":[{"id":"s","title":"S","blocks":[{"id":"n","label":"N","kind":"number"}]}]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let words = ReportWords { yes: "Yes", no: "No", signature: "Signed", day_first: false };
    let column = definition_columns(&definition).remove(0);
    let responses: Vec<FormsResponse> = case["values"].as_array().unwrap().iter().enumerate().map(|(index, item)| {
        let text = item["value"].as_str().unwrap();
        let number = match item["kind"].as_str().unwrap() {
            "uint" => Number::UInt(text.parse().unwrap()),
            "int" => Number::Int(text.parse().unwrap()),
            _ => Number::Float(text.parse().unwrap()),
        };
        let value = DslValue::Number(number);
        if item["kind"] != "float" { assert_eq!(answer_text(&column, &value, &words), text); }
        let mut response: FormsResponse = decode(&serde_json::json!({ "id": format!("n{index}"), "submittedAt": index, "definitionVersion": "v", "answers": [{ "questionId": "n", "label": "N", "kind": "number", "value": 0 }] }));
        response.answers[0].value = value;
        response
    }).collect();
    for (descending, key) in [(false, "ascending"), (true, "descending")] {
        let query = ReportQuery { sort: "n".into(), descending, ..Default::default() };
        assert_eq!(report(&definition, &responses, query, &words).matched, serde_json::from_value::<Vec<u32>>(case[key].clone()).unwrap());
    }
}

#[test]
fn wide_integer_ranges_and_histograms_are_exact() {
    use semio_framework_value::Number;
    let fixture = fixture();
    let definition: FormsDefinition = semio_framework_pack_json::from_json_str(r#"{"steps":[{"id":"s","title":"S","blocks":[{"id":"n","label":"N","kind":"number"}]}]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let words = ReportWords { yes: "Yes", no: "No", signature: "Signed", day_first: false };
    for case in fixture["wideIntegers"].as_array().unwrap() {
        let responses: Vec<FormsResponse> = case["values"].as_array().unwrap().iter().enumerate().map(|(index, item)| {
            let text = item.as_str().unwrap();
            let number = if index == 0 && case["firstFloat"].as_bool().unwrap_or(false) { Number::Float(text.parse().unwrap()) } else { text.parse::<i64>().map(Number::Int).unwrap_or_else(|_| Number::UInt(text.parse().unwrap())) };
            let mut response: FormsResponse = decode(&serde_json::json!({ "id": format!("n{index}"), "submittedAt": index, "definitionVersion": "v", "answers": [{ "questionId": "n", "label": "N", "kind": "number", "value": 0 }] }));
            response.answers[0].value = DslValue::Number(number);
            response
        }).collect();
        let report = report(&definition, &responses, ReportQuery::default(), &words);
        let question = &report.questions[0];
        let number = question.number.as_ref().unwrap();
        assert_eq!(number.min_text, case["minText"].as_str().unwrap());
        assert_eq!(number.max_text, case["maxText"].as_str().unwrap());
        let transport: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(number)).unwrap();
        assert_eq!(transport["minText"], case["minText"]);
        assert_eq!(transport["maxText"], case["maxText"]);
        assert_eq!(&decode::<NumberSummary>(&transport), number);
        let bars: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&question.bars)).unwrap();
        assert_eq!(bars, case["bars"], "{}", case["name"]);
    }
}
