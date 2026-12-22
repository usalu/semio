use super::*;
use protocol::Inference;
use semio_framework_value::ToValue;

#[test]
fn an_empty_program_reports_every_kind_and_its_gaps() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let inferred = ProgramAnalysisInference::infer(&ProgramSnapshot::default()).expect("analysis");
    assert_eq!(inferred.analyses.len() as u64, fixture["expected"]["analysisCount"].as_u64().expect("count"));
    let kinds: Vec<String> = inferred.analyses.iter().map(|analysis| match analysis.kind.to_value() {
        semio_framework_value::DslValue::String(kind) => kind,
        other => panic!("kind {other:?}"),
    }).collect();
    assert_eq!(serde_json::json!(kinds), fixture["expected"]["kinds"]);
    for finding in fixture["expected"]["gapFindings"].as_array().expect("findings") {
        assert!(inferred.analyses[0].findings.iter().any(|found| Some(found.as_str()) == finding.as_str()), "{finding}");
    }
}
