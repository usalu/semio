//! 🧪️ The canvas surface.

use super::*;

#[test]
fn the_canvas_renders_every_bundled_example() {
    for document in crate::examples::documents() {
        let tree = render(&document, &Nest2dConfig::default(), &Marks { labels: true, ..Marks::default() }, Locale::En).expect("canvas surface");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
    }
}

