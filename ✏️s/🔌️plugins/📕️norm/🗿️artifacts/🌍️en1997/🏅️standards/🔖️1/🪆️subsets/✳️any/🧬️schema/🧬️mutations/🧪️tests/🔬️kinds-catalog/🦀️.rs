use super::*;

/// 🏷️ [`KINDS`] must name every declared variant, in the exact order and spelling
/// `#[derive(dsl::Mutations)]` assigns, and every one of those spellings must also appear in the
/// committed `en1997-1-any` catalog. The framework never parses Rust, so this is the only thing
/// standing between a renamed variant and a completeness gate that silently measures the wrong
/// set.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = <En1997Mutation as protocol::SemanticMutation<En1997Snapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared En1997Mutation variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    semio_s_mutation_vectors::assert_mutation_catalogue(KINDS, &semio_framework_test_fixtures::fixture_path!("../../../../../../🔮️oracles/🔣️.json"));
}
