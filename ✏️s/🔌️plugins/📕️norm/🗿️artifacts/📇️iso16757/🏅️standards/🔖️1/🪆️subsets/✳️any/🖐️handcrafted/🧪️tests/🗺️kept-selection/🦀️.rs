//! 🗺️ The law of the kept selection, shared by the editor and the viewer: after a document change the framework keeps every row a window or the outline can select, and drops a row that is gone.

use crate::handcrafted::{projection, render, Context, Surface, CLASSES, DOMAIN, SHEET};
use semio_os_kernel::wire::encode_scoped_identity;
use semio_plugin::{InteractionTopology, TreeWindows};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_app_surface::{collection_rows, nested_rows, row_address};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use std::collections::BTreeSet;

const SECOND: &str = "second-product";

fn two_products() -> Iso16757Snapshot {
    let mut document = Iso16757Snapshot::default();
    let mut product = document.catalogue.products[0].clone();
    product.id = SECOND.into();
    document.catalogue.products.push(product);
    document
}

/// 🖱️ The addresses a click on the rows of the window `role` selects.
fn clicked(surface: Surface, role: &str, document: &Iso16757Snapshot, picked: &[String]) -> Vec<String> {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let context = Context { surface, document, report: &CheckReport::default(), picked, locale: Locale::En, windows: &TreeWindows::unhosted() };
    let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(role, &context).expect("window"))).expect("projection");
    shown.replace('\\', "").split("\"key\":\"scope:").skip(1).filter_map(|rest| Some(format!("scope:{}", rest.split_once('"')?.0))).collect()
}

/// 🌲️ The addresses of the rows the outline lists, the nested ones included.
fn outlined(document: &Iso16757Snapshot) -> Vec<String> {
    let tree = projection::tree_of(document);
    let mut addresses = Vec::new();
    for kind in semio_s_artifact_norm_iso16757_scene::ENTITY_KINDS {
        for row in collection_rows(kind.collection, tree.get(kind.collection).and_then(|list| list.as_array()).expect("list"), "") {
            addresses.extend(row_address(&row));
            addresses.extend(nested_rows(&row).iter().filter_map(|(_, nested)| row_address(nested)));
        }
    }
    addresses
}

/// 🧹️ What the framework keeps of the selected `address` after a document change that leads to `topology`.
async fn kept(address: &str, topology: &InteractionTopology) -> Vec<String> {
    use semio_os_kernel::{validate_state, DomainSelection, InteractionState};
    let definition = semio_s_plugin_norm_app_surface::viewer_interaction_definition("iso16757");
    assert_eq!(definition.id, DOMAIN);
    let selection = DomainSelection { granularity: String::new(), ids: vec![address.to_owned()], anchor_id: None };
    let state = InteractionState { selection: [(DOMAIN.to_owned(), selection)].into_iter().collect(), ..Default::default() };
    validate_state(&[definition.outline().await], topology, &state).await.selection[DOMAIN].ids.clone()
}

/// ⚖️ Selects each row of two products, renames the second product and expects the row to stay selected and in focus; without the second product its selection goes.
pub async fn assert_every_selection_is_kept(surface: Surface, topology: impl Fn(&Iso16757Snapshot) -> InteractionTopology) {
    let document = two_products();
    let second = encode_scoped_identity(&[projection::Kind::Product.collection(), SECOND]).expect("address");
    let targets = projection::type5_variant_collection(SECOND);
    let variant = encode_scoped_identity(&[&targets, &document.catalogue.products[1].variants[0].id]).expect("address");
    let picked = [second.clone()];
    let mut addresses: BTreeSet<String> = [CLASSES, SHEET].into_iter().flat_map(|role| clicked(surface, role, &document, &picked)).collect();
    assert!(addresses.contains(&second), "{addresses:?}");
    addresses.extend(outlined(&document));
    addresses.insert(variant.clone());
    let mut edited = document.clone();
    edited.catalogue.products[1].names.preferred.text = "Renamed".into();
    let after = topology(&edited);
    let known: Vec<&str> = after.domains[DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(known.len(), known.iter().collect::<BTreeSet<_>>().len(), "each row once");
    for address in &addresses {
        assert_eq!(kept(address, &after).await, [address.clone()], "{address} stays selected");
    }
    for address in [&second, &variant] {
        assert_eq!(projection::focus_from_picks(&edited, &kept(address, &after).await).product.as_deref(), Some(SECOND));
    }
    edited.catalogue.products.pop();
    let gone = topology(&edited);
    for address in [&second, &variant] {
        assert!(kept(address, &gone).await.is_empty(), "{address} is gone");
    }
}
