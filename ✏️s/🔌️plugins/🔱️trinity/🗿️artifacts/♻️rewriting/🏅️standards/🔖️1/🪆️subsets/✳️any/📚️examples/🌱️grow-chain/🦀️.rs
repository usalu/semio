//! 📚️ Example `grow-chain`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "grow-chain";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Grow a chain", "Kette wachsen lassen")
}
pub const ICON: &str = "sprout";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🌱️grow-chain/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
