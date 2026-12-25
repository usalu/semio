//! 📚️ Example `column`: a form with a question of the building component extension.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "column";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Column (needs the building component extension)", "Stütze (benötigt die Bauteil-Erweiterung)")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🏛️column/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
