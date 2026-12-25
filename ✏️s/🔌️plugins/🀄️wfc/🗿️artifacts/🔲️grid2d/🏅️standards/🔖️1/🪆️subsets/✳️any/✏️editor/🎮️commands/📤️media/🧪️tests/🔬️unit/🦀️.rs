//! 🧪️ The file commands of the grid2d editor: a download per declared format, a file request, and an import that is one mutation.

use super::*;
use crate::editor::grid2d::{create_grid2d_editor, Grid2dEditorCommand};
use semio_plugin::ArtifactEditor;

type Out = Emit<Grid2dMutation, semio_plugin::NoConfigMutation>;

#[test]
fn every_export_format_downloads_one_file() {
    let document = crate::examples::grid2d::pipes::document();
    for format in crate::standards::v1::subsets::any::io::exchange::EXPORT_FORMATS {
        let emit: Out = export(&document, &BTreeMap::new(), format, None).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        assert!(emit.effects.iter().any(|effect| matches!(effect, Effect::DownloadMediaExport { filename, data, .. } if filename.ends_with(format) && !data.is_empty())), "{format}");
        assert!(emit.artifact_mutations.is_empty());
    }
    assert!(export::<semio_plugin::NoConfigMutation>(&document, &BTreeMap::new(), "exe", None).is_err());
}

#[test]
fn a_request_opens_a_file_and_the_opened_file_replaces_the_grid_in_one_mutation() {
    let document = crate::examples::grid2d::pipes::document();
    let emit: Out = request();
    assert!(matches!(&emit.effects[..], [Effect::RequestFileOpen { import_action, .. }] if import_action == "importMediaFile"));
    let mut next = document.clone();
    next.seed += 1;
    let payload = semio_framework_pack_json::to_json_string(&next);
    let emit: Out = import(&document, "grid.json", &payload).unwrap();
    assert_eq!(emit.artifact_mutations.len(), 1);
    assert_eq!(protocol::apply_mutation(&document, &emit.artifact_mutations[0]).unwrap().0, next);
    let unchanged: Out = import(&next, "grid.json", &payload).unwrap();
    assert!(unchanged.artifact_mutations.is_empty());
    assert!(import::<semio_plugin::NoConfigMutation>(&document, "grid.json", "{").is_err());
}

#[test]
fn the_file_commands_are_declared_and_decode_from_their_actions() {
    let definition = create_grid2d_editor();
    for id in ["exportMedia", "loadMediaRequest", "importMediaFile"] {
        assert!(definition.commands.iter().any(|command| command.id == id), "{id}");
        <crate::editor::grid2d::Grid2dEditor as ArtifactEditor>::command_from_action(id, &mut None, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
    }
    assert!(matches!(<crate::editor::grid2d::Grid2dEditor as ArtifactEditor>::command_from_action("loadMediaRequest", &mut None, &mut None), Ok(Grid2dEditorCommand::LoadMediaRequest)));
}

/// 🌐️ What a format drops is told in the person's language alone; a caller without a person gets it as data with both texts.
#[test]
fn a_loss_notice_speaks_only_the_persons_language() {
    use crate::standards::v1::subsets::any::io::exchange::{export_file, EXPORT_FORMATS};
    let document = crate::examples::grid2d::pipes::document();
    let mut lossy = 0;
    for format in EXPORT_FORMATS {
        let file = export_file(&document, &BTreeMap::new(), format).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        if file.notices.is_empty() {
            continue;
        }
        lossy += 1;
        let notices = |locale: Option<semio_ui_locale::Locale>| {
            let emit = export::<semio_plugin::NoConfigMutation>(&document, &BTreeMap::new(), format, locale).unwrap_or_else(|error| panic!("{format}: {error:?}"));
            emit.effects.iter().filter_map(|effect| match effect { Effect::Notify { message } => Some(message.clone()), _ => None }).collect::<Vec<_>>()
        };
        for locale in semio_ui_locale::Locale::ALL {
            assert_eq!(notices(Some(locale)), vec![file.notices.iter().filter_map(|notice| notice.text.in_locale(locale.as_str())).collect::<Vec<_>>().join(" ")], "{format}");
        }
        let data: serde_json::Value = serde_json::from_str(&notices(None)[0]).expect("without a person the notice is data");
        for (at, notice) in file.notices.iter().enumerate() {
            let entry = &data[at.to_string()];
            assert_eq!(entry["code"].as_str(), Some(notice.code.0.as_str()), "{format}");
            assert_eq!((entry["text"]["en"].as_str(), entry["text"]["de"].as_str()), (Some(notice.text.en.as_str()), Some(notice.text.de.as_str())), "{format}");
        }
    }
    assert!(lossy > 0, "some format drops something");
}
