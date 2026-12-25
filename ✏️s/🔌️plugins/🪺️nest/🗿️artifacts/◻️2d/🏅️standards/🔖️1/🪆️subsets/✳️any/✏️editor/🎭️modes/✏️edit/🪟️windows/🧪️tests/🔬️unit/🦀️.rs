//! 🧪️ Table rows and surfaces in both languages.

use super::*;
use crate::Nest2dSnapshot;
use semio_ui_locale::Locale;

fn document() -> Nest2dSnapshot {
    crate::examples::cabinet_panels::document()
}

#[test]
fn every_list_window_renders_in_both_languages() {
    let document = document();
    for locale in [Locale::En, Locale::De] {
        assert_eq!(parts::rows(&document, locale).len(), document.parts.len());
        assert_eq!(stock::rows(&document).len(), document.stock.len());
        for tree in [parts::render(&document, locale), stock::render(&document, locale), report::render(&document, locale)] {
            let tree = semio_plugin::ComponentTree::new(tree.expect("table surface"));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("projects");
        }
    }
    let english = crate::scene::tables::report_rows(&document, Locale::En);
    let german = crate::scene::tables::report_rows(&document, Locale::De);
    assert_eq!(english.len(), german.len());
    assert_ne!(english[0].1[0], german[0].1[0]);
}

#[test]
fn only_parts_with_unplaced_copies_can_be_dragged() {
    let mut document = document();
    document.placements.clear();
    let id = format!("part:{}", document.parts[0].id);
    assert!(parts::drag_payload(&document, &id).is_some());
    assert!(parts::drag_payload(&document, "stock:x").is_none());
    document.parts.iter_mut().for_each(|part| part.quantity = 0);
    assert!(parts::drag_payload(&document, &id).is_none());
}
