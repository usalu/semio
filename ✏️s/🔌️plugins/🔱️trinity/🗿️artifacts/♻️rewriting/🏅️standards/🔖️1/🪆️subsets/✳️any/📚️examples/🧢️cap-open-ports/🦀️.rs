//! 📚️ Example `cap-open-ports`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "cap-open-ports";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Cap open ports", "Offene Anschlüsse verschließen")
}
pub const ICON: &str = "shield";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🧢️cap-open-ports/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
