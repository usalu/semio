//! 🧭️ The xlsx grid's cells are pick targets of the `cells` selection domain: the table carries the domain, the `cell` granularity and the one `interactionSelect` activation, and every materialised row names its cells `rId1!B2`, the ids copy, cut and paste read back. Oracle: the language-neutral `🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks` fixture states the id shape and the verb.

extern crate semio_os_kernel as protocol;

use semio_plugin::{Component, TreeWindows, UiPublicationRevision, UiValue};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::{render, BASE_CONTROLLER_ID};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};
use semio_ui_locale::Locale;

const FIXTURE: &str = include_str!("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/🔣️.json");

fn descendants<'a>(node: &'a semio_plugin::BuiltNode, out: &mut Vec<&'a semio_plugin::BuiltNode>) {
    out.push(node);
    for child in &node.children {
        descendants(child, out);
    }
}

#[semio_framework_async_macros::async_test]
async fn grid_cells_pick_into_the_cells_domain_under_relationship_bang_address_ids() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("third-party JSON parser reads the table-picks fixture");
    let sheet_name = "Q1!Sales";
    let document = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: sheet_name.into(), cells: vec![XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(10.0) }] }], ..Default::default() });
    let relationship = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(&document).unwrap()[0].0.clone();
    let node = render(&document, Locale::En, &TreeWindows::unhosted(), UiPublicationRevision(7)).expect("grid render");
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_))).expect("worksheet table");
        let Component::Table(props) = &table.component else { unreachable!() };
        assert_eq!(props.interaction_domain.as_ref().map(|domain| domain.as_str()), fixture["domain"].as_str());
        assert_eq!(props.granularity.as_ref().map(|granularity| granularity.as_str()), fixture["granularity"].as_str());
        let binding = table.bindings.iter().find(|binding| binding.trigger == semio_plugin::Trigger::Activate).expect("table-level pick binding");
        assert_eq!(binding.action.name.as_str(), fixture["verb"].as_str().unwrap());
        assert_eq!(binding.action.scope.as_str(), BASE_CONTROLLER_ID);
        let Some(UiValue::Map(arguments)) = &binding.args else { panic!("pick binding carries the domain argument") };
        assert!(arguments.iter().any(|(key, value)| key.as_str() == "domainId" && matches!(value, UiValue::Text(domain) if domain.as_str() == fixture["domain"].as_str().unwrap())));
        let rows: Vec<_> = nodes.iter().filter_map(|node| match &node.component { Component::TableRow(row) => Some(row), _ => None }).collect();
        assert!(rows.len() > 1, "the grid materialises more than one row");
        for (position, row) in rows.iter().enumerate() {
            assert_eq!(row.cell_ids.len(), row.cells.len(), "one pick id per materialised cell");
            let ids: Vec<&str> = row.cell_ids.iter().map(|id| id.as_str()).collect();
            let expected: Vec<String> = ["A", "B", "C", "D", "E", "F", "G", "H"].iter().take(ids.len()).map(|letter| format!("{relationship}!{letter}{}", position + 1)).collect();
            assert_eq!(ids, expected.iter().map(String::as_str).collect::<Vec<_>>(), "row {} ids", position + 1);
        }
    });
}
