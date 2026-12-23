//! 🧪️ The file commands of the grid2d editor: a download per declared format, a file request, and an import that is one mutation.

use super::*;
use crate::editor::grid2d::{create_grid2d_editor, Grid2dEditorCommand};
use semio_plugin::ArtifactEditor;

type Out = Emit<Grid2dMutation, semio_plugin::NoConfigMutation>;

#[test]
fn every_export_format_downloads_one_file() {
    let document = crate::examples::grid2d::pipes::document();
    for format in crate::standards::v1::subsets::any::io::exchange::EXPORT_FORMATS {
        let emit: Out = export(&document, &BTreeMap::new(), format).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        assert!(emit.effects.iter().any(|effect| matches!(effect, Effect::DownloadMediaExport { filename, data, .. } if filename.ends_with(format) && !data.is_empty())), "{format}");
        assert!(emit.artifact_mutations.is_empty());
    }
    assert!(export::<semio_plugin::NoConfigMutation>(&document, &BTreeMap::new(), "exe").is_err());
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
