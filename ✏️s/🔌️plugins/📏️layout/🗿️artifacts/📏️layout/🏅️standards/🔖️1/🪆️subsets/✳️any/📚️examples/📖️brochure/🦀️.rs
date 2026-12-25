//! 📖️ Six pages of a designed brochure with a parent page, threaded text, a list, text wrap, groups and cards.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "brochure";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/📖️brochure/🗣️.dsl.semio");

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, LocalizedLabel::native("Brochure: Lindenhof Pavilion", "Broschüre: Lindenhof-Pavillon"), PRIMARY_TEXT, "file")
}
