//! 📚️ Example `demo` — compliant geotechnical package with a 6 m excavation and seismic coefficients at the retaining wall (default subject).

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "demo";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Compliant project with excavation and earthquake", "Konformes Projekt mit Baugrube und Erdbeben")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🎬️demo/🗣️.dsl.semio");
pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
