//! 🧪️ The shared answering fixtures run against the Rust core.
use super::{acknowledged, apply_answer, draft_changes, drafts_from, navigate, pages, phase, render, Draft, DraftReason, AnswerState, Change, Command, Edit, Navigation, Phase};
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
        let result = phase(&definition, &AnswerState { pending, ..state(raw) }, &values(entry), number(entry, "responses") as usize, submitted);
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

fn draft(value: &Value) -> Draft {
    Draft { question_id: text(value, "questionId").expect("questionId").to_string(), label: text(value, "label").expect("label").to_string(), kind: text(value, "kind").expect("kind").to_string(), value: member(value, "value").cloned().unwrap_or(Value::Null) }
}

fn entries(value: &Value) -> Vec<(String, Value)> {
    member(value, "values").and_then(Value::as_object).expect("values").iter().map(|(key, value)| (key.to_string(), value.clone())).collect()
}

#[test]
fn drafts_keep_what_the_respondent_saw_and_report_what_changed_since() {
    let definition = definition();
    for entry in list(&fixture(), "drafts") {
        let drafts = drafts_from(&definition, list(entry, "before").iter().map(draft).collect(), &entries(entry));
        assert_eq!(drafts, list(entry, "expect").iter().map(draft).collect::<Vec<_>>(), "{:?}", text(entry, "name"));
        let changes: Vec<(String, DraftReason)> = draft_changes(&definition, &drafts).into_iter().map(|change| (change.question_id, change.reason)).collect();
        let expected: Vec<(String, DraftReason)> = list(entry, "changes").iter().map(|change| (text(change, "questionId").expect("questionId").to_string(), if text(change, "reason") == Some("removed") { DraftReason::Removed } else { DraftReason::Changed })).collect();
        assert_eq!(changes, expected, "{:?}", text(entry, "name"));
        assert!(draft_changes(&definition, &acknowledged(&definition, drafts)).is_empty());
    }
}

#[test]
fn a_file_draft_never_carries_the_files_content() {
    let fixture = fixture();
    let case = member(&fixture, "fileDraft").expect("fileDraft");
    let definition: FormsDefinition = typed(member(case, "definition").expect("definition"));
    assert_eq!(drafts_from(&definition, Vec::new(), &entries(case)), list(case, "expect").iter().map(draft).collect::<Vec<_>>());
}

#[test]
fn a_committed_text_input_value_is_read_from_either_transport() {
    for entry in list(&fixture(), "committed") {
        let joined = super::committed_text(&value_to_dsl(member(entry, "value").expect("value")));
        assert_eq!(joined.as_deref(), text(entry, "expect"), "{:?}", text(entry, "name"));
    }
}
