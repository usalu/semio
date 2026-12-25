//! 🪧️ One A3 poster with a picture, a 3D model, shapes and a group.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "poster";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🪧️poster/🗣️.dsl.semio");

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, LocalizedLabel::native("Poster: Open Garden Day", "Plakat: Tag des offenen Gartens"), PRIMARY_TEXT, "image")
}
