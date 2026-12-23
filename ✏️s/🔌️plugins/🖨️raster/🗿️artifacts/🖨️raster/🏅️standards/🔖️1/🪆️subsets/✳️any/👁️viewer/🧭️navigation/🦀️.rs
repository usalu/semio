//! 🧭️ Per-window read-only Raster navigation.

use semio_s_artifact_raster_raster_host_navigation::{RasterCompositeWindowConfig, RasterCompositeWindowConfigMutation, RasterCompositeWindowConfigSet};
use crate::modes::view::windows::{composite, navigator};

semio_s_artifact_raster_raster_host_navigation::raster_navigation_owner!(ImageWindowConfigOwner, composite::RASTER_VIEW_WINDOW_COMPOSITE);
semio_s_artifact_raster_raster_host_navigation::raster_navigation_owner!(NavigatorWindowConfigOwner, navigator::RASTER_VIEW_WINDOW_NAVIGATOR);

/// 🪟️ Registers a separate retained owner for each Viewer window kind.
pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<ImageWindowConfigOwner>()?;
    registry.register::<NavigatorWindowConfigOwner>()
}

/// 🎯️ Addresses an update to an exact live navigation window.
pub fn addressed(view: &semio_plugin::ViewModel, patch: RasterCompositeWindowConfigSet) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("raster-view-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("raster-view-window-stale"))?;
    let mutation = RasterCompositeWindowConfigMutation::Set(patch);
    match kind {
        composite::RASTER_VIEW_WINDOW_COMPOSITE => Ok(semio_plugin::WindowConfigMutation::of::<ImageWindowConfigOwner>(id, mutation)),
        navigator::RASTER_VIEW_WINDOW_NAVIGATOR => Ok(semio_plugin::WindowConfigMutation::of::<NavigatorWindowConfigOwner>(id, mutation)),
        _ => Err(semio_plugin::Fault::from("raster-view-window-kind-required")),
    }
}

/// 📸️ Reads only the addressed window configuration.
pub fn current<'a, C>(view: &'a semio_plugin::ConfigView<'_, C>) -> Option<&'a RasterCompositeWindowConfig> {
    view.window::<ImageWindowConfigOwner>().or_else(|| view.window::<NavigatorWindowConfigOwner>())
}

/// 🔗️ Finds the focused Image or a stable remaining Image for a Navigator.
pub fn linked_image(view: &semio_plugin::ViewModel) -> Option<&str> {
    let candidates = view.window_instances.iter().filter(|window| window.window_kind_id == composite::RASTER_VIEW_WINDOW_COMPOSITE);
    if let Some(focused) = view.focused_window_id.as_deref() {
        if candidates.clone().any(|window| window.id == focused) { return Some(focused); }
    }
    candidates.clone().find(|window| window.id == composite::RASTER_VIEW_WINDOW_COMPOSITE).or_else(|| candidates.min_by(|a, b| a.id.cmp(&b.id))).map(|window| window.id.as_str())
}

/// 🎞️ Builds the read-only Paint2d scene for an addressed window; the publication fills its assets lane.
pub fn scene(document: &semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot, window: Option<&RasterCompositeWindowConfig>, linked: Option<&semio_plugin::WindowConfigSnapshot>, navigator: bool, active_utility: &str) -> semio_plugin::Paint2dScene {
    let mut scene = semio_s_artifact_raster_raster_io::raster_readonly_spine(document, if navigator { "navigator" } else { "viewer" });
    scene.active_utility = active_utility.into();
    if navigator {
        scene.camera_json = window.filter(|window| window.camera_initialized).map(|window| semio_framework_pack_json::to_json_string(&window.viewport)).unwrap_or_default();
        if let Some((snapshot, image)) = linked.and_then(|snapshot| snapshot.get::<ImageWindowConfigOwner>().map(|config| (snapshot, config))) {
            scene.composite_window_id = Some(snapshot.window_id().into());
            scene.composite_camera_json = Some(semio_framework_pack_json::to_json_string(&image.viewport));
            scene.composite_viewport_json = (image.viewport_width > 0.0 && image.viewport_height > 0.0).then(|| semio_framework_pack_json::to_json_string(&semio_s_artifact_raster_raster_model::RasterViewportSize { width: image.viewport_width, height: image.viewport_height }));
        }
    } else if let Some(window) = window {
        scene.camera_json = semio_framework_pack_json::to_json_string(&window.viewport);
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_tracks_focused_and_remaining_images() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_instances = [("left", composite::RASTER_VIEW_WINDOW_COMPOSITE), ("right", composite::RASTER_VIEW_WINDOW_COMPOSITE), ("nav", navigator::RASTER_VIEW_WINDOW_NAVIGATOR)].into_iter().map(|(id, kind)| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }).collect();
        view.focused_window_id = Some("right".into());
        assert_eq!(linked_image(&view), Some("right"));
        view.window_instances.retain(|window| window.id != "right");
        assert_eq!(linked_image(&view), Some("left"));
        view.window_instances.retain(|window| window.id != "left");
        assert_eq!(linked_image(&view), None);
    }
    #[test]
    fn camera_updates_are_isolated_and_match_json_fixture() {
        use semio_plugin::WindowConfigApplyMutation;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
        let mut image = RasterCompositeWindowConfig::default();
        let other = RasterCompositeWindowConfig::default();
        let initial: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&image)).unwrap();
        assert_eq!(initial, fixture["initial"]);
        let patch = semio_framework_pack_json::from_json_str(&fixture["patch"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mutation = RasterCompositeWindowConfigMutation::Set(patch);
        assert!(mutation.admissible());
        let inverse = mutation.exchange(&mut image).unwrap();
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&image)).unwrap();
        assert_eq!(actual, fixture["result"]);
        assert_eq!(other, RasterCompositeWindowConfig::default());
        inverse.exchange(&mut image).unwrap();
        assert_eq!(image, other);
    }

    #[test]
    fn image_scene_uses_only_camera_and_read_only_mode() {
        let document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document();
        let mut window = RasterCompositeWindowConfig::default();
        window.viewport.x = 8.0;
        window.viewport.zoom = 2.0;
        let scene = scene(&document, Some(&window), None, false, "panCanvas");
        assert_eq!(scene.view_mode, "viewer");
        assert_eq!(scene.selection_json, "[]");
        assert!(scene.pixel_selection_json.is_none());
        let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
        assert_eq!(camera["x"].as_f64(), Some(8.0));
        assert_eq!(camera["zoom"].as_f64(), Some(2.0));
    }

}

#[path = "jobs.rs"]
pub mod jobs;
