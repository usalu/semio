use crate::standards::v1::subsets::any::io::text::mutations::*;
use protocol::{OpBinary, OpText};
use semio_framework_dsl::{parse_grammar, FragmentRegistry, Recognizer};

const FIXTURE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🔬️contract/🔤️text/🔣️.json");

/// 🧾️ The events of the shared fixture, split by the third-party JSON reader, then the demo events.
fn cases() -> Vec<FormMutation> {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let shared = fixture["mutations"].as_array().unwrap().iter().map(|value| decode_form_mutation_json(&value.to_string()).unwrap_or_else(|error| panic!("{value}: {error}")));
    shared.chain(demo_mutation_cases()).collect()
}

fn roundtrip(mutation: &FormMutation) -> String {
    let printed = mutation.print_op();
    assert!(!printed.contains('\n'), "print_op must be one line, got {printed:?}");
    let parsed = <FormMutation as OpText>::parse_op(&printed).unwrap_or_else(|error| panic!("parse_op({printed:?}) failed: {error}"));
    assert_eq!(&parsed, mutation, "print_op/parse_op round-trip mismatch (printed {printed:?})");
    printed
}

#[semio_framework_async_macros::async_test]
async fn op_text_binary_roundtrip_law() {
    for mutation in cases() {
        roundtrip(&mutation);
        let encoded = mutation.encode_op().unwrap_or_else(|error| panic!("encode_op failed: {error}"));
        let decoded = <FormMutation as OpBinary>::decode_op(&encoded).unwrap_or_else(|error| panic!("decode_op failed: {error}"));
        assert_eq!(decoded, mutation, "encode_op/decode_op round-trip mismatch");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_op_line_is_in_the_declared_grammar() {
    let grammar = parse_grammar(COMPONENT_GRAMMAR_SEMIO).unwrap();
    let recognizer = Recognizer::compile(&grammar, &FragmentRegistry::new(), Vec::new()).unwrap();
    let mut verbs = std::collections::BTreeSet::new();
    for mutation in cases() {
        let printed = mutation.print_op();
        assert!(recognizer.recognize(&printed).unwrap(), "{printed}");
        assert!(!recognizer.recognize(&format!("{printed} unknown-field=1")).unwrap(), "{printed}");
        assert!(<FormMutation as OpText>::parse_op(&format!("{printed} unknown-field=1")).is_err(), "{printed}");
        verbs.insert(printed.split(' ').next().unwrap().to_string());
    }
    assert_eq!(verbs, crate::mutations::KINDS.iter().map(|kind| kind.to_string()).collect());
}

#[semio_framework_async_macros::async_test]
async fn octets_of_a_file_answer_survive_the_op_line() {
    let line = "commit-response response={\"id\":\"r\",\"submittedAt\":1,\"definitionVersion\":\"1\",\"answers\":[{\"questionId\":\"f\",\"label\":\"F\",\"kind\":\"file\",\"value\":{\"content\":b\"007fff\",\"ratio\":2.0,\"delta\":-3}}]} index=null";
    let mutation = <FormMutation as OpText>::parse_op(line).unwrap();
    assert_eq!(roundtrip(&mutation), line);
}

#[semio_framework_async_macros::async_test]
async fn refusals_name_line_and_column() {
    for (line, column) in [("paint id=\"a\"", 1), ("delete-step id=", 16), ("delete-step id=\"a", 16), ("delete-step id=\"ä\" id=\"b\"", 20), ("rename-step id=\"ü\" new-title=oops", 30), ("delete-step id=\"a\" extra=1", 20)] {
        let error = <FormMutation as OpText>::parse_op(line).expect_err(line);
        assert_eq!((error.span.line, error.span.column), (1, column), "{line}: {}", error.message);
        assert!(error.to_string().ends_with(&format!("at 1:{column}")), "{error}");
    }
}
