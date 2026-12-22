use super::*;
use semio_framework_job::OriginalNativeReceivingOutcome;

fn kind(value: &serde_json::Value) -> Option<ValueRefusalKind> {
    match value.as_str() {
        Some("OwnershipLimit") => Some(ValueRefusalKind::OwnershipLimit),
        Some("DepthLimit") => Some(ValueRefusalKind::DepthLimit),
        Some("InvalidValue") => Some(ValueRefusalKind::InvalidValue),
        None => None,
        _ => panic!("unknown refusal fixture"),
    }
}

#[test]
fn receiving_refusal_preserves_first_cause_progress_and_path() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let progress = RetainedCloneProgress { copied_items: row["progress"].as_u64().unwrap() as usize, ..Default::default() };
        let error = |field: &str| kind(&row[field]).map(|kind| ValueError::literal(kind, "fixture").with_retained_progress(progress));
        let operation = error("operation");
        let context = error("context");
        let receipt_refusal = error("receipt");
        let call = if operation.is_some() || context.is_some() || receipt_refusal.is_some() {
            Err(semio_framework_value::native_decoding::NativeCallFailure { output: None, operation, context, receipt_refusal })
        } else {
            Ok(())
        };
        let outcome = OriginalNativeReceivingOutcome { call, source_refusal: error("source"), scope_refusal: error("scope"), observation_refusal: error("observation"), settlement_refusal: error("settlement") };
        let original = OwnedSchemaDecodeDiagnostic { offset: 37, ..OwnedSchemaDecodeDiagnostic::before("process3d-envelope.mutation-pack-receive", OwnedSchemaPath::ROOT) };
        let actual = mutation_receiving_diagnostic(original, &outcome);
        assert_eq!(actual.refusal_kind, kind(&row["expected"]).unwrap(), "{}", row["name"]);
        assert_eq!(actual.retained_progress, progress);
        assert_eq!(actual.offset, original.offset);
        assert_eq!(actual.path, original.path);
        assert_eq!(actual.code, original.code);
    }
}
