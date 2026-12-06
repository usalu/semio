extern crate semio_framework_repo_tree as tree;
fn main() {
    let source = tree::MemoryTreeSource::from_json(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let node = tree::build_monorepo_tree(&source, tree::TreeBuildOptions { include_sections: std::env::args().nth(2).is_some() });
    print!("{}", tree::canonical_tree_json(&node));
}
