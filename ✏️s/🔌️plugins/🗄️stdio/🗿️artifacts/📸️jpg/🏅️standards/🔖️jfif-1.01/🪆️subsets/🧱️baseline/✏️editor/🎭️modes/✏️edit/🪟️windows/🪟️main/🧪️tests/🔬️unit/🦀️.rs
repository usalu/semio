use crate::standards::v_jfif_1_01::subsets::baseline::schema::snapshot::JpgSnapshot;
use crate::editor::jpg_baseline::modes::edit::windows::main::*;

#[semio_framework_async_macros::async_test]
async fn definition_uses_the_frozen_window_kit_kind_id() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let document = JpgSnapshot::default();
    let _node = render(&document, semio_ui_locale::Locale::En).expect("window with the re-encode notice");
}

#[semio_framework_async_macros::async_test]
async fn region_painting_is_a_whole_artifact_mutation_command_and_no_window_action() {
    assert!(definition().actions.is_empty());
    let paint = paint_region_command();
    assert_eq!((paint.id.as_str(), paint.kind, paint.category.as_str()), ("paint-region", semio_plugin::ActionKind::Mutation, "document"));
}

#[semio_framework_async_macros::async_test]
async fn re_encode_notice_is_localized() {
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        render(&JpgSnapshot::default(), locale).expect("notice renders in every locale");
    }
}
