#[allow(unused_imports)]
use crate::editor::shooting::terminology::ShootingLabels;
#[allow(unused_imports)]
use semio_ui_locale::LabelText;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::TreeWindows;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;
use crate::editor::shooting::panels::catalogue::*;
use crate::editor::shooting::unit_tests::context::{render as render_body, shooting_app};

#[semio_framework_async_macros::async_test]
async fn catalogue_lists_the_shot_presets_and_model_asset() {
    let mut app = shooting_app().await;
    let json = render_body(&mut app, SHOOTING_PLAY_BODY_CATALOGUE).await;
    assert!(json.contains("Add Shot"));
    assert!(json.contains("Add Asset"));
    assert!(json.contains("SVG Rectangle"));
    assert!(json.contains("Import 3D model"));
    assert!(json.contains("importAssetRequest"));
}
