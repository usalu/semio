use semio_s_artifact_stdio_contract::apply_mutation;
use super::*;
use semio_plugin::ArtifactEditor;
use semio_s_artifact_stdio_contract::editing;

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_dwg_ac1018_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, DWG_AC1018_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<DwgAc1018Editor as ArtifactEditor>::DIALECT, DWG_AC1018_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_and_viewer_share_one_dialect() {
    semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect::<DwgAc1018Editor, crate::viewer::dwg_ac1018::DwgAc1018Viewer>().await;
}

semio_plugin::history_edit_acceptance_law!("stdio", super::DwgAc1018Editor, || semio_plugin::App { definition: super::create_dwg_ac1018_editor(), examples: Vec::new() }, "../../../../../../4️⃣ac1018/🪆️subsets/✳️any");

#[semio_framework_async_macros::async_test]
async fn details_edits_resolve_to_the_kind_of_the_addressed_block() {
    
    let base = semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::demo_dwg_snapshot();
    let title = editing::SnapshotEditEvent::SetValue { path: "/summary/title".into(), value: semio_framework_value::DslValue::String("renamed".into()) };
    let emit = <DwgAc1018Editor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&title, &base).expect("a summary edit resolves");
    let [mutation @ DwgMutation::SetSummary(_)] = emit.artifact_mutations.as_slice() else { panic!("a summary edit raises the summary kind") };
    let mut state = base.clone();
    apply_mutation(&mut state, mutation);
    assert_eq!(state.summary.title, "renamed");
    let codepage = editing::SnapshotEditEvent::SetValue { path: "/codepage".into(), value: semio_framework_value::DslValue::uint(u64::from(base.codepage) + 1) };
    let emit = <DwgAc1018Editor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&codepage, &base).expect("a preamble edit resolves");
    let [mutation @ DwgMutation::SetVersionInfo(_)] = emit.artifact_mutations.as_slice() else { panic!("a preamble edit raises the version-info kind") };
    apply_mutation(&mut state, mutation);
    assert_eq!(state.codepage, base.codepage + 1);
    let stamp = editing::SnapshotEditEvent::SetValue { path: "/schema".into(), value: semio_framework_value::DslValue::String("other".into()) };
    assert_eq!(<DwgAc1018Editor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&stamp, &base).err().expect("the schema stamp has no kind").code.0, "stdio.snapshot-edit.unsupported-path");
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<DwgAc1018Editor>>(create_dwg_ac1018_editor).await;
}

#[test]
fn dwg_window_scope_ac1018_uses_the_same_canvas_targets() {
    let rows = semio_framework_pack_json::parse(include_str!("../../../../../../🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/scope.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        for (id, kind) in [("left", "dwg-canvas"), ("right", "dwg-canvas"), ("side", "dwg-layers")] {
            view.window_instances.push(semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() });
        }
        view.window_id = row.get("window").and_then(|v| v.as_str()).map(str::to_string);
        view.focused_window_id = row.get("focused").and_then(|v| v.as_str()).map(str::to_string);
        let command = editing::SnapshotEditingCommand::Native(semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::commands::DwgEditorCommand { action: "canvasPointerDown".into(), payload: "{}".into() });
        let expected = row.get("canvas").and_then(|v| v.as_str()).map(|id| (id, "dwg-canvas"));
        assert_eq!(<DwgAc1018Editor as ArtifactEditor>::retained_window_transient_target(&command, Some(&view)).unwrap(), expected);
        assert_eq!(<DwgAc1018Editor as ArtifactEditor>::render_window_transient_target("dwg-layers", &view), expected);
    }
    let manifest = create_dwg_ac1018_editor();
    assert!(manifest.interactions.iter().any(|interaction| interaction.id == "dwg-object"));
    assert!(manifest.interactions.iter().any(|interaction| interaction.id == "dwg-space"));
}
