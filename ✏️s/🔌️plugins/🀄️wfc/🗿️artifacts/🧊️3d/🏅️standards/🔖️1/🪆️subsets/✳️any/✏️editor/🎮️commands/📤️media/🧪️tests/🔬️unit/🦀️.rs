//! 📤️ The file verbs: what the editor hands the shell, and the one edit an opened file becomes.

use super::*;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::io::exchange::export_file;

type Config = crate::editor::wfc3d::config::Wfc3dConfigMutation;

fn document() -> Wfc3dSnapshot {
    crate::examples::two_room_corridor::snapshot()
}

#[test]
fn export_downloads_the_problem_and_never_edits() {
    let emit = export::<Config>(&document(), &BTreeMap::new(), "json").expect("json exports");
    assert!(emit.artifact_mutations.is_empty());
    let [Effect::DownloadMediaExport { filename, mime_type, encoding, .. }] = emit.effects.as_slice() else { panic!("one download, no notice") };
    assert_eq!((filename.as_str(), mime_type.as_str(), encoding), ("wfc3d.json", "application/json", &None));
}

#[test]
fn a_refused_export_names_its_reason() {
    let fault = export::<Config>(&document(), &BTreeMap::new(), "step").expect_err("step is no wfc3d format");
    assert_eq!(fault.code.0, "wfc3d.media.format");
}

#[test]
fn the_file_request_answers_with_the_import_command() {
    let emit = request::<Config>();
    let [Effect::RequestFileOpen { accept, import_action, .. }] = emit.effects.as_slice() else { panic!("one file request") };
    assert_eq!((accept.as_str(), import_action.as_str()), (".json,.txt", "importMediaFile"));
}

#[test]
fn an_opened_file_is_one_edit_and_an_identical_one_is_none() {
    let next = document();
    let file = export_file(&next, &BTreeMap::new(), "json").expect("json exports");
    let payload = String::from_utf8(file.bytes).expect("utf-8");
    assert!(import::<Config>(&next, &file.name, &payload).expect("identical file").artifact_mutations.is_empty());
    let mut other = next.clone();
    other.seed += 1;
    assert_eq!(import::<Config>(&other, &file.name, &payload).expect("changed file").artifact_mutations.len(), 1);
    assert_eq!(import::<Config>(&next, "mesh.obj", "v 0 0 0").expect_err("a mesh is no problem").code.0, "wfc3d.media.format");
    assert_eq!(import::<Config>(&next, "bad.json", "{").expect_err("broken json").code.0, "wfc3d.media.unreadable");
}
