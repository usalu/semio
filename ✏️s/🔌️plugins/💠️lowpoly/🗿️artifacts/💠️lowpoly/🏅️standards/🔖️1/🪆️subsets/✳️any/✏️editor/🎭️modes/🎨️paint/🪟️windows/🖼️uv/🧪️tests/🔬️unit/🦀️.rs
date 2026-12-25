extern crate semio_os_kernel as protocol;
#[path = "../../../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{app, render};

#[semio_framework_async_macros::async_test]
async fn renders_uv_canvas() {
    let mut a = app().await;
    assert!(render(&mut a, semio_s_artifact_lowpoly_lowpoly_modes::editor::lowpoly::modes::paint::windows::uv::LOWPOLY_PLAY_BODY_UV).await.contains("canvas-2d"));
}

#[test]
fn the_option_bar_offers_only_what_acts_on_texture_coordinates() {
    use semio_s_artifact_lowpoly_lowpoly_modes::editor::lowpoly::modes::paint::windows::uv;
    let config = semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig::default();
    let labels = &semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels::NATIVE_EN;
    let snapshot = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot::default();
    let shared = semio_s_artifact_lowpoly_lowpoly_modes::lowpoly_window_engagement(semio_s_artifact_lowpoly_lowpoly_view::LowpolyView { snapshot: &snapshot, config: &config }, "brush", labels);
    let engagement = uv::engagement(shared, &config, labels, &Default::default());
    let options: Vec<String> = engagement.options.iter().flatten().map(|option| option.id.clone()).collect();
    assert_eq!(options, ["select-vertex", "select-edge", "select-face", "uv-island", "uv-checker", "uv-pixel-snap", "uv-fit"].map(|id| format!("lowpoly.opt.{id}")));
    assert!(engagement.input.is_none() && engagement.status.is_some());
    let measures = serde_json::to_string(&uv::window_measures(&config, labels, 256)).expect("measures");
    for kept in ["uvChecker", "uvPixelSnap", "fitUv", "brushSize", "fillScope"] {
        assert!(measures.contains(kept), "{kept}");
    }
    for model_only in ["setSelectionMode", "toggleShowEdges", "setSunAzimuth", "gumball", "snapGrid"] {
        assert!(!measures.contains(model_only), "{model_only}");
    }
}
