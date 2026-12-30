//! 🧪️ The mounted catalogue download: exact bytes, cancellation, a changed document and refusals, each with every owner returned.

use super::*;
use crate::commands::export_ifc_catalogue::ExportIfcCatalogue;
use crate::download_pages::harness::{Case, Outcome, TURN, run};
use semio_plugin::ArtifactEditor;
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::export_ifc_step;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

fn document(edit: &str) -> Iso16757Snapshot {
    let mut document = Iso16757Snapshot::reference_fixture();
    let catalogue = &mut document.catalogue;
    match edit {
        "none" => {}
        "reverse" => { catalogue.product_classes.reverse(); catalogue.product_series.reverse(); catalogue.property_definitions.reverse(); catalogue.products.reverse(); }
        "duplicateClass" => catalogue.product_classes.push(catalogue.product_classes[0].clone()),
        "longManufacturer" => catalogue.manufacturer.names.preferred.text = "x".repeat(1021),
        _ => panic!("unknown catalogue edit {edit}"),
    }
    document
}

#[test]
fn the_mounted_download_equals_the_batch_export_or_names_its_reason() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("cases");
    for case in cases.as_array().expect("cases") {
        let id = case["id"].as_str().expect("id");
        let document = document(case["edit"].as_str().expect("edit"));
        let expected = export_ifc_step(&document.catalogue);
        let outcome = run(Case {
            id, document, command: Iso16757Command::ExportIfcCatalogue(ExportIfcCatalogue {}), turn: TURN, contract: contract(),
            foreign_revision: case["foreignRevision"] == true, cancel_after: case["cancelAfterTurns"].as_u64(), stale_at: None,
        }, CatalogueIfcWork::default());
        assert_eq!(outcome.label(), case["result"].as_str().expect("result"), "{id}");
        if let Outcome::File { name, mime, bytes } = outcome {
            assert_eq!((name.as_str(), mime.as_str()), (work::NAME, work::MIME));
            assert!(bytes == expected.expect("batch export").into_bytes(), "{id}: {}", String::from_utf8_lossy(&bytes));
        }
    }
}

#[test]
fn the_classes_window_offers_the_catalogue_download() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    assert!(matches!(Iso16757PlayApp::command_from_action(TOOL_ID, &mut None, &mut None), Ok(Iso16757Command::ExportIfcCatalogue(_))));
    assert!(crate::create_iso16757_app().commands.iter().any(|command| command.id == TOOL_ID));
    for locale in [Locale::En, Locale::De] {
        let below = semio_s_plugin_norm_app_surface::render_text("classes").expect("window");
        let node = render(below, &TreeWindows::unhosted(), locale).expect("download row");
        let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projection");
        assert!(shown.contains(TOOL_ID) && shown.contains(&chrome(TITLE.0, TITLE.1, locale)), "{shown}");
    }
}
