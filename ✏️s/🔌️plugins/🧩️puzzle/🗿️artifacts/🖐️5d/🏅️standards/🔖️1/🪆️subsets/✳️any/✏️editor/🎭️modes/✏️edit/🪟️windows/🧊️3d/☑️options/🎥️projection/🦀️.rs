//! 🔘️ one-two-three-point / curvilinear plus their parameters), delegated wholesale to the framework's
//! 🎥️ 3D-window option — the world projection picker (orthographic / axonometric / oblique /
//! shared `world3d_projection_measures` builder over this pane's own `Puzzle5dCamera3d::projection`.
use crate::editor::puzzle5d::entities::puzzle5d_action;

use crate::editor::puzzle5d::config::Puzzle5dRuntime;
use semio_plugin::world3d_projection_measures;
use semio_plugin::WindowMeasure;

/// 🧭️ The projection select plus its parameter sliders for this window instance's camera.
/// 🔗️ `world3d_projection_measures` is a framework helper still bound to `semio_framework_pack_json::Value`
/// (framework file, out of this crate's remit) while `puzzle5d_action` takes the DSL-side
/// `semio_framework_pack_json::Value`, so this closure bridges the seam through the framework's own
/// `DslValue: From<&semio_framework_pack_json::Value>` impl rather than widening `puzzle5d_action`'s signature —
/// the identical bridge `☑️options/☀️sun` already carries.
pub fn measure(runtime: &Puzzle5dRuntime, locale: semio_plugin::Locale) -> WindowMeasure {
    world3d_projection_measures("puzzle5d", &runtime.camera3d.projection, locale, |action, args| puzzle5d_action(action, args.map(|value| semio_framework_pack_json::from_dsl_value(&value))))
}
