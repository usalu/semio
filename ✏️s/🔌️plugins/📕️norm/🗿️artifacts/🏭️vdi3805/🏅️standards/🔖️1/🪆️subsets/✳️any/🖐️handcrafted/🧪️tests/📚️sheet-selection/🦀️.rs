//! 📚️ The law of the sheet selection, shared by the editor and the viewer: every sheet of the registry can be selected through its own row, the row is marked and the attributes window shows the data of that sheet; the numbers and names of `📋️sheets.tsv` are written by hand. A test holds one UI arena for all its windows, because opening one takes about a second.

use super::projection::{self, Focus, SHEET};
use super::windows::sheets::row_of;
use super::{render, Context, Surface, ATTRIBUTES, CURVE, DOMAIN, MATRIX, SHEETS};
use semio_plugin::{BuiltNode, InteractionTopology, TreeWindows};
use semio_s_artifact_norm_vdi3805_model::{Vdi3805Snapshot, SHEET_ENTRIES};
use semio_s_artifact_norm_vdi3805_scene::{CURVES, GEOMETRY, PRODUCTS};
use semio_s_plugin_norm_app_surface::handcrafted_panels::Panel;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;

const LOCALES: [Locale; 2] = [Locale::En, Locale::De];

fn projected(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("the window projects")
}

fn window(surface: Surface, role: &str, document: &Vdi3805Snapshot, picked: &[String], locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    projected(render(role, &Context { surface, document, report: &CheckReport::default(), picked, locale, windows: &TreeWindows::unhosted() }).expect("the window renders"))
}

fn marked(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(fields) => fields.get("selected").and_then(serde_json::Value::as_bool) == Some(true) || fields.values().any(marked),
        serde_json::Value::Array(values) => values.iter().any(marked),
        serde_json::Value::String(text) => serde_json::from_str::<serde_json::Value>(text).is_ok_and(|value| (value.is_object() || value.is_array()) && marked(&value)),
        _ => false,
    }
}

fn row_is_marked(row: &projection::SheetRow, focus: &Focus) -> bool {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let windows = TreeWindows::unhosted();
    let node = Panel::new("law", &windows, Surface::View.controller(), DOMAIN).and_then(|panel| panel.fixed("law.row", "law", true, vec![row_of(row, focus, Locale::En)?])).and_then(Panel::build).expect("the row renders");
    marked(&serde_json::from_str(&projected(node)).expect("projected json"))
}

/// 🖱️ The address a click on the row of a sheet selects.
fn clicked(row: &projection::SheetRow) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let node = row_of(row, &Focus::default(), Locale::En).expect("the row renders");
    let address = node.key.as_str().to_owned();
    semio_plugin::retire_unplaced(node);
    address
}

fn address(collection: &str, id: &str) -> String {
    crate::protocol::wire::encode_scoped_identity(&[collection, id]).expect("address")
}

/// 🗺️ The framework keeps the selection of every row: the topology of a document names the address of each sheet row, product, geometry and curve, each once.
pub fn assert_every_row_is_kept(topology: impl Fn(&Vdi3805Snapshot) -> InteractionTopology) {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for document in [Vdi3805Snapshot::default(), semio_s_artifact_norm_vdi3805_model::conforming_pump_dataset()] {
        let topology = topology(&document);
        let mut held = std::collections::BTreeMap::new();
        topology.domains.get(DOMAIN).expect("the domain of the artifact").ordered.iter().for_each(|node| *held.entry(node.id.as_str()).or_insert(0) += 1);
        let sheets = projection::sheet_rows(&document, Locale::En).iter().map(clicked).collect::<Vec<_>>();
        let products = document.catalog.products.iter().map(|product| address(PRODUCTS, &product.id));
        let geometries = document.geometry.values().map(|geometry| address(GEOMETRY, &geometry.id));
        let curves = document.curves.values().map(|curve| address(CURVES, &curve.id));
        let lost: Vec<String> = sheets.into_iter().chain(products).chain(geometries).chain(curves).filter(|address| held.get(address.as_str()) != Some(&1)).collect();
        assert!(lost.is_empty(), "{lost:#?}");
    }
}

/// 🔎️ The outline filter narrows the products, geometries and curves of the topology, so "Select all" never takes a hidden row; the sheets stay.
#[test]
fn a_filtered_outline_keeps_hidden_rows_out_of_the_topology() {
    use semio_framework_value::{DslValue, ToValue};
    const FILTERED: &str = "norm.vdi3805.filter-law";
    let document = Vdi3805Snapshot::default();
    let first = &document.catalog.products[0].id;
    let rows = DslValue::Object(vec![(PRODUCTS.to_owned(), DslValue::Array(document.catalog.products.iter().map(ToValue::to_value).collect()))]);
    let named = |filter: &str| {
        semio_s_plugin_norm_app_surface::publish_visible_rows(FILTERED, &rows, filter);
        projection::with_rows(InteractionTopology::default(), FILTERED, &document).domains[FILTERED].ordered.iter().map(|node| node.id.clone()).collect::<Vec<_>>()
    };
    let (all, filtered) = (named(""), named(first));
    assert_eq!(all.len(), document.catalog.products.len() + document.geometry.values().count() + document.curves.values().count() + SHEET_ENTRIES.len());
    assert_eq!(filtered.len(), 1 + SHEET_ENTRIES.len());
    assert_eq!(filtered[0], address(PRODUCTS, first));
}

#[test]
fn selecting_each_sheet_marks_it_and_changes_the_attributes_window() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = Vdi3805Snapshot::default();
    let rows = projection::sheet_rows(&document, Locale::En);
    assert_eq!(rows.len(), SHEET_ENTRIES.len());
    let mut shown = std::collections::BTreeSet::new();
    for row in &rows {
        let picked = [clicked(row)];
        let focus = projection::focus(&document, &picked);
        assert_eq!((focus.sheet, &focus.product), (Some(row.id), &row.first_product), "{}", row.title);
        assert!(row_is_marked(row, &focus), "{} is marked", row.title);
        assert!(!row_is_marked(row, &Focus { product: None, sheet: Some(row.id % 100 + 1) }), "{} is not marked for another sheet", row.title);
        assert!(shown.insert(window(Surface::Play, ATTRIBUTES, &document, &picked, Locale::En)), "{} shows the attributes window of another sheet", row.title);
    }
}

#[test]
fn a_selected_sheet_states_its_own_data_in_every_window() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = Vdi3805Snapshot::default();
    for line in include_str!("📋️sheets.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let sheet: u16 = fields[0].parse().expect("sheet");
        let (products, admits) = (fields[3].parse::<usize>().expect("products"), fields[4] == "true");
        for (locale, title, attribute) in [(Locale::En, fields[1], fields[5]), (Locale::De, fields[2], fields[6])] {
            let rows = projection::sheet_rows(&document, locale);
            let row = rows.iter().find(|row| row.id == sheet).expect("registered");
            assert_eq!((row.title.as_str(), row.products, row.admits_products), (title, products, admits));
            let picked = [clicked(row)];
            for surface in [Surface::Play, Surface::View] {
                let [sheets, attributes, matrix, curve] = [SHEETS, ATTRIBUTES, MATRIX, CURVE].map(|role| window(surface, role, &document, &picked, locale));
                assert!(sheets.contains(&format!("{}: {title}.", if locale == Locale::De { "Gewähltes Blatt" } else { "Selected sheet" })), "{sheets}");
                assert!(attribute == "-" || attributes.contains(attribute), "{attribute}: {attributes}");
                let empty = projection::no_product_text(&projection::focus(&document, &picked), locale);
                for text in [&attributes, &matrix, &curve] {
                    assert_eq!(text.contains(&empty), products == 0, "{empty}: {text}");
                }
                if products == 0 {
                    assert!(empty.starts_with(title) && attributes.contains(&row.status), "{attributes}");
                    assert_eq!(attributes.contains("insertItem"), surface.editable() && admits, "{title}: {attributes}");
                    assert_eq!(sheets.contains("insertItem"), surface.editable() && admits, "{title}: {sheets}");
                }
            }
        }
    }
}

#[test]
fn a_sheet_shows_its_product_as_soon_as_it_holds_one() {
    let mut document = Vdi3805Snapshot::default();
    let picked = [clicked(&projection::sheet_rows(&document, Locale::En)[3])];
    let pump = semio_s_artifact_norm_vdi3805_model::conforming_pump_dataset().catalog.products[0].clone();
    document.catalog.products.push(pump.clone());
    assert_eq!(projection::focus(&document, &picked), Focus { product: Some(pump.id), sheet: Some(4) });
}

#[test]
fn a_product_id_that_looks_like_a_sheet_stays_a_product() {
    let mut document = Vdi3805Snapshot::default();
    let mut product = document.catalog.products[0].clone();
    product.id = projection::sheet_id(4);
    document.catalog.products.push(product.clone());
    let address = |collection: &str| crate::protocol::wire::encode_scoped_identity(&[collection, &product.id]).expect("address");
    assert_eq!(projection::focus(&document, &[address("catalog.products")]).sheet, Some(2));
    assert_eq!(projection::focus(&document, &[address(SHEET)]), Focus { product: None, sheet: Some(4) });
    document.catalog.products.clear();
    assert_eq!(projection::focus(&document, &[]), Focus::default());
    assert_eq!(projection::no_product_text(&Focus::default(), Locale::En), "The catalogue holds no product yet.");
}
