use crate::*;
use semio_framework_value::DslValue;
use semio_plugin::{TreeWindowRequest, ViewModel};

fn entity(id: &str, name: Option<&str>) -> DslValue {
    let mut entries = vec![("id".to_string(), DslValue::String(id.into()))];
    if let Some(name) = name {
        entries.push(("name".into(), DslValue::String(name.into())));
    }
    DslValue::Object(entries)
}

fn project(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(node)).expect("projection")
}

#[test]
fn titles_prefer_id_and_name_then_position() {
    assert_eq!(entity_title(&entity("b1", Some("Main beam")), 0), "b1 — Main beam");
    assert_eq!(entity_title(&entity("b1", Some("b1")), 0), "b1");
    assert_eq!(entity_title(&entity("b1", None), 0), "b1");
    assert_eq!(entity_title(&DslValue::object([("name".into(), DslValue::String("Slab".into()))]), 4), "Slab");
    assert_eq!(entity_title(&DslValue::object([]), 4), "#5");
}

#[test]
fn the_filter_matches_every_word_case_insensitively_over_title_and_path() {
    assert!(filter_matches("", "anything"));
    assert!(filter_matches("MAIN beam", "b1 — Main beam members[id=b1]"));
    assert!(!filter_matches("column beam", "b1 — Main beam"));
    let items = vec![entity("b1", Some("Main beam")), entity("c2", Some("Column")), entity("b3", None)];
    let rows = collection_rows("members", &items, "beam");
    assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["b1"]);
    assert_eq!(rows[0].path, "members[id=b1]");
    assert_eq!(collection_rows("members", &items, "").len(), 3);
    assert_eq!(collection_rows("members", &items, "members[id=c").len(), 1);
}

#[test]
fn only_object_lists_are_entity_collections() {
    assert!(is_entity_collection(&[]));
    assert!(is_entity_collection(&[entity("a", None)]));
    assert!(!is_entity_collection(&[DslValue::float(1.0)]));
}

#[test]
fn a_collection_renders_rows_with_status_selection_add_remove_and_an_optional_filter() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let items = vec![entity("b1", Some("Main beam")), entity("c2", None)];
    let mut report = CheckReport::default();
    report.push(
        semio_s_plugin_norm_compliance::CheckResult::assess(
            "b1.u",
            "p",
            ClauseId::new("EN", "1", "1"),
            semio_s_plugin_norm_compliance::SubjectRef::new("b1", "members[id=b1].length", semio_s_plugin_norm_compliance::LocalizedCopy::new("b1", "b1")),
            semio_s_plugin_norm_compliance::LocalizedCopy::new("t", "t"),
        )
        .utilization(Quantity::new(QuantityKind::Dimensionless, 1.2), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .explanation(semio_s_plugin_norm_compliance::LocalizedCopy::new("x", "x"))
        .build(),
    );
    let state = OutlinerState { selected: vec!["c2".into()], filter: String::new(), filter_action: Some("setOutlinerFilter"), ..Default::default() };
    let windows = TreeWindows::unhosted();
    let context = OutlinerContext { report: &report, locale: Locale::En, controller_id: "norm.mock", windows: &windows, state: &state };
    let node = render_collection(&context, "members", "Members", &items, true, Some(admitted_list_meta), |row| tree_item_desc(format!("body.{}", row.id), norm_ui_label("body").expect("label"), None)).expect("collection");
    let json = project(node);
    assert!(json.contains("Members (2)") && json.contains("b1 — Main beam · ✗ 120 %"), "{json}");
    assert!(json.contains("norm-outliner.members[id=c2]") && json.contains("body.c2"), "{json}");
    assert!(json.contains("insertItem") && json.contains("removeItem") && json.contains("setOutlinerFilter"), "{json}");
    let plain = OutlinerState::default();
    let windows = TreeWindows::unhosted();
    let context = OutlinerContext { state: &plain, windows: &windows, ..context };
    let json = project(render_collection(&context, "members", "Members", &items, true, Some(admitted_list_meta), |row| tree_item_desc(format!("body.{}", row.id), norm_ui_label("body").expect("label"), None)).expect("collection"));
    assert!(!json.contains("setOutlinerFilter") && !json.contains(".filter"), "{json}");
}

#[test]
fn a_filtered_collection_reports_shown_over_total() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let items = vec![entity("b1", Some("Main beam")), entity("c2", None)];
    let state = OutlinerState { filter: "beam".into(), ..Default::default() };
    let windows = TreeWindows::unhosted();
    let report = CheckReport::default();
    let context = OutlinerContext { report: &report, locale: Locale::De, controller_id: "norm.mock", windows: &windows, state: &state };
    let json = project(render_collection(&context, "members", "Bauteile", &items, true, Some(admitted_list_meta), |row| tree_item_desc(format!("body.{}", row.id), norm_ui_label("x").expect("label"), None)).expect("collection"));
    assert!(json.contains("Bauteile (1/2)") && json.contains("body.b1") && !json.contains("body.c2"), "{json}");
    assert!(json.contains("Entfernen") && json.contains("Eintrag hinzufügen"), "{json}");
}

#[test]
fn the_document_outliner_lists_entity_kinds_first_then_supporting_tables_and_marks_the_selection() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::object([
        ("sections".into(), DslValue::Array(vec![entity("s1", Some("HEB 240"))])),
        ("members".into(), DslValue::Array(vec![entity("b1", Some("Main beam")), entity("c2", None)])),
        ("annex".into(), DslValue::String("en".into())),
        ("empty".into(), DslValue::Array(Vec::new())),
    ]);
    let entities = [OutlinedCollection { path: "members", label_en: "Members", label_de: "Stäbe" }];
    let state = OutlinerState { selected: vec!["c2".into()], ..Default::default() };
    let windows = TreeWindows::unhosted();
    let report = CheckReport::default();
    let context = OutlinerContext { report: &report, locale: Locale::De, controller_id: "norm.mock", windows: &windows, state: &state };
    let json = project(render_outliner_document(&tree, &entities, None, &context).expect("outliner"));
    let members = json.find("Stäbe (2)").expect("entity kind first");
    let sections = json.find("sections (1)").expect("supporting table second");
    assert!(members < sections && !json.contains("empty (") && !json.contains("annex ("), "{json}");
    assert!(json.contains("norm-outliner.members[id=c2]") && json.contains("b1 — Main beam"), "{json}");
}


#[test]
fn a_reorderable_collection_offers_drag_drop_and_up_down_steps_that_raise_move_entity() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let items = vec![entity("b1", None), entity("b2", None), entity("b3", None)];
    let report = CheckReport::default();
    let windows = TreeWindows::unhosted();
    let render = |reorderable: Vec<&'static str>, locale| {
        let windows = TreeWindows::unhosted();
        let state = OutlinerState { reorderable, ..Default::default() };
        let context = OutlinerContext { report: &report, locale, controller_id: "norm.mock", windows: &windows, state: &state };
        project(render_collection(&context, "members", "Members", &items, true, Some(admitted_list_meta), |row| tree_item_desc(format!("body.{}", row.id), norm_ui_label("body").expect("label"), None)).expect("collection"))
    };
    let plain = render(Vec::new(), Locale::En);
    assert!(!plain.contains("moveEntity") && !plain.contains(ROW_DRAG_MIME), "a collection without a reorder rule offers nothing: {plain}");
    let json = render(vec!["members"], Locale::En);
    assert!(json.contains("moveEntity") && json.contains(ROW_DRAG_MIME), "{json}");
    assert!(json.contains("norm-outliner.members[id=b2].move-up") && json.contains("norm-outliner.members[id=b2].move-down"), "a middle row moves both ways: {json}");
    assert!(!json.contains("norm-outliner.members[id=b1].move-up") && json.contains("norm-outliner.members[id=b1].move-down"), "the first row only moves down: {json}");
    assert!(json.contains("norm-outliner.members[id=b3].move-up") && !json.contains("norm-outliner.members[id=b3].move-down"), "the last row only moves up: {json}");
    assert!(json.contains("Move up") && json.contains("Move down"), "{json}");
    let german = render(vec!["members"], Locale::De);
    assert!(german.contains("Nach oben") && german.contains("Nach unten") && !german.contains("Move up"), "{german}");
}

#[test]
fn the_reorderable_collections_are_the_top_level_lists_of_the_move_rules() {
    const RULES: NormEditRules = NormEditRules {
        set_field_arguments: &[],
        move_item: &[MoveItemRule { path: "members", kind: "change-member-order", selectors: &[], from: "fromIndex", to: "toIndex" }, MoveItemRule { path: "groups[].items", kind: "change-group-item-order", selectors: &[SelectorKey::Id("groupId")], from: "fromIndex", to: "toIndex" }],
        set_field: &[],
        insert_item: &[],
        remove_item: &[],
    };
    assert_eq!(OutlinerState::default().with_reorderable(&RULES).reorderable, ["members"], "a nested list is not an outliner collection");
    assert!(OutlinerState::default().reorderable.is_empty());
}

#[test]
fn unsupported_list_controls_preserve_rows_without_offering_mutating_actions() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::object([("unsupported".into(), DslValue::Array(vec![entity("row-1", Some("Visible record"))]))]);
    let report = CheckReport::default();
    let state = OutlinerState::default();
    let kinds = [OutlinedCollection { path: "unsupported", label_en: "Unsupported collection", label_de: "Nicht bearbeitbare Liste" }];
    for locale in [Locale::En, Locale::De] {
        let windows = TreeWindows::unhosted();
        let context = OutlinerContext { report: &report, locale, controller_id: "norm.mock", windows: &windows, state: &state };
        let json = project(render_outliner_document(&tree, &kinds, Some(empty_field_meta), &context).expect("read-only list"));
        assert!(json.contains("row-1") && json.contains("Visible record"), "{json}");
        assert!(!json.contains("insertItem") && !json.contains("removeItem"), "{json}");
    }
}

#[test]
fn the_artifact_tree_holds_only_bare_entity_rows_with_row_actions_and_the_interaction_selection() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::object([
        ("sections".into(), DslValue::Array(vec![entity("s1", Some("HEB 240"))])),
        ("members".into(), DslValue::Array(vec![entity("b1", Some("Main beam")), entity("c2", None)])),
        ("empty".into(), DslValue::Array(Vec::new())),
        ("annex".into(), DslValue::String("en".into())),
    ]);
    let entities = [OutlinedCollection { path: "members", label_en: "Members", label_de: "Stäbe" }, OutlinedCollection { path: "empty", label_en: "Nothing", label_de: "Nichts" }];
    let report = CheckReport::default();
    let render = |locale| {
        let windows = TreeWindows::unhosted();
        let state = OutlinerState { selected: vec!["c2".into()], interaction_domain: Some("norm.mock.domain"), reorderable: vec!["members"], ..Default::default() };
        let context = OutlinerContext { report: &report, locale, controller_id: "norm.mock", windows: &windows, state: &state };
        project(render_artifact_tree(&tree, &entities, Some(admitted_list_meta), &context).expect("artifact tree"))
    };
    let json = render(Locale::En);
    assert!(json.contains("norm-artifact-tree") && json.contains("Members (2)") && json.contains("sections (1)"), "{json}");
    assert!(json.find("Members (2)") < json.find("sections (1)"), "entity kinds come first: {json}");
    assert!(!json.contains("Nothing") && !json.contains("annex") && !json.contains("No entities") && !json.contains("Empty list"), "empty collections and scalars are not rows or hints: {json}");
    assert!(!json.contains("\"label\":\"Select") && !json.contains("setSelectedCheckId"), "rows carry no body: {json}");
    let b1 = crate::protocol::wire::encode_scoped_identity(&["members", "b1"]).expect("address");
    let c2 = crate::protocol::wire::encode_scoped_identity(&["members", "c2"]).expect("address");
    assert!(json.contains("b1 — Main beam") && json.contains(&b1) && json.contains(&c2) && json.contains("interactionSelect"), "rows are stable per-entity interaction addresses: {json}");
    assert!(json.contains("removeItem") && json.contains("moveEntity") && json.contains("norm-outliner.members[id=b1].remove"), "per-entity row actions: {json}");
    assert!(!json.contains("checks") && !json.contains("failing") && !json.contains("worst u"), "no status summary: {json}");
    let german = render(Locale::De);
    assert!(german.contains("Stäbe (2)") && german.contains("Entfernen") && german.contains("Nach oben") && !german.contains("Remove"), "{german}");
}

#[test]
fn an_empty_artifact_tree_shows_exactly_one_localized_hint() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::object([("members".into(), DslValue::Array(Vec::new()))]);
    let entities = [OutlinedCollection { path: "members", label_en: "Members", label_de: "Stäbe" }];
    let report = CheckReport::default();
    let state = OutlinerState::default();
    for (locale, hint) in [(Locale::En, "No entities"), (Locale::De, "Keine Entitäten")] {
        let windows = TreeWindows::unhosted();
        let context = OutlinerContext { report: &report, locale, controller_id: "norm.mock", windows: &windows, state: &state };
        let json = project(render_artifact_tree(&tree, &entities, None, &context).expect("empty artifact tree"));
        assert_eq!(json.matches("\"key\":\"norm-artifact-root.empty\"").count(), 1, "{json}");
        assert!(json.contains(&format!("\"label\":\"{hint}\"")), "{json}");
        assert!(!json.contains("Members") && !json.contains("Stäbe") && !json.contains("Empty list"), "{json}");
    }
}

#[test]
fn the_artifact_tree_windows_an_oversized_collection_and_stamps_its_total() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let items: Vec<DslValue> = (0..400).map(|index| entity(&format!("e{index:03}"), None)).collect();
    let tree = DslValue::object([("members".into(), DslValue::Array(items))]);
    let entities = [OutlinedCollection { path: "members", label_en: "Members", label_de: "Stäbe" }];
    let report = CheckReport::default();
    let state = OutlinerState::default();
    let windows = TreeWindows::unhosted();
    let context = OutlinerContext { report: &report, locale: Locale::En, controller_id: "norm.mock", windows: &windows, state: &state };
    let json = project(render_artifact_tree(&tree, &entities, None, &context).expect("oversized artifact tree"));
    assert!(json.contains("Members (400)") && json.contains("e000"), "{json}");
    assert!(!json.contains("e399"), "only a window of rows is materialised: {json}");
}

fn admitted_list_meta(_: &str) -> Option<FieldSpec> {
    Some(FieldSpec { can_insert: true, can_remove: true, ..FieldSpec::EMPTY })
}

#[test]
fn a_list_has_one_heading_with_its_count_and_the_path_the_host_asks_for() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let items = vec![entity("b1", None), entity("b2", None), entity("b3", None)];
    let report = CheckReport::default();
    let state = OutlinerState { filter_action: Some("setOutlinerFilter"), ..Default::default() };
    let key = inputs_section_id("members");
    let view = ViewModel { tree_windows: vec![TreeWindowRequest { body_key: "body".into(), node_key: key.clone(), open: Some(true), offset: 1, rows: 2 }], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
    for (locale, add) in [(Locale::En, "Add item"), (Locale::De, "Eintrag hinzufügen")] {
        let windows = TreeWindows::for_body(&view, "body");
        let context = OutlinerContext { report: &report, locale, controller_id: "norm.mock", windows: &windows, state: &state };
        let node = render_collection(&context, "members", "Members", &items, false, Some(admitted_list_meta), |row| tree_item_desc(format!("body.{}", row.id), norm_ui_label("x").expect("label"), None)).expect("collection");
        assert_eq!(node.key.as_str(), key, "the group is the window the host addresses");
        let json = project(node);
        assert!(!json.contains("\"Members\""), "no second heading without the count: {json}");
        assert!(json.contains("Members (3)") && json.contains("setOutlinerFilter"), "{json}");
        assert!(json.contains("body.b2") && json.contains("body.b3") && !json.contains("body.b1") && !json.contains(add), "the requested rows only: {json}");
    }
    let windows = TreeWindows::unhosted();
    let context = OutlinerContext { report: &report, locale: Locale::En, controller_id: "norm.mock", windows: &windows, state: &state };
    let node = render_collection(&context, "members", "Members", &items, true, Some(admitted_list_meta), |row| tree_item_desc(format!("body.{}", row.id), norm_ui_label("x").expect("label"), None)).expect("collection");
    assert_eq!(node.children.len(), 5, "the filter input, three rows and the add action, no list node between");
    project(node);
}
