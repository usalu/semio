use super::*;
use store::snapshot::ArtifactDsl;

const SHIPPED: [&str; 6] = [
    include_str!("../../../🖼️assets/🎬️demo/🗣️.dsl.semio"),
    include_str!("../../../🖼️assets/✂️prune-stubs/🗣️.dsl.semio"),
    include_str!("../../../🖼️assets/🧢️cap-open-ports/🗣️.dsl.semio"),
    include_str!("../../../🖼️assets/🌱️grow-chain/🗣️.dsl.semio"),
    include_str!("../../../🖼️assets/🔁️oscillating/🗣️.dsl.semio"),
    include_str!("../../../🖼️assets/📄️blank/🗣️.dsl.semio"),
];

#[test]
fn every_shipped_example_parses_prints_itself_and_resolves_its_working_graph() {
    let mut children = std::collections::BTreeSet::new();
    let mut rewritten = Vec::new();
    for text in SHIPPED {
        let document = RewritingSnapshot::parse_dsl(text).unwrap_or_else(|error| panic!("{}: {error:?}", text.lines().nth(1).unwrap_or_default()));
        let child_id = document.working_graph.content.child_id.clone();
        let printed = document.print_dsl();
        if printed != text {
            rewritten.push(format!("<<<{child_id}\n{printed}>>>"));
        }
        let pack = genesis_working_child_pack(&document, WORKING_CHILD_SLOT, &child_id).unwrap_or_else(|error| panic!("{child_id}: {error:?}"));
        assert!(pack.is_some_and(|pack| !pack.is_empty()), "{child_id}");
        if text != SHIPPED[5] {
            children.insert(child_id);
        }
    }
    assert!(rewritten.is_empty(), "not in canonical form:\n{}", rewritten.join("\n"));
    assert_eq!(children, EXAMPLE_GRAPHS.iter().map(|(id, _)| id.to_string()).collect());
}

#[test]
fn the_blank_example_is_the_blank_rule() {
    assert_eq!(SHIPPED[5], empty_rule_state().print_dsl());
    assert_eq!(RewritingSnapshot::parse_dsl(SHIPPED[5]).unwrap(), empty_rule_state());
}
