//! 🧪️ What the inspector shows for each selection.

use super::*;
use semio_ui_locale::Terminology;

#[test]
fn every_selection_kind_renders() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::cabinet_panels::document();
    let part = format!("part:{}", document.parts[0].id);
    let stock = format!("stock:{}", document.stock[0].id);
    assert_eq!(inspected(&document, &[]), Inspected::Rules);
    assert_eq!(inspected(&document, std::slice::from_ref(&part)), Inspected::Part(document.parts[0].id.clone()));
    assert_eq!(inspected(&document, std::slice::from_ref(&stock)), Inspected::Stock(document.stock[0].id.clone()));
    for locale in [Locale::En, Locale::De] {
        for selection in [Vec::new(), vec![part.clone()], vec![stock.clone()]] {
            let tree = render(&document, &selection, &ViewModel::new(locale, Terminology::Native)).expect("inspector");
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
        }
    }
}
