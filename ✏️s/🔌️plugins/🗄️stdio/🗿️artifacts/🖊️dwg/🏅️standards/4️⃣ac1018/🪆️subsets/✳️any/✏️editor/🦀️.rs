//! ✏️ DWG AC1018 editor — the AC1024 CAD editor under the AC1018 dialect; both standards share one logical drawing and codec.

pub use semio_s_artifact_stdio_dwg_model::standards::v_ac1018::subsets::any::schema::mutations::DwgMutation;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::{AppDefinition, Editor};

//#region 🔖️Dialect
pub const DWG_AC1018_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1018"), subset: SubsetId::ANY };
pub const DWG_AC1018_DOCUMENT_SCHEMA: &str = "stdio.dwg";
//#endregion 🔖️Dialect

#[derive(Default, Clone, Copy)]
pub struct DwgAc1018Editor;

semio_s_artifact_stdio_dwg_editor::dwg_editor!(editor: DwgAc1018Editor, dialect: DWG_AC1018_DIALECT, format_kind: "s.stdio.dwg@ac1018", controller: "s.stdio.dwg@ac1018/*#editor", owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/✏️editor/🦀️.rs", edit_rules: crate::editor::dwg_ac1018::edit_rules::EDIT_RULES);

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_dwg_ac1018_editor() -> AppDefinition {
    semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::editor_definition(Editor::builder(DWG_AC1018_DIALECT).document(["stdio", "dwgac1018"]))
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_dwg_ac1018_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::DwgAc1018Editor>(&definition, &(<super::DwgAc1018Editor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
