//! 📚️ Example `ifc-box` with an unbound catalogue box.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "ifc-box";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("IFC box", "IFC-Quader")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/📦️ifc-box/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
