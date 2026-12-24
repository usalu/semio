//! 📚️ Example `demo`.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod art_cad_demo_tests;
//#endregion 🧩️Modules

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "demo";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Demo", "Demo")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}

/// 🏠️ Example `house`: a small house with layers, a door and a window opening and its floor plan as a reference.
pub mod house {
    use semio_plugin::ExampleSource;
    use semio_ui_locale::LocalizedLabel;

    pub const ID: &str = "house";
    pub fn label() -> LocalizedLabel {
        LocalizedLabel::native("House", "Haus")
    }
    pub const ICON: &str = "home";
    pub const PRIMARY_TEXT: &str = include_str!("../🏠️house/🖼️assets/🗣️.dsl.semio");
    pub fn source() -> ExampleSource {
        ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
    }
}
