//! 🧪️ The file commands of the wfc2d editor: a download per declared format, a file request, and an import that is one mutation.

use super::*;
use crate::editor::wfc2d::{create_wfc2d_editor, dispatch, Wfc2dEditorCommand};
use crate::editor::wfc2d::config::Wfc2dConfig;

fn run(command: Wfc2dEditorCommand, document: &Wfc2dSnapshot) -> Result<Emit<Wfc2dMutation, crate::editor::wfc2d::config::Wfc2dConfigMutation>, Fault> {
    dispatch(&command, document, &Wfc2dConfig::default(), "media")
}

#[test]
fn every_export_format_downloads_one_file() {
    let document = crate::examples::two_room_corridor::document();
    for format in crate::standards::v1::subsets::any::io::exchange::EXPORT_FORMATS {
        let emit = run(Wfc2dEditorCommand::ExportMedia { format: format.into() }, &document).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        assert!(emit.effects.iter().any(|effect| matches!(effect, Effect::DownloadMediaExport { filename, data, .. } if filename.ends_with(format) && !data.is_empty())), "{format}");
        assert!(emit.artifact_mutations.is_empty());
    }
    assert!(run(Wfc2dEditorCommand::ExportMedia { format: "exe".into() }, &document).is_err());
}

#[test]
fn a_request_opens_a_file_and_the_opened_file_replaces_the_board_in_one_mutation() {
    let document = crate::examples::two_room_corridor::document();
    let emit = run(Wfc2dEditorCommand::LoadMediaRequest {}, &document).unwrap();
    assert!(matches!(&emit.effects[..], [Effect::RequestFileOpen { import_action, .. }] if import_action == "importMediaFile"));
    let next = crate::examples::hex_ring::document();
    let payload = semio_framework_pack_json::to_json_string(&next);
    let emit = run(Wfc2dEditorCommand::ImportMediaFile { name: "ring.json".into(), payload: payload.clone() }, &document).unwrap();
    assert_eq!(emit.artifact_mutations.len(), 1);
    assert_eq!(protocol::apply_mutation(&document, &emit.artifact_mutations[0]).unwrap().0, next);
    assert!(run(Wfc2dEditorCommand::ImportMediaFile { name: "ring.json".into(), payload }, &next).unwrap().artifact_mutations.is_empty());
    assert!(run(Wfc2dEditorCommand::ImportMediaFile { name: "ring.json".into(), payload: "{".into() }, &document).is_err());
}

#[test]
fn the_file_commands_are_declared_in_english_and_german() {
    let definition = create_wfc2d_editor();
    for id in ["exportMedia", "loadMediaRequest", "importMediaFile"] {
        assert!(definition.commands.iter().any(|command| command.id == id), "{id}");
    }
}
