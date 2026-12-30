use crate::*;

/// 🏷️ [`KINDS`] must name every declared variant, in the exact order and spelling
/// `#[derive(dsl::Mutations)]` assigns, and every one of those spellings must also appear in the
/// committed `en1993-1-any` catalog. The framework never parses Rust, so this is the only thing
/// standing between a renamed variant and a completeness gate that silently measures the wrong
/// set.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = <En1993Mutation as protocol::SemanticMutation<En1993Snapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared En1993Mutation variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    semio_s_mutation_vectors::assert_mutation_catalogue(KINDS, &semio_framework_test_fixtures::fixture_path!("../../../../🔮️oracles/🔣️.json"));
}

/// 📡️ The codec refuses a kind without a record, so a missing one makes the edit impossible to store.
#[test]
fn every_mutation_kind_has_exactly_one_binary_record() {
    let (mut records, mut tags): (Vec<&str>, Vec<u64>) = dsl::protocol_record::records(semio_s_artifact_norm_en1993_mutations_protocol::LEAF).unzip();
    let mut kinds = KINDS.to_vec();
    records.sort_unstable();
    kinds.sort_unstable();
    assert_eq!(records, kinds);
    tags.sort_unstable();
    tags.dedup();
    assert_eq!(tags.len(), kinds.len());
}
