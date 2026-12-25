//! 📚️ Example `demo`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "demo";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Workshop registration", "Workshop-Anmeldung")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🎬️demo/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
/// 🌐️ The German counterpart; `@de` declares the language the shell matches against the interface language.
pub const ID_DE: &str = "demo@de";
pub const PRIMARY_TEXT_DE: &str = include_str!("../../🖼️assets/🎬️demo-de/🗣️.dsl.semio");
pub fn source_de() -> ExampleSource {
    ExampleSource::new(ID_DE, label(), PRIMARY_TEXT_DE, ICON)
}
