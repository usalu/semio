//! 🧪️ Optional saved-head fallback preserves source and cancellation failures.
use semio_plugin_document_media::archive_turn::optional_head_decode_refusal;
use semio_framework_job::{OriginalTurnFailure, OriginalTurnPrimary};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;

#[test]
fn only_isolated_invalid_snapshot_falls_back() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("head-refusal.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let kind = ValueRefusalKind::from_wire(row["kind"].as_str().unwrap()).unwrap();
        let error = ValueError::literal(kind, "fixture refusal");
        let primary = if row["source"].as_bool().unwrap() { OriginalTurnPrimary::Value(error) } else { OriginalTurnPrimary::NativeDecoder(NativeReceivingFailure::from(error)) };
        let failure = OriginalTurnFailure { effects: Default::default(), primary, receipt_refusal: row["receipt"].as_bool().unwrap().then(|| ValueError::invariant("receipt refused")), context_refusal: None, work_refusal: None };
        assert_eq!(optional_head_decode_refusal(&failure), row["fallback"].as_bool().unwrap());
    }
}
