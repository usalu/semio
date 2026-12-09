use semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::inspection::*;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_load_target;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_combination::ADD_TERM_FIELD;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_combination::REMOVE_TERM_FIELD;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_combination::TERM_FIELD_PREFIX;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_kind;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_load_owner;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::Fem3dInteractionSnapshot;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_COMBINATION;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_ELEMENT;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_LOAD;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_LOAD_CASE;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_MATERIAL;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_NODE;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_SECTION;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_SOLID;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_SUPPORT;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_INTERACTION_DOMAIN;
use semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::artifact::dof_symbol;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::Fem3dLabels;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::fem3d_action;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::ui_label;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::load_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemCombination;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoadCase;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMaterial;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemNode;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSection;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_plugin::plugin_app_close_prelude::Buildable;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::plugin_app_close_prelude::HasChildren;
use semio_plugin::plugin_app_close_prelude::InputKind;
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::ActionId;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::Trigger;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiMapBuilder;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;
use semio_ui_contract as ui;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example::SetActiveExample;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::fem3d_labels;
use crate::context::dispatch;
use crate::context::fem3d_app;
use crate::context::render as render_body;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_plugin::ComponentTree;
use semio_ui_locale::Locale;
use semio_ui_locale::Terminology;
use semio_plugin::ViewModel;

/// 🎬️ The bundled `demo` fixture — the only built-in document carrying solids, supports and both
/// load cases, so every law over `n20_l1`/`sol1`/`s_00`/`l2` is stated over it.
fn demo() -> crate::context::Retiring<Fem3dSnapshot> {
    crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo snapshot"))
}

/// 🌲️ The document the app actually boots on (`concrete-forest`) — frames and member UDLs only.
fn boot() -> crate::context::Retiring<Fem3dSnapshot> {
    crate::context::Retiring::new(semio_s_artifact_fem_3d_io::standards::v1::subsets::any::io::fem3d_boot_snapshot().expect("boot snapshot"))
}

fn selecting(doc: &Fem3dSnapshot, ids: &[&str]) -> Fem3dInteractionSnapshot {
    let targets = ids.iter().map(|id| {
        if let Some(case) = doc.load_cases.iter().find(|case| case.loads.iter().any(|load| load_id(load) == *id)) { return fem3d_load_target(&case.id, id).unwrap(); }
        let kind = if doc.elements.iter().any(|element| element_id(element) == *id) { "element" }
            else if doc.solids.iter().any(|solid| solid.id == *id) { "solid" }
            else if doc.supports.iter().any(|support| support.id == *id) { "support" }
            else if doc.materials.iter().any(|material| material.id.as_str() == *id) { "material" }
            else if doc.sections.iter().any(|section| section.id == *id) { "section" }
            else if doc.load_cases.iter().any(|case| case.id == *id) { "loadCase" }
            else if doc.combinations.iter().any(|combination| combination.id == *id) { "combination" }
            else { "node" };
        semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target(kind, id).unwrap()
    });
    Fem3dInteractionSnapshot::selecting(targets)
}

fn panel(doc: &Fem3dSnapshot, ids: &[&str], view_state: &ViewModel) -> String {
    let built = render(doc, &selecting(doc, ids), fem3d_labels(view_state), &TreeWindows::unhosted()).expect("fem3d inspector assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(ComponentTree::new(built)).expect("fem3d inspector projection")
}

fn english(doc: &Fem3dSnapshot, ids: &[&str]) -> String {
    panel(doc, ids, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))
}

/// 🔎️ The projected node carrying `key`, anywhere under the body.
fn node_at<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| node_at(child, key))
}

/// 🧩️ The `Component::…` discriminant of the node keyed `key`.
fn component_at(json: &str, key: &str) -> String {
    let tree: serde_json::Value = serde_json::from_str(json).expect("the inspector projection is JSON");
    let node = node_at(&tree, key).unwrap_or_else(|| panic!("no node keyed {key} in {json}"));
    node["component"]["type"].as_str().expect("every projected component names its type").to_owned()
}

/// 🌲️ Every inspector body is a `Component::Tree` of sections and `treeItem` rows.
fn carries_a_tree(json: &str) -> bool {
    json.contains("\"tree\"") || json.contains("\"treeSection\"") || json.contains("\"treeItem\"")
}

#[semio_framework_async_macros::async_test]
async fn a_selected_node_renders_bound_ordinate_inputs_3d() {
    let json = english(&demo(), &["n20_l1"]);
    for axis in ["x", "y", "z"] {
        let key = format!("fem3d-play-inspection.node.{axis}.input");
        assert_eq!(component_at(&json, &key), "input", "{axis} is a real input");
    }
    assert!(json.contains("patchNode"), "the ordinate inputs dispatch the node patch command");
    assert!(json.contains("\"n20_l1\""), "the argument map addresses the selected node");
    assert!(!json.contains("fem3d-play-inspection.summary.nodes"), "a live selection replaces the summary");
    assert_eq!(component_at(&json, "fem3d-play-inspection.node"), "treeSection", "a group is a tree section");
    assert!(carries_a_tree(&json), "{json}");
}

/// 🧾️ Editable fields are `treeItem` rows whose inline control stays bound to its patch command.
#[semio_framework_async_macros::async_test]
async fn a_node_section_carries_a_number_input_bound_to_patch_node_3d() {
    let json = english(&demo(), &["n20_l1"]);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("the inspector projection is JSON");
    let control = node_at(&tree, "fem3d-play-inspection.node.x.input").unwrap_or_else(|| panic!("{json}"));
    assert_eq!(control["component"]["type"].as_str(), Some("input"), "the X row is an input, not a tree item: {control}");
    assert_eq!(control["component"]["kind"].as_str(), Some("number"), "{control}");
    let bindings = control["bindings"].to_string();
    assert!(bindings.contains("patchNode"), "{bindings}");
    assert!(bindings.contains("\"x\""), "the binding names the field it patches: {bindings}");
    let row = node_at(&tree, "fem3d-play-inspection.node.x").unwrap_or_else(|| panic!("{json}"));
    assert_eq!(row["component"]["type"].as_str(), Some("treeItem"), "the input sits inside its labelled tree row: {row}");
}

#[test]
fn selected_entity_controls_carry_localized_accessible_names() {
    let doc = demo();
    for (locale, names) in [
        (Locale::En, ["X", "Axis", "Poisson Ratio", "Self Weight"]),
        (Locale::De, ["X", "Achse", "Querdehnzahl", "Eigengewicht"]),
    ] {
        let view = ViewModel::new(locale, Terminology::Native);
        for ((id, key), label) in [
            ("n20_l1", "node.x.input"),
            ("sol1", "solid.axis.select"),
            ("concrete", "material.nu.slider"),
            ("dead", "load-case.self-weight.toggle"),
        ].into_iter().zip(names) {
            let tree: serde_json::Value = serde_json::from_str(&panel(&doc, &[id], &view)).expect("inspector projection");
            let key = format!("fem3d-play-inspection.{key}");
            let control = node_at(&tree, &key).unwrap_or_else(|| panic!("missing {key}"));
            assert_eq!(control["accessibility"]["label"].as_str(), Some(label), "{id} {key}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_selected_frame_offers_its_reference_selects_and_roll_3d() {
    let json = english(&demo(), &["e1"]);
    for row in ["element.kind", "element.start", "element.end", "element.material", "element.section"] {
        assert_eq!(component_at(&json, &format!("fem3d-play-inspection.{row}.select")), "select", "{row} is a real select");
    }
    assert_eq!(component_at(&json, "fem3d-play-inspection.element.roll.input"), "input", "a frame exposes its roll");
    assert!(json.contains("patchElement"));
    assert!(json.contains("Steel S235"), "a material option reads as its name, not its id");
}

#[semio_framework_async_macros::async_test]
async fn a_selected_material_mixes_inputs_and_a_bounded_slider_3d() {
    let json = english(&demo(), &["concrete"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.material.nu.slider"), "slider");
    assert_eq!(component_at(&json, "fem3d-play-inspection.material.e.input"), "input");
    assert_eq!(component_at(&json, "fem3d-play-inspection.material.g.input"), "input");
    assert!(json.contains("patchMaterial"));
}

#[semio_framework_async_macros::async_test]
async fn a_selected_support_renders_one_toggle_per_dof_3d() {
    let json = english(&demo(), &["s_00"]);
    for row in ["support.tx", "support.ty", "support.tz", "support.rx", "support.ry", "support.rz"] {
        assert_eq!(component_at(&json, &format!("fem3d-play-inspection.{row}.toggle")), "toggle", "{row} is a real toggle");
    }
    assert!(json.contains("patchSupport"));
}

#[semio_framework_async_macros::async_test]
async fn a_selected_solid_edits_its_extrusion_and_shows_its_polygon_read_only_3d() {
    let json = english(&demo(), &["sol1"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.solid.axis.select"), "select", "{json}");
    assert_eq!(component_at(&json, "fem3d-play-inspection.solid.height.input"), "input");
    assert_eq!(component_at(&json, "fem3d-play-inspection.solid.mesh-size.input"), "input");
    assert_eq!(component_at(&json, "fem3d-play-inspection.solid.outline"), "treeItem", "a read-only value is a tree row with a description");
    assert!(json.contains("patchSolid"));
}

#[semio_framework_async_macros::async_test]
async fn a_selected_load_names_its_owning_case_3d() {
    let json = english(&demo(), &["l2"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.load.dof.select"), "select");
    assert_eq!(component_at(&json, "fem3d-play-inspection.load.value.input"), "input");
    assert!(json.contains("Live Load"), "a load row states the case it is applied in");
    assert!(json.contains("patchLoad"));
    let area = english(&demo(), &["l1"]);
    assert_eq!(component_at(&area, "fem3d-play-inspection.load.pressure.input"), "input");
    assert_eq!(component_at(&area, "fem3d-play-inspection.load.solid.select"), "select");
    assert!(area.contains("Dead Load"));
}

#[semio_framework_async_macros::async_test]
async fn a_selected_load_case_lists_its_loads_as_picks_3d() {
    let json = english(&boot(), &["live"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.load-case.self-weight.toggle"), "toggle");
    assert!(json.contains("patchLoadCase"));
    assert!(json.contains("interactionSelect"), "a load row hands the load to the framework-owned selection");
    assert_eq!(component_at(&json, &fem3d_load_target("live", "q_l_spine").unwrap()), "treeItem", "a pick row is an activatable tree item");
    assert_eq!(component_at(&json, &fem3d_load_target("live", "q_l_b0").unwrap()), "treeItem");
    assert!(carries_a_tree(&json), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn a_selected_combination_renders_one_factor_input_per_term_3d() {
    let json = english(&demo(), &["uls"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.combination.term.dead.input"), "input");
    assert_eq!(component_at(&json, "fem3d-play-inspection.combination.term.live.input"), "input");
    assert!(json.contains("term:dead"), "a factor input binds the term field its case names");
    assert!(json.contains("patchCombination"));
    assert_eq!(component_at(&json, "fem3d-play-inspection.combination.add-term.select"), "select", "the Add Term control stays present even when every case is already superposed");
    assert!(json.contains("Add Term"), "{json}");
    let de = panel(&demo(), &["uls"], &ViewModel::new(Locale::De, Terminology::Native));
    assert_eq!(component_at(&de, "fem3d-play-inspection.combination.add-term.select"), "select");
    assert!(de.contains("Term hinzufügen"), "{de}");
    assert_eq!(component_at(&json, "fem3d-play-inspection.combination.remove-term.select"), "select", "a term can be dropped");
    let mut doc = demo();
    doc.combinations[0].terms.remove("live");
    let json = english(&doc, &["uls"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.combination.add-term.select"), "select");
    assert!(json.contains("addTerm"));
}

#[semio_framework_async_macros::async_test]
async fn a_multi_selection_headers_the_count_and_inspects_the_first_3d() {
    let json = english(&boot(), &["lc1b", "lc2b", "l_col1"]);
    assert!(json.contains("3 Selected"), "{json}");
    assert!(json.contains("fem3d-play-inspection.node.x.input"), "the fields belong to the first selected id");
    assert!(json.contains("Node lc1b") && json.contains("Node lc2b"), "selection text must expose entity nouns and semantic ids");
    let de = panel(&boot(), &["lc1b", "lc2b"], &ViewModel::new(Locale::De, Terminology::Native));
    assert!(de.contains("Knoten lc1b") && de.contains("Knoten lc2b"));
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../🕹️interaction/🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("localized selection vectors");
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for row in fixture["selectionLabels"].as_array().expect("selection label cases") {
        let locale = match row["locale"].as_str().unwrap() { "en" => Locale::En, "de" => Locale::De, _ => panic!("explicit supported locale") };
        let view = ViewModel::new(locale, Terminology::Native);
        let identity = row["identity"].as_str().unwrap();
        let built = selection_row(identity, fem3d_labels(&view)).unwrap();
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(ComponentTree::new(built)).unwrap();
        let decoded: serde_json::Value = serde_json::from_str(&projection).unwrap();
        assert!(decoded.to_string().contains(row["expected"].as_str().unwrap()));
        assert_eq!(decoded["key"].as_str(), Some(format!("{ROOT}.selection.{identity}").as_str()));
    }
}

/// 🎯️ Focus and delete are activatable tree rows in the Actions section.
#[semio_framework_async_macros::async_test]
async fn the_actions_group_binds_focus_and_delete_as_tree_items_3d() {
    let json = english(&demo(), &["sol1"]);
    assert_eq!(component_at(&json, "fem3d-play-inspection.actions.focus"), "treeItem", "{json}");
    assert_eq!(component_at(&json, "fem3d-play-inspection.actions.delete"), "treeItem");
    assert!(json.contains("focusEntity") && json.contains("removeSelection"), "{json}");
    let material = english(&demo(), &["steel"]);
    assert!(!material.contains("fem3d-play-inspection.actions.focus"), "a material has no viewport geometry to focus: {material}");
    assert_eq!(component_at(&material, "fem3d-play-inspection.actions.delete"), "treeItem");
}

#[semio_framework_async_macros::async_test]
async fn nothing_selected_renders_the_document_summary_3d() {
    let doc = demo();
    let json = english(&doc, &[]);
    assert!(json.contains("fem3d-play-inspection.summary.nodes"), "{json}");
    assert!(json.contains("fem3d-play-inspection.summary.solids"));
    assert!(json.contains(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FEM_3D_SCHEMA));
    assert!(json.contains("fem3d-play-inspection.summary.deformation-scale"), "the analysis settings are reported, not edited, here");
    assert!(!json.contains("patchNode"));
    assert!(carries_a_tree(&json), "the empty-selection summary is still a tree panel: {json}");
    assert!(english(&doc, &["deleted-yesterday"]).contains("fem3d-play-inspection.summary.nodes"), "an unowned id falls back to the summary");
}

#[semio_framework_async_macros::async_test]
async fn german_resolves_every_field_label_the_inspector_binds_3d() {
    let view_state = ViewModel { locale: Locale::De, terminology: Terminology::Native, ..ViewModel::new(Locale::De, Terminology::Native) };
    let doc = demo();
    assert!(panel(&doc, &["concrete"], &view_state).contains("Querdehnzahl"));
    assert!(panel(&doc, &["sol1"], &view_state).contains("Netzweite"));
    assert!(panel(&doc, &["live"], &view_state).contains("Eigengewicht"));
    assert!(panel(&doc, &[], &view_state).contains("Übersicht"));
}

/// 🧮️ LAW: the analysis settings are no entity of the tree: with nothing selected the inspection states them next to the document counts.
#[semio_framework_async_macros::async_test]
async fn the_analysis_settings_are_reachable_from_the_empty_selection_3d() {
    let json = english(&demo(), &[]);
    for row in ["summary.modal-count", "summary.buckling-count", "summary.deformation-scale"] {
        assert!(json.contains(row), "{row}: {json}");
    }
}

/// 🖼️ The panel reaches the shell through its body key, on the live app — `render` with no request
/// context carries an empty `"fem3d"` domain, which is the summary path.
#[semio_framework_async_macros::async_test]
async fn the_body_key_routes_to_this_panel_on_the_live_app_3d() {
    let mut app = fem3d_app();
    dispatch(&mut app, Fem3dCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
    let json = render_body(&mut app, BODY_KEY);
    assert!(json.contains("fem3d-play-inspection.summary.nodes"), "{json}");
    assert!(json.contains("16"), "the demo's sixteen nodes are counted");
}

/// 🏠️ The bundled House: 63 nodes and supports, far past what a select can carry.
fn house() -> crate::context::Retiring<Fem3dSnapshot> {
    crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(semio_s_artifact_fem_3d_io::examples::house::PRIMARY_TEXT).expect("house snapshot"))
}

fn windowed_panel(doc: &Fem3dSnapshot, id: &str, requests: Vec<semio_plugin::TreeWindowRequest>) -> serde_json::Value {
    let view = ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let windows = TreeWindows::for_body(&view, BODY_KEY);
    let built = render(doc, &selecting(doc, &[id]), fem3d_labels(&view), &windows).expect("fem3d inspector assembly");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(ComponentTree::new(built)).expect("fem3d inspector projection");
    serde_json::from_str(&json).expect("the inspector projection is JSON")
}

fn open_window(node_key: &str, offset: u32, rows: u32) -> semio_plugin::TreeWindowRequest {
    semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: node_key.into(), open: Some(true), offset, rows }
}

/// 🎯️ LAW: a reference whose targets exceed the select capacity is never truncated — it is a windowed
/// picker whose extent is every node, and scrolling it reaches each one with a bound patch action.
#[semio_framework_async_macros::async_test]
async fn a_support_node_reference_over_the_select_capacity_reaches_every_node_3d() {
    let doc = house();
    let nodes: Vec<String> = doc.nodes.iter().map(|node| node.id.as_str().to_owned()).collect();
    assert!(nodes.len() > semio_plugin::REFERENCE_SELECT_ITEMS_MAX, "the fixture must overflow a select: {}", nodes.len());
    let support = doc.supports.first().expect("house has supports").id.clone();
    let key = "fem3d-play-inspection.support.node";
    let closed = windowed_panel(&doc, &support, Vec::new());
    let picker = node_at(&closed, key).expect("the node reference row");
    assert_eq!(picker["component"]["type"].as_str(), Some("treeItem"), "an overflowing reference is a picker, not a select: {picker}");
    assert_eq!(picker["component"]["window"]["total"].as_u64(), Some(nodes.len() as u64), "the window spans every node");
    assert!(node_at(&closed, &format!("{key}.select")).is_none(), "no truncated select is rendered");
    let mut reached = std::collections::BTreeSet::new();
    for offset in (0..nodes.len() as u32).step_by(16) {
        let page = windowed_panel(&doc, &support, vec![open_window(key, offset, 16)]);
        let picker = node_at(&page, key).expect("the open picker");
        for row in picker["children"].as_array().expect("open picker rows") {
            let target = row["component"]["target"]["args"].to_string();
            assert!(target.contains("patchSupport") || target.contains("nodeId"), "{target}");
            let option = row["key"].as_str().and_then(|row_key| row_key.strip_prefix(&format!("{key}.option."))).expect("option row key");
            assert!(target.contains(&format!("\"value\":\"{option}\"")), "the row carries its own id as the value: {target}");
            reached.insert(option.to_owned());
        }
    }
    assert_eq!(reached, nodes.iter().cloned().collect(), "every node is reachable");
}

/// 🔽️ LAW: a reference that fits stays a plain select with every target as an option.
#[semio_framework_async_macros::async_test]
async fn a_support_node_reference_within_the_select_capacity_stays_a_select_3d() {
    let doc = demo();
    assert!(doc.nodes.len() <= semio_plugin::REFERENCE_SELECT_ITEMS_MAX);
    let support = doc.supports.first().expect("demo has supports").id.clone();
    let tree = windowed_panel(&doc, &support, Vec::new());
    let select = node_at(&tree, "fem3d-play-inspection.support.node.select").expect("the node select");
    assert_eq!(select["component"]["type"].as_str(), Some("select"));
    assert_eq!(select["component"]["items"].as_array().map(Vec::len), Some(doc.nodes.len()), "every node is an option");
}
