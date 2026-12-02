//! 🔁️ Neutral calculation-property vectors through the independent XLSX oracle.

use semio_s_artifact_stdio_xlsx_test_oracle::standards::v_ecma_376::subsets::base::{oracle_apply_inverse, oracle_apply_mutation};
use semio_s_plugin_stdio_document_test_oracle::ooxml::{read_parts, write_parts};

const FIXTURE: &[u8] = include_bytes!("../../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📕️reuse-marketplaces.xlsx");
const VECTORS: &str = include_str!("../../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔁️calculation-properties/🔣️.json");

/// 🔁️ Applies and reverses the neutral calculation-property vectors.
#[test]
fn calculation_properties_match_neutral_vectors_and_restore_the_original() {
    let vectors = semio_repo_test_host::parse_json(VECTORS).unwrap();
    for row in vectors.array("cases") {
        let mut parts = read_parts(FIXTURE).unwrap();
        parts.iter_mut().find(|(name, _)| name == "xl/workbook.xml").unwrap().1 = row.str("before").into_bytes();
        let before = write_parts(&parts).unwrap();
        let mutation = row.get("mutation").unwrap();
        let result = oracle_apply_mutation(&before, mutation);
        if row.get("after").is_none() { assert!(result.is_err(), "{}", row.str("id")); continue; }
        let result = result.unwrap();
        let result_parts = read_parts(&result).unwrap();
        let xml = &result_parts.iter().find(|(name, _)| name == "xl/workbook.xml").unwrap().1;
        assert_eq!(std::str::from_utf8(xml).unwrap(), row.str("after"), "{}", row.str("id"));
        let restored = oracle_apply_inverse(&before, &result, mutation).unwrap();
        assert_eq!(read_parts(&restored).unwrap(), parts, "{}", row.str("id"));
    }
}
