//! 🧪️ The viewer renders both windows and declares nothing that writes.

use super::*;
use semio_ui_locale::Locale;

#[test]
fn both_windows_render_every_example() {
    for document in [crate::examples::mixed_carton_pallet::snapshot(), crate::examples::loaded_container::snapshot(), crate::examples::additive_build_volume::snapshot()] {
        for body in [layout::BODY, report::BODY] {
            for locale in [Locale::En, Locale::De] {
                semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(render_body(body, &document, locale).expect("renders")).expect("projects");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<Nest3dViewer>>(create_nest3d_viewer).await;
}
