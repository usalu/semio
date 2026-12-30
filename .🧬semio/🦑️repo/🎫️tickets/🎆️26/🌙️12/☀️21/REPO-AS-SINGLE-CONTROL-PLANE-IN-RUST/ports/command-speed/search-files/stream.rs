//! 🧪️ Streamed search: the same tree as the direct projection, hits before it, en and de, stoppable.

use super::*;

fn case() -> Json { serde_json::from_str(include_str!("🔣️.json")).expect("case") }

fn texts(value: &Json) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("text").to_owned()).collect()
}

fn checkout(tag: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().canonicalize().expect("temporary folder").join(format!("semio-search-stream-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, content) in case()["files"].as_object().expect("files") {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        std::fs::write(file, content.as_str().expect("text")).expect("content");
    }
    root
}

#[test]
fn streamed_search_answers_what_the_direct_parse_answers() {
    let root = checkout("same");
    let context = semio_framework_repo_graphql_fs::FsRepoContext::open(&root);
    for row in case()["queries"].as_array().expect("queries") {
        let only_kinds = BTreeMap::from([(TreeNodeKind::File, true), (TreeNodeKind::Section, true)]);
        let filter = TreeFilter { query: row["query"].as_str().expect("query").to_owned(), only_kinds: Some(only_kinds), ..TreeFilter::default() };
        let mut direct = FsTreeSource::load(&context, false, "", Some(&filter));
        direct.include_sections = true;
        let expected = shaped(assembled(&direct), &filter);
        let mut hits = Vec::new();
        let mut seen = |part: &FsTreeSource| {
            let tree = shaped(assembled(part), &filter);
            hits.extend(semio_framework_repo_tree::search_tree_hits(&tree, &filter.query).into_iter().map(|node| (node.kind, node.label.clone(), node.id.clone())));
        };
        let streamed = projected_tree_observed(&context, &filter, "", &|| false, Some(&mut seen)).expect("tree");
        assert_eq!(streamed, expected, "{}", filter.query);
        let mut all = Vec::new();
        flatten_tree(&expected, &mut all);
        assert!(hits.iter().all(|(_, _, id)| all.iter().any(|node| &node.id == id)), "{hits:?}");
        for path in texts(&row["files"]) {
            let name = path.rsplit('/').next().expect("name");
            assert!(hits.iter().any(|(kind, label, _)| *kind == TreeNodeKind::File && label == name), "{path}: {hits:?}");
        }
        let mut sections: Vec<&str> = hits.iter().filter(|(kind, _, _)| *kind == TreeNodeKind::Section).map(|(_, label, _)| label.as_str()).collect();
        sections.sort_unstable();
        sections.dedup();
        let mut wanted = texts(&row["sections"]);
        wanted.dedup();
        assert_eq!(sections, wanted, "{}", filter.query);
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_hit_line_is_printed_once_and_the_count_speaks_both_languages() {
    for row in case()["status"].as_array().expect("status") {
        assert_eq!(hit_status(row["language"].as_str().expect("language"), row["hits"].as_u64().expect("hits") as usize), row["text"].as_str().expect("text"));
    }
    let part = FsTreeSource { files: vec![semio_framework_repo_tree::FileRecord { id: "one".into(), path: "notes/quokka.md".into(), name: "quokka.md".into(), ..Default::default() }], ..FsTreeSource::default() };
    let mut out = Vec::new();
    let mut stream = HitStream::new(TreeFilter { query: "quokka".into(), ..TreeFilter::default() }, "de", &mut out);
    stream.take(&part);
    stream.take(&part);
    stream.finish();
    let text = String::from_utf8(out).expect("utf-8");
    assert_eq!(text.matches("notes/quokka.md").count(), 1, "{text}");
    assert!(text.ends_with("1 Treffer\n"), "{text}");
}

#[test]
fn a_stopped_search_is_cancelled() {
    let root = checkout("stopped");
    let context = semio_framework_repo_graphql_fs::FsRepoContext::open(&root);
    let answer = projected_tree_observed(&context, &TreeFilter { query: "quokka".into(), ..TreeFilter::default() }, "", &|| true, None);
    assert_eq!(answer.err(), Some(semio_framework_repo_codebase::IndexError::Cancelled));
    let _ = std::fs::remove_dir_all(root);
}
