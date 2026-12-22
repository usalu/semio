#[allow(unused_imports)]
use crate::editor::bim::kit::window_config;
use crate::editor::bim::modes::edit::windows::section::config::*;
use protocol::{OpBinary, OpText};
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};

fn pinned() -> BimSectionWindowConfig {
    BimSectionWindowConfig { view: "v-section".into(), framed: true, isolated_elements: vec!["w-south".into()], hidden_elements: vec!["w-east".into()], selected_options: Vec::new(), workset_visibility: Vec::new(), viewport: store::Viewport2d { x: 4.0, y: -1.0, zoom: 30.0 } }
}

fn replace(config: BimSectionWindowConfig) -> BimSectionWindowConfigMutation {
    BimSectionWindowConfigMutation::Replace(Replace { config })
}

#[semio_framework_async_macros::async_test]
async fn the_config_round_trips_through_text_pack_and_the_op_codecs() {
    let config = pinned();
    assert_eq!(BimSectionWindowConfig::parse_dsl(&config.print_dsl()).expect("text"), config);
    assert_eq!(BimSectionWindowConfig::decode_pack(&config.encode_pack()).expect("pack"), config);
    let mutation = replace(config);
    assert_eq!(BimSectionWindowConfigMutation::parse_op(&mutation.print_op()).expect("op text"), mutation);
    assert_eq!(BimSectionWindowConfigMutation::decode_op(&mutation.encode_op().expect("encode")).expect("op binary"), mutation);
}
