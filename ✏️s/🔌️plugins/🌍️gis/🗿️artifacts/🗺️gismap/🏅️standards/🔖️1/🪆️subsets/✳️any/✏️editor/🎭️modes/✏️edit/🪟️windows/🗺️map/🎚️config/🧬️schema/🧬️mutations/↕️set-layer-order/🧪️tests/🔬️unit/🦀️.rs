use crate::editor::gis2d::modes::edit::windows::map::config::mutations::set_layer_order::*;
use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfigMutation;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn direct_payload_metadata_codecs_and_inverse_match_the_neutral_fixture() {
    crate::editor::gis2d::modes::edit::windows::map::config::direct_mutation_tests::assert_leaf::<SetLayerOrder>(8, MapWindowConfigMutation::SetLayerOrder, fixture_text!("../../🧬️schema/🧬️mutations/↕️set-layer-order/🔣️.json"));
}
