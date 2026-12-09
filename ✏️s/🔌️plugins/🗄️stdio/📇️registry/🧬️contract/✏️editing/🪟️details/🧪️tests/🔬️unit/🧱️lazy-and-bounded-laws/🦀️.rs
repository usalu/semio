/// 🧱️ Bounded leaf, lazy native snapshot and lazy collection details laws.

#[test]
fn intrinsic_bytes_details_use_a_bounded_leaf_and_validate_the_json_octet_domain() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧬️bytes/🧪️tests/🧬️base64/🧫️fixtures/🔣️.json")).unwrap();
    let schema = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"type":"array","items":{"type":"integer","minimum":0,"maximum":255}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let wrong = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"type":"array","items":{"type":"string"}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = serde_json::from_value(row["octets"].clone()).unwrap();
        let value = DslValue::Bytes(bytes.clone());
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(DslValue::Object(vec![("octets".into(), value.clone())]));
        let path = [SnapshotDetailPathSegment::Key("octets".into())];
        assert_eq!(provider.value(&path), Some(SnapshotDetailValue::Bytes { len: bytes.len() }));
        assert_eq!(provider.child_count(&path), 0);
        assert!(template_candidate_is_valid(&schema, &schema, &value, 0));
        assert_eq!(template_candidate_is_valid(&wrong, &wrong, &value, 0), bytes.is_empty());
    }
}

struct LazyPixels {
    count: usize,
}

impl SnapshotDetailsProvider for LazyPixels {
    fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
        match path {
            [] => Some(SnapshotDetailValue::Object),
            [SnapshotDetailPathSegment::Key(key)] if key == "pixels" => Some(SnapshotDetailValue::Array),
            [SnapshotDetailPathSegment::Key(key), SnapshotDetailPathSegment::Index(index)] if key == "pixels" && *index < self.count => Some(SnapshotDetailValue::Number(Number::UInt((*index % 256) as u64))),
            _ => None,
        }
    }

    fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
        match path {
            [] => 1,
            [SnapshotDetailPathSegment::Key(key)] if key == "pixels" => self.count,
            _ => 0,
        }
    }

    fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> {
        (path.is_empty() && index == 0).then(|| "pixels".into())
    }
}

#[test]
fn details_definition_declares_no_snapshot_verb_because_they_are_whole_artifact_commands_in_both_languages() {
    let definition = snapshot_details_window_definition();
    assert_eq!(definition.id, SNAPSHOT_DETAILS_WINDOW_KIND_ID);
    assert_eq!(definition.body_key, SNAPSHOT_DETAILS_BODY_KEY);
    assert!(definition.actions.is_empty(), "the snapshot edits are app commands, never window actions");
    assert_eq!(snapshot_edit_commands().len(), SNAPSHOT_EDIT_ACTION_IDS.len());
    assert_ne!(definition.label.resolve(semio_ui_locale::Terminology::Native, Locale::En), "");
    assert_ne!(definition.label.resolve(semio_ui_locale::Terminology::Native, Locale::De), "");
}

struct NativeLazySnapshot;

impl ToValue for NativeLazySnapshot {
    fn to_value(&self) -> DslValue {
        panic!("details must not materialize a native snapshot")
    }

    fn value_at_path(&self, path: &[&str]) -> Result<DslValue, semio_framework_value::ValueError> {
        match path {
            ["schema"] => Ok(DslValue::String("stdio.lazy-details-test".into())),
            ["title"] => Ok(DslValue::String("Projected title".into())),
            _ => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "container reads must use shape/key access")),
        }
    }

    fn value_shape_at_path(&self, path: &[&str]) -> Result<ValueShape, semio_framework_value::ValueError> {
        match path {
            [] => Ok(ValueShape::Object { len: 2 }),
            ["schema"] | ["title"] => Ok(ValueShape::String),
            _ => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "unknown test path")),
        }
    }

    fn value_key_at_path(&self, path: &[&str], index: usize) -> Result<String, semio_framework_value::ValueError> {
        match (path, index) {
            ([], 0) => Ok("schema".into()),
            ([], 1) => Ok("title".into()),
            _ => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "unknown test key")),
        }
    }
}

impl ArtifactDsl for NativeLazySnapshot {
    const EXTENSION: &'static str = "lazy-details-test";

    fn parse_dsl(_text: &str) -> Result<Self, crate::kernel::TextError> {
        Ok(Self)
    }

    fn print_dsl(&self) -> String {
        "lazy-details-test".into()
    }
}

#[test]
fn native_details_use_shape_key_and_scalar_projections_without_materializing_the_snapshot() {
    let provider = DslSnapshotDetailsProvider::new_with_schema_hint(&NativeLazySnapshot, Some("s.stdio.unrelated@test/*#editor"));
    assert_eq!(provider.child_count(&[]), 2);
    assert_eq!(provider.object_key(&[], 1).as_deref(), Some("title"));
    assert_eq!(provider.value(&[SnapshotDetailPathSegment::Key("title".into())]), Some(SnapshotDetailValue::String("Projected title".into())));
}

#[test]
fn lazy_collection_renders_a_bounded_page_without_materializing_every_pixel() {
    let _arena = ui_arena();
    let provider = LazyPixels { count: 16_000_000 };
    let result = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "s.stdio.png@test/*#editor", &TreeWindows::unhosted());
    assert!(result.is_ok());
}

#[test]
fn lazy_large_object_controls_do_not_scan_unpaged_keys() {
    let _arena = ui_arena();
    use std::cell::Cell;
    struct LazyObject {
        key_reads: Cell<usize>,
    }
    impl SnapshotDetailsProvider for LazyObject {
        fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
            match path {
                [] => Some(SnapshotDetailValue::Object),
                [SnapshotDetailPathSegment::Key(_)] => Some(SnapshotDetailValue::String("value".into())),
                _ => None,
            }
        }
        fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
            if path.is_empty() {
                16_000_000
            } else {
                0
            }
        }
        fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> {
            if path.is_empty() && index < 16_000_000 {
                self.key_reads.set(self.key_reads.get() + 1);
                Some(format!("key-{index}"))
            } else {
                None
            }
        }
        fn collection_insertion_key(&self, path: &[SnapshotDetailPathSegment]) -> Option<String> {
            path.is_empty().then(|| "new-16000001".into())
        }
    }
    let provider = LazyObject { key_reads: Cell::new(0) };
    render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.lazy-object#editor", &TreeWindows::unhosted()).expect("bounded large object");
    assert!(provider.key_reads.get() < 1_024, "visible paging must bound key reads, got {}", provider.key_reads.get());
}

#[test]
fn an_exact_chunk_budget_parent_omits_unbindable_derived_insert_controls_without_failing_the_panel() {
    let _arena = ui_arena();
    struct BoundaryPath {
        key: String,
    }
    impl SnapshotDetailsProvider for BoundaryPath {
        fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
            match path {
                [] | [SnapshotDetailPathSegment::Key(_)] => Some(SnapshotDetailValue::Object),
                _ => None,
            }
        }
        fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
            if path.is_empty() {
                1
            } else {
                0
            }
        }
        fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> {
            (path.is_empty() && index == 0).then(|| self.key.clone())
        }
        fn has_source(&self) -> bool {
            true
        }
        fn source(&self) -> Option<String> {
            Some("{}".into())
        }
        fn collection_insertion_key(&self, path: &[SnapshotDetailPathSegment]) -> Option<String> {
            (!path.is_empty()).then(|| "new".into())
        }
    }
    let key = "a".repeat(ui_contract::UI_TEXT_MAX_BYTES * ui_contract::UI_VALUE_MAX_ITEMS - 1);
    let path = pointer(&[SnapshotDetailPathSegment::Key(key.clone())]);
    assert!(path_is_bindable(&path));
    assert!(!path_is_bindable(&format!("{path}/new")));
    let provider = BoundaryPath { key };
    let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.boundary-path#editor", &TreeWindows::unhosted()).expect("derived path is safely omitted");
    let id = path_id(&[SnapshotDetailPathSegment::Key(provider.key.clone())]);
    assert!(!contains_key(&rendered, &format!("{id}-add-0")));
    assert!(!contains_key(&rendered, SOURCE_DRAFT_ID), "the details window never shows the source draft");
}

fn contains_key(node: &BuiltNode, key: &str) -> bool {
    node.key.as_str() == key || node.children.iter().any(|child| contains_key(child, key))
}

fn find_key<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
    (node.key.as_str() == key).then_some(node).or_else(|| node.children.iter().find_map(|child| find_key(child, key)))
}

/// 🗃️ Builds an XLSX-shaped snapshot: an `opc` object beside an `xmlParts` array of parts holding recursive XML element trees.
fn xml_parts_value(parts: usize, elements: usize) -> DslValue {
    let element = |index: usize| format!(r#"{{"kind":"element","name":"c","attrs":[{{"name":"r","value":"A{index}"}},{{"name":"s","value":"1"}}],"children":[{{"kind":"text","value":"{index}"}}]}}"#);
    let children = (0..elements).map(element).collect::<Vec<_>>().join(",");
    let part = |index: usize| format!(r#"{{"path":"xl/worksheets/sheet{index}.xml","document":{{"root":{{"kind":"element","name":"worksheet","attributes":[],"children":[{children}]}}}}}}"#);
    let parts = (0..parts).map(part).collect::<Vec<_>>().join(",");
    let json = format!(r#"{{"schema":"test","opc":{{"contentTypes":[{{"extension":"xml"}}],"relationships":[{{"id":"rId1"}}]}},"xmlParts":[{parts}]}}"#);
    semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn xml_parts_collection_renders_every_part_row_and_opens_each_node_tree_on_request() {
    let _arena = ui_arena();
    let part_path = |index: usize| [SnapshotDetailPathSegment::Key("xmlParts".into()), SnapshotDetailPathSegment::Index(index)];
    for (parts, elements) in [(3usize, 4usize), (8, 300)] {
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(xml_parts_value(parts, elements));
        let render = |windows: &TreeWindows<'_>| render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.xml-parts#editor", windows).expect("xml parts details");
        let rendered = render(&TreeWindows::unhosted());
        let collection = find_key(&rendered, &path_id(&part_path(0)[..1])).expect("xmlParts item");
        let semio_ui_contract::Component::TreeItem(props) = &collection.component else { panic!("xmlParts tree item") };
        assert_eq!(props.window.as_ref().map(|window| window.total), Some(parts as u32), "the window spans every part");
        assert!(collection.children.iter().filter(|child| child.key.as_str() != path_id(&part_path(0)[..1]) && !child.key.as_str().ends_with("-controls") && !child.key.as_str().ends_with("-collection-controls")).count() >= 2, "first paint materialises part rows");
        assert!(find_key(&rendered, &path_id(&part_path(0))).is_some() && find_key(&rendered, &path_id(&part_path(1))).is_some());
        let last = path_id(&part_path(0)[..1]);
        let last_view = ViewModel { tree_windows: vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [ROOT_SECTION_ID.to_string(), last].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(true), offset: parts as u32 - 1, rows: 1 }], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        assert!(find_key(&render(&TreeWindows::for_body(&last_view, SNAPSHOT_DETAILS_BODY_KEY)), &path_id(&part_path(parts - 1))).is_some(), "the last part is reachable by window offset");
        let parts_children = path_id(&[SnapshotDetailPathSegment::Key("xmlParts".into())]);
        let node_key = [ROOT_SECTION_ID.to_string(), parts_children, path_id(&part_path(0))].join(TREE_WINDOW_PATH_SEPARATOR);
        let view = ViewModel { tree_windows: vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: 2 }], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let opened = render(&TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY));
        let path = [part_path(0)[0].clone(), part_path(0)[1].clone(), SnapshotDetailPathSegment::Key("path".into())];
        let document = [part_path(0)[0].clone(), part_path(0)[1].clone(), SnapshotDetailPathSegment::Key("document".into())];
        assert!(find_key(&opened, &path_id(&path)).is_some() && find_key(&opened, &path_id(&document)).is_some(), "parts={parts} elements={elements}: opened part must expose path and document");
    }
}

fn xlsx_shaped_snapshot() -> DslValue {
    let element = |name: &str, attrs: &[(&str, &str)], children: &str| format!(r#"{{"kind":"element","name":"{name}","attrs":[{}],"children":[{children}]}}"#, attrs.iter().map(|(key, value)| format!(r#"{{"name":"{key}","value":"{value}"}}"#)).collect::<Vec<_>>().join(","));
    let text = |value: &str| format!(r#"{{"kind":"text","text":"{value}"}}"#);
    let workbook = element("workbook", &[("xmlns", "main")], &element("sheets", &[], &[element("sheet", &[("name", "Data"), ("sheetId", "1")], ""), element("sheet", &[("name", "Budget"), ("sheetId", "2")], "")].join(",")));
    let cells = [element("c", &[("r", "A1"), ("s", "1")], &element("v", &[], &text("5"))), element("c", &[("r", "B1"), ("s", "2")], &element("v", &[], &text("7")))].join(",");
    let sheet = element("worksheet", &[("xmlns", "main")], &element("sheetData", &[], &element("row", &[("r", "1")], &cells)));
    let strings = element("sst", &[("count", "1")], &element("si", &[], &element("t", &[], &text("Hello"))));
    let part = |path: &str, root: String| format!(r#"{{"path":"{path}","document":{{"root":{root}}}}}"#);
    let json = format!(r#"{{"schema":"test","opc":{{"contentTypes":[{{"extension":"xml"}}],"relationships":[{{"id":"rId1"}}]}},"xmlParts":[{},{},{}]}}"#, part("xl/workbook.xml", workbook), part("xl/worksheets/sheet1.xml", sheet), part("xl/sharedStrings.xml", strings));
    semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn render_opened(provider: &DslSnapshotDetailsProvider<'_, NativeLazySnapshot>, chain: &[Vec<SnapshotDetailPathSegment>], extra_windows: &[(usize, &str)]) -> BuiltNode {
    let mut opened = Vec::new();
    let mut requests: Vec<TreeWindowRequest> = chain.iter().map(|path| {
        opened.push(path_id(path));
        let node_key = [ROOT_SECTION_ID.to_string()].into_iter().chain(opened.iter().cloned()).collect::<Vec<_>>().join(TREE_WINDOW_PATH_SEPARATOR);
        TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: 6 }
    }).collect();
    for (depth, extra) in extra_windows {
        let node_key = [ROOT_SECTION_ID.to_string()].into_iter().chain(opened.iter().take(*depth).cloned()).chain([(*extra).to_string()]).collect::<Vec<_>>().join(TREE_WINDOW_PATH_SEPARATOR);
        requests.push(TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: 8 });
    }
    let view = ViewModel { tree_windows: requests, ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
    render_snapshot_details_provider_revisioned(provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.xlsx-xml#editor", &TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY)).expect("xlsx xml details")
}

fn at(names: &[&str]) -> Vec<SnapshotDetailPathSegment> {
    names.iter().map(|name| name.parse::<usize>().map_or_else(|_| SnapshotDetailPathSegment::Key((*name).into()), SnapshotDetailPathSegment::Index)).collect()
}

fn prefixes(names: &[&str], lengths: &[usize]) -> Vec<Vec<SnapshotDetailPathSegment>> {
    lengths.iter().map(|length| at(&names[..*length])).collect()
}

fn input_action(node: &BuiltNode) -> Option<String> {
    node.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::Commit || binding.trigger == semio_ui_contract::Trigger::Activate).map(|binding| binding.action.name.as_str().to_string())
}

#[test]
fn a_worksheet_cell_style_attribute_is_reachable_and_editable_inside_the_node_budget() {
    let _arena = ui_arena();
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(xlsx_shaped_snapshot());
    let cell = ["xmlParts", "1", "document", "root", "children", "0", "children", "0", "children", "1"];
    let rendered = render_opened(&provider, &prefixes(&["xmlParts", "1", "document", "root", "children", "0", "children", "0", "children", "1"], &[1, 2, 3, 4, 6, 8, 10]), &[]);
    let mut style = cell.to_vec();
    style.extend(["attrs", "1", "value"]);
    let input = find_key(&rendered, &format!("{}-text", path_id(&at(&style)))).expect("the cell s attribute is an editable input");
    assert_eq!(input_action(input).as_deref(), Some(SET_SNAPSHOT_VALUE_ACTION_ID));
    let semio_ui_contract::Component::Input(props) = &input.component else { panic!("attribute input") };
    assert_eq!(props.value.as_str(), "2");
}

#[test]
fn a_shared_string_text_node_is_reachable_and_editable_inside_the_node_budget() {
    let _arena = ui_arena();
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(xlsx_shaped_snapshot());
    let text = ["xmlParts", "2", "document", "root", "children", "0", "children", "0", "children", "0", "text"];
    let rendered = render_opened(&provider, &prefixes(&text, &[1, 2, 3, 4, 6, 8]), &[]);
    let input = find_key(&rendered, &format!("{}-text", path_id(&at(&text)))).expect("the shared string text is an editable input");
    let semio_ui_contract::Component::Input(props) = &input.component else { panic!("text input") };
    assert_eq!(props.value.as_str(), "Hello");
}

#[test]
fn a_workbook_sheet_name_is_editable_and_a_sheet_can_be_inserted_and_removed() {
    let _arena = ui_arena();
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(xlsx_shaped_snapshot());
    let sheet = ["xmlParts", "0", "document", "root", "children", "0", "children", "1"];
    let sheets = &sheet[..6];
    let add_window = format!("{}-xml-add", path_id(&at(sheets)));
    let rendered = render_opened(&provider, &prefixes(&sheet, &[1, 2, 3, 4, 6, 8]), &[(5, add_window.as_str())]);
    let mut name = sheet.to_vec();
    name.extend(["attrs", "0", "value"]);
    let input = find_key(&rendered, &format!("{}-text", path_id(&at(&name)))).expect("the sheet name attribute is an editable input");
    let semio_ui_contract::Component::Input(props) = &input.component else { panic!("name input") };
    assert_eq!(props.value.as_str(), "Budget");
    assert!(find_key(&rendered, &format!("{}-remove", path_id(&at(&sheet)))).is_some(), "a sheet element can be removed");
    let copy = find_key(&rendered, &format!("{add_window}-3")).expect("add a copy of the last sheet element");
    assert_eq!(input_action(copy).as_deref(), Some(INSERT_SNAPSHOT_VALUE_ACTION_ID));
    assert!(find_key(&rendered, &format!("{add_window}-1")).is_some(), "add an empty element");
    for (index, encoding) in [(0, "xml-attribute-name"), (1, "xml-element-name"), (2, "xml-text")] {
        let entry = find_key(&rendered, &format!("{add_window}-{index}")).expect("an inline name input replaces the placeholder insert");
        let semio_ui_contract::Component::Input(props) = &entry.component else { panic!("add input {index}") };
        assert_eq!(props.value.as_str(), "", "no placeholder name is inserted");
        assert_eq!(props.commit.as_ref().map(|commit| commit.as_str()), Some("enter"), "the typed name commits on Enter");
        assert_eq!(input_action(entry).as_deref(), Some(INSERT_SNAPSHOT_VALUE_ACTION_ID));
        let binding = entry.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::Commit).expect("commit binding");
        let Some(semio_ui_contract::UiValue::Map(arguments)) = &binding.args else { panic!("static arguments") };
        assert!(arguments.iter().any(|(key, value)| key.as_str() == "valueEncoding" && matches!(value, semio_ui_contract::UiValue::Text(value) if value.as_str() == encoding)), "{encoding}");
    }
}

/// 🧮️ A worksheet shaped like an edited workbook: `rows` rows of `cells` formula cells, each carrying `f` and `v`, under a root that holds only `sheetData`.
fn formula_worksheet_snapshot(rows: usize, cells: usize) -> DslValue {
    let element = |name: &str, attrs: &[(&str, String)], children: String| format!(r#"{{"kind":"element","name":"{name}","attrs":[{}],"children":[{children}]}}"#, attrs.iter().map(|(key, value)| format!(r#"{{"name":"{key}","value":"{value}"}}"#)).collect::<Vec<_>>().join(","));
    let text = |value: &str| format!(r#"{{"kind":"text","text":"{value}"}}"#);
    let cell = |column: usize, index: usize| element("c", &[("r", format!("{}{index}", (b'A' + column as u8) as char))], [element("f", &[], text("A1*2")), element("v", &[], text("8"))].join(","));
    let row = |index: usize| element("row", &[("r", index.to_string())], (0..cells).map(|column| cell(column, index)).collect::<Vec<_>>().join(","));
    let worksheet = element("worksheet", &[("xmlns", "main".into())], element("sheetData", &[], (1..=rows).map(row).collect::<Vec<_>>().join(",")));
    let part = |index: usize, root: Option<&str>| format!(r#"{{"path":"xl/p{index}.xml","contentType":"application/xml","document":{{"declaration":{{"version":"1.0","quote":"double","encoding":"UTF-8","standalone":true}},"root":{}}}}}"#, root.unwrap_or(r#"{"kind":"element","name":"x","attrs":[],"children":[]}"#));
    let json = format!(r#"{{"schema":"test","opc":{{"contentTypes":[{{"extension":"xml"}},{{"extension":"rels"}}],"relationships":[{{"id":"rId1"}},{{"id":"rId2"}}]}},"xmlParts":[{},{},{},{}]}}"#, part(0, None), part(1, None), part(2, Some(&worksheet)), part(3, None));
    semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn the_worksheet_root_window_keeps_its_closed_sheet_data_row_whatever_the_sheet_size() {
    let _arena = ui_arena();
    for (rows, cells) in [(3, 3), (12, 4), (15, 4), (15, 7), (20, 7), (40, 7)] {
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(formula_worksheet_snapshot(rows, cells));
        let chain = [at(&["xmlParts"]), at(&["xmlParts", "2"]), at(&["xmlParts", "2", "document"]), at(&["xmlParts", "2", "document", "root"])];
        let window_rows = [4usize, 3, 2, 2];
        let mut opened = Vec::new();
        let mut requests = vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [ROOT_SECTION_ID.to_string(), path_id(&at(&["opc"]))].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(false), offset: 0, rows: 0 }];
        for (path, rows) in chain.iter().zip(window_rows) {
            opened.push(path_id(path));
            let node_key = [ROOT_SECTION_ID.to_string()].into_iter().chain(opened.iter().cloned()).collect::<Vec<_>>().join(TREE_WINDOW_PATH_SEPARATOR);
            requests.push(TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: rows as u32 });
        }
        let view = ViewModel { tree_windows: requests, tree_viewport_rows: Some(29), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.formula-sheet#editor", &TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY)).expect("formula sheet details render");
        assert!(find_key(&rendered, &path_id(&at(&["xmlParts", "2", "document", "root", "children", "0"]))).is_some(), "the closed sheetData row stays in the worksheet window at {rows} rows of {cells} cells");
    }
}

#[test]
fn opening_a_cached_value_of_an_edited_sheet_keeps_every_ancestor_row_down_to_its_text() {
    let _arena = ui_arena();
    for (rows, cells) in [(12, 5), (15, 5), (20, 7), (40, 7)] {
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(formula_worksheet_snapshot(rows, cells));
        let base = ["xmlParts", "2", "document", "root"];
        let tail = ["children", "0", "children", "0", "children", "1", "children", "1", "children", "0"];
        let chain = [vec!["xmlParts"], vec!["xmlParts", "2"], vec!["xmlParts", "2", "document"], base.to_vec(), [&base[..], &tail[..2]].concat(), [&base[..], &tail[..4]].concat(), [&base[..], &tail[..6]].concat(), [&base[..], &tail[..8]].concat()];
        let window_rows = [4usize, 3, 2, 2, rows, 5, 3, 1];
        let mut opened = Vec::new();
        let mut requests = vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [ROOT_SECTION_ID.to_string(), path_id(&at(&["opc"]))].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(false), offset: 0, rows: 0 }];
        for (path, rows) in chain.iter().zip(window_rows) {
            opened.push(path_id(&at(path)));
            let node_key = [ROOT_SECTION_ID.to_string()].into_iter().chain(opened.iter().cloned()).collect::<Vec<_>>().join(TREE_WINDOW_PATH_SEPARATOR);
            requests.push(TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: rows as u32 });
        }
        let view = ViewModel { tree_windows: requests, tree_viewport_rows: Some(29), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.formula-sheet#editor", &TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY)).expect("formula sheet details render");
        for path in chain.iter().skip(1) {
            assert!(find_key(&rendered, &path_id(&at(path))).is_some(), "the row {path:?} stays at {rows} rows of {cells} cells");
        }
        let text = [&base[..], &tail[..]].concat();
        assert!(find_key(&rendered, &path_id(&at(&text))).is_some(), "the cached text row shows at {rows} rows of {cells} cells");
    }
}

#[test]
fn a_stale_deep_request_does_not_starve_the_rows_that_lead_to_it() {
    let _arena = ui_arena();
    for (rows, cells) in [(12, 5), (15, 5), (20, 7)] {
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(formula_worksheet_snapshot(rows, cells));
        let base = ["xmlParts", "2", "document", "root"];
        let tail = ["children", "0", "children", "0", "children", "1"];
        let chain = [vec!["xmlParts"], vec!["xmlParts", "2"], vec!["xmlParts", "2", "document"], base.to_vec(), [&base[..], &tail[..2]].concat(), [&base[..], &tail[..4]].concat(), [&base[..], &tail[..6]].concat()];
        let window_rows = [4usize, 3, 2, 2, 0, 0, 53];
        let mut opened = Vec::new();
        let mut requests = vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [ROOT_SECTION_ID.to_string(), path_id(&at(&["opc"]))].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(false), offset: 0, rows: 0 }];
        for (path, rows) in chain.iter().zip(window_rows) {
            opened.push(path_id(&at(path)));
            let node_key = [ROOT_SECTION_ID.to_string()].into_iter().chain(opened.iter().cloned()).collect::<Vec<_>>().join(TREE_WINDOW_PATH_SEPARATOR);
            requests.push(TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: rows as u32 });
        }
        let view = ViewModel { tree_windows: requests, tree_viewport_rows: Some(29), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.formula-sheet#editor", &TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY)).expect("formula sheet details render");
        for path in chain.iter().take(5).skip(1) {
            assert!(find_key(&rendered, &path_id(&at(path))).is_some(), "the row {path:?} stays at {rows} rows of {cells} cells while a stale deeper window asks for 53 rows");
        }
    }
}

fn big_worksheet_snapshot(rows: usize) -> DslValue {
    let element = |name: &str, attrs: &[(&str, String)], children: String| format!(r#"{{"kind":"element","name":"{name}","attrs":[{}],"children":[{children}]}}"#, attrs.iter().map(|(key, value)| format!(r#"{{"name":"{key}","value":"{value}"}}"#)).collect::<Vec<_>>().join(","));
    let row = |index: usize| element("row", &[("r", index.to_string()), ("spans", "1:3".into())], (0..3).map(|cell| element("c", &[("r", format!("{}{index}", ["A", "B", "C"][cell])), ("s", "1".into())], element("v", &[], r#"{"kind":"text","text":"1"}"#.into()))).collect::<Vec<_>>().join(","));
    let sheet_data = element("sheetData", &[], (1..=rows).map(row).collect::<Vec<_>>().join(","));
    let worksheet = element("worksheet", &[("xmlns", "main".into())], [element("dimension", &[("ref", "A1".into())], String::new()), element("cols", &[], String::new()), sheet_data, element("mergeCells", &[], String::new())].join(","));
    let part = |index: usize, root: Option<&str>| format!(r#"{{"path":"xl/p{index}.xml","contentType":"application/xml","document":{{"root":{}}}}}"#, root.unwrap_or(r#"{"kind":"element","name":"x","attrs":[],"children":[]}"#));
    let json = format!(r#"{{"schema":"test","opc":{{"contentTypes":[{{"extension":"xml"}},{{"extension":"rels"}}],"relationships":[{{"id":"rId1"}},{{"id":"rId2"}}]}},"xmlParts":[{},{},{},{},{}]}}"#, part(0, None), part(1, None), part(2, None), part(3, Some(&worksheet)), part(4, None));
    semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn opening_a_large_sheet_data_element_keeps_its_ancestor_rows_and_shows_its_rows() {
    let _arena = ui_arena();
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(big_worksheet_snapshot(80));
    let chain = [at(&["xmlParts"]), at(&["xmlParts", "3"]), at(&["xmlParts", "3", "document"]), at(&["xmlParts", "3", "document", "root"]), at(&["xmlParts", "3", "document", "root", "children", "2"])];
    let rows = [5usize, 3, 2, 5, 48];
    let mut opened = Vec::new();
    let mut requests = vec![TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key: [ROOT_SECTION_ID.to_string(), path_id(&at(&["opc"]))].join(TREE_WINDOW_PATH_SEPARATOR), open: Some(false), offset: 0, rows: 0 }];
    for (path, rows) in chain.iter().zip(rows) {
        opened.push(path_id(path));
        let node_key = [ROOT_SECTION_ID.to_string()].into_iter().chain(opened.iter().cloned()).collect::<Vec<_>>().join(TREE_WINDOW_PATH_SEPARATOR);
        requests.push(TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows: rows as u32 });
    }
    let view = ViewModel { tree_windows: requests, tree_viewport_rows: Some(48), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
    let rendered = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), Locale::En, "test.big-sheet#editor", &TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY)).expect("big sheet details");
    let present = |names: &[&str]| find_key(&rendered, &path_id(&at(names))).is_some();
    assert!(present(&["xmlParts", "3", "document", "root"]), "the worksheet row survives opening sheetData");
    assert!(present(&["xmlParts", "3", "document", "root", "children", "2"]), "sheetData row survives");
    assert!(present(&["xmlParts", "3", "document", "root", "children", "2", "children", "1"]), "sheetData shows its rows");
}

