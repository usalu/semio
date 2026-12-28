//! ✏️ Raster play app — the `edit` mode: the default two-window layout (composite + navigator).

use crate::modes::edit::windows::{composite, navigator};
use semio_plugin::{create_default_layout, Axis};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::ToolRef;
use semio_plugin::WindowLayout;

pub const RASTER_PLAY_MODE_EDIT: &str = "edit";
pub const RASTER_TOOLS: [&str; 23] = ["selectLayers", "transformMove", "transformFree", "transformCrop", "selectMarquee", "selectEllipse", "selectLasso", "selectWand", "paintBrush", "paintPencil", "paintEraser", "paintMagicEraser", "paintBucket", "paintGradient", "retouchClone", "retouchHeal", "retouchSmudge", "retouchDodge", "retouchBurn", "sampleColor", "addText", "addShape", "zoomCanvas"];

/// 🧰️ `(id, [English, German] name, icon, key)` of every tool in [`RASTER_TOOLS`], in the same order.
pub const RASTER_TOOL_DEFINITIONS: &[(&str, [&str; 2], &str, &str)] = &[
    ("selectLayers", ["Select Layers", "Ebenen auswählen"], "mouse-pointer-2", "v"),
    ("transformMove", ["Move", "Verschieben"], "move", "q"),
    ("transformFree", ["Free Transform", "Frei transformieren"], "scaling", "shift+t"),
    ("transformCrop", ["Crop", "Zuschneiden"], "frame", "c"),
    ("selectMarquee", ["Marquee Select", "Rahmenauswahl"], "square-dashed", "m"),
    ("selectEllipse", ["Ellipse Select", "Ellipsenauswahl"], "circle", "o"),
    ("selectLasso", ["Lasso Select", "Lassoauswahl"], "lasso", "l"),
    ("selectWand", ["Wand Select", "Zauberstabauswahl"], "magnet", "w"),
    ("paintBrush", ["Brush", "Pinsel"], "paintbrush", "b"),
    ("paintPencil", ["Pencil", "Bleistift"], "pencil", "p"),
    ("paintEraser", ["Eraser", "Radiergummi"], "eraser", "e"),
    ("paintMagicEraser", ["Magic Eraser", "Magischer Radierer"], "eraser", "shift+e"),
    ("paintBucket", ["Bucket", "Farbeimer"], "paint-bucket", "g"),
    ("paintGradient", ["Gradient", "Verlauf"], "combine", "shift+g"),
    ("retouchClone", ["Clone Stamp", "Kopierstempel"], "copy", "s"),
    ("retouchHeal", ["Healing Brush", "Reparaturpinsel"], "wand-sparkles", "j"),
    ("retouchSmudge", ["Smudge", "Verwischen"], "hand", "r"),
    ("retouchDodge", ["Dodge", "Abwedeln"], "sun", "k"),
    ("retouchBurn", ["Burn", "Nachbelichten"], "moon", "shift+k"),
    ("sampleColor", ["Sample Color", "Farbe aufnehmen"], "pipette", "i"),
    ("addText", ["Text", "Text"], "type", "t"),
    ("addShape", ["Shape", "Form"], "shapes", "u"),
    ("zoomCanvas", ["Zoom", "Zoom"], "zoom-in", "z"),
];

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::raster::create_raster_app`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: RASTER_PLAY_MODE_EDIT.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: RASTER_TOOLS.iter().map(|id| ToolRef::from(*id)).collect(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The app's default window layout — this mode is the app's `default_mode_id`, so its layout IS the
/// app-level `default_layout`.
pub fn layout() -> WindowLayout {
    create_default_layout(&[composite::RASTER_PLAY_WINDOW_COMPOSITE.into(), navigator::RASTER_PLAY_WINDOW_NAVIGATOR.into()], Axis::Horizontal, Some(&[0.72, 0.28]), Some(&["Composite".into(), "Navigator".into()]))
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[path = "🛠️tools/🦀️.rs"]
pub mod tools;
//#endregion 🧪️Tests

//#region 🪢️TaxonomyMounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/☑️options/🔍️zoom/🦀️.rs"]
    pub mod zoom;
    #[path = "🪟️windows/🖼️composite/🦀️.rs"]
    pub mod composite;
    #[path = "🪟️windows/🧭️navigator/🦀️.rs"]
    pub mod navigator;
}
//#endregion 🪢️TaxonomyMounts
