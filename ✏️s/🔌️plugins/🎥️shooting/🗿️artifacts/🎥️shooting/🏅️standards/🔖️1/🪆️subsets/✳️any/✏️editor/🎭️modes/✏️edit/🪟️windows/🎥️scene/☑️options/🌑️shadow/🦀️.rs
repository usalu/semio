//! 🌑️ Scene-window option — the shadow-enabled toggle.
//! Its command handler lives in `🎮️commands/☀️scene::set_shadow_enabled`.

use crate::editor::shooting::terminology::ShootingLabels;
use crate::ShootingSnapshot;
use semio_plugin::WindowMeasure;

//#region 🔖️Measure
pub fn measure(snapshot: &ShootingSnapshot, labels: &ShootingLabels) -> WindowMeasure {
    WindowMeasure::Toggle {
        id: "shooting.measure.shadow".into(),
        icon_id: "sun".into(),
        label: Some(labels.measure_shadow.into()),
        pressed: snapshot.scene.shadow.enabled,
        text: None,
        on_change: crate::editor::shooting::ui_helpers_and_io::shooting_window_action("setShadowEnabled", None),
    }
}
//#endregion 🔖️Measure

//#region 🧪️Tests

//#endregion 🧪️Tests

/// 🎚️ The shadow opacity slider.
pub fn opacity(snapshot: &ShootingSnapshot, labels: &ShootingLabels) -> WindowMeasure {
    WindowMeasure::Slider {
        id: "shooting.measure.shadow-opacity".into(),
        label: Some(labels.measure_shadow_opacity.into()),
        value: snapshot.scene.shadow.opacity,
        min: 0.0,
        max: 1.0,
        step: Some(0.05),
        ready: None,
        loading: None,
        waiting: None,
        disabled: None,
        on_change: crate::editor::shooting::ui_helpers_and_io::shooting_window_action("setShadowOpacity", None),
    }
}

/// 🎚️ The shadow softness slider.
pub fn softness(snapshot: &ShootingSnapshot, labels: &ShootingLabels) -> WindowMeasure {
    WindowMeasure::Slider {
        id: "shooting.measure.shadow-softness".into(),
        label: Some(labels.measure_shadow_softness.into()),
        value: snapshot.scene.shadow.softness,
        min: 0.0,
        max: 1.0,
        step: Some(0.05),
        ready: None,
        loading: None,
        waiting: None,
        disabled: None,
        on_change: crate::editor::shooting::ui_helpers_and_io::shooting_window_action("setShadowSoftness", None),
    }
}
