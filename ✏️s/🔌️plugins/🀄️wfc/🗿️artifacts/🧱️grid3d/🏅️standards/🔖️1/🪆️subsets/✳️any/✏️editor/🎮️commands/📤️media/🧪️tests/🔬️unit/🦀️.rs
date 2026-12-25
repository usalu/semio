//! 📤️ The file verbs: what the editor hands the shell, and the one edit an opened file becomes.

use super::*;
use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::io::exchange::export_file;

type Config = semio_plugin::NoConfigMutation;

fn document() -> Grid3dSnapshot {
    crate::examples::blocks::snapshot()
}

#[test]
fn export_downloads_the_problem_and_never_edits() {
    let emit = export::<Config>(&document(), &BTreeMap::new(), "json", None).expect("json exports");
    assert!(emit.artifact_mutations.is_empty());
    let [Effect::DownloadMediaExport { filename, mime_type, encoding, .. }] = emit.effects.as_slice() else { panic!("one download, no notice") };
    assert_eq!((filename.as_str(), mime_type.as_str(), encoding), ("grid3d.json", "application/json", &None));
}

#[test]
fn a_refused_export_names_its_reason() {
    let fault = export::<Config>(&document(), &BTreeMap::new(), "step", None).err().expect("step is no grid3d format");
    assert_eq!(fault.code.0, "wfc.grid3d.export.format");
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
    assert_eq!(import::<Config>(&next, "mesh.obj", "v 0 0 0").err().expect("a mesh is no problem").code.0, "wfc.grid3d.import.extension");
    assert_eq!(import::<Config>(&next, "bad.json", "{").err().expect("broken json").code.0, "wfc.grid3d.import.json");
}

/// 🌐️ What a format drops is told in the person's language alone; a caller without a person gets it as data with both texts.
#[test]
fn a_loss_notice_speaks_only_the_persons_language() {
    let shown = BTreeMap::from([("0:0:0".to_owned(), document().tiles[0].id.clone())]);
    let file = export_file(&document(), &shown, "png").expect("png exports");
    assert!(!file.losses.is_empty(), "a picture drops the geometry");
    let notices = |locale: Option<semio_ui_locale::Locale>| {
        let emit = export::<Config>(&document(), &shown, "png", locale).expect("png exports");
        emit.effects.iter().filter_map(|effect| match effect { Effect::Notify { message } => Some(message.clone()), _ => None }).collect::<Vec<_>>()
    };
    for locale in semio_ui_locale::Locale::ALL {
        assert_eq!(notices(Some(locale)), vec![file.losses.iter().map(|loss| loss.message(locale.as_str())).collect::<Vec<_>>().join(" ")]);
    }
    assert_ne!(notices(Some(semio_ui_locale::Locale::En)), notices(Some(semio_ui_locale::Locale::De)));
    let data: serde_json::Value = serde_json::from_str(&notices(None)[0]).expect("without a person the notice is data");
    for (at, loss) in file.losses.iter().enumerate() {
        let entry = &data[at.to_string()];
        assert!(entry["code"].as_str().is_some_and(|code| code.starts_with("wfc.grid3d.export.")), "{data}");
        assert_eq!((entry["text"]["en"].as_str(), entry["text"]["de"].as_str()), (Some(loss.message("en").as_str()), Some(loss.message("de").as_str())), "{data}");
    }
}
