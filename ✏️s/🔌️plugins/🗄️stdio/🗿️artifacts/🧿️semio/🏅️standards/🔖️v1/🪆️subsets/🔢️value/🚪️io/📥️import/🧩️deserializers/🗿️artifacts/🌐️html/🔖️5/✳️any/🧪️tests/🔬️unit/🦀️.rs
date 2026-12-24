use super::*;

/// 🧪️ The edge's dialects; its round trip and oracle live with the export leaf.
#[test]
fn reads_html_into_the_value_subset() {
    assert_eq!(SemioValueFromHtml::INTO.subset, SubsetId("value"));
    assert_eq!(SemioValueFromHtml::FROM.artifact_kind, "s.stdio.html");
}
