//! 💬️ The subject reports authored BIM coordination issues and enforces byte parity with their BCF export.

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
fn frame(ctx: &semio_repo_test_host::Context) -> Result<semio_repo_test_host::Outcome, String> {
    use semio_repo_test_host::{parse_json, Outcome};
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf, table_json};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json;

    let source = String::from_utf8(ctx.input_bytes("shared://🚪️bcf/🏢️frame/model.json")?).map_err(|error| error.to_string())?;
    let model = decode_model_snapshot_json(&source)?;
    if export_bcf(&model)? != ctx.input_bytes("shared://🚪️bcf/🏢️frame/issues.bcf")? {
        return Err("The frame export differs from the committed BCF container".into());
    }
    let table = table_json(&model);
    let result = parse_json(&table)?;
    Ok(Outcome::with_raw(table.into_bytes(), result))
}

#[cfg(feature = "sut")]
fn standalone(ctx: &semio_repo_test_host::Context) -> Result<semio_repo_test_host::Outcome, String> {
    use semio_repo_test_host::{Json, Outcome};
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::import_standalone;

    let outcome = import_standalone(&ctx.input_bytes("shared://🚪️bcf/🏢️frame/issues.bcf")?).map_err(|error| format!("{error:?}"))?;
    let model = outcome.value;
    let issues = model.issues.iter().map(|(id, issue)| {
        let mut comments: Vec<_> = model.issue_comments.values().filter(|comment| &comment.issue == id).map(|comment| comment.text.clone()).collect();
        comments.sort();
        let row = Json::Object(vec![
            ("comments".to_string(), Json::Array(comments.into_iter().map(Json::String).collect())),
            ("selection".to_string(), Json::Number(issue.elements.len() as f64)),
            ("isolate".to_string(), Json::Number(issue.viewpoint.as_ref().map_or(0, |view| view.isolate.len()) as f64)),
        ]);
        (issue.title.clone(), row)
    }).collect();
    let warnings = outcome.diagnostics.into_iter().map(|warning| Json::String(warning.message)).collect();
    Ok(Outcome::projection(Json::Object(vec![
        ("issues".to_string(), Json::Object(issues)),
        ("warnings".to_string(), Json::Array(warnings)),
    ])))
}

/// 🧭️ Registers the BIM frame subject.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter.subject("export-bcf-frame", frame).subject("import-bcf-standalone", standalone);
    adapter
}
