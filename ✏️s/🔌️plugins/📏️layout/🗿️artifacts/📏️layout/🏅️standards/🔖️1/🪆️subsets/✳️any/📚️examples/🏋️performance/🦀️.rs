//! 🏋️ Twenty pages with two hundred frames, to feel how fast the editor stays.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "performance";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🏋️performance/🗣️.dsl.semio");

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, LocalizedLabel::native("Performance: Construction Log", "Leistung: Bautagebuch"), PRIMARY_TEXT, "file")
}
