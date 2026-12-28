use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use crate::schema::terrain_descriptor::TerrainDescriptorJson;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::io::text::snapshot::build_terrain_scene_json;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::io::text::snapshot::fixture_descriptor;
#[allow(unused_imports)]
use crate::GisTerrainSnapshot;
#[allow(unused_imports)]
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
#[allow(unused_imports)]
use semio_plugin::scene_surface;
#[allow(unused_imports)]
use semio_plugin::world3d_selection_json;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use semio_plugin::World3dScene;
#[allow(unused_imports)]
use semio_framework_surface::terrain::projection;
#[allow(unused_imports)]
use serde_json::{json, Value};
use crate::viewer::gisterrain::modes::view::windows::terrain::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_world3d_terrain_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.surface_kind, SurfaceKind::World3d);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let document = semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::snapshot::default_terrain_document();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let marked = vec!["r_sart_tilman".to_string()];
    let node = render(&document, Default::default(), &marked, &view).expect("render");
    let scene = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::World3dScene>(&node).expect("terrain scene");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.selection_json).expect("selection lane")["ids"], serde_json::json!(marked));
}

#[semio_framework_async_macros::async_test]
async fn a_viewer_window_config_mutation_applies_and_reverses() {
    use semio_os_kernel::{ColdMutation, Mutation, OpBinary, OpText};

    let base = config::GisTerrainViewerWindowConfig::default();
    let display = config::TerrainDisplaySettings { mode: "aspect".into(), ramp: "grayscale".into(), sun_azimuth_degrees: 135, sun_altitude_degrees: 30 };
    for operation in [
        config::GisTerrainViewerWindowConfigMutation::SetTerrainDisplay(config::SetTerrainDisplay { display: display.clone() }),
        config::GisTerrainViewerWindowConfigMutation::SetCamera(config::SetCamera { camera_json: r#"{"position":[1.0,2.0,3.0]}"#.into() }),
    ] {
        let next = semio_os_kernel::apply_diff_cold(operation.diff(&base).diff(), &base).expect("apply");
        assert_ne!(next, base);
        let backwards = operation.inverse(&base).expect("inverse");
        assert_eq!(semio_os_kernel::apply_diff_cold(backwards[0].diff(&next).diff(), &next).expect("restore"), base);
        assert_eq!(config::GisTerrainViewerWindowConfigMutation::parse_op(&operation.print_op()).unwrap(), operation);
        assert_eq!(config::GisTerrainViewerWindowConfigMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
    }
}
