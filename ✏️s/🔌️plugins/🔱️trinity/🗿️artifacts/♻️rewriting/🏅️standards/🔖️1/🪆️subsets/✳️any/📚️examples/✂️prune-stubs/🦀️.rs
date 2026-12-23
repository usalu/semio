//! 📚️ Example `prune-stubs`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "prune-stubs";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Prune stubs", "Stummel entfernen")
}
pub const ICON: &str = "scissors";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/✂️prune-stubs/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
