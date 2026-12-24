use super::*;

/// 🧪️ The edge's dialects; its round trip and oracle live with the export leaf.
#[test]
fn reads_tsv_into_the_value_subset() {
    assert_eq!(SemioValueFromTsv::INTO.subset, SubsetId("value"));
    assert_eq!(SemioValueFromTsv::FROM.artifact_kind, "s.stdio.tsv");
}
