//! 🔬️ The file commands: a markdown deck imports as one edit, an export downloads the chosen format and a PNG export of a
//! linked source first asks for the picture.

use super::export_deck::{handle as export, ExportDeck};
use super::import_deck_file::{handle as import, ImportDeckFile};
use super::*;

const OUTLINE: &str = "# Roof garden\n\n---\n\n# Stair tower\n";

fn context() -> PresentationDispatchCtx {
    PresentationDispatchCtx { selected_ids: Vec::new(), view_state: None }
}

fn run<T>(deck: &PresentationSnapshot, call: impl FnOnce(&ArtifactView<'_, PresentationSnapshot>, &ConfigView<'_, PresentationConfig>, &mut PresentationDispatchCtx) -> T) -> T {
    let history = semio_plugin::HistoryView::empty();
    let document = ArtifactView::new(deck, &history);
    let snapshot = PresentationConfig::default();
    let config = ConfigView { snapshot: &snapshot, window: None };
    call(&document, &config, &mut context())
}

#[test]
fn a_markdown_deck_replaces_the_tiles_and_reports_the_lost_crops() {
    let deck = crate::default_snapshot();
    let command = ImportDeckFile { name: "deck.md".into(), payload: OUTLINE.into() };
    let emit = run(&deck, |document, config, ctx| import(&command, document, config, ctx)).expect("import");
    let created: Vec<String> = emit.artifact_mutations.iter().filter_map(|mutation| match mutation { PresentationMutation::CreateTile(create) => Some(create.tile.name.clone()), _ => None }).collect();
    assert_eq!(created, ["Roof garden", "Stair tower"]);
    assert!(emit.effects.iter().any(|effect| matches!(effect, Effect::Notify { .. })));
}

#[test]
fn an_export_downloads_the_chosen_format() {
    let command = ExportDeck { format: "md".into(), payload: String::new() };
    let emit = run(&crate::demo_snapshot(), |document, config, ctx| export(&command, document, config, ctx)).expect("export");
    assert!(matches!(emit.effects.first(), Some(Effect::DownloadMediaExport { mime_type, .. }) if mime_type == "text/markdown"));
    assert!(emit.artifact_mutations.is_empty());
}

#[test]
fn a_png_export_of_a_linked_source_asks_for_the_picture() {
    let command = ExportDeck { format: "png".into(), payload: String::new() };
    let emit = run(&crate::demo_snapshot(), |document, config, ctx| export(&command, document, config, ctx)).expect("export");
    assert!(matches!(emit.effects.as_slice(), [Effect::RequestFileOpen { import_action, .. }] if import_action == "exportDeck"));
}

#[test]
fn opened_files_decode_from_text_and_data_urls() {
    assert_eq!(opened_file_bytes("# One").unwrap(), b"# One");
    assert_eq!(opened_file_bytes("data:text/markdown;base64,IyBPbmU=").unwrap(), b"# One");
    assert!(opened_file_bytes("data:broken").is_err());
}
