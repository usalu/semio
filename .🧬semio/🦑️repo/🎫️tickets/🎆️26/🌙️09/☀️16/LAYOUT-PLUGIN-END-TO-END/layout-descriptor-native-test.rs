use semio_s_artifact_layout_layout_descriptor_diff::DIFF_FACET;

#[test]
fn published_diff_facets_identify_layout_diff() {
    for (facet, declaration) in [
        (DIFF_FACET.rust, "pub struct LayoutDiff"),
        (DIFF_FACET.typescript, "export interface LayoutDiff"),
        (DIFF_FACET.graphql, "type LayoutDiff"),
        (DIFF_FACET.json_schema, "\"title\": \"LayoutDiff\""),
        (DIFF_FACET.proto, "message LayoutDiff"),
    ] {
        assert!(facet.contains(declaration), "missing {declaration}");
    }
}
