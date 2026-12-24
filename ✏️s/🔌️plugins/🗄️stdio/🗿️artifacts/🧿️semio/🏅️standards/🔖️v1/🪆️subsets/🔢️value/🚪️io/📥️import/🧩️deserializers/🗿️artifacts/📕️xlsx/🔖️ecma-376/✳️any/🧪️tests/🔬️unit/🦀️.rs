use super::*;

/// 🧪️ The edge's dialects; its round trip and oracle live with the export leaf.
#[test]
fn reads_xlsx_into_the_value_subset() {
    assert_eq!(SemioValueFromXlsx::INTO.subset, SubsetId("value"));
    assert_eq!(SemioValueFromXlsx::FROM.artifact_kind, "s.stdio.xlsx");
}
