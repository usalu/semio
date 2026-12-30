//! 🔑️ The notes, drafts and downloads stacked below the handcrafted windows: they never share a sibling key, and no window grows beyond the nodes one surface may have; the projection refuses both.

use crate::handcrafted::{self, Context, Surface};
use crate::{catalogue_download, geometry_downloads, selection_draft, symbolic_draft, type5_evidence};
use semio_plugin::{BuiltNode, TreeWindowRequest, TreeWindows, UiPublicationRevision, ViewModel};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_ui_locale::{Locale, Terminology};

const PRODUCT: &str = "product-cv";

/// 🪟️ The `role` window of the editor with every note, draft and download the live renderer adds, or the read-only one of the viewer.
fn window(context: &Context<'_, '_>, role: &str) -> BuiltNode {
    let Context { document, picked, locale, windows, .. } = *context;
    let revision = UiPublicationRevision(1);
    let tree = handcrafted::render(role, context).expect("window");
    match role {
        _ if context.surface == Surface::View => tree,
        handcrafted::GEOMETRY => {
            let tree = symbolic_draft::render(tree, document, picked, locale, revision).expect("symbolic draft");
            geometry_downloads::render(tree, document, picked, windows, locale).expect("downloads")
        }
        handcrafted::SHEET => {
            let tree = type5_evidence::render(tree, document, picked, locale, revision).expect("type 5 draft");
            selection_draft::render(tree, locale, revision).expect("selection draft")
        }
        handcrafted::CLASSES => catalogue_download::render(tree, windows, locale).expect("downloads"),
        _ => tree,
    }
}

#[test]
fn stacked_notes_and_drafts_project_without_equal_sibling_keys() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = Iso16757Snapshot::reference_fixture();
    let report = semio_s_artifact_norm_iso16757_inferences::evaluate(&document);
    let picked = [PRODUCT.to_owned()];
    for (role, drafts) in [
        (handcrafted::GEOMETRY, &["iso16757-symbolic.geom-valve-50"][..]),
        (handcrafted::SHEET, &["iso16757-type5.product-product-cv", "iso16757-selection-condition"][..]),
    ] {
        for locale in [Locale::En, Locale::De] {
            let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(window(&Context { surface: Surface::Play, document: &document, report: &report, picked: &picked, locale, windows: &TreeWindows::unhosted() }, role))).expect("no two siblings share a key");
            for draft in drafts {
                assert!(shown.contains(&format!("\"key\":\"{draft}\"")), "{role} shows {draft}: {shown}");
            }
        }
    }
}

include!("../../../🧬️schema/💡️inferences/🧪️tests/🧮️unit-reads/🧾️every-list.rs");

/// 📚️ [`every_list`] with 60 products, conditions, variants, properties, ports, spaces and body primitives: longer than any window shows at once.
fn richest() -> Iso16757Snapshot {
    use semio_s_artifact_norm_iso16757_model::part_2::{BooleanOperator, GeometryNode};
    let mut document = every_list();
    let catalogue = &mut document.catalogue;
    let (product, class, definition) = (catalogue.products[0].clone(), catalogue.product_classes[0].clone(), catalogue.property_definitions[0].clone());
    let variant = product.variants[0].clone();
    let object = document.geometry.objects.get_mut("geom-valve-50").expect("object");
    let (port, space, shape) = (object.ports[0].clone(), object.spaces[0].clone(), object.shape.clone().expect("shape"));
    let condition = document.selection.constraints[0].clone();
    for index in 0..60 {
        let named = |id: &str| format!("{id}-{index}");
        catalogue.product_classes.push(semio_s_artifact_norm_iso16757_model::part_1::ProductClass { id: named("class"), ..class.clone() });
        catalogue.property_definitions.push(semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition { id: named("prop"), ..definition.clone() });
        catalogue.product_classes[0].required_property_ids.push(named("prop"));
        catalogue.products.push(semio_s_artifact_norm_iso16757_model::part_1::Product { id: named("product"), ..product.clone() });
        catalogue.products[0].variants.push(semio_s_artifact_norm_iso16757_model::part_1::ProductVariant { id: named("variant"), ..variant.clone() });
        document.selection.constraints.push(semio_s_artifact_norm_iso16757_model::part_1::SelectionConstraint { id: named("condition"), ..condition.clone() });
        object.ports.push(semio_s_artifact_norm_iso16757_model::part_2::PortDefinition { id: named("port"), ..port.clone() });
        object.spaces.push(semio_s_artifact_norm_iso16757_model::part_2::SpaceEnvelope { id: named("space"), ..space.clone() });
    }
    object.shape = Some(GeometryNode::Boolean { operator: BooleanOperator::Union, children: vec![shape; 60] });
    document
}

fn node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// 📑️ Every section of a window that arrives in parts, with the number of all its rows.
fn sections(node: &BuiltNode, found: &mut Vec<(String, u32)>) {
    if let semio_plugin::Component::TreeSection(props) = &node.component {
        found.extend(props.window.as_ref().map(|window| (node.key.as_str().to_owned(), window.total)));
    }
    node.children.iter().for_each(|child| sections(child, found));
}

/// 📏️ Whatever the height of the view, with the sections as they open and with all of them open, every window of editor and viewer stays within the 128 nodes of a surface (its root and wrapper included) and still states how many rows it has.
#[test]
fn every_window_is_drawn_at_every_viewport_height() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let demo = semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_dsl(semio_s_artifact_norm_iso16757_examples::demo::PRIMARY_TEXT).expect("demo");
    let mut wrong = Vec::new();
    for (name, document) in [("demo", demo), ("richest", richest())] {
        let report = semio_s_artifact_norm_iso16757_inferences::evaluate(&document);
        for (role, surface) in handcrafted::SIGNATURE_ROLES.into_iter().flat_map(|role| [(role, Surface::Play), (role, Surface::View)]) {
            for (locale, picked) in [Locale::En, Locale::De].into_iter().flat_map(|locale| [(locale, Vec::new()), (locale, vec![PRODUCT.to_owned()])]) {
                let mut known: Option<Vec<(String, u32)>> = None;
                for rows in [40, 100, 200] {
                    let mut view = ViewModel { tree_viewport_rows: Some(rows), ..ViewModel::new(locale, Terminology::Native) };
                    for state in ["as it opens", "all open"] {
                        let tree = window(&Context { surface, document: &document, report: &report, picked: &picked, locale, windows: &TreeWindows::for_body(&view, &surface.body_key(role)) }, role);
                        let (count, mut found) = (node_count(&tree), Vec::new());
                        sections(&tree, &mut found);
                        semio_plugin::retire_unplaced(tree);
                        view.tree_windows = found.iter().map(|(key, _)| TreeWindowRequest { body_key: surface.body_key(role), node_key: key.clone(), open: Some(true), offset: 0, rows }).collect();
                        let known = known.get_or_insert_with(|| found.clone());
                        if count + 2 > 128 || *known != found {
                            wrong.push(format!("{name} {surface:?} {role} {locale:?} at {rows} rows, {state}: {count} nodes, {found:?}"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[path = "../../../🖐️handcrafted/🧪️tests/🗺️kept-selection/🦀️.rs"]
mod kept_selection;

#[semio_framework_async_macros::async_test]
async fn the_editor_keeps_the_selection_of_every_row() {
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    kept_selection::assert_every_selection_is_kept(Surface::Play, |document| {
        crate::Iso16757PlayApp::interaction_topology(&ArtifactView::new(document, &HistoryView::empty()), &ConfigView { snapshot: &NoConfig::default(), window: None }).expect("topology")
    })
    .await;
}
