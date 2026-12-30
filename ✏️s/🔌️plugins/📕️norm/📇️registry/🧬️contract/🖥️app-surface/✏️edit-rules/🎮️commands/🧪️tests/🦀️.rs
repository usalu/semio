//! 🧪️ Atomic typed edit staging and semantic admission laws.

use super::*;
use semio_framework_value::DslValue;

#[path = "🧫️model/🦀️.rs"]
pub(crate) mod model;

#[test]
fn sibling_writes_replay_against_the_preceding_typed_parent() {
    use semio_framework_value::FromValue;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/🪆️nested-edit/🧫️cases/🔣️.json")).expect("language-neutral cases");
    let bundle = &fixture["bundle"];
    let source = model::Document::from_value(DslValue::from(&bundle["document"])).expect("typed source");
    let writes: Vec<_> = bundle["writes"].as_array().expect("writes").iter().map(|write| FieldWrite { path: write["path"].as_str().expect("path").to_owned(), value: DslValue::from(&write["value"]) }).collect();
    let operations = resolve_set_fields(&source, &writes, model::resolve).expect("typed bundle");
    let expected = model::Document::from_value(DslValue::from(&bundle["expected"])).expect("typed expected output");
    assert_eq!(model::replay(&source, &operations), expected);
    assert_eq!(source, model::document());
    let mut oracle = bundle["document"].clone();
    for write in bundle["writes"].as_array().expect("writes") {
        *oracle.pointer_mut(write["pointer"].as_str().expect("JSON Pointer")).expect("existing target") = write["value"].clone();
    }
    assert_eq!(semio_framework_value::ToValue::to_value(&model::replay(&source, &operations)), DslValue::from(&oracle));
}

#[test]
fn a_number_typed_into_a_count_field_reaches_the_family_as_a_count() {
    let source = model::document();
    let reaching = |typed: f64| {
        let mut seen = None;
        let _ = handle_set_field(&source, "configuration.count", DslValue::float(typed), |_, edit| {
            if let NormEdit::SetField { value, .. } = edit { seen = Some(value.clone()) }
            Err::<Vec<model::Operation>, String>("observed".into())
        });
        seen
    };
    assert_eq!(reaching(6.0), Some(DslValue::uint(6)));
    assert_eq!(reaching(0.0), Some(DslValue::uint(0)));
    assert_eq!(reaching(0.5), None);
}

#[test]
fn a_count_refuses_what_it_cannot_hold_with_a_sentence_and_keeps_every_other_kind() {
    use semio_framework_value::DslValue;
    for typed in [4.5, -1.0, 1e300] {
        let refused = coerce_like("studs", &DslValue::uint(1), &DslValue::float(typed)).unwrap_err();
        assert!(refused.contains("“studs” takes whole numbers only") && refused.contains(" / „studs“ nimmt nur ganze Zahlen"), "{refused}");
        assert_eq!(unresolved(refused).code.0, "norm.editor.whole-number");
    }
    let too_large = name_the_range("lanes", &DslValue::uint(300), "newLanes.expected an exact u8 integer, found UInt(300)".into());
    assert!(too_large.contains("from 0 to 255; 300 was entered"), "{too_large}");
    assert_eq!(coerce_like("n", &DslValue::Null, &DslValue::float(6.0)), Ok(DslValue::uint(6)));
    assert_eq!(coerce_like("n", &DslValue::Null, &DslValue::float(0.5)), Ok(DslValue::float(0.5)));
    assert_eq!(coerce_like("flag", &DslValue::Bool(false), &DslValue::float(1.0)), Ok(DslValue::Bool(true)));
    assert_eq!(coerce_like("kind", &DslValue::String("a".into()), &DslValue::String("b".into())), Ok(DslValue::String("b".into())));
}

#[test]
fn typed_bundle_refuses_errors_and_fatals_but_preserves_warning_operations() {
    let source = model::document();
    let writes = [FieldWrite::number("configuration.a", 3.0), FieldWrite::number("configuration.b", 4.0)];
    for fatal in [false, true] {
        model::reset_retired();
        let mut calls = 0;
        let result = resolve_set_fields(&source, &writes, |document, edit| {
            calls += 1;
            if calls == 2 { return Ok(vec![if fatal { model::Operation::Fatal } else { model::Operation::Error }]) }
            model::resolve(document, edit)
        });
        assert!(result.is_err(), "semantic refusal must not emit a partial bundle");
        assert_eq!(model::retired(), 2, "every unissued operation retires through its domain owner");
        assert_eq!(source, model::document());
    }
    let operations = resolve_set_fields(&source, &writes, |document, edit| {
        model::resolve(document, edit).map(|operations| operations.into_iter().map(|operation| match operation { model::Operation::Replace(value) => model::Operation::Warning(value), other => other }).collect())
    }).expect("warnings remain admissible");
    assert_eq!(model::replay(&source, &operations).configuration, model::Configuration { a: 3.0, b: 4.0, count: 1 });
    assert!(operations.iter().all(|operation| matches!(operation, model::Operation::Warning(_))));
}

#[test]
fn public_typed_admission_keeps_exact_values_and_refuses_a_coercible_raw_draft() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/🪆️nested-edit/🧫️cases/🔣️.json")).expect("typed admission cases");
    for case in fixture["typedAdmission"].as_array().expect("typed admission cases") {
        model::reset_retired();
        let source = model::document();
        let raw = DslValue::from(&case["value"]);
        let edits = [NormEdit::SetField { path: "configuration.a".into(), value: DslValue::float(3.0) }, NormEdit::SetField { path: "configuration.count".into(), value: raw.clone() }];
        let mut observed = None;
        let result = resolve_norm_edits(&source, &edits, |document, edit| {
            if let NormEdit::SetField { path, value } = edit {
                if path == "configuration.count" {
                    assert_eq!(document.configuration.a, 3.0);
                    observed = Some(value.clone());
                }
            }
            model::resolve(document, edit)
        });
        assert_eq!(observed, Some(raw), "{}", case["name"]);
        assert_eq!(result.is_ok(), case["accept"].as_bool().expect("accept"), "{}", case["name"]);
        assert_eq!(model::retired(), usize::from(!case["accept"].as_bool().expect("accept")));
        if let Ok(operations) = result {
            let output = model::replay(&source, &operations);
            let mut oracle = serde_json::json!({"configuration":{"a":1.0,"b":2.0,"count":1}});
            *oracle.pointer_mut("/configuration/a").expect("a") = serde_json::json!(3.0);
            *oracle.pointer_mut("/configuration/count").expect("count") = case["count"].clone();
            assert_eq!(semio_framework_value::ToValue::to_value(&output), DslValue::from(&oracle));
        }
        assert_eq!(source, model::document());
    }
}

#[test]
fn ui_numeric_adaptation_precedes_exact_typed_admission() {
    let source = model::document();
    let fraction = [FieldWrite::number("configuration.a", 3.0), FieldWrite::number("configuration.count", 5.6)];
    let refused = resolve_set_fields(&source, &fraction, model::resolve).expect_err("a count is never rounded");
    assert!(refused.contains("“configuration.count” takes whole numbers only"), "{refused}");
    let writes = [FieldWrite::number("configuration.a", 3.0), FieldWrite::number("configuration.count", 6.0)];
    let operations = resolve_set_fields(&source, &writes, model::resolve).expect("UI numeric adaptation");
    assert_eq!(model::replay(&source, &operations).configuration, model::Configuration { a: 3.0, b: 2.0, count: 6 });
    assert_eq!(source, model::document());
}

#[test]
fn joint_remedies_share_atomic_apply_preview_and_fixture_output() {
    use semio_s_plugin_norm_compliance::{CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/🪆️nested-edit/🧫️cases/🩹️joint.json")).unwrap();
    let writes = fixture["writes"].as_array().unwrap();
    let paths: Vec<String> = writes.iter().map(|w| w["path"].as_str().unwrap().to_owned()).collect();
    let subject = SubjectRef::new("fixture", &paths[0], LocalizedCopy::new("Fixture", "Beispiel"));
    let mut builder = CheckResult::assess("joint", "fixture", ClauseId::new("fixture", "1", "1"), subject, LocalizedCopy::new("Joint", "Gemeinsam"));
    for write in writes {
        let subject = SubjectRef::new("fixture", write["path"].as_str().unwrap(), LocalizedCopy::new("Field", "Feld"));
        let mut remedy = Remedy::at_least(subject, Quantity::new(QuantityKind::Force, 1.0), Quantity::new(QuantityKind::Force, write["value"].as_f64().unwrap()), LocalizedCopy::new("Apply", "Anwenden"));
        remedy.options = paths.clone();
        builder = builder.remedy(remedy);
    }
    let mut report = CheckReport::default();
    report.push(builder.build());
    let tree = DslValue::from(&fixture["document"]);
    for index in 0..writes.len() {
        let edits = remedy_resolutions(&report, "joint", index, 0, &tree).unwrap();
        let edits: Vec<_> = edits.into_iter().map(|edit| match edit { RemedyEdit::Set { path, value } => NormEdit::SetField { path, value }, _ => panic!("numeric write") }).collect();
        let operations = resolve_norm_edits(&model::document(), &edits, model::resolve).unwrap();
        let actual = semio_framework_value::ToValue::to_value(&model::replay(&model::document(), &operations));
        let mut oracle = fixture["document"].clone();
        for write in writes { *oracle.pointer_mut(write["pointer"].as_str().unwrap()).unwrap() = write["value"].clone(); }
        assert_eq!(actual, DslValue::from(&oracle));
        assert_eq!(actual, DslValue::from(&fixture["expected"]));
        assert_eq!(preview_remedy(&report, &tree, "joint", index, 0).unwrap().writes.len(), writes.len());
        let mut changed = tree.clone();
        apply_remedy_edit(&report, "joint", index, 0, &mut changed).unwrap();
        assert_eq!(changed, actual);
    }
    report.checks[0].remedies.pop();
    let mut unchanged = tree.clone();
    assert!(apply_remedy_edit(&report, "joint", 0, 0, &mut unchanged).is_err());
    assert_eq!(unchanged, tree);
}

/// 🌡️ A temperature remedy carries K and writes the unit its target field stores.
#[test]
fn temperature_remedies_write_the_unit_their_field_stores() {
    use semio_s_plugin_norm_compliance::{CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/🌡️temperature-remedy/🔣️.json")).unwrap();
    let kelvin = |value: &serde_json::Value| Quantity::new(QuantityKind::Temperature, value.as_f64().unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let subject = SubjectRef::new("fixture", "temperature", LocalizedCopy::new("Temperature", "Temperatur"));
        let remedy = Remedy::at_most(subject.clone(), kelvin(&case["current"]), kelvin(&case["required"]), LocalizedCopy::new("Apply", "Anwenden"));
        let mut report = CheckReport::default();
        report.push(CheckResult::assess("t", "fixture", ClauseId::new("fixture", "1", "1"), subject, LocalizedCopy::new("Limit", "Grenze")).utilization(kelvin(&case["current"]), kelvin(&case["required"])).remedy(remedy).build());
        let tree = DslValue::from(&serde_json::json!({ "temperature": case["field"] }));
        let (_, written) = remedy_edit(&report, "t", 0, 0, &tree).unwrap();
        assert!((written.as_f64().unwrap() - case["written"].as_f64().unwrap()).abs() < 1e-9, "{}", case["name"]);
    }
}
