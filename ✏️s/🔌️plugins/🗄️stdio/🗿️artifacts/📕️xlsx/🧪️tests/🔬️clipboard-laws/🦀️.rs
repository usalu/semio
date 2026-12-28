//! 🧪️ The xlsx clipboard laws, as an integration target over the base editor's public API.

extern crate semio_os_kernel as protocol;

#[path = "../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs"]
mod clipboard_tests;

#[test]
fn xlsx_editor_descriptors_classify_array_creation_in_every_profile() {
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor;
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;

    for definition in [create_xlsx_editor(), create_xlsx_strict_editor(), create_xlsx_transitional_editor()] {
        let window = definition.window_kinds.iter().find(|window| window.id == "framework.window.table").unwrap();
        assert!(window.actions.iter().all(|action| action.id != "create-array-formula"));
        let command = definition.commands.iter().find(|command| command.id == "create-array-formula").unwrap();
        assert_eq!(command.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated);
        assert_eq!(command.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), ["sheetName", "range", "value", "locale"]);
        assert!(!command.in_palette);
    }
}
