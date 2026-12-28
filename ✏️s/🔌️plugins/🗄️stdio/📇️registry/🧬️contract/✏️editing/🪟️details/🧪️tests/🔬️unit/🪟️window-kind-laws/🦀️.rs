/// 🪟️ The details and source windows are two single-purpose window kinds over one document.

struct SourceFixtureProvider(DslSnapshotDetailsProvider<'static, NativeLazySnapshot>, String);

impl SnapshotDetailsProvider for SourceFixtureProvider {
    fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
        self.0.value(path)
    }
    fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
        self.0.child_count(path)
    }
    fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> {
        self.0.object_key(path, index)
    }
    fn has_source(&self) -> bool {
        true
    }
    fn source(&self) -> Option<String> {
        Some(self.1.clone())
    }
}

fn window_kind_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🪟️window-kinds/🔣️.json")).expect("window kind fixture")
}

fn window_kind_provider(fixture: &serde_json::Value) -> SourceFixtureProvider {
    let snapshot: DslValue = semio_framework_pack_json::from_json_str(&fixture["snapshot"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture snapshot");
    let source = snapshot_edit_source(&snapshot);
    SourceFixtureProvider(DslSnapshotDetailsProvider::from_value(snapshot), source)
}

fn locale_name(locale: Locale) -> &'static str {
    if locale == Locale::De { "de" } else { "en" }
}

fn collect_keys(node: &BuiltNode, keys: &mut Vec<String>) {
    keys.push(node.key.as_str().to_string());
    node.children.iter().for_each(|child| collect_keys(child, keys));
}

fn draft_surface(node: &BuiltNode) -> Option<&BuiltNode> {
    matches!(node.component, semio_ui_contract::Component::Surface(_)).then_some(node).or_else(|| node.children.iter().find_map(draft_surface))
}

fn draft_scene_and_settings(surface: &BuiltNode) -> (semio_ui_scene::TextEditorScene, serde_json::Value) {
    let semio_ui_contract::Component::Surface(props) = &surface.component else { panic!("draft must be a surface") };
    let mut scene: semio_ui_scene::TextEditorScene = semio_ui_scene::decode(props).expect("draft scene");
    for carrier in &surface.children {
        let mut payload = String::new();
        let mut frontier = vec![carrier];
        while let Some(node) = frontier.pop() {
            if let semio_ui_contract::Component::Text(text) = &node.component {
                payload.push_str(&text.packed_payload());
            }
            frontier.extend(node.children.iter().rev());
        }
        assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), payload));
    }
    let settings = serde_json::from_str(scene.settings_json.as_deref().expect("draft settings")).expect("settings JSON");
    (scene, settings)
}

#[test]
fn details_and_source_are_two_declared_window_kinds_in_both_languages() {
    let fixture = window_kind_fixture();
    for (name, definition, id, body_key) in [
        ("details", snapshot_details_window_definition(), SNAPSHOT_DETAILS_WINDOW_KIND_ID, SNAPSHOT_DETAILS_BODY_KEY),
        ("source", snapshot_source_window_definition(), SNAPSHOT_SOURCE_WINDOW_KIND_ID, SNAPSHOT_SOURCE_BODY_KEY),
    ] {
        let expected = &fixture["kinds"][name];
        assert_eq!(definition.id, expected["id"].as_str().unwrap());
        assert_eq!(definition.id, id);
        assert_eq!(definition.body_key, expected["bodyKey"].as_str().unwrap());
        assert_eq!(definition.body_key, body_key);
        assert_eq!(serde_json::to_value(&definition.icon_id).unwrap(), expected["icon"]);
        assert!(definition.actions.is_empty(), "{name}: edits are app commands, never window actions");
        for locale in [Locale::En, Locale::De] {
            assert_eq!(definition.label.resolve(semio_ui_locale::Terminology::Native, locale), expected["label"][locale_name(locale)].as_str().unwrap());
        }
    }
    assert_ne!(SNAPSHOT_DETAILS_WINDOW_KIND_ID, SNAPSHOT_SOURCE_WINDOW_KIND_ID);
    assert_ne!(SNAPSHOT_DETAILS_BODY_KEY, SNAPSHOT_SOURCE_BODY_KEY);
    assert_eq!(fixture["kinds"]["source"]["editAction"], REPLACE_SNAPSHOT_SOURCE_ACTION_ID);
}

#[test]
fn the_details_body_has_no_source_section_even_when_the_document_has_source() {
    let _arena = ui_arena();
    let fixture = window_kind_fixture();
    let provider = window_kind_provider(&fixture);
    assert!(provider.has_source(), "the document offers its source; only the source window shows it");
    for locale in [Locale::En, Locale::De] {
        let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), locale, "test.window-kinds#editor", &TreeWindows::unhosted()).expect("details body");
        let mut keys = Vec::new();
        collect_keys(&rendered, &mut keys);
        assert!(keys.iter().all(|key| !key.contains("source")), "details keys: {keys:?}");
        let mut stack = vec![&rendered];
        while let Some(node) = stack.pop() {
            if matches!(node.component, semio_ui_contract::Component::Surface(_)) {
                let (_, settings) = draft_scene_and_settings(node);
                assert_ne!(settings["editAction"], REPLACE_SNAPSHOT_SOURCE_ACTION_ID, "no replace-source draft inside the details body");
            }
            stack.extend(node.children.iter());
        }
    }
}

#[test]
fn the_source_body_has_apply_and_discard_and_shows_the_document_source() {
    let _arena = ui_arena();
    let fixture = window_kind_fixture();
    let provider = window_kind_provider(&fixture);
    for locale in [Locale::En, Locale::De] {
        let rendered = render_snapshot_source_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), locale).expect("source body");
        assert!(find_key(&rendered, SOURCE_DRAFT_ID).is_some());
        let (scene, settings) = draft_scene_and_settings(draft_surface(&rendered).expect("source draft surface"));
        let controls = &fixture["kinds"]["source"]["controls"][locale_name(locale)];
        assert_eq!(settings["applyLabel"], controls[0]);
        assert_eq!(settings["discardLabel"], controls[1]);
        assert_eq!(settings["editAction"], REPLACE_SNAPSHOT_SOURCE_ACTION_ID);
        assert_eq!(settings["readOnly"], false);
        assert_eq!(settings["commit"], "explicit");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.buffer).expect("third-party source oracle"), fixture["snapshot"]);
        assert_eq!(scene.buffer, provider.1);
    }
}

#[test]
fn the_default_stack_holds_details_and_source_as_tabs_of_one_stack() {
    let fixture = window_kind_fixture();
    let expected: Vec<&str> = fixture["defaultStack"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    let layout = snapshot_details_split_layout("framework.window.tree");
    let WindowLayoutNode::Split { children, .. } = layout.root else { panic!("details layout must be split") };
    let WindowLayoutNode::Stack { children: tabs, .. } = &children[1] else { panic!("details stack") };
    let kinds: Vec<&str> = tabs.iter().map(|tab| match tab { WindowLayoutNode::Window { window_kind_id, .. } => window_kind_id.as_str(), _ => panic!("tab must be a window") }).collect();
    assert_eq!(kinds, expected);
}

#[test]
fn selected_subtree_is_read_only_without_instant_edits() {
    let _arena = ui_arena();
    let provider = window_kind_provider(&window_kind_fixture());
    let path = [SnapshotDetailPathSegment::Key("schema".into())];
    let rendered = render_snapshot_details_subtree_provider_revisioned(&provider, &path, semio_ui_contract::UiPublicationRevision(42), Locale::En, "test.window-kinds#editor", &TreeWindows::unhosted()).unwrap();
    assert!(draft_surface(&rendered).is_none());
    let mut stack = vec![&rendered];
    while let Some(node) = stack.pop() {
        if matches!(node.component, semio_ui_contract::Component::Button(_) | semio_ui_contract::Component::Input(_) | semio_ui_contract::Component::Select(_) | semio_ui_contract::Component::Toggle(_)) {
            assert!(node.bindings.is_empty(), "selected controls must not dispatch an unfenced immediate edit");
        }
        stack.extend(node.children.iter());
    }
}
