use crate::standards::v1::subsets::any::io::component::text::snapshot::*;
use semio_s_artifact_cad_cad_testing::sample_scene;

/// 🧪️ The bundled composed document preserves its literal child fields through native Text.
#[semio_framework_async_macros::async_test]
async fn every_shipped_example_dsl_round_trips() {
    for text in [CAD_DEFAULT_EXAMPLE_TEXT, include_str!("../../../../../📚️examples/🏠️house/🖼️assets/🗣️.dsl.semio")] {
        semio_os_store_test_support::assert_dsl_round_trip(&parse_dsl(text).expect("parse shipped .cad example"));
    }
}

#[semio_framework_async_macros::async_test]
async fn cad_scene_round_trips_through_dsl_document() {
    semio_os_store_test_support::assert_dsl_round_trip(&sample_scene());
}
