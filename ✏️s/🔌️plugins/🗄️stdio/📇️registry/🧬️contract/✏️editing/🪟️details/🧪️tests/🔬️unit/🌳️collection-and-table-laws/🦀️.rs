use semio_plugin::WindowLayoutNode;
/// 🌳️ Collection rows, table first paint, paging, derived schema controls and revisioned inputs.

#[test]
fn root_add_section_uses_the_parent_window_path_for_all_seven_variants() {
    struct Root;
    impl SnapshotDetailsProvider for Root {
        fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
            match path { [] => Some(SnapshotDetailValue::Object), [SnapshotDetailPathSegment::Key(_)] => Some(SnapshotDetailValue::String("value".into())), _ => None }
        }
        fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize { if path.is_empty() { 33 } else { 0 } }
        fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> { (path.is_empty() && index < 33).then(|| format!("field-{index}")) }
        fn has_source(&self) -> bool { true }
        fn source(&self) -> Option<String> { Some(serde_json::json!({"fields": vec!["x".repeat(115); 33]}).to_string()) }
        fn collection_insertion_key(&self, _: &[SnapshotDetailPathSegment]) -> Option<String> { Some("extra".into()) }
    }
    let _arena = ui_arena();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪟️collection-tree-shape/🔣️.json")).unwrap();
    let case = &fixture["rootAddWindow"];
    let parent = case["parent"].as_str().unwrap();
    let section = case["section"].as_str().unwrap();
    let rows = case["rows"].as_u64().unwrap() as u32;
    assert_eq!(parent, ROOT_SECTION_ID);
    for (open, expected) in [(false, 0), (true, rows as usize)] {
        let view = ViewModel { tree_windows: vec![
            TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: parent.into(), open: Some(true), offset: 0, rows: 33 },
            TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [parent, section].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(open), offset: 0, rows },
        ], tree_viewport_rows: Some(39), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let root = render_snapshot_details_provider_revisioned(&Root, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.root#editor", &TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY)).expect("root Add section");
        let add = find_key(&root, section).expect("Add window");
        assert_eq!(add.children.len(), expected);
        if open {
            assert!(contains_key(add, case["first"].as_str().unwrap()));
            assert!(contains_key(add, case["last"].as_str().unwrap()));
            for (index, row) in add.children.iter().enumerate() {
                let semio_ui_contract::Component::TreeItem(props) = &row.component else { panic!("each window row must be a tree item") };
                assert!(row.bindings.is_empty(), "tree row actions belong to its target");
                let target = props.target.as_ref().expect("Add row target");
                assert_eq!(target.scope.as_str(), "test.root#editor");
                assert_eq!(target.activation.as_ref().map(|name| name.as_str()), Some(INSERT_SNAPSHOT_VALUE_ACTION_ID));
                let args = serde_json::to_value(target.args.as_ref().expect("Add row insertion arguments")).expect("row arguments JSON");
                assert_eq!(args["path"], case["insertPath"]);
                assert_eq!(args["value"], case["values"][index]);
            }
        }
    }
}

#[test]
fn collection_rows_are_open_windowed_tree_item_descendants_with_edit_controls() {
    let _arena = ui_arena();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪟️collection-tree-shape/🔣️.json")).expect("collection tree fixture");
    let source = serde_json::to_string(&fixture["snapshot"]).expect("third-party snapshot oracle");
    let schema = serde_json::to_string(&fixture["input"]["schema"]).expect("third-party schema oracle");
    let collection_key = fixture["collectionKey"].as_str().expect("collection key");
    let expected_values = fixture["expectedValues"].as_array().expect("expected values");
    let snapshot: DslValue = semio_framework_pack_json::from_json_str(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native fixture parse");
    let native_source = snapshot_edit_source(&snapshot);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&native_source).expect("third-party native-source oracle"), fixture["snapshot"]);
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value_and_schema(snapshot, &schema);
    let records_path = [SnapshotDetailPathSegment::Key(collection_key.into())];
    let records_id = path_id(&records_path);
    let children_id = format!("{records_id}{}", fixture["windowSuffix"].as_str().expect("window suffix"));
    let node_key = [ROOT_SECTION_ID, children_id.as_str()].join(TREE_WINDOW_PATH_SEPARATOR);
    let closed_view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: node_key.clone(), open: Some(false), offset: 0, rows: expected_values.len() as u32 }],
        tree_viewport_rows: Some(16),
        ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let closed = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.collection-tree-shape#editor", &TreeWindows::for_body(&closed_view, SNAPSHOT_DETAILS_BODY_KEY)).expect("closed collection render");
    let closed_records = find_key(&closed, &records_id).expect("closed records item");
    let semio_ui_contract::Component::TreeItem(closed_props) = &closed_records.component else { panic!("collection must render as a tree item") };
    assert_eq!(closed_props.default_open, Some(true));
    assert_eq!(closed_props.window.as_ref().map(|window| window.total), Some(expected_values.len() as u32));
    assert!(!closed_records.children.iter().any(|child| matches!(child.component, semio_ui_contract::Component::TreeItem(_))), "closed host state must not materialize entry rows");

    let open_view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: expected_values.len() as u32 }],
        tree_viewport_rows: Some(16),
        ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let open = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.collection-tree-shape#editor", &TreeWindows::for_body(&open_view, SNAPSHOT_DETAILS_BODY_KEY)).expect("open collection render");
    let records = find_key(&open, &records_id).expect("open records item");
    let semio_ui_contract::Component::TreeItem(props) = &records.component else { panic!("collection must remain a tree item") };
    let window = props.window.as_ref().expect("collection tree item window");
    assert_eq!((window.total, window.offset), (expected_values.len() as u32, 0));
    assert_eq!(props.default_open, Some(true));
    assert!(contains_key(records, &format!("{records_id}-add-template")), "typed creation remains independently actionable");
    assert!(!records.children.iter().any(|child| matches!(child.component, semio_ui_contract::Component::TreeSection(_))), "tree sections may only be direct tree-root children");
    for (index, expected) in expected_values.iter().enumerate() {
        let child_path = [SnapshotDetailPathSegment::Key(collection_key.into()), SnapshotDetailPathSegment::Index(index)];
        let child_id = path_id(&child_path);
        let child = records.children.iter().find(|child| child.key.as_str() == child_id).expect("materialized entry must be a direct descendant");
        assert!(matches!(child.component, semio_ui_contract::Component::TreeItem(_)));
        let value_id = path_id(&[SnapshotDetailPathSegment::Key(collection_key.into()), SnapshotDetailPathSegment::Index(index), SnapshotDetailPathSegment::Key("value".into())]);
        let value = find_key(child, &value_id).expect("entry value remains reachable");
        assert!(matches!(value.component, semio_ui_contract::Component::TreeItem(_)));
        let editor = find_key(value, &format!("{value_id}-text")).expect("entry value remains editable");
        let semio_ui_contract::Component::Input(editor_props) = &editor.component else { panic!("entry value text input") };
        assert_eq!(editor_props.value.as_str(), expected.as_str().expect("expected value"));
        assert!(editor_props.draft_target.as_ref().is_some_and(|target| target.as_str().contains(SET_SNAPSHOT_VALUE_ACTION_ID)));
    }
    let rendered_entries = expected_values
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let entry_id = path_id(&[SnapshotDetailPathSegment::Key(collection_key.into()), SnapshotDetailPathSegment::Index(index)]);
            let entry = find_key(records, &entry_id).expect("projected entry");
            let semio_ui_contract::Component::TreeItem(entry_props) = &entry.component else { panic!("projected entry tree item") };
            let value_id = path_id(&[SnapshotDetailPathSegment::Key(collection_key.into()), SnapshotDetailPathSegment::Index(index), SnapshotDetailPathSegment::Key("value".into())]);
            let value = find_key(entry, &value_id).expect("projected value");
            let semio_ui_contract::Component::TreeItem(value_props) = &value.component else { panic!("projected value tree item") };
            let input = find_key(value, &format!("{value_id}-text")).expect("projected value input");
            let semio_ui_contract::Component::Input(input_props) = &input.component else { panic!("projected value input component") };
            let action = input.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::Commit).map(|binding| binding.action.name.as_str());
            serde_json::json!({
                "key": entry.key.as_str(),
                "label": entry_props.label.0.as_str(),
                "defaultOpen": entry_props.default_open,
                "value": {
                    "key": value.key.as_str(),
                    "label": value_props.label.0.as_str(),
                    "input": {
                        "key": input.key.as_str(),
                        "label": input.accessibility.label.as_ref().map(|label| label.0.as_str()),
                        "value": input_props.value.as_str(),
                        "action": action,
                        "draftTargetContains": SET_SNAPSHOT_VALUE_ACTION_ID,
                    },
                },
            })
        })
        .collect::<Vec<_>>();
    let rendered_hierarchy = serde_json::json!({
        "key": records.key.as_str(),
        "label": props.label.0.as_str(),
        "defaultOpen": props.default_open,
        "window": { "total": window.total, "offset": window.offset },
        "entries": rendered_entries,
    });
    assert_eq!(rendered_hierarchy, fixture["rendererHierarchy"], "the renderer fixture must remain an exact semantic projection of the native hierarchy");
}

#[test]
fn table_details_first_paint_keeps_fields_reachable_across_repeated_projection() {
    let _arena = ui_arena();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪟️first-paint/🔣️.json")).unwrap();
    let source = serde_json::to_string(&fixture["snapshot"]).unwrap();
    let schema = serde_json::to_string(&fixture["input"]["schema"]).unwrap();
    let snapshot: DslValue = semio_framework_pack_json::from_json_str(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&snapshot_edit_source(&snapshot)).unwrap(), fixture["snapshot"]);
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value_and_schema(snapshot, &schema);
    let folded_collection = fixture["foldedPath"][0].as_str().expect("folded collection key");
    let folded_collection_id = path_id(&[SnapshotDetailPathSegment::Key(folded_collection.into())]);
    let closed_view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [ROOT_SECTION_ID, &folded_collection_id].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(false), offset: 0, rows: 16 }],
        tree_viewport_rows: Some(16),
        ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    for _ in 0..fixture["repeatCount"].as_u64().unwrap() {
        let tree = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.table-details#editor", &TreeWindows::for_body(&closed_view, SNAPSHOT_DETAILS_BODY_KEY)).expect("details first paint");
        for key in fixture["firstPaintFields"].as_array().unwrap() {
            assert!(contains_key(&tree, &path_id(&[SnapshotDetailPathSegment::Key(key.as_str().unwrap().into())])), "field {key} must remain reachable");
        }
        let path = fixture["foldedPath"]
            .as_array()
            .unwrap()
            .iter()
            .map(|segment| match segment {
                serde_json::Value::String(key) => SnapshotDetailPathSegment::Key(key.clone()),
                serde_json::Value::Number(index) => SnapshotDetailPathSegment::Index(index.as_u64().unwrap() as usize),
                _ => panic!("fixture path segment"),
            })
            .collect::<Vec<_>>();
        assert!(!contains_key(&tree, &path_id(&path)), "folded collection payload stays unmaterialized");
        let mut retirement = ui_contract::BuiltTreeRetirement::new(tree);
        while !retirement.close_step(1, 4096).unwrap().complete {}
        while !ui_contract::close_ui_value_page_with_grant(1, 4096).unwrap().complete {}
    }
}

#[test]
fn nested_collection_honours_an_explicit_second_page_without_counting_controls_as_rows() {
    let _arena = ui_arena();
    let provider = LazyPixels { count: 1_000 };
    let pixels_path = [SnapshotDetailPathSegment::Key("pixels".into())];
    let pixels_id = path_id(&pixels_path);
    let node_key = [ROOT_SECTION_ID, &pixels_id].join(TREE_WINDOW_PATH_SEPARATOR);
    let view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 100, rows: 3 }],
        tree_viewport_rows: Some(4),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let windows = TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY);
    let node = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "s.stdio.png@test/*#editor", &windows).expect("nested details page");
    for index in 100..103 {
        let path = [SnapshotDetailPathSegment::Key("pixels".into()), SnapshotDetailPathSegment::Index(index)];
        assert!(contains_key(&node, &path_id(&path)), "requested logical row {index} is reachable");
    }
    for index in [0, 99, 103] {
        let path = [SnapshotDetailPathSegment::Key("pixels".into()), SnapshotDetailPathSegment::Index(index)];
        assert!(!contains_key(&node, &path_id(&path)), "row {index} is outside the requested page");
    }
}

#[test]
fn derived_schema_controls_render_only_the_requested_pages() {
    let _arena = ui_arena();
    use std::cell::Cell;
    struct DerivedControls {
        variant_reads: Cell<usize>,
        property_reads: Cell<usize>,
        variants: usize,
        properties: usize,
    }
    impl SnapshotDetailsProvider for DerivedControls {
        fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
            path.is_empty().then_some(SnapshotDetailValue::Object)
        }
        fn child_count(&self, _path: &[SnapshotDetailPathSegment]) -> usize {
            0
        }
        fn object_key(&self, _path: &[SnapshotDetailPathSegment], _index: usize) -> Option<String> {
            None
        }
        fn variant_count(&self, path: &[SnapshotDetailPathSegment], _locale: Locale) -> usize {
            if path.is_empty() {
                self.variants
            } else {
                0
            }
        }
        fn variant(&self, path: &[SnapshotDetailPathSegment], _locale: Locale, index: usize) -> Option<SnapshotDetailVariant> {
            if !path.is_empty() || index >= self.variants {
                return None;
            }
            self.variant_reads.set(self.variant_reads.get() + 1);
            Some(SnapshotDetailVariant { label: format!("Variant {index}"), value: DslValue::Object(vec![("kind".into(), DslValue::String(format!("variant-{index}")))]) })
        }
        fn missing_property_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
            if path.is_empty() {
                self.properties
            } else {
                0
            }
        }
        fn missing_property_template(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<(String, DslValue)> {
            if !path.is_empty() || index >= self.properties {
                return None;
            }
            self.property_reads.set(self.property_reads.get() + 1);
            Some((format!("optional{index}"), DslValue::String(String::new())))
        }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪟️derived-controls/🔣️.json")).expect("derived-control paging fixture");
    let number = |group: &str, field: &str| fixture[group][field].as_u64().expect("fixture number") as usize;
    let provider = DerivedControls { variant_reads: Cell::new(0), property_reads: Cell::new(0), variants: number("variants", "total"), properties: number("missingProperties", "total") };
    let variant_id = format!("{ROOT_PATH_ID}-variants");
    let property_id = format!("{ROOT_PATH_ID}-missing-properties");
    let view = ViewModel {
        tree_windows: vec![
            TreeWindowRequest {
                body_key: SNAPSHOT_DETAILS_BODY_KEY.into(),
                node_key: [ROOT_SECTION_ID, variant_id.as_str()].join(TREE_WINDOW_PATH_SEPARATOR),
                open: Some(true),
                offset: number("variants", "offset") as u32,
                rows: number("variants", "rows") as u32,
            },
            TreeWindowRequest {
                body_key: SNAPSHOT_DETAILS_BODY_KEY.into(),
                node_key: [ROOT_SECTION_ID, property_id.as_str()].join(TREE_WINDOW_PATH_SEPARATOR),
                open: Some(true),
                offset: number("missingProperties", "offset") as u32,
                rows: number("missingProperties", "rows") as u32,
            },
        ],
        tree_viewport_rows: Some(128),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let windows = TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY);
    let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.derived-controls#editor", &windows).expect("windowed derived controls");
    for index in 100..103 {
        assert!(contains_key(&rendered, &format!("{ROOT_PATH_ID}-variant-{index}")));
    }
    for index in 200..202 {
        assert!(contains_key(&rendered, &format!("{ROOT_PATH_ID}-add-property-{index}")));
    }
    assert_eq!(provider.variant_reads.get(), number("variants", "rows"));
    assert_eq!(provider.property_reads.get(), number("missingProperties", "rows"));
}

#[test]
fn split_layout_keeps_canvas_and_details_visible() {
    let layout = snapshot_details_split_layout("framework.window.tree");
    let WindowLayoutNode::Split { children, .. } = layout.root else { panic!("details layout must be split") };
    assert_eq!(children.len(), 2);
    for child in &children {
        let WindowLayoutNode::Stack { children: windows, .. } = child else { panic!("details layout children must be stacks") };
        assert!(windows.iter().all(|window| matches!(window, WindowLayoutNode::Window { title: None, .. })), "titles must come from the localized window-kind labels");
    }
    let details = snapshot_details_window_definition();
    assert_eq!(details.label.resolve(semio_ui_locale::Terminology::Native, Locale::En), "Details");
    assert_eq!(details.label.resolve(semio_ui_locale::Terminology::Native, Locale::De), "Details");
}

#[test]
fn numeric_controls_preserve_json_number_kinds_through_the_action_parser() {
    let _arena = ui_arena();
    struct Numeric(Number);
    impl SnapshotDetailsProvider for Numeric {
        fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
            path.is_empty().then(|| SnapshotDetailValue::Number(self.0))
        }
        fn child_count(&self, _path: &[SnapshotDetailPathSegment]) -> usize {
            0
        }
        fn object_key(&self, _path: &[SnapshotDetailPathSegment], _index: usize) -> Option<String> {
            None
        }
    }
    for (number, expected) in [(Number::Float(1.0), DslValue::Number(Number::Float(1.0))), (Number::UInt(u64::MAX), DslValue::Number(Number::UInt(u64::MAX))), (Number::Int(i64::MIN), DslValue::Number(Number::Int(i64::MIN)))] {
        let rendered = render_snapshot_details_provider_revisioned(&Numeric(number), semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.number#editor", &TreeWindows::unhosted()).expect("number details");
        let input = find_key(&rendered, &format!("{ROOT_PATH_ID}-number")).expect("number input");
        let semio_ui_contract::Component::Input(props) = &input.component else { panic!("number editor must remain an exact JSON text input") };
        assert_eq!(props.kind, semio_ui_contract::InputKind::Text);
        assert!(props.draft_target.as_ref().is_some_and(|target| target.as_str().contains(SET_SNAPSHOT_VALUE_ACTION_ID)));
        let binding = input.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::Commit).expect("commit binding");
        let Some(UiValue::Map(arguments)) = &binding.args else { panic!("static arguments") };
        assert!(arguments.iter().any(|(key, value)| key.as_str() == "valueEncoding" && matches!(value, UiValue::Text(value) if value.as_str() == "json")));
        let args = DslValue::Object(vec![("path".into(), DslValue::String(String::new())), ("value".into(), DslValue::String(props.value.as_str().into())), ("valueEncoding".into(), DslValue::String("json".into()))]);
        let event = snapshot_edit_event_from_action(SET_SNAPSHOT_VALUE_ACTION_ID, Some(&args)).expect("parse").expect("known action");
        assert_eq!(event, SnapshotEditEvent::SetValue { path: String::new(), value: expected });
    }
}

#[test]
fn revisioned_details_inputs_publish_the_exact_committed_document_revision() {
    let _arena = ui_arena();
    struct Text;
    impl SnapshotDetailsProvider for Text {
        fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
            path.is_empty().then(|| SnapshotDetailValue::String("value".into()))
        }
        fn child_count(&self, _path: &[SnapshotDetailPathSegment]) -> usize {
            0
        }
        fn object_key(&self, _path: &[SnapshotDetailPathSegment], _index: usize) -> Option<String> {
            None
        }
    }
    let rendered = render_snapshot_details_provider_revisioned(&Text, ui_contract::UiPublicationRevision(u64::MAX), Locale::En, "test.publication#editor", &TreeWindows::unhosted()).expect("revisioned details");
    let input = find_key(&rendered, &format!("{ROOT_PATH_ID}-text")).expect("text input");
    let ui_contract::Component::Input(props) = &input.component else { panic!("text details remain an input") };
    assert_eq!(props.publication_revision, Some(ui_contract::UiPublicationRevision(u64::MAX)));
    assert_eq!(serde_json::to_value(props.publication_revision).expect("third-party serde oracle"), serde_json::Value::String(u64::MAX.to_string()));
}
/// 🔑️ LAW: a schema-keyed array exposes a JSON-pointer object-key rename address without changing its stored item path.
#[test]
fn schema_keyed_collection_exposes_escaped_rename_address() {
    let _arena = ui_arena();
    let schema = r#"{"type":"object","properties":{"entries":{"type":"array","x-semio-keyed-by":"key","items":{"type":"object","properties":{"key":{"type":"string"},"value":{"type":"string"}},"required":["key","value"]}}}}"#;
    let value = DslValue::from(serde_json::json!({"entries":[{"key":"A/B~C","value":"retained"}]}));
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value_and_schema(value, schema);
    let path = vec![SnapshotDetailPathSegment::Key("entries".into()), SnapshotDetailPathSegment::Index(0)];
    assert_eq!(provider.keyed_rename(&path), Some(("/entries/A~1B~0C".into(), "A/B~C".into())));
    for locale in [Locale::En, Locale::De] {
        let row = detail_tree_and_window::detail_node(&provider, &path, "Item 1", None, Some((0, 1)), labels(locale), "test.keyed#editor", &TreeWindows::unhosted(), Some(semio_ui_contract::UiPublicationRevision(1))).unwrap();
        let input = find_key(&row, &format!("{}-key", path_id(&path))).expect("keyed rename control");
        let binding = input.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::Commit).expect("rename commit");
        assert_eq!(binding.action.name.as_str(), "renameSnapshotKey");
        let Some(UiValue::Map(args)) = &binding.args else { panic!("rename arguments") };
        assert!(args.iter().any(|(key, value)| key.as_str() == "path" && matches!(value, UiValue::Text(value) if value.as_str() == "/entries/A~1B~0C")));
        let renamed = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value_and_schema(DslValue::from(serde_json::json!({"entries":[{"key":"next","value":"retained"}]})), schema);
        let next = detail_tree_and_window::detail_node(&renamed, &path, "Item 1", None, Some((0, 1)), labels(locale), "test.keyed#editor", &TreeWindows::unhosted(), Some(semio_ui_contract::UiPublicationRevision(2))).unwrap();
        let next_input = find_key(&next, &format!("{}-key", path_id(&path))).expect("republished rename control");
        let (semio_ui_contract::Component::Input(before), semio_ui_contract::Component::Input(after)) = (&input.component, &next_input.component) else { panic!("rename inputs") };
        assert_eq!(before.draft_target, after.draft_target, "rename keeps the storage row's draft identity");
        let next_binding = next_input.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::Commit).expect("new rename commit");
        let Some(UiValue::Map(next_args)) = &next_binding.args else { panic!("new rename arguments") };
        assert!(next_args.iter().any(|(key, value)| key.as_str() == "path" && matches!(value, UiValue::Text(value) if value.as_str() == "/entries/next")));
    }
    let ordinary = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value_and_schema(DslValue::from(serde_json::json!({"entries":[{"key":"x","value":"y"}]})), &schema.replace("\"x-semio-keyed-by\":\"key\",", ""));
    assert_eq!(ordinary.keyed_rename(&path), None);
    let read_only = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value_and_schema(DslValue::from(serde_json::json!({"entries":[{"key":"x","value":"y"}]})), &schema.replace("\"key\":{\"type\":\"string\"}", "\"key\":{\"type\":\"string\",\"readOnly\":true}"));
    assert_eq!(read_only.keyed_rename(&path), None);
}

/// 🧱️ LAW: an unbindable virtual key suppresses only its rename control, not the Details row.
#[test]
fn oversized_keyed_rename_does_not_break_details_row() {
    let _arena = ui_arena();
    struct LongKey;
    impl SnapshotDetailsProvider for LongKey {
        fn value(&self, _path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> { Some(SnapshotDetailValue::String("value".into())) }
        fn child_count(&self, _path: &[SnapshotDetailPathSegment]) -> usize { 0 }
        fn object_key(&self, _path: &[SnapshotDetailPathSegment], _index: usize) -> Option<String> { None }
        fn keyed_rename(&self, _path: &[SnapshotDetailPathSegment]) -> Option<(String, String)> {
            let key = "a".repeat(semio_ui_contract::UI_TEXT_MAX_BYTES * semio_ui_contract::UI_VALUE_MAX_ITEMS + 1);
            Some((format!("/entries/{key}"), key))
        }
    }
    let path = vec![SnapshotDetailPathSegment::Index(0)];
    let row = detail_tree_and_window::detail_node(&LongKey, &path, "Item", None, Some((0, 1)), labels(Locale::En), "test.keyed#editor", &TreeWindows::unhosted(), None).expect("ordinary row survives");
    assert!(find_key(&row, &format!("{}-key", path_id(&path))).is_none());
    assert!(find_key(&row, &format!("{}-text", path_id(&path))).is_some());
}
