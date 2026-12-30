//! 🧪️ The kept board view fixture against `show`, `keep`, the window target and the config's codecs.

use super::*;
use protocol::{ColdMutation, OpBinary, OpText};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn kept_view(value: &serde_json::Value) -> BlockBoardView {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn number(value: &serde_json::Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

#[test]
fn a_kept_view_decides_the_camera_and_the_framing() {
    let fixture = fixture();
    let revision = fixture["framingRevision"].as_u64().unwrap() as u32;
    for row in fixture["shown"].as_array().unwrap() {
        let authored = &fixture["authored"];
        let mut scene = Canvas2dScene::base(number(authored, "x"), number(authored, "y"), number(authored, "zoom"), "[{\"role\":\"meta\"}]".to_string());
        scene.framing = Some(semio_plugin::Canvas2dFraming { revision, bounds: [0.0, 0.0, 1.0, 1.0], padding: 0.0 });
        show(&kept_view(&row["kept"]), &mut scene);
        let camera = &row["camera"];
        assert_eq!((scene.camera_x, scene.camera_y, scene.zoom), (number(camera, "x"), number(camera, "y"), number(camera, "zoom")), "{}", row["name"]);
        assert_eq!(scene.framing.is_some(), row["framing"].as_bool().unwrap(), "{}", row["name"]);
        let layers: serde_json::Value = serde_json::from_str(&scene.layers_json).unwrap();
        assert_eq!(layers[1]["keepsView"].as_u64(), Some(u64::from(revision)));
    }
}

#[test]
fn only_a_board_window_with_a_usable_camera_keeps_its_view() {
    let fixture = fixture();
    let revision = fixture["framingRevision"].as_u64().unwrap() as u32;
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_instances = vec![
        semio_plugin::ViewWindowInstance { id: "board".into(), window_kind_id: crate::BLOCK_BOARD_VIEW_WINDOW_KIND.into() },
        semio_plugin::ViewWindowInstance { id: "other".into(), window_kind_id: "block-other".into() },
    ];
    for row in fixture["published"].as_array().unwrap() {
        let window = view.for_window_instance(row["window"].as_str().unwrap()).unwrap();
        let args = &row["args"];
        let camera = &args["camera"];
        let published = BlockBoardView { x: number(camera, "x"), y: number(camera, "y"), zoom: number(camera, "zoom"), revision: 0, fitted: args["fitted"].as_bool().unwrap_or_default() };
        let writes = keep(Some(&window), published, revision);
        assert_eq!(writes.len(), usize::from(!row["kept"].is_null()), "{}", row["name"]);
        let target = window_target(BLOCK_BOARD_VIEW_ACTION, Some(&window)).unwrap();
        assert_eq!(target.is_some(), row["window"] == "board", "{}", row["name"]);
    }
    assert!(window_target("addHandle", view.for_window_instance("board").as_ref()).unwrap().is_none());
}

#[test]
fn the_config_mutation_round_trips_and_applies_once() {
    let next = BlockBoardView { x: 1.5, y: -2.0, zoom: 3.0, revision: 41, fitted: true };
    let mutation = BlockBoardWindowConfigMutation::SetView(next);
    assert_eq!(BlockBoardWindowConfigMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
    assert_eq!(BlockBoardWindowConfigMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
    let base = BlockBoardWindowConfig::default();
    assert_eq!(mutation.inverse(&base).unwrap(), vec![BlockBoardWindowConfigMutation::SetView(BlockBoardView::default())]);
    let unchanged = BlockBoardWindowConfig { view: next };
    assert_eq!(mutation.diff(&unchanged), protocol::MutationOutcome::empty());
    let pack = pack::snapshot::ArtifactPack::encode_pack(&unchanged);
    assert_eq!(<BlockBoardWindowConfig as pack::snapshot::ArtifactPack>::decode_pack(&pack).unwrap(), unchanged);
}
