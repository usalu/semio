
#[test]
fn large_table_keeps_removed_question_columns_after_staged_report() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("historical-columns.json")).unwrap();
    let mut snapshot = responses(fixture["smallCount"].as_u64().unwrap() as usize, 1);
    snapshot.definition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    snapshot.responses[0].answers[0].question_id = "current".into();
    snapshot.responses[0].answers.push(semio_framework_pack_json::from_json_str(&fixture["answer"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let expected_label = fixture["answer"]["label"].as_str().unwrap();
    let expected_value = fixture["answer"]["value"].as_str().unwrap();
    let state = shown("table");
    let small = rendered(&snapshot, &state, Locale::En);
    assert!(small.contains(expected_label) && small.contains(expected_value));
    let original = snapshot.responses[0].clone();
    snapshot.responses = (0..fixture["largeCount"].as_u64().unwrap()).map(|index| {
        let mut response = original.clone();
        response.id = format!("response-{index}");
        response.submitted_at += index;
        response
    }).collect();
    assert!(!fits_inline(&snapshot));
    let words = report_words(forms_play_labels(&view(Locale::En)), Locale::En);
    let mut builder = crate::schema::response::report::ReportBuilder::new(&snapshot.definition, query_of(&state), &words);
    while !builder.advance(&snapshot.responses, &words, fixture["reportStep"].as_u64().unwrap() as usize) {}
    let report = builder.finish();
    assert!(report.questions.iter().any(|question| question.id == "removed" && question.label == expected_label));
    let kept = keep(&REVISION, state, &report, Locale::En);
    let large = rendered(&snapshot, &kept, Locale::En);
    assert!(large.contains(expected_label) && large.contains(expected_value));
}
