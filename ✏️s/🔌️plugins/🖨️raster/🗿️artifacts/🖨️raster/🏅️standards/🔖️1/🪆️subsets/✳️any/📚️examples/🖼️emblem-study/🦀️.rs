//! 🖼️ A single-layer study of the Semio emblem.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "emblem-study";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🖼️emblem-study/🗣️.dsl.semio");
pub fn source() -> ExampleSource { ExampleSource::new(ID, LocalizedLabel::native("Emblem Study", "Emblemstudie"), PRIMARY_TEXT, "file") }
