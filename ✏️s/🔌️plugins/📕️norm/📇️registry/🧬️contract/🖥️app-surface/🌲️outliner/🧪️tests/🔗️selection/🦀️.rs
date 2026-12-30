//! 🎯️ Integration of the outliner and selection mirror through the public panels surface.

use crate::*;
use semio_framework_value::DslValue;

fn entity(id: &str, name: Option<&str>) -> DslValue {
    let mut entries = vec![("id".to_string(), DslValue::String(id.into()))];
    if let Some(name) = name { entries.push(("name".into(), DslValue::String(name.into()))); }
    DslValue::Object(entries)
}

fn project(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(node)).expect("projection")
}

#[test]
fn rows_of_an_interaction_domain_are_scoped_pick_targets_the_selection_mirror_resolves() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::object([("members".into(), DslValue::Array(vec![entity("b1", Some("Main beam")), entity("c2", None)])), ("loads".into(), DslValue::Array(vec![entity("b1", None)]))]);
    let entities = [OutlinedCollection { path: "members", label_en: "Members", label_de: "Stäbe" }, OutlinedCollection { path: "loads", label_en: "Loads", label_de: "Lasten" }];
    let state = OutlinerState { interaction_domain: Some("norm.mock"), ..Default::default() };
    let windows = TreeWindows::unhosted();
    let report = CheckReport::default();
    let context = OutlinerContext { report: &report, locale: Locale::En, controller_id: "norm.mock", windows: &windows, state: &state };
    let json = project(render_outliner_document(&tree, &entities, None, &context).expect("outliner"));
    let member = crate::protocol::wire::encode_scoped_identity(&["members", "b1"]).expect("address");
    let load = crate::protocol::wire::encode_scoped_identity(&["loads", "b1"]).expect("address");
    assert_ne!(member, load, "equal ids of different collections stay distinct");
    assert!(json.contains(&member) && json.contains(&load) && json.contains("\"entity\""), "{json}");
    let row = EntityRow { path: "members[id=b1]".into(), id: "b1".into(), title: "b1".into(), index: 0, value: &entity("b1", None) };
    assert_eq!(row_address(&row), Some(member.clone()));
    let picked = NormSelection::resolve(&report, None, &[member]);
    assert_eq!(picked.entities, ["b1"], "the mirror resolves the scoped row address to the entity");
    assert_eq!(picked.outliner_state_in("norm.mock").interaction_domain, Some("norm.mock"));
}

#[test]
fn every_outliner_row_offers_a_pick_of_its_own_address_that_selects_it() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::object([("sections".into(), DslValue::Array(vec![entity("sec-i120", None), entity("sec-chs168", None)])), ("materials".into(), DslValue::Array(vec![entity("mat-6082", None)]))]);
    let entities = [OutlinedCollection { path: "sections", label_en: "Sections", label_de: "Querschnitte" }];
    let state = OutlinerState { interaction_domain: Some("norm.mock"), ..Default::default() };
    let windows = TreeWindows::unhosted();
    let report = CheckReport::default();
    let context = OutlinerContext { report: &report, locale: Locale::En, controller_id: "norm.mock", windows: &windows, state: &state };
    let json = project(render_outliner_document(&tree, &entities, None, &context).expect("outliner"));
    assert_eq!(json.matches("\"targets\"").count(), 3, "one Select pick per row, beside the tree's own binding: {json}");
    for (collection, id) in [("sections", "sec-i120"), ("sections", "sec-chs168"), ("materials", "mat-6082")] {
        let address = crate::protocol::wire::encode_scoped_identity(&[collection, id]).expect("address");
        assert!(json.matches(&address).count() >= 2, "row {id} carries its address as key and as pick target: {json}");
        assert_eq!(NormSelection::resolve(&report, None, &[address]).entities, [id]);
    }
}
