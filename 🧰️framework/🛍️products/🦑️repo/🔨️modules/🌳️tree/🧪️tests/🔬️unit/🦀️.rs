use super::*;

fn leaf(kind: TreeNodeKind, id: &str, label: &str) -> TreeNode {
    tree_node(kind, id, label, "")
}

#[test]
fn sorts_folders_before_files_then_by_label() {
    let mut root = tree_node(TreeNodeKind::Category, "", "root", "");
    root.children = Some(vec![
        leaf(TreeNodeKind::File, "", "z.ts"),
        leaf(TreeNodeKind::File, "", "a.ts"),
        leaf(TreeNodeKind::Folder, "", "src"),
    ]);
    sort_tree_children(&mut root);
    let labels: Vec<String> = children_of(&root).iter().map(|node| node.label.clone()).collect();
    assert_eq!(labels, vec!["src", "a.ts", "z.ts"]);
}

#[test]
fn digest_is_stable_and_content_addressed() {
    let mut left = tree_node(TreeNodeKind::Category, "", "root", "");
    left.children = Some(vec![leaf(TreeNodeKind::File, "a", "a.ts")]);
    let mut right = left.clone();
    assert_eq!(tree_content_digest(&left), tree_content_digest(&right));
    right.children = Some(vec![leaf(TreeNodeKind::File, "b", "b.ts")]);
    assert_ne!(tree_content_digest(&left), tree_content_digest(&right));
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn mermaid_treemap_indents_by_four_spaces_per_level() {
    let treemap = MermaidTreemap {
        title: "Lines of Code".to_string(),
        nodes: vec![MermaidNode {
            label: "🛠️repo".to_string(),
            value: None,
            children: vec![MermaidNode { label: "\"cli\"".to_string(), value: Some(12), children: Vec::new() }],
        }],
    };
    assert_eq!(render_mermaid_treemap(&treemap), "treemap-beta\n\"Lines of Code\"\n    \"🛠️repo\"\n        \"'cli'\": 12\n");
}

#[test]
fn cache_envelope_round_trips_through_the_shared_gzip_codec() {
    let mut tree = leaf(TreeNodeKind::Category, "root", "Root");
    tree.children = Some(vec![leaf(TreeNodeKind::Folder, "f", "folder"), leaf(TreeNodeKind::File, "a", "a.ts")]);
    let payload = encode_tree_cache(&tree);
    assert_eq!(&payload[..3], &[0x1f, 0x8b, 0x08]);
    assert_eq!(decode_tree_cache(&payload).unwrap(), tree);
    assert!(decode_tree_cache(b"not gzip at all!!!!").is_err());
}

#[test]
fn fuzzy_matches_independent_byte_oracle() {
    let corpus: Value = serde_json::from_str(include_str!("../🔦️search/fuzzy-vectors.json")).unwrap();
    assert_eq!(corpus["version"], 1);
    for row in corpus["rows"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        let term = row["term"].as_str().unwrap();
        assert_eq!(levenshtein(text, term), row["distance"].as_u64().unwrap() as usize, "{text:?} {term:?}");
        assert_eq!(fuzzy_contains(text, term), row["matches"].as_bool().unwrap(), "{text:?} {term:?}");
    }
}

#[test]
fn assembled_and_filtered_trees_preserve_the_shared_wire_projections() {
    let source = MemoryTreeSource::from_json(include_str!("../🧫️fixtures/🌳️tree-source.json")).unwrap();
    let expected: Value = serde_json::from_str(include_str!("../🧫️fixtures/📤️tree-build-expectations.json")).unwrap();
    for (include_sections, digest_key) in [(false, "contentDigest"), (true, "contentDigestWithSections")] {
        let root = build_monorepo_tree(&source, TreeBuildOptions { include_sections });
        assert_eq!(tree_content_digest(&root), expected[digest_key].as_str().unwrap());
    }
    let cases: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔎️filter-vectors.json")).unwrap();
    let root = TreeNodeSpec::from_json(&cases["tree"].to_string()).unwrap().to_tree_node();
    for case in cases["vectors"].as_array().unwrap() {
        let filter = TreeFilterSpec::from_json(&case["filter"].to_string()).unwrap().to_filter();
        let outline = tree_outline(&filter_monorepo_tree(root.clone(), Some(&filter)));
        assert_eq!(serde_json::to_value(outline).unwrap(), case["outline"], "{}", case["id"]);
    }
}

#[test]
fn search_document_preserves_field_separators_raw_strings_and_compact_json() {
    let fixture: Value = serde_json::from_str(include_str!("../🔦️search/search-document.json")).unwrap();
    let flattened = fixture["flattened"].as_str().unwrap();
    let mut node = leaf(TreeNodeKind::File, "id", "name");
    node.data = Some(serde_json::from_value(fixture["data"].clone()).unwrap());
    assert_eq!(serialize_tree_node_data(node.data.as_ref()), flattened);
    node.children = Some(vec![leaf(TreeNodeKind::Category, "excluded", "invisible"), leaf(TreeNodeKind::Folder, "f", "child")]);
    let fields = ["name", "id", "", "", &node.uri, "", "", node.kind.as_str(), flattened, "child", "f", "", ""];
    assert_eq!(build_search_document_text(&node), fields.join(" "));
}

#[test]
fn renderers_stop_on_failed_output() {
    use std::io::{self, Write};

    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::ErrorKind::BrokenPipe.into()) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    let mut root = leaf(TreeNodeKind::Category, "", "root");
    root.children = Some(vec![leaf(TreeNodeKind::File, "file", "Grün.rs")]);
    assert_eq!(write_monorepo_tree(&mut Closed, &root, &DefaultEntityRenderer).unwrap_err().kind(), io::ErrorKind::BrokenPipe);
    assert_eq!(write_monorepo_tree_markdown(&mut Closed, &root, &DefaultEntityRenderer).unwrap_err().kind(), io::ErrorKind::BrokenPipe);
}
