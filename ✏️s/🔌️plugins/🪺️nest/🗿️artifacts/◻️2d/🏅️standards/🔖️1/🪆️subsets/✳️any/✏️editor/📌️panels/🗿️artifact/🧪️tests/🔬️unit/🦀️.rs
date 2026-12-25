//! 🧪️ The artifact tree and the selection topology.

use super::*;
use semio_ui_locale::{Locale, Terminology};

#[test]
fn the_topology_names_every_part_stock_and_placed_copy() {
    let document = crate::examples::cabinet_panels::document();
    let topology = interaction_topology(&document);
    assert_eq!(topology.domains[DOMAIN].ordered.len(), document.parts.len() + document.stock.len() + document.placements.len());
    assert_eq!((granularity("part:a"), granularity("stock:s"), granularity("a#0")), ("part", "stock", "instance"));
}

#[test]
fn the_tree_renders_in_both_languages() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for locale in [Locale::En, Locale::De] {
        let tree = render(&crate::examples::cabinet_panels::document(), &ViewModel::new(locale, Terminology::Native)).expect("tree");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
    }
}
