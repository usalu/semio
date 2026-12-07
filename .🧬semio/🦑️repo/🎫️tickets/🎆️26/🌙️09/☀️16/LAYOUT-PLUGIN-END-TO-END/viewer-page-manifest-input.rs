pub fn create_layout_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(LAYOUT_DIALECT)
        .document(["semio", "layout"])
        .icon_id("layout")
        .mode_def(view::definition())
        .default_mode_id(view::LAYOUT_VIEW_MODE_VIEW)
        .window_kind_def(preview::definition())
        .default_layout(view::layout())
        .action_with(semio_plugin::ActionDefinition::bounded_catalog(
            VIEW_PAGE_TOOL,
            semio_ui_locale::LocalizedLabel::native("Set Active Page", "Aktive Seite festlegen"),
            semio_plugin::ActionKind::View,
        ).with_args(vec![semio_plugin::ActionArgDef::text("value", semio_ui_locale::LocalizedLabel::native("Page", "Seite")).required()]).in_palette(false))
        .action_audience(VIEW_PAGE_TOOL, semio_plugin::CapabilityAudience::Chrome)
        .action_interactive_job(VIEW_PAGE_TOOL, semio_plugin::InteractiveJobClassification::Migrated)
        .build_definition()
}
