//! 📨️ Review and export submissions independently of the form authoring layout.
use semio_plugin::{create_default_layout, Axis};
use semio_plugin::create_named_layout;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::NamedLayout;
pub use semio_s_artifact_forms_forms_diff::editor::forms::modes::responses::results;
pub const MODE: &str = "responses";
pub const LAYOUT: &str = "forms-responses";

pub fn definition() -> ModeDefinition {
    ModeDefinition { id: MODE.into(), label: LocalizedLabel::native("Responses", "Antworten"), icon_id: "list-checks".into(), tools: Vec::new(), layout_id: Some(LAYOUT.into()), commands: Vec::new() }
}

pub fn layout() -> NamedLayout {
    create_named_layout(LAYOUT, LocalizedLabel::native("Responses", "Antworten"), create_default_layout(&[results::WINDOW.into()], Axis::Horizontal, None, None), "builtin", Some("list-checks".into()), None)
}

