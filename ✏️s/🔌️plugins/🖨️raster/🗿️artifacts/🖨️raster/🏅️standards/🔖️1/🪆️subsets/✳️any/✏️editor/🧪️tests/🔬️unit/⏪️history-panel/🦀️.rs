//! ⏪️ The raster editor shows the framework's history panel, and every command that writes history names itself in English and German.

use semio_s_artifact_raster_raster_editor::create_raster_app;
use semio_ui_locale::{Locale, Terminology};

#[test]
fn the_app_carries_the_framework_history_panel_and_labelled_commands() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).expect("fixture");
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_owned();
    let app = create_raster_app();
    let tabs: Vec<_> = app.panel_tabs.iter().filter(|tab| tab.body_key.as_deref() == fixture["bodyKey"].as_str()).collect();
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs[0].label.resolve(Terminology::Native, Locale::En), text(&fixture["label"]["en"]));
    assert_eq!(tabs[0].label.resolve(Terminology::Native, Locale::De), text(&fixture["label"]["de"]));
    for (id, label) in fixture["commands"].as_object().expect("commands") {
        let command = app.commands.iter().chain(app.modes.iter().flat_map(|mode| &mode.commands)).find(|command| &command.id == id).unwrap_or_else(|| panic!("{id} is not declared"));
        assert_eq!(command.label.resolve(Terminology::Native, Locale::En), text(&label["en"]), "{id}");
        assert_eq!(command.label.resolve(Terminology::Native, Locale::De), text(&label["de"]), "{id}");
    }
}
