use crate::FormQuestion;
use semio_framework_pack_json::Value;
use crate::question_extensions::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn extension_render_inputs_match_shared_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for item in vectors["cases"].as_array().unwrap() {
        let question: FormQuestion = semio_framework_pack_json::from_json_str(&item["question"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let values = semio_framework_pack_json::parse(&item["values"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let target = &item["target"];
        let surface = if target["surface"] == "blueprint" {
            ExtensionSurface::Blueprint
        } else if target.get("windowId").is_none() {
            ExtensionSurface::View
        } else {
            ExtensionSurface::Try { window_id: target["windowId"].as_str().unwrap(), window_kind_id: target["windowKindId"].as_str().unwrap() }
        };
        let result = render_payload(&question, values.as_object().unwrap(), "forms-play", surface, item["interactive"].as_bool().unwrap());
        let actual: serde_json::Value = serde_json::from_str(&result.to_string()).unwrap();
        assert_eq!(actual, item["expected"], "{}", item["name"]);
    }
}

fn registry_vectors() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../🧩️extensions/🧪️tests/🧫️fixtures/🔣️registry.json")).unwrap()
}

#[test]
fn contributions_resolve_by_plugin_id_and_every_refused_one_is_named() {
    let vectors = registry_vectors();
    let registry = question_kind_registry(&semio_framework::parse_contributions(&vectors["contributions"].to_string()));
    let kinds: Vec<_> = registry.kinds.iter().map(|row| serde_json::json!({ "pluginId": row.plugin_id, "questionKind": row.contribution.question_kind })).collect();
    assert_eq!(serde_json::Value::from(kinds), vectors["expected"]["kinds"]);
    let problems: Vec<_> = registry.problems.iter().map(|problem| {
        let mut row = serde_json::json!({ "code": problem.code.as_str(), "pluginId": problem.plugin_id });
        if let Some(kind) = &problem.question_kind { row["questionKind"] = kind.clone().into(); }
        if let Some(winner) = &problem.winner { row["winner"] = winner.clone().into(); }
        row
    }).collect();
    assert_eq!(serde_json::Value::from(problems), vectors["expected"]["problems"]);
}

#[test]
fn extension_answers_are_parameter_objects() {
    for item in registry_vectors()["answers"].as_array().unwrap() {
        let question: FormQuestion = semio_framework_pack_json::from_json_str(&serde_json::json!({ "id": "q", "label": "Q", "kind": item["kind"], "required": item["required"] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let value = semio_framework_pack_json::parse(&item["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let error = crate::schema::validation::answer_error(&question, &semio_s_artifact_forms_forms_snapshot::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(&value));
        assert_eq!(error.as_ref().map(|error| error.code.as_str()), item["code"].as_str(), "{}", item["name"]);
    }
}
