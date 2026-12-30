use super::*;
use protocol::{OpBinary, OpText};

/// 🧫️ Every committed `✅apply` mutation vector of the family, decoded through the bridge the repository test host reaches.
fn vector_mutations() -> Vec<En1992Mutation> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../🧪️tests/🧫️fixtures/🧬️mutations");
    let mut leaves: Vec<_> = std::fs::read_dir(&root).expect("the committed mutation vectors").flatten().map(|entry| entry.path()).collect();
    leaves.sort();
    leaves
        .into_iter()
        .filter_map(|leaf| std::fs::read_to_string(leaf.join("✅apply").join("🔣️.mutation.json")).ok())
        .map(|text| decode_en1992_mutation_json(&text).expect("a committed vector decodes"))
        .collect()
}

#[semio_framework_async_macros::async_test]
async fn op_text_binary_roundtrip_law() {
    let mutations = vector_mutations();
    assert!(!mutations.is_empty(), "no mutation vector found");
    for mutation in mutations {
        let printed = mutation.print_op();
        assert!(!printed.contains('\n'), "print_op must be one line, got {printed:?}");
        let parsed = <En1992Mutation as OpText>::parse_op(&printed).unwrap_or_else(|e| panic!("parse_op({printed:?}) failed: {e}"));
        assert_eq!(parsed, mutation, "print_op/parse_op round-trip mismatch (printed {printed:?})");

        let encoded = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op failed: {e}"));
        let decoded = <En1992Mutation as OpBinary>::decode_op(&encoded).unwrap_or_else(|e| panic!("decode_op failed: {e}"));
        assert_eq!(decoded, mutation, "encode_op/decode_op round-trip mismatch");
    }
}

/// 🔤 A title with every kind of white space is one token of the line and comes back unchanged.
#[test]
fn white_space_inside_a_text_survives_the_line() {
    for title in ["Tank wall W1 (copy)", "Behälterwand\u{a0}W1\u{2009}(Kopie)", "a=b  c\td\ne", " "] {
        let mutation = En1992Mutation::ChangeTitle(change_title::ChangeTitle { new_title: title.into() });
        let printed = mutation.print_op();
        assert_eq!(printed.split_whitespace().count(), 2, "{printed:?}");
        assert_eq!(<En1992Mutation as OpText>::parse_op(&printed).unwrap_or_else(|e| panic!("{printed:?}: {e}")), mutation);
    }
}
