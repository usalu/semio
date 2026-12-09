#[semio_framework_async_macros::async_test]
async fn primary_asset_is_a_replayable_command_session() {
    let text = include_str!("../../🖼️assets/🎮️.cmd.semio");
    assert!(text.len() > 64);
    assert!(text.starts_with("semio norm.en1990.cmd v1\n"));
    assert!(text.contains("\nsteps=[\n"));
    assert!(text.contains("\nexampleId=high-consequence-office\n"));
    let steps: Vec<&str> = text.lines().skip_while(|line| *line != "steps=[").skip(1).take_while(|line| *line != "]").map(str::trim).collect();
    assert!(steps.len() >= 2);
    assert_eq!(steps[0], "setActiveExample exampleId=high-consequence-office");
    for step in steps {
        let verb = step.split_whitespace().next().expect("verb");
        assert!(["setActiveExample", "evaluateUnits"].contains(&verb), "unknown verb {verb}");
    }
}
