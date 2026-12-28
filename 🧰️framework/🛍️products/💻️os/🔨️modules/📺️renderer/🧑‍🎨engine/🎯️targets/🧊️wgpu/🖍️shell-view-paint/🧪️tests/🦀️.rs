//! 🖍️ Unit tests of shell-view-paint; the work package moves the tests of its sources here.
use super::*;

#[test]
fn native_generation_progress_reuses_the_localized_shell_banner() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️plugin-generation.json")).unwrap();
    for case in cases {
        let phase = match case["phase"].as_str().unwrap() {
            "resolving" => ShellPluginInstallPhase::Resolving,
            "loading" => ShellPluginInstallPhase::Loading,
            "cancelled" => ShellPluginInstallPhase::Cancelled,
            "failed" => ShellPluginInstallPhase::Failed(case["reason"].as_str().unwrap().into()),
            _ => panic!("unknown plugin phase"),
        };
        let progress = case["progress"].as_array().map(|counts| (
            counts[0].as_u64().unwrap() as usize,
            counts[1].as_u64().unwrap() as usize,
        ));
        let install = ShellPluginInstall::new(case["target"].as_str().unwrap().into(), phase, progress, semio_framework_async::CancelToken::root_now());
        assert_eq!(plugin_install_banner_text(&install, false), case["en"].as_str().unwrap());
        assert_eq!(plugin_install_banner_text(&install, true), case["de"].as_str().unwrap());
    }
}

#[test]
fn status_cells_share_an_edge_and_leave_the_editor_controls_clear() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/🧪️tests/🗂️catalogue/rail.json")).unwrap();
    for case in fixture["controls"]["statusLayout"].as_array().unwrap() {
        let size = |key: &str| case[key].as_f64().unwrap() as f32;
        let mut theme = Theme::light();
        theme.control_height = size("unit");
        let body = Rect::new(13.0, 27.0, size("width"), size("height"));
        let (pane, clock, marker) = window_status_layout(&theme, body, true, true);
        let boxes = [pane, clock.unwrap(), marker.unwrap()].map(|r| [r.x - body.x, r.y - body.y, r.w, r.h].map(|n| n as i64));
        assert_eq!(serde_json::json!(boxes), case["boxes"]);
        assert!(surface_fits_overlay(&theme, pane));
        assert_eq!(window_status_layout(&theme, body, false, false), (body, None, None));
    }
}
