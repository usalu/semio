/// 🌳️ Artifact tree kit laws: the language-agnostic fixture, a third-party parser oracle, laziness and the tree-only body.

fn artifact_tree_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🌳️artifact-tree/🔣️.json")).expect("artifact tree fixture")
}

fn expected_rows(rows: &serde_json::Value) -> Vec<(String, Option<String>)> {
    rows.as_array().expect("rows").iter().map(|row| (row["label"].as_str().expect("label").to_string(), row["description"].as_str().map(str::to_string))).collect()
}

fn observed(adapter: &dyn ArtifactTreeAdapter, path: &[usize], count: usize) -> Vec<(String, Option<String>)> {
    (0..count)
        .map(|index| {
            let mut at = path.to_vec();
            at.push(index);
            let row = adapter.row(&at, Locale::En).expect("row");
            (row.label, row.description)
        })
        .collect()
}

#[test]
fn artifact_tree_rows_match_the_fixture_and_the_serde_json_oracle() {
    let fixture = artifact_tree_fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let text = case["json"].as_str().expect("json");
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value"));
        let tree = ProviderArtifactTree::new(&provider);
        let top = expected_rows(&case["expectTop"]);
        assert_eq!(tree.child_count(&[]), top.len(), "{}", case["id"]);
        assert_eq!(observed(&tree, &[], top.len()), top, "{}", case["id"]);
        for (index, rows) in case["expectChildren"].as_object().expect("children") {
            let path = [index.parse::<usize>().expect("index")];
            let rows = expected_rows(rows);
            assert_eq!(tree.child_count(&path), rows.len(), "{}", case["id"]);
            assert_eq!(observed(&tree, &path, rows.len()), rows, "{}", case["id"]);
        }
        let oracle: serde_json::Value = serde_json::from_str(text).expect("oracle parse");
        match &oracle {
            serde_json::Value::Object(members) => {
                assert_eq!(members.len(), top.len(), "{}", case["id"]);
                for (label, description) in &top {
                    let member = members.get(label).unwrap_or_else(|| panic!("{}: the oracle has no member {label}", case["id"]));
                    let wanted = match member {
                        serde_json::Value::String(value) => format!("\"{value}\""),
                        serde_json::Value::Bool(_) | serde_json::Value::Number(_) => member.to_string(),
                        serde_json::Value::Array(items) => format!("{} item{}", items.len(), if items.len() == 1 { "" } else { "s" }),
                        serde_json::Value::Object(fields) if fields.get("kind").and_then(|kind| kind.as_str()) == Some("element") => format!("<{}>", fields["name"].as_str().expect("element name")),
                        serde_json::Value::Object(fields) => format!("{} field{}", fields.len(), if fields.len() == 1 { "" } else { "s" }),
                        serde_json::Value::Null => "null".to_string(),
                    };
                    assert_eq!(description.as_deref(), Some(wanted.as_str()), "{}: {label}", case["id"]);
                }
            }
            serde_json::Value::Array(items) => assert_eq!(items.len(), top.len(), "{}", case["id"]),
            _ => panic!("fixture roots are collections"),
        }
    }
}

#[test]
fn artifact_tree_labels_follow_the_language() {
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(semio_framework_pack_json::from_json_str::<DslValue>(r#"[1,2]"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let tree = ProviderArtifactTree::new(&provider);
    assert_eq!(tree.row(&[0], Locale::En).expect("en").label, "Item 1");
    assert_eq!(tree.row(&[0], Locale::De).expect("de").label, "Eintrag 1");
    assert_eq!((tree.title(Locale::En), tree.title(Locale::De)), ("Document".to_string(), "Dokument".to_string()));
}

#[test]
fn artifact_tab_is_a_workbench_artifact_tab_with_both_languages() {
    let tab = semio_s_artifact_stdio_contract_editing::artifact_tree_tab();
    assert_eq!(tab.kind, semio_plugin::PanelTabKind::App(semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()));
    assert_eq!(tab.group, semio_plugin::PanelGroup::Workbench);
    assert_eq!(tab.body_key.as_deref(), Some(ARTIFACT_TREE_BODY_KEY));
    assert!(tab.children.is_empty());
    for locale in [Locale::En, Locale::De] {
        assert_ne!(tab.label.resolve(semio_ui_locale::Terminology::Native, locale), "");
    }
}

fn only_tree_nodes(node: &BuiltNode) -> bool {
    matches!(node.component, semio_ui_contract::Component::Tree(_) | semio_ui_contract::Component::TreeSection(_) | semio_ui_contract::Component::TreeItem(_)) && node.children.iter().all(only_tree_nodes)
}

#[test]
fn a_million_row_artifact_streams_through_windows_and_holds_only_entity_rows() {
    let _arena = ui_arena();
    let provider = LazyPixels { count: 1_000_000 };
    let tree = ProviderArtifactTree::new(&provider);
    assert_eq!(tree.child_count(&[0]), 1_000_000);
    let node_key = ["artifact-tree.rows", "artifact-tree.n.0"].join(TREE_WINDOW_PATH_SEPARATOR);
    let view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: ARTIFACT_TREE_BODY_KEY.into(), node_key, open: Some(true), offset: 999_000, rows: 16 }],
        tree_viewport_rows: Some(16),
        ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let built = render_artifact_tree(&tree, &view, "test.artifact-tree#editor").expect("artifact tree");
    assert!(only_tree_nodes(&built));
    let group = find_key(&built, "artifact-tree.n.0").expect("group row");
    let semio_ui_contract::Component::TreeItem(props) = &group.component else { panic!("group is a tree item") };
    let window = props.window.as_ref().expect("group window");
    assert_eq!((window.total, window.offset), (1_000_000, 999_000));
    assert_eq!(group.children.len(), 16);
    assert_eq!(props.granularity.as_ref().map(|granularity| granularity.as_str()), Some(ARTIFACT_TREE_GRANULARITY));
}

#[test]
fn an_empty_artifact_shows_exactly_one_hint_row() {
    let _arena = ui_arena();
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(DslValue::Object(Vec::new()));
    let built = render_artifact_tree(&ProviderArtifactTree::new(&provider), &ViewModel::new(Locale::De, semio_ui_locale::Terminology::Native), "test.artifact-tree#editor").expect("empty tree");
    assert!(only_tree_nodes(&built));
    assert!(contains_key(&built, "artifact-tree.empty"));
    assert_eq!(built.children.len(), 1);
    assert_eq!(built.children[0].children.len(), 1);
}

fn framework_verbs(case: &serde_json::Value) -> std::collections::BTreeMap<String, semio_plugin::ActionKind> {
    case["verbs"].as_object().into_iter().flatten().map(|(verb, kind)| (verb.clone(), match kind.as_str().expect("kind") { "mutation" => semio_plugin::ActionKind::Mutation, "view" => semio_plugin::ActionKind::View, "interaction" => semio_plugin::ActionKind::Interaction, other => panic!("unknown kind {other}") })).collect()
}

#[test]
fn rendered_artifact_trees_satisfy_the_framework_panel_tree_law() {
    let fixture = artifact_tree_fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let _arena = ui_arena();
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(semio_framework_pack_json::from_json_str::<DslValue>(case["json"].as_str().expect("json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value"));
        let built = render_artifact_tree(&ProviderArtifactTree::new(&provider), &ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native), "test.artifact-tree#editor").expect("artifact tree");
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(built)).expect("projection");
        let tree: serde_json::Value = serde_json::from_str(&projection).expect("projection json");
        let findings = semio_plugin::artifact_app_laws::artifact_panel_tree_findings(&tree, &std::collections::BTreeMap::new());
        let expected: Vec<String> = case["expectFindings"].as_array().expect("findings").iter().map(|finding| finding.as_str().expect("finding").to_string()).collect();
        assert_eq!(findings, expected, "{}", case["id"]);
    }
}

#[test]
fn the_framework_law_rejects_a_planted_mutating_artifact_row() {
    let fixture = artifact_tree_fixture();
    for case in fixture["plantedRows"].as_array().expect("planted rows") {
        let findings = semio_plugin::artifact_app_laws::artifact_panel_tree_findings(&case["tree"], &framework_verbs(case));
        let expected: Vec<String> = case["findings"].as_array().expect("findings").iter().map(|finding| finding.as_str().expect("finding").to_string()).collect();
        assert_eq!(findings, expected, "{}", case["id"]);
    }
}

fn row_ids(node: &BuiltNode, ids: &mut Vec<String>) {
    if node.key.as_str().starts_with("artifact-tree.n.") {
        ids.push(node.key.as_str().to_string());
    }
    node.children.iter().for_each(|child| row_ids(child, ids));
}

#[test]
fn the_targets_walked_without_a_surface_are_the_rows_a_fully_opened_surface_mounts() {
    let fixture = artifact_tree_fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let _arena = ui_arena();
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(semio_framework_pack_json::from_json_str::<DslValue>(case["json"].as_str().expect("json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value"));
        let tree = ProviderArtifactTree::new(&provider);
        let walked = artifact_tree_targets(&tree, Locale::En, &semio_plugin::tree_targets::TreeTargetQuery::Page { from: 0, count: 256 });
        assert!(!walked.more, "{}", case["id"]);
        let mut chains = std::collections::BTreeMap::new();
        for target in &walked.targets {
            let chain = match &target.parent {
                Some(parent) => format!("{}{TREE_WINDOW_PATH_SEPARATOR}{}", chains[parent], target.id),
                None => ["artifact-tree.rows", target.id.as_str()].join(TREE_WINDOW_PATH_SEPARATOR),
            };
            chains.insert(target.id.clone(), chain);
        }
        let view = ViewModel {
            tree_windows: chains.values().map(|node_key| TreeWindowRequest { body_key: ARTIFACT_TREE_BODY_KEY.into(), node_key: node_key.clone(), open: Some(true), offset: 0, rows: 64 }).collect(),
            tree_viewport_rows: Some(256),
            ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
        };
        let mut mounted = Vec::new();
        row_ids(&render_artifact_tree(&tree, &view, "test.artifact-tree#editor").expect("artifact tree"), &mut mounted);
        assert_eq!(walked.targets.iter().map(|target| target.id.clone()).collect::<Vec<_>>(), mounted, "{}", case["id"]);
    }
}

#[test]
fn reading_targets_of_a_million_row_artifact_is_bounded_by_the_query() {
    use semio_plugin::tree_targets::{TreeTargetQuery, TREE_TARGET_CAP};
    let provider = LazyPixels { count: 1_000_000 };
    let tree = ProviderArtifactTree::new(&provider);
    let reads = [("page", TreeTargetQuery::Page { from: 0, count: TREE_TARGET_CAP }, TREE_TARGET_CAP, true), ("named", TreeTargetQuery::Named(vec!["artifact-tree.n.0.999999".into(), "artifact-tree.n.0.1000000".into()]), 1, false), ("span", TreeTargetQuery::Span(vec!["artifact-tree.n.0.10".into(), "artifact-tree.n.0.20".into()]), 11, false)];
    for (name, query, rows, more) in reads {
        let started = std::time::Instant::now();
        let answer = artifact_tree_targets(&tree, Locale::En, &query);
        eprintln!("[tree-targets] {name} {} rows in {:?}", answer.targets.len(), started.elapsed());
        assert_eq!((answer.targets.len(), answer.more), (rows, more), "{name}");
    }
}
