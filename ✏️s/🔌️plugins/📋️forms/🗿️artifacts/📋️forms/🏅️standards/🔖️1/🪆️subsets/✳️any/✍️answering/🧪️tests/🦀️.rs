//! 🧪️ The shared answering fixtures run against the Rust core.
use super::{apply_answer, navigate, pages, phase, render, AnswerState, Change, Command, Edit, Navigation, Phase};
use crate::playbook::PlaybookValues;
use crate::schema::definition::{FormsDefinition, FormsSettings};
use crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl;
use crate::FormQuestion;
use semio_framework_pack_json::{JsonMemberPolicy, Value};

fn fixture() -> Value { semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️.json"), JsonMemberPolicy::Reject).expect("answering fixture") }
fn member<'a>(value: &'a Value, key: &str) -> Option<&'a Value> { value.as_object().and_then(|object| object.get(key)) }
fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] { member(value, key).and_then(Value::as_array).map(Vec::as_slice).expect(key) }
fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> { member(value, key).and_then(Value::as_str) }
fn number(value: &Value, key: &str) -> u32 { member(value, key).and_then(Value::as_f64).unwrap_or(0.0) as u32 }
fn flag(value: &Value, key: &str) -> bool { member(value, key).and_then(Value::as_bool).unwrap_or(false) }
fn typed<T: semio_framework_value::FromValue>(value: &Value) -> T { semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(value), JsonMemberPolicy::Reject).expect("fixture record") }
fn values(entry: &Value) -> PlaybookValues { member(entry, "values").and_then(Value::as_object).expect("values").iter().map(|(key, value)| (key.to_string(), value_to_dsl(value))).collect() }
fn definition() -> FormsDefinition { typed(member(&fixture(), "definition").expect("definition")) }
fn state(value: &Value) -> AnswerState {
    AnswerState { current_step_index: number(value, "currentStepIndex"), current_page: number(value, "currentPage"), started: flag(value, "started"), reviewing: flag(value, "reviewing"), attempted: flag(value, "attempted"), pending: false }
}

#[test]
fn phases() {
    for entry in list(&fixture(), "phases") {
        let mut definition = definition();
        if let Some(settings) = member(entry, "settings") {
            let base = definition.settings.take().unwrap_or_default();
            let patch: FormsSettings = typed(settings);
            definition.settings = Some(FormsSettings { closed: patch.closed, response_limit: patch.response_limit, ..base });
        }
        let raw = member(entry, "state").expect("state");
        let pending = text(raw, "submittedResponseId").is_some() && member(entry, "committed").and_then(Value::as_bool) == Some(false);
        let submitted = text(raw, "submittedResponseId").is_some() && !pending;
        let answers = values(entry);
        let result = phase(&definition, &AnswerState { pending, ..state(raw) }, &answers, number(entry, "responses") as usize, submitted);
        answers.retire_cold();
        let expect = member(entry, "expect").expect("expect");
        let expected = match text(expect, "phase").expect("phase") {
            "submitted" => Phase::Submitted,
            "sending" => Phase::Sending,
            "closed" => Phase::Closed,
            "limit" => Phase::Limit,
            "empty" => Phase::Empty,
            "welcome" => Phase::Welcome,
            "review" => Phase::Review,
            _ => Phase::Step { index: number(expect, "stepIndex") as usize, position: number(expect, "position") as usize, total: number(expect, "total") as usize },
        };
        assert_eq!(result, expected, "{:?}", text(entry, "name"));
    }
}

#[test]
fn navigation() {
    let definition = definition();
    for entry in list(&fixture(), "navigation") {
        let invalid: Vec<&str> = list(entry, "invalid").iter().filter_map(Value::as_str).collect();
        let command = match text(entry, "command") { Some("next") => Command::Next, Some("previous") => Command::Previous, _ => Command::Submit };
        let target = member(entry, "target").and_then(|target| text(target, "stepId"));
        let answers = values(entry);
        let result = navigate(&definition, &state(member(entry, "state").expect("state")), &answers, command, target, 0, &mut |index| {
            vec![super::visible_questions(&definition.steps[index], &answers).iter().any(|question| invalid.contains(&question.id.as_str()))]
        });
        let expect = member(entry, "expect").expect("expect");
        let expected = if expect.as_str() == Some("commit") { Navigation::Commit } else { Navigation::Move(state(expect)) };
        assert_eq!(result, expected, "{:?}", text(entry, "name"));
        answers.retire_cold();
    }
}

#[test]
fn paging() {
    for entry in list(&fixture(), "paging") {
        let costs: Vec<usize> = list(entry, "costs").iter().filter_map(Value::as_f64).map(|cost| cost as usize).collect();
        let expected: Vec<(usize, usize)> = list(entry, "expect").iter().filter_map(Value::as_array).map(|pair| (pair[0].as_f64().unwrap_or(0.0) as usize, pair[1].as_f64().unwrap_or(0.0) as usize)).collect();
        assert_eq!(pages(&costs, number(entry, "budget") as usize), expected);
    }
}

#[test]
fn edits() {
    for entry in list(&fixture(), "edits") {
        let mut raw = member(entry, "question").expect("question").as_object().expect("question object").clone();
        raw.insert("id".to_string(), Value::from("q".to_string()));
        raw.insert("label".to_string(), Value::from("Q".to_string()));
        if let Some(options) = raw.get("options").and_then(Value::as_array) {
            let options = options.iter().map(|option| {
                let mut option = option.as_object().expect("option").clone();
                option.insert("label".to_string(), Value::from("Option".to_string()));
                Value::Object(option)
            }).collect();
            raw.insert("options".to_string(), Value::Array(options));
        }
        let question: FormQuestion = typed(&Value::Object(raw));
        let change = member(entry, "change").expect("change");
        let change = Change { value: member(change, "value").cloned(), option: text(change, "option").map(str::to_string), param_key: text(change, "paramKey").map(str::to_string), operation: text(change, "operation").map(str::to_string) };
        let Edit::Value(result) = apply_answer(&question, member(entry, "current").cloned().unwrap_or(Value::Null), change) else { panic!("unexpected bound: {:?}", text(entry, "name")) };
        assert_eq!(semio_framework_pack_json::to_string(&result), semio_framework_pack_json::to_string(member(entry, "expect").expect("expect")), "{:?}", text(entry, "name"));
    }
}

#[test]
fn messages() {
    for entry in list(&fixture(), "messages") {
        let code = text(entry, "code").expect("code");
        let kind = text(entry, "kind").expect("kind");
        assert_eq!(render::error_text(false, code, kind, text(entry, "bound"), text(entry, "message")), text(entry, "en").expect("en"));
        assert_eq!(render::error_text(true, code, kind, text(entry, "bound"), text(entry, "message")), text(entry, "de").expect("de"));
    }
}

#[test]
fn a_committed_text_input_value_is_read_from_either_transport() {
    for entry in list(&fixture(), "committed") {
        let joined = super::committed_text(&value_to_dsl(member(entry, "value").expect("value")));
        assert_eq!(joined.as_deref(), text(entry, "expect"), "{:?}", text(entry, "name"));
    }
}

#[test]
fn the_people_on_a_form_are_named_by_label_or_actor() {
    let peer = |label: Option<&str>| semio_plugin::app::PeerPresence { color: None, surface: None, interaction: None, label: label.map(str::to_string), presence_pack: None };
    let (ada, unnamed) = (peer(Some("Ada")), peer(None));
    let peers = || [("actor-1", &ada), ("actor-2", &unnamed)].into_iter();
    assert_eq!(super::also_here(peers(), false).as_deref(), Some("Also here: Ada, actor-2"));
    assert_eq!(super::also_here(peers(), true).as_deref(), Some("Auch hier: Ada, actor-2"));
    assert_eq!(super::also_here(std::iter::empty(), false), None);
    assert!(super::selected_by(peers(), "fields").is_empty());
}

#[test]
fn an_extension_the_host_cannot_offer_never_blocks() {
    let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::parse(include_str!("../../🧪️tests/🧫️fixtures/✅️validation/🔣️availability.json"), JsonMemberPolicy::Reject).unwrap();
    let steps: Vec<crate::FormStep> = member(&fixture, "steps").and_then(Value::as_array).unwrap().iter().map(typed).collect();
    for case in member(&fixture, "cases").and_then(Value::as_array).unwrap() {
        let offered: Vec<String> = member(case, "offered").and_then(Value::as_array).unwrap().iter().filter_map(Value::as_str).map(str::to_string).collect();
        let answers = values(case);
        let found: Vec<(String, String)> = super::failures(&steps[0], &answers, &offered).into_iter().map(|failure| (failure.question_id, failure.code)).collect();
        let expected: Vec<(String, String)> = member(case, "errors").and_then(Value::as_array).unwrap().iter().map(|error| (member(error, "questionId").and_then(Value::as_str).unwrap().to_string(), member(error, "code").and_then(Value::as_str).unwrap().to_string())).collect();
        assert_eq!(found, expected);
        answers.retire_cold();
    }
}

#[test]
fn images_without_sources_use_a_localized_placeholder() {
    for entry in list(&fixture(), "images") {
        let question: FormQuestion = typed(member(entry, "question").unwrap());
        for (german, language) in [(false, "en"), (true, "de")] {
            let form = render::Form { prefix: "test", german, bind: None, text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
            let value = Value::Null;
            let answer = render::Answer { value: &value, error: None, filter: "", offset: 0, column_offset: 0 };
            let node = render::render_question(&form, &question, &answer).unwrap();
            let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
            assert!(output.contains(text(entry, language).unwrap()), "{output}");
            assert!(!output.contains("data:image/png;base64,\""), "{output}");
        }
    }
}

#[test]
fn numeric_input_retains_exact_integers_and_refuses_overflow() {
    let rows = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️numeric-input.json"), JsonMemberPolicy::Reject).unwrap();
    let question: FormQuestion = typed(&semio_framework_pack_json::parse(r#"{"id":"q","label":"Q","kind":"number"}"#, JsonMemberPolicy::Reject).unwrap());
    for row in rows.as_array().unwrap() {
        let input = text(row, "input").unwrap();
        let Edit::Value(value) = apply_answer(&question, Value::Null, Change { value: Some(Value::from(input.to_string())), ..Default::default() }) else { panic!("unexpected bound") };
        assert_eq!(semio_framework_pack_json::to_string(&value), text(row, "expected").unwrap(), "{input}");
    }
}

#[test]
fn exact_default_and_stored_answer_rehydrate_the_number_control() {
    let question: FormQuestion = typed(&semio_framework_pack_json::parse(r#"{"id":"q","label":"Q","kind":"number","default":9007199254740993}"#, JsonMemberPolicy::Reject).unwrap());
    let form = render::Form { prefix: "test", german: false, bind: None, text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
    for value in [super::initial_answer(&question), semio_framework_pack_json::parse("9007199254740993", JsonMemberPolicy::Reject).unwrap()] {
        let answer = render::Answer { value: &value, error: None, filter: "", offset: 0, column_offset: 0 };
        let node = render::render_question(&form, &question, &answer).unwrap();
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(output.contains(r#""value":"9007199254740993""#), "{output}");
        assert!(output.contains(r#""commit":"numberText""#), "{output}");
    }
}

#[test]
fn wide_matrix_columns_keep_the_chosen_value_visible_on_every_page() {
    let fixture = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️matrix-columns.json"), JsonMemberPolicy::Reject).unwrap();
    let columns = (1..=number(&fixture, "columnCount")).map(|index| format!(r#"{{"value":"c{index}","label":"Choice {index:02}."}}"#)).collect::<Vec<_>>().join(",");
    for case in list(&fixture, "cases") {
        let clearable = flag(case, "clearable");
        let source = format!(r#"{{"id":"m","label":"Matrix","kind":"matrix","required":{},"rows":[{{"value":"row","label":"Row"}}],"options":[{columns}]}}"#, !clearable);
        let question: FormQuestion = typed(&semio_framework_pack_json::parse(&source, JsonMemberPolicy::Reject).unwrap());
        let chosen = number(case, "chosen");
        let value = semio_framework_pack_json::parse(&format!(r#"{{"row":"c{chosen}"}}"#), JsonMemberPolicy::Reject).unwrap();
        let bind = |command: &str, _: Vec<(&'static str, semio_ui_contract::UiValue)>| semio_plugin::ActionFactory::new("forms-test").action(command, None);
        let form = render::Form { prefix: "test", german: false, bind: Some(&bind), text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
        let answer = render::Answer { value: &value, error: None, filter: "", offset: 0, column_offset: number(case, "offset") as usize };
        let node = render::render_question(&form, &question, &answer).unwrap();
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        let choice = |index| format!("Choice {index:02}.");
        let first = number(case, "first");
        let last = number(case, "last");
        for index in (first..=last).chain([chosen]) { assert!(output.contains(&choice(index)), "{output}"); }
        assert!(!output.contains(&choice(number(case, "hidden"))), "{output}");
        assert_eq!(output.matches("Choice ").count(), (last - first + 2) as usize);
        assert_eq!(output.contains("Clear answer for Row"), clearable);
        assert_eq!(output.contains("Previous columns"), first > 1);
        assert_eq!(output.contains("Next columns"), last < number(&fixture, "columnCount"));
    }
}

#[test]
fn choice_search_can_find_unselected_after_thirty_selections() {
    let fixture = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️choice-search.json"), JsonMemberPolicy::Reject).unwrap();
    let options = (1..=number(&fixture, "optionCount")).map(|index| format!(r#"{{"value":"c{index}","label":"Choice {index:02}."}}"#)).collect::<Vec<_>>().join(",");
    let question: FormQuestion = typed(&semio_framework_pack_json::parse(&format!(r#"{{"id":"q","label":"Q","kind":"multi","options":[{options}]}}"#), JsonMemberPolicy::Reject).unwrap());
    let chosen = (1..=number(&fixture, "selectedCount")).map(|index| format!(r#""c{index}""#)).collect::<Vec<_>>().join(",");
    let value = semio_framework_pack_json::parse(&format!("[{chosen}]"), JsonMemberPolicy::Reject).unwrap();
    let bind = |command: &str, _: Vec<(&'static str, semio_ui_contract::UiValue)>| semio_plugin::ActionFactory::new("forms-test").action(command, None);
    let form = render::Form { prefix: "test", german: false, bind: Some(&bind), text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
    for case in list(&fixture, "cases") {
        let answer = render::Answer { value: &value, error: None, filter: text(case, "filter").unwrap(), offset: 0, column_offset: 0 };
        let node = render::render_question(&form, &question, &answer).unwrap();
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(output.contains(&format!("Choice {:02}.", number(case, "visible"))), "{output}");
        assert!(!output.contains(&format!("Choice {:02}.", number(case, "hidden"))), "{output}");
    }
    for case in list(&fixture, "pages") {
        let answer = render::Answer { value: &value, error: None, filter: "Choice", offset: number(case, "offset") as usize, column_offset: 0 };
        let node = render::render_question(&form, &question, &answer).unwrap();
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        let first = number(case, "first");
        let last = number(case, "last");
        for index in 1..=number(&fixture, "optionCount") {
            assert_eq!(output.contains(&format!("Choice {index:02}.")), index >= first && index <= last, "{output}");
        }
        let labels: Vec<_> = (first..=last).map(|index| format!("Choice {index:02}.")).collect();
        assert!(labels.windows(2).all(|pair| output.find(&pair[0]) < output.find(&pair[1])), "{output}");
        let changed = semio_framework_pack_json::parse(r#"["c32"]"#, JsonMemberPolicy::Reject).unwrap();
        let changed_answer = render::Answer { value: &changed, ..answer };
        let changed_node = render::render_question(&form, &question, &changed_answer).unwrap();
        let changed_output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(changed_node)).unwrap();
        for index in 1..=number(&fixture, "optionCount") { assert_eq!(changed_output.contains(&format!("Choice {index:02}.")), index >= first && index <= last); }
        assert_eq!(output.contains("Show earlier"), flag(case, "earlier"));
        assert_eq!(output.contains("Show more"), flag(case, "later"));
    }
    for (filter, expected, german) in [("31", "1 of 40 choices match.", false), ("absent", "0 of 40 choices match.", false), ("absent", "0 von 40 Auswahlmöglichkeiten stimmen überein.", true)] {
        let localized = render::Form { prefix: "test", german, bind: Some(&bind), text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
        let answer = render::Answer { value: &value, error: None, filter, offset: 32, column_offset: 0 };
        let node = render::render_question(&localized, &question, &answer).unwrap();
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(output.contains(expected), "{output}");
        assert_eq!(output.contains("Choice 31."), filter == "31");
    }
    let source = format!(r#"{{"id":"q","label":"Q","kind":"single","options":[{options}]}}"#);
    let single: FormQuestion = typed(&semio_framework_pack_json::parse(&source, JsonMemberPolicy::Reject).unwrap());
    let selected = semio_framework_pack_json::parse(r#""c1""#, JsonMemberPolicy::Reject).unwrap();
    let answer = render::Answer { value: &selected, error: None, filter: "31", offset: 0, column_offset: 0 };
    let node = render::render_question(&form, &single, &answer).unwrap();
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    assert!(output.contains("Choice 01."), "{output}");
    assert!(output.contains("Choice 31."), "{output}");
    let answer = render::Answer { value: &selected, error: None, filter: "Choice", offset: 16, column_offset: 0 };
    let node = render::render_question(&form, &single, &answer).unwrap();
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    assert!(output.contains("Choice 01.") && output.contains("Choice 17.") && output.contains("Choice 32."), "{output}");
    assert!(!output.contains("Choice 33."), "{output}");
}

fn built_nodes(node: &semio_ui_contract::BuiltNode) -> usize { 1 + node.children.iter().map(built_nodes).sum::<usize>() }

fn first_image(node: &semio_ui_contract::BuiltNode) -> Option<&semio_ui_contract::BuiltNode> {
    if matches!(&node.component, semio_ui_contract::Component::Image(_)) { Some(node) } else { node.children.iter().find_map(first_image) }
}

#[test]
fn long_image_source_uses_the_retained_image_carrier() {
    let fixture = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️image-source.json"), JsonMemberPolicy::Reject).unwrap();
    let source = text(&fixture, "source").unwrap();
    let alt = text(&fixture, "alt").unwrap();
    let mut definition = semio_framework_pack_json::Object::new();
    definition.insert("id", Value::from("image"));
    definition.insert("label", Value::from("Image"));
    definition.insert("kind", Value::from("image"));
    definition.insert("src", Value::from(source));
    definition.insert("alt", Value::from(alt));
    let question: FormQuestion = typed(&Value::Object(definition));
    let form = render::Form { prefix: "test", german: false, bind: None, text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
    let answer = render::Answer { value: &Value::Null, error: None, filter: "", offset: 0, column_offset: 0 };
    let node = render::render_question(&form, &question, &answer).unwrap();
    let semio_ui_contract::Component::Image(image) = &node.component else { panic!("expected image") };
    assert_eq!(image.source_body_bytes, Some(source.len() as u32));
    assert_eq!(image.alt.as_ref().map(|value| value.0.as_str()), Some(alt));
    assert_eq!(semio_plugin::artifact_app_laws::built_carrier_text(&node.children[0]), source);
    assert!(render::node_cost(&question) >= 1 + semio_plugin::paged_text_carrier_nodes(source));
    let source_json = semio_framework_pack_json::to_string(&Value::from(source));
    let raw = format!(r#"{{"id":"choice","label":"Choice","kind":"single","appearance":"images","options":[{{"value":"a","label":"A","src":{source_json}}}]}}"#);
    let question: FormQuestion = typed(&semio_framework_pack_json::parse(&raw, JsonMemberPolicy::Reject).unwrap());
    let node = render::render_question(&form, &question, &answer).unwrap();
    let image = first_image(&node).unwrap();
    assert_eq!(semio_plugin::artifact_app_laws::built_carrier_text(&image.children[0]), source);
    assert!(render::node_cost(&question) >= semio_plugin::paged_text_carrier_nodes(source) + 3);
    let small = text(&fixture, "smallSource").unwrap();
    let small_json = semio_framework_pack_json::to_string(&Value::from(small));
    let small_options = (0..number(&fixture, "smallCount")).map(|index| format!(r#"{{"value":"s{index}","label":"Small","src":{small_json}}}"#)).collect::<Vec<_>>().join(",");
    let raw = format!(r#"{{"id":"mixed","label":"Mixed","kind":"multi","appearance":"images","options":[{{"value":"a","label":"Large","src":{source_json}}},{small_options}]}}"#);
    let mixed: FormQuestion = typed(&semio_framework_pack_json::parse(&raw, JsonMemberPolicy::Reject).unwrap());
    assert_eq!(render::node_cost(&mixed), 7 + (number(&fixture, "smallCount") as usize + 2) * 3 + semio_plugin::paged_text_carrier_nodes(source));
    let long_options = (0..number(&fixture, "singleCount")).map(|index| format!(r#"{{"value":"l{index}","label":"Long","src":{source_json}}}"#)).collect::<Vec<_>>().join(",");
    let raw = format!(r#"{{"id":"single","label":"Single","kind":"single","appearance":"images","options":[{long_options}]}}"#);
    let single: FormQuestion = typed(&semio_framework_pack_json::parse(&raw, JsonMemberPolicy::Reject).unwrap());
    let size = render::choice_page_size(&single);
    assert_eq!(render::node_cost(&single), 7 + (size + 1) * (3 + semio_plugin::paged_text_carrier_nodes(source)));
    let thirty_options = (0..number(&fixture, "singleCount") - 1).map(|index| format!(r#"{{"value":"m{index}","label":"Long","src":{source_json}}}"#)).collect::<Vec<_>>().join(",");
    let raw = format!(r#"{{"id":"many","label":"Many","kind":"multi","appearance":"images","options":[{thirty_options}]}}"#);
    let many: FormQuestion = typed(&semio_framework_pack_json::parse(&raw, JsonMemberPolicy::Reject).unwrap());
    let bind = |command: &str, _: Vec<(&'static str, semio_ui_contract::UiValue)>| semio_plugin::ActionFactory::new("forms-test").action(command, None);
    let interactive = render::Form { prefix: "test", german: false, bind: Some(&bind), text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
    let node = render::render_question(&interactive, &many, &answer).unwrap();
    assert!(built_nodes(&node) <= render::CHOICE_PAGE_NODES);
    assert!(render::try_node_cost(&many) <= render::CHOICE_PAGE_NODES);
    let selected = Value::from("l30");
    let answer = render::Answer { value: &selected, error: None, filter: "", offset: size, column_offset: 0 };
    let node = render::render_question(&interactive, &single, &answer).unwrap();
    assert!(built_nodes(&node) <= render::CHOICE_PAGE_NODES);
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    assert!(output.contains("test.single.l30.toggle") && output.contains("test.single.l12.toggle"), "{output}");
}

#[test]
fn oversized_image_keeps_its_choice_available() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../🧪️tests/🧫️fixtures/🖼️resource.json"), JsonMemberPolicy::Reject).unwrap();
    let oversized = member(&fixture, "oversized").unwrap();
    let source = format!("{}{}{}", text(&fixture, "prefix").unwrap(), "x".repeat(number(oversized, "repeat") as usize), text(&fixture, "suffix").unwrap());
    let mut definition = semio_framework_pack_json::Object::new();
    definition.insert("id", Value::from("gallery"));
    definition.insert("label", Value::from("Gallery"));
    definition.insert("kind", Value::from("multi"));
    definition.insert("appearance", Value::from("images"));
    let mut option = semio_framework_pack_json::Object::new();
    option.insert("value", Value::from("blue"));
    option.insert("label", Value::from("Blue square"));
    option.insert("src", Value::from(source.as_str()));
    definition.insert("options", Value::Array(vec![Value::Object(option)]));
    let question: FormQuestion = typed(&Value::Object(definition));
    let bind = |command: &str, _: Vec<(&'static str, semio_ui_contract::UiValue)>| semio_plugin::ActionFactory::new("forms-test").action(command, None);
    let answer = render::Answer { value: &Value::Null, error: None, filter: "", offset: 0, column_offset: 0 };
    for (german, language) in [(false, "en"), (true, "de")] {
        let resources = semio_plugin::WindowResourceRequests { window_id: "window", body_key: "forms.play.try", requests: &[] };
        let form = render::Form { prefix: "test", german, bind: Some(&bind), text_route: None, resources: Some(resources), contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
        let node = render::render_question(&form, &question, &answer).unwrap();
        assert!(built_nodes(&node) <= render::CHOICE_PAGE_NODES);
        assert!(first_image(&node).is_none());
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(output.contains(text(oversized, language).unwrap()) && output.contains("test.gallery.blue.toggle"), "{output}");
        assert_eq!(question.options.as_ref().unwrap()[0].src.as_deref(), Some(source.as_str()));
    }
}

#[test]
fn resource_choice_pages_match_the_carrier_budget() {
    let fixture = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🖼️multiple-resources.json"), JsonMemberPolicy::Reject).unwrap();
    let source = format!("{}{}{}", text(&fixture, "sourcePrefix").unwrap(), text(&fixture, "sourceRepeat").unwrap().repeat(number(&fixture, "sourceRepeatCount") as usize), text(&fixture, "sourceSuffix").unwrap());
    let options = list(&fixture, "options").iter().map(|option| {
        let mut option = option.as_object().unwrap().clone();
        option.insert("src", Value::from(source.as_str()));
        Value::Object(option)
    }).collect();
    let mut definition = semio_framework_pack_json::Object::new();
    definition.insert("id", Value::from("gallery"));
    definition.insert("label", Value::from("Gallery"));
    definition.insert("kind", Value::from("multi"));
    definition.insert("appearance", Value::from("images"));
    definition.insert("options", Value::Array(options));
    let question: FormQuestion = typed(&Value::Object(definition));
    let bind = |command: &str, _: Vec<(&'static str, semio_ui_contract::UiValue)>| semio_plugin::ActionFactory::new("forms-test").action(command, None);
    for enabled in [false, true] {
        let resources = enabled.then_some(semio_plugin::WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] });
        let form = render::Form { prefix: "test", german: false, bind: Some(&bind), text_route: None, resources, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
        let answer = render::Answer { value: &Value::Null, error: None, filter: "", offset: 0, column_offset: 0 };
        let node = render::render_question(&form, &question, &answer).unwrap();
        assert!(built_nodes(&node) <= render::try_node_cost(&question));
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(output.contains("test.gallery.amber.toggle") && output.contains("test.gallery.blue.toggle"));
        assert_eq!(output.contains("test.gallery.green.toggle"), enabled);
        if !enabled {
            let answer = render::Answer { offset: 2, ..answer };
            let node = render::render_question(&form, &question, &answer).unwrap();
            assert!(built_nodes(&node) <= render::try_node_cost(&question));
            let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
            assert!(output.contains("test.gallery.green.toggle") && !output.contains("test.gallery.amber.toggle"));
        }
    }
    let mut single = question.clone();
    single.kind = "single".into();
    let template = single.options.as_ref().unwrap()[0].clone();
    single.options = Some((0..10).map(|index| {
        let mut option = template.clone();
        option.value = format!("v{index}");
        option.label = format!("Option {index}");
        option
    }).collect());
    let size = render::choice_page_size_for(&single, true, true);
    assert!(size > 1 && size < 9);
    let resources = semio_plugin::WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let form = render::Form { prefix: "test", german: false, bind: Some(&bind), text_route: None, resources: Some(resources), contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
    let selected = Value::from("v9");
    let answer = render::Answer { value: &selected, error: None, filter: "", offset: size, column_offset: 0 };
    let node = render::render_question(&form, &single, &answer).unwrap();
    assert!(built_nodes(&node) <= render::try_node_cost(&single));
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    for key in ["test.gallery.v9.toggle", "test.gallery.v9.image", "test.gallery.earlier", "test.gallery.later"] { assert!(output.contains(key), "missing {key}"); }
    assert!(output.contains(&format!("test.gallery.v{size}.toggle")));

    let mut fallback = question.clone();
    let options = fallback.options.as_mut().unwrap();
    options[0].src = Some(String::new());
    options[1].src = Some(format!("https://example.test/{}", "x".repeat(600_000)));
    options[2].src = Some(format!("data:image/png;base64,{}", "x".repeat(4_194_305)));
    let answer = render::Answer { value: &Value::Null, error: None, filter: "", offset: 0, column_offset: 0 };
    let node = render::render_question(&form, &fallback, &answer).unwrap();
    assert!(built_nodes(&node) <= render::CHOICE_PAGE_NODES);
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    for value in ["amber", "blue", "green"] { assert!(output.contains(&format!("test.gallery.{value}.toggle"))); }
    assert!(output.contains("Image is too large to display."));
}

#[test]
fn long_choice_references_render_in_try_and_view_without_key_collisions() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🔣️references.json"), JsonMemberPolicy::Reject).unwrap();
    let cases = list(&fixture, "cases");
    let options = cases.iter().map(|case| format!("{{\"value\":{},\"label\":{}}}", semio_framework_pack_json::to_string(member(case, "value").unwrap()), semio_framework_pack_json::to_string(member(case, "label").unwrap()))).collect::<Vec<_>>().join(",");
    let bind = |command: &str, _: Vec<(&'static str, semio_ui_contract::UiValue)>| semio_plugin::ActionFactory::new("forms-test").action(command, None);
    for kind in ["single", "multi", "ranking", "matrix"] {
        let source = format!("{{\"id\":\"q\",\"label\":\"Question\",\"kind\":\"{kind}\",\"options\":[{options}],\"rows\":[{options}]}}");
        let question: FormQuestion = typed(&semio_framework_pack_json::parse(&source, JsonMemberPolicy::Reject).unwrap());
        for interactive in [false, true] {
            let form = render::Form { prefix: "test", german: false, bind: if interactive { Some(&bind) } else { None }, text_route: None, resources: None, contributions: &[], extension: crate::question_extensions::ExtensionSurface::View, controller_id: "test" };
            let value = Value::Null;
            let answer = render::Answer { value: &value, error: None, filter: "", offset: 0, column_offset: 0 };
            let node = render::render_question(&form, &question, &answer).unwrap();
            let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
            for case in cases { assert!(output.contains(text(case, "reference").unwrap()), "{kind}: {output}"); }
        }
    }
}

#[test]
fn option_references_preserve_full_values_and_reject_stale_indices() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🔣️references.json"), JsonMemberPolicy::Reject).unwrap();
    let cases = list(&fixture, "cases");
    let mut options: Vec<crate::playbook::PlaybookBlockOption> = cases.iter().map(|case| crate::playbook::PlaybookBlockOption { value: text(case, "value").unwrap().into(), label: text(case, "label").unwrap().into(), src: None }).collect();
    for case in cases {
        let index = number(case, "index") as usize;
        let expected = text(case, "reference").unwrap();
        assert_eq!(super::option_reference(index, &options[index].value), expected);
        assert_eq!(super::resolve_option_reference(&options, expected), Some(options[index].value.as_str()));
    }
    let stale = text(&cases[1], "reference").unwrap();
    options.swap(1, 2);
    assert_eq!(super::resolve_option_reference(&options, stale), None);
    assert_eq!(super::resolve_option_reference(&options, "999.invalid"), None);
}

#[test]
fn oversized_and_authored_reference_keys_are_disjoint() {
    let long = "a".repeat(513);
    let reference = super::option_reference(0, &long);
    let key = render::option_key("forms-try.q", &long, &reference);
    let authored_reference = super::option_reference(1, &key);
    let authored_key = render::option_key("forms-try.q", &key, &authored_reference);
    assert_ne!(key, authored_key);
    assert_eq!(render::option_key("forms-try.q", "plain", &reference), "plain");
    assert_ne!(render::option_key("forms-try.q", super::OTHER, &reference), super::OTHER);
}

#[test]
fn a_submission_stands_where_the_shared_fixture_says() {
    let fixture = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️delivery.json"), JsonMemberPolicy::Reject).expect("delivery fixture");
    for case in list(&fixture, "cases") {
        let config = member(case, "config").expect("config");
        let id = member(config, "submittedResponseId").and_then(Value::as_str);
        let visible = id.is_some_and(|id| list(case, "responses").iter().any(|response| response.as_str() == Some(id)));
        let stands = match super::delivery(id.is_some(), member(config, "delivered").and_then(Value::as_bool) == Some(true), visible) {
            super::Delivery::Unsent => "unsent",
            super::Delivery::InFlight => "inFlight",
            super::Delivery::Arrived => "arrived",
            super::Delivery::Delivered => "delivered",
        };
        assert_eq!(member(case, "expect").and_then(Value::as_str), Some(stands), "{:?}", member(case, "name"));
    }
}

#[test]
fn the_file_limit_is_the_shared_fixture_limit() {
    let fixture = semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️file-limit.json"), JsonMemberPolicy::Reject).expect("file limit fixture");
    let bound = |name: &str| member(&fixture, name).and_then(Value::as_f64).map(|value| value as usize);
    assert_eq!(bound("maxFileBytes"), Some(super::MAX_FILE_BYTES as usize));
    assert_eq!(bound("maxAnswerBytes"), Some(super::MAX_ANSWER_BYTES));
    assert_eq!(bound("maxAnswersBytes"), Some(super::MAX_ANSWERS_BYTES));
}
