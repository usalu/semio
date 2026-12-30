//! 🧪️ Every bundled template validates, round-trips and is submitted with the shared answers, and replaces a form only after review as one undo step.

use crate::editor::forms::commands::set_active_example::{handle, SetActiveExample};
use crate::editor::forms::unit_tests::context::{close, forms_app, render};
use crate::editor::forms::FormsCommand;
use crate::editor::forms::FORMS_PLAY_BODY_CATALOGUE;
use crate::forms_config::FormsConfig;
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_form_snapshot_json, encode_form_snapshot_json, parse_forms_dsl, print_forms_dsl};
use crate::templates::{forms_template, localize_template, TEMPLATE_SOURCES};
use crate::FormsSnapshot;
use semio_framework_pack_json::{JsonMemberPolicy, Value};
use semio_framework_test_fixtures::fixture_text;
use semio_plugin::{ArtifactView, ConfigView};
use semio_ui_locale::Locale;

fn answers() -> &'static str {
    fixture_text!("../../../🖼️assets/🧩️templates/🧪️tests/🧫️fixtures/🔣️.json")
}

fn command(example_id: &str, locale: Locale) -> SetActiveExample {
    SetActiveExample { example_id: example_id.into(), language: Some(locale.as_str().into()), replace: None }
}

fn templated(id: &str, locale: Locale) -> FormsSnapshot {
    let template = forms_template(id, locale).expect("bundled template");
    let mut snapshot = crate::schema::empty_forms_snapshot();
    snapshot.title = Some(template.title.clone());
    snapshot.definition = template.definition.clone();
    snapshot
}

fn outcome(payload: &SetActiveExample, current: &FormsSnapshot) -> Result<usize, String> {
    let history = semio_plugin::HistoryView::empty();
    let config = FormsConfig::default();
    handle(payload, &ArtifactView::new(current, &history), &ConfigView { snapshot: &config, window: None }).map(|emit| emit.artifact_mutations.len()).map_err(|fault| format!("{fault:?}"))
}

#[test]
fn templates_validate_and_round_trip_in_both_languages() {
    for (id, _) in TEMPLATE_SOURCES {
        for locale in Locale::ALL {
            let snapshot = templated(id, locale);
            snapshot.validate().unwrap_or_else(|reason| panic!("{id} {locale}: {reason}"));
            assert_eq!(parse_forms_dsl(&print_forms_dsl(&snapshot)).expect("native text"), snapshot, "{id} {locale}");
            assert_eq!(decode_form_snapshot_json(&encode_form_snapshot_json(&snapshot)).expect("JSON"), snapshot, "{id} {locale}");
        }
        assert_ne!(templated(id, Locale::En).title, templated(id, Locale::De).title, "{id}");
    }
}

/// 🔮️ `serde_json` compares what was decoded with what the template says, so no authored field is dropped on the way.
#[test]
fn no_authored_field_is_lost() {
    fn numbers(value: serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
            serde_json::Value::Array(items) => serde_json::Value::Array(items.into_iter().map(numbers).collect()),
            serde_json::Value::Object(members) => serde_json::Value::Object(members.into_iter().map(|(key, item)| (key, numbers(item))).collect()),
            other => other,
        }
    }
    for (id, source) in TEMPLATE_SOURCES {
        for locale in Locale::ALL {
            let parsed = semio_framework_pack_json::parse(source, JsonMemberPolicy::Reject).expect("template JSON");
            let authored: serde_json::Value = serde_json::from_str(&localize_template(&parsed, locale).to_string()).expect("JSON");
            let decoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&forms_template(id, locale).expect("bundled template").definition)).expect("JSON");
            assert_eq!(numbers(decoded), numbers(authored["definition"].clone()), "{id} {locale}");
        }
    }
}

#[test]
fn sensible_answers_submit_and_missing_ones_are_named() {
    let fixture = semio_framework_pack_json::parse(answers(), JsonMemberPolicy::Reject).expect("fixture");
    for case in fixture.get("cases").and_then(Value::as_array).expect("cases") {
        let name = case.get("name").and_then(Value::as_str).expect("name");
        for locale in Locale::ALL {
            let template = forms_template(case.get("template").and_then(Value::as_str).expect("template"), locale).expect("bundled template");
            let prepare = |answers: &str| {
                let values: crate::playbook::PlaybookValues = semio_framework_pack_json::from_json_str(answers, JsonMemberPolicy::Reject).expect("answers");
                let prepared = crate::schema::response::prepare_response(&template.definition, &values, "response".into(), 1, "1".into());
                values.retire_cold();
                prepared
            };
            let ids = |key: &str| case.get(key).and_then(Value::as_array).expect("ids").iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>();
            let response = prepare(&localize_template(case.get("answers").expect("answers"), locale).to_string()).unwrap_or_else(|errors| panic!("{name} {locale}: {errors:?}"));
            assert_eq!(response.answers.iter().map(|answer| answer.question_id.clone()).collect::<Vec<_>>(), ids("submitted"), "{name}");
            let errors = prepare("{}").expect_err("an empty form is incomplete");
            assert_eq!(errors.iter().map(|error| error.question_id.clone()).collect::<Vec<_>>(), ids("missing"), "{name}");
            assert!(errors.iter().all(|error| error.code == "required"), "{name}");
        }
    }
}

#[test]
fn a_form_with_questions_is_replaced_only_after_review() {
    let current = templated("contact", Locale::En);
    let mut quiz = command("quiz", Locale::De);
    assert!(outcome(&quiz, &current).unwrap_err().contains("forms.template.review"));
    quiz.replace = Some(true);
    assert!(outcome(&quiz, &current).expect("reviewed replacement") > 0);
    assert!(outcome(&command("quiz", Locale::De), &crate::schema::empty_forms_snapshot()).expect("empty form applies at once") > 0);
    assert!(outcome(&SetActiveExample { example_id: "quiz".into(), language: None, replace: None }, &current).unwrap_err().contains("forms.template.language"));
    assert!(outcome(&command("onboarding", Locale::En), &current).unwrap_err().contains("forms.template.unknown"));
}

#[semio_framework_async_macros::async_test]
async fn applying_a_template_is_one_undo_step_with_its_pages_and_settings() {
    let mut app = forms_app().await;
    let projection = |app: &crate::editor::forms::unit_tests::context::FormsApp| {
        let snapshot = app.snapshot().expect("projection");
        (snapshot.title.clone(), snapshot.definition.clone())
    };
    let before = projection(&app.0);
    let template = forms_template("job-application", Locale::De).expect("bundled template");
    let after = (Some(template.title.clone()), template.definition.clone());
    semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, FormsCommand::SetActiveExample(SetActiveExample { replace: Some(true), ..command("job-application", Locale::De) }), projection, before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_catalogue_offers_every_template() {
    let mut app = forms_app().await;
    let json = render(&mut app, FORMS_PLAY_BODY_CATALOGUE).await;
    for (id, _) in TEMPLATE_SOURCES {
        assert!(json.contains(&format!("forms-play-catalogue.template.{id}")), "{id}");
    }
    close(&mut app);
}
