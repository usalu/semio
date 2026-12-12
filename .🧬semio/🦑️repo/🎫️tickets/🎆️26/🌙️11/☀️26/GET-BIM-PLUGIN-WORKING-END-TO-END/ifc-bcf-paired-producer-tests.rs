#[cfg(test)]
mod pair_publication_tests {
    use super::*;
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::testkit::house;

    fn name(phase: PairPhase) -> &'static str { match phase {
        PairPhase::Inference => "inference", PairPhase::Ifc => "ifc", PairPhase::Bcf => "bcf", PairPhase::Receipt => "receipt", PairPhase::Archive => "archive", PairPhase::Verify => "verify", PairPhase::Publish => "publish",
    }}

    #[test]
    fn stop_at_each_publication_boundary_returns_no_pair() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️publication.json")).expect("publication vectors");
        let model = house();
        for row in vectors["cases"].as_array().expect("cases").iter().filter(|row| row["cancelBefore"].is_string() || row["failureAt"].is_string()) {
            let stop = row["cancelBefore"].as_str().or_else(|| row["failureAt"].as_str()).unwrap();
            let mut observed = Vec::new();
            let outcome = serialize_pair_checked(&model, |event| {
                if let PairProgress::Phase(phase) = event {
                    if name(phase) == stop { return Err(ValueError::literal(ValueRefusalKind::Canceled, "canceled")); }
                    observed.push(name(phase));
                }
                Ok(())
            });
            assert!(outcome.is_err(), "{}", row["id"]);
            let expected: Vec<_> = row["completed"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
            assert_eq!(observed, expected, "{}", row["id"]);
        }
    }

    #[test]
    fn completed_pair_receipt_binds_source_and_emitted_members() {
        let model = house();
        let result = serialize_pair_checked(&model, |_| Ok(())).expect("paired output");
        let semio_framework::io_schema::IoPayload::Binary(bytes) = result.value else { panic!("binary pair required") };
        let pair = verify_pair(&bytes).expect("verified pair");
        let canonical = semio_framework_pack_json::to_json_string(&model);
        assert_eq!(pair.receipt.source_revision, semio_framework_hash::sha256_hex(canonical.as_bytes()));
        assert_eq!(pair.receipt.ifc.sha256, semio_framework_hash::sha256_hex(&pair.ifc));
        assert_eq!(pair.receipt.bcf.sha256, semio_framework_hash::sha256_hex(&pair.bcf));
    }
}
