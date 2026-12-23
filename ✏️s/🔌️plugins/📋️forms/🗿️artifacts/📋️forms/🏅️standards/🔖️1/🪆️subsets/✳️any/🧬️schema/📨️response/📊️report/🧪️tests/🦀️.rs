use super::*;
use semio_framework_test_fixtures::fixture_text;

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("🧫️fixtures/🔣️.json")).unwrap()
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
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
