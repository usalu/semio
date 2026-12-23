use super::*;
use flow_extension_sdk::evaluate_json;
use neural_engine::{inject_channel_defaults, ColdOwner, Dictionary, OperatorInfo};
use semio_framework_pack_json::{self as json, Value as Json};
use semio_framework_value::{FromValue, ToValue};

fn parse(text: &str) -> Json {
    json::parse(text, json::JsonMemberPolicy::Reject).unwrap()
}

fn cases() -> Vec<Json> {
    parse(include_str!("../🧫️fixtures/🔣️.json")).get("cases").and_then(Json::as_array).unwrap().to_vec()
}

fn dictionary(value: &Json) -> Dictionary {
    Dictionary::from_value(json::to_dsl_value(value)).unwrap()
}

fn text_of<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("{key} is missing"))
}

pub(super) fn assert_value(actual: &Json, expected: &Json, partial: bool, context: &str) {
    if let Some(expected) = expected.as_object() {
        let actual = actual.as_object().unwrap_or_else(|| panic!("{context}: expected an object"));
        if !partial {
            assert_eq!(actual.len(), expected.len(), "{context}: {actual:?}");
        }
        for (key, value) in expected.iter() {
            assert_value(actual.get(key).unwrap_or_else(|| panic!("{context}: output lacks {key}")), value, partial, context);
        }
    } else if let (Some(expected), Some(actual)) = (expected.as_f64(), actual.as_f64()) {
        assert!((actual - expected).abs() <= 1e-9 * expected.abs().max(1.0), "{context}: {actual} differs from {expected}");
    } else {
        assert_eq!(actual, expected, "{context}");
    }
}

fn is_component(info: &OperatorInfo) -> bool {
    info.group.first().is_some_and(|group| group == "Schemas")
}

#[test]
fn every_shared_case_matches_the_registry() {
    let registry = ColdOwner::new(module_registry());
    for case in cases() {
        let operator = text_of(&case, "operator");
        let context = format!("{operator} {}", json::to_string(case.get("input").unwrap()));
        let outcome = registry.dispatch_cold(operator, dictionary(case.get("input").unwrap()));
        match (case.get("output"), outcome) {
            (Some(expected), Ok(output)) => assert_value(&json::from_dsl_value(&output.to_value()), expected, case.get("partial").is_some(), &context),
            (Some(_), Err(error)) => panic!("{context}: {error}"),
            (None, Ok(_)) => panic!("{context}: must be refused"),
            (None, Err(error)) => assert!(error.to_string().contains(text_of(&case, "error")), "{context}: {error}"),
        }
    }
}

#[test]
fn every_operator_has_normal_edge_and_refusal_cases() {
    let cases = cases();
    let registry = ColdOwner::new(module_registry());
    for info in registry.operator_infos() {
        let kinds: Vec<&str> = cases.iter().filter(|case| text_of(case, "operator") == info.id).map(|case| text_of(case, "kind")).collect();
        let required: &[&str] = if is_component(info) || info.group.iter().any(|group| group == "Constants") { &["normal"] } else { &["normal", "edge", "refusal"] };
        for kind in required {
            assert!(kinds.contains(kind), "{} has no {kind} case", info.id);
        }
    }
}

#[test]
fn every_operator_and_channel_is_translated() {
    let translations = parse(include_str!("../../🌐️translations/🔣️.json"));
    let translations = translations.as_object().unwrap();
    let registry = ColdOwner::new(module_registry());
    assert_eq!(translations.len(), registry.operator_infos().len(), "a translation has no operator or an operator has none");
    let check = |entry: &Json, id: &str, context: &str| {
        for language in ["en", "de"] {
            let text = text_of(entry, language);
            assert!(!text.is_empty() && text != id, "{context} {language}");
        }
    };
    for info in registry.operator_infos() {
        let entry = translations.get(&info.id).unwrap_or_else(|| panic!("{} is not translated", info.id));
        check(entry.get("name").unwrap(), &info.id, &info.id);
        check(entry.get("summary").unwrap(), &info.id, &info.id);
        check(entry.get("group").unwrap(), "", &format!("{} group", info.id));
        let channels = entry.get("channels").and_then(Json::as_object).unwrap();
        for channel in info.inputs.iter().chain(&info.outputs) {
            let translated = channels.get(&channel.name).unwrap_or_else(|| panic!("{} {} is not translated", info.id, channel.name));
            check(translated, "", &format!("{} {}", info.id, channel.name));
        }
        assert!(channels.iter().all(|(name, _)| info.inputs.iter().chain(&info.outputs).any(|channel| channel.name == *name)), "{} translates an unknown channel", info.id);
    }
}

#[test]
fn every_operator_has_an_icon_value_types_and_unique_short_names() {
    let registry = ColdOwner::new(module_registry());
    let mut icons = std::collections::BTreeSet::new();
    for info in registry.operator_infos() {
        assert!(info.icon.starts_with("emoji:"), "{}", info.id);
        assert!(!info.group.is_empty(), "{}", info.id);
        if !is_component(info) {
            assert!(icons.insert(info.icon.clone()), "{} shares its icon {}", info.id, info.icon);
            assert!(info.summary.chars().count() <= 80 && info.summary.ends_with('.'), "{}", info.id);
        }
        for side in [&info.inputs, &info.outputs] {
            for (at, channel) in side.iter().enumerate() {
                assert!(!channel.value_types.is_empty(), "{} {}", info.id, channel.name);
                assert_eq!(channel.value_types.iter().any(|schema| schema == "list"), !channel.item_types.is_empty() || channel.name == "errors", "{} {}", info.id, channel.name);
                assert!(channel.code.chars().count() <= 2 && channel.abbreviation.chars().count() <= 4, "{} {}", info.id, channel.name);
                for other in &side[at + 1..] {
                    assert!(channel.code != other.code && channel.abbreviation != other.abbreviation && channel.name != other.name && channel.full_name != other.full_name, "{} {} and {}", info.id, channel.name, other.name);
                }
            }
        }
        assert!(info.outputs.iter().all(|output| info.inputs.iter().all(|input| input.name != output.name)), "{} reuses an input name", info.id);
    }
}

#[test]
fn a_freshly_placed_operator_shows_a_result_unless_it_needs_a_list() {
    const NEEDS_A_LIST: [&str; 8] = ["math.mean", "math.median", "math.variance", "math.standardDeviation", "math.minimumOf", "math.maximumOf", "math.histogram", "math.addVariadic"];
    let registry = ColdOwner::new(module_registry());
    for info in registry.operator_infos().filter(|info| !is_component(info)) {
        let mut input = inject_channel_defaults(Dictionary::new(), info);
        for channel in &info.inputs {
            if channel.value_types.iter().any(|schema| schema == "list") {
                input = input.insert(channel.name.clone(), neural_engine::Value::Dictionary(Dictionary::with_schema("list")));
            }
        }
        let outcome = registry.dispatch_cold(&info.id, input);
        assert_eq!(outcome.is_err(), NEEDS_A_LIST.contains(&info.id.as_str()), "{}: {:?}", info.id, outcome.err().map(|error| error.to_string()));
    }
}

#[test]
fn manifest_lists_math_operators_and_schemas() {
    let manifest = extension_manifest_json();
    for expected in ["flow.extension", "math.vector", "math.domain", "math.expression", "Addieren", "formula"] {
        assert!(manifest.contains(expected), "{expected}");
    }
}

#[test]
fn evaluate_json_adds_numbers() {
    let registry = ColdOwner::new(module_registry());
    let output = parse(&evaluate_json(&registry, "math.add", r#"{"a":{"$schema":"number","value":2},"b":{"$schema":"number","value":1}}"#));
    assert_value(&output, &parse(r#"{"sum":{"$schema":"number","value":3}}"#), false, "math.add");
}

#[path = "⏱️retained.rs"]
mod retained_math;

#[test]
fn no_operator_answers_inside_the_turn_that_asked() {
    let registry = neural_engine::ColdOwner::new(module_registry());
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}
