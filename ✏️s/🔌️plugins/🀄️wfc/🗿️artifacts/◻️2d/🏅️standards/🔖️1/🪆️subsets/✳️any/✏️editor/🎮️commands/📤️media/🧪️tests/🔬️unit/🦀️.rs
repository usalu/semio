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

/// 🌐️ What a format drops is told in the person's language alone; a caller without a person gets it as data with both texts.
#[test]
fn a_loss_notice_speaks_only_the_persons_language() {
    use crate::standards::v1::subsets::any::io::exchange::{export_file, EXPORT_FORMATS};
    let document = crate::examples::two_room_corridor::document();
    let mut lossy = 0;
    for format in EXPORT_FORMATS {
        let file = export_file(&document, &BTreeMap::new(), format).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        if file.notices.is_empty() {
            continue;
        }
        lossy += 1;
        let notices = |locale: Option<semio_ui_locale::Locale>| {
            let emit = export::<crate::editor::wfc2d::config::Wfc2dConfigMutation>(&document, &BTreeMap::new(), format, locale).unwrap_or_else(|error| panic!("{format}: {error:?}"));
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

/// 🚫️ A refused file is its reason's code with its places, and the editor publishes a notice for every such code.
#[test]
fn a_refused_file_is_a_fault_the_editor_words() {
    use crate::standards::v1::subsets::any::io::exchange::REFUSALS;
    let document = crate::examples::two_room_corridor::document();
    let fault = run(Wfc2dEditorCommand::ImportMediaFile { name: "board.svg".into(), payload: "<svg/>".into() }, &document).err().expect("a picture is refused");
    assert_eq!(fault.code.0, "wfc2d.import.extension");
    assert_eq!(fault.params.as_ref().and_then(|params| params.get("file")), Some("board.svg"));
    let data: serde_json::Value = serde_json::from_str(&fault.message).expect("the message is data");
    assert!(data["0"]["text"]["en"] != data["0"]["text"]["de"]);
    let notices = <crate::editor::wfc2d::Wfc2dEditor as semio_plugin::ArtifactEditor>::fault_notices();
    for (code, _, _) in REFUSALS {
        assert!(notices.iter().any(|(id, _)| *id == code), "{code}");
    }
}

/// 🧱️ A board whose tiles, pins, restrictions, layout, seed and solver are all its own.
fn edited_board() -> Wfc2dSnapshot {
    use crate::schema::snapshot::{Wfc2dHeuristic, Wfc2dRestart, Wfc2dRestartKind, Wfc2dSolver, Wfc2dTile};
    let mut board = crate::examples::two_room_corridor::document();
    let tile = board.tiles[0].id.clone();
    board.tiles.push(Wfc2dTile { id: "zz-own".into(), label: Some("Mine".into()), weight: 2.0, media: Default::default() });
    board.seed += 4_242;
    board.solver = Wfc2dSolver { heuristic: Wfc2dHeuristic::Scanline, max_backtracks: Some(0), restart: Wfc2dRestart { kind: Wfc2dRestartKind::Geometric, base: Some(2), factor: Some(1.5) }, max_attempts: 3 };
    board.slots[0].x -= 2.0;
    board.slots[0].pinned_tile_id = Some("zz-own".into());
    board.slots[1].allowed_tile_ids = vec![tile, "zz-own".into()];
    board
}

/// 📨️ The command that opens `board` as a file of `format`, and the board that file holds.
fn opening(board: &Wfc2dSnapshot, format: &str) -> (Wfc2dEditorCommand, Wfc2dSnapshot) {
    let file = export_file(board, &BTreeMap::new(), format).unwrap_or_else(|error| panic!("{format}: {error:?}"));
    let held = import_file(&file.name, &file.bytes).unwrap_or_else(|error| panic!("{format}: {error:?}"));
    (Wfc2dEditorCommand::ImportMediaFile { name: file.name, payload: String::from_utf8(file.bytes).expect("utf-8") }, held)
}

fn manifest() -> semio_plugin::App {
    semio_plugin::App { definition: create_wfc2d_editor(), examples: Vec::new() }
}

/// 📥️ An opened file is one edit of the running editor: one undo restores the whole earlier board, one redo the opened one.
#[semio_framework_async_macros::async_test]
async fn undoing_an_import_restores_the_document() {
    use semio_plugin::artifact_app_laws::{assert_undo_redo_round_trip, close_registered_fixture_app, dispatch_original_fixture_command, fixture_identity, meta, new_app_with_registry, settle_registered_typed_operation, OriginalFixtureScope};
    use semio_plugin::PluginApp as _;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    for format in ["json", "txt"] {
        let mut scope = OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<semio_plugin::EditorApp<crate::editor::wfc2d::Wfc2dEditor>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut fixture_identity()).await;
        let receiver = meta("local").instance_id;
        app.bind_instance_id(receiver).await;
        let (prepare, previous) = opening(&edited_board(), format);
        let (import, opened) = opening(&crate::examples::hex_ring::document(), format);
        dispatch_original_fixture_command(&mut app, &prepare, &meta("local"), policy, &mut fixture_identity(), scope.cx()).await.expect("the earlier board opens");
        settle_registered_typed_operation(&mut app, receiver, policy, &mut fixture_identity(), scope.cx()).await.expect("the earlier board publishes");
        assert_eq!(app.snapshot().expect("snapshot"), previous, "{format}");
        assert_undo_redo_round_trip(&mut app, import, |app| app.snapshot().expect("snapshot"), previous, opened, policy, &mut fixture_identity(), scope.cx()).await;
        close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    }
}

/// 👥️ Another person edits the opened board before the import is taken back: both replicas still agree, whether that edit
/// needs a slot of the opened board or not.
#[semio_framework_async_macros::async_test]
async fn an_undone_import_beside_another_persons_edit_keeps_replicas_converged() {
    let (prepare, _) = opening(&edited_board(), "json");
    let (import, opened) = opening(&crate::examples::hex_ring::document(), "json");
    let slot = opened.slots.iter().find(|slot| slot.pinned_tile_id.is_none() && slot.allowed_tile_ids.is_empty()).expect("an open slot");
    let pin = Wfc2dEditorCommand::PinSlot { id: slot.id.clone(), tile_id: opened.tiles[0].id.clone() };
    for (channel, second) in [("mem://wfc2d-undo-import-dependent", pin), ("mem://wfc2d-undo-import-independent", Wfc2dEditorCommand::ChangeSeed { seed: 99 })] {
        let pair = semio_plugin::artifact_app_laws::UndoMergePair { setup: vec![prepare.clone()], first: import.clone(), second };
        semio_plugin::artifact_app_laws::assert_undo_keeps_replicas_converged::<semio_plugin::EditorApp<crate::editor::wfc2d::Wfc2dEditor>, _, _, _>(
            channel,
            || std::future::ready(manifest()),
            &pair,
            |app| app.snapshot().expect("snapshot"),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut semio_plugin::artifact_app_laws::fixture_identity(),
        )
        .await;
    }
}
