use crate::SOURCING_DIALECT;
use semio_plugin::{ArtifactViewer, Viewer};
#[allow(unused_imports)]
use crate::{CurationSnapshot, SOURCING_CURATION_SCHEMA};
#[allow(unused_imports)]
use crate::viewer::sourcing::modes::view;
#[allow(unused_imports)]
use crate::viewer::sourcing::modes::view::windows::pool;
#[allow(unused_imports)]
use {semio_plugin::ArtifactView, semio_plugin::ConfigView, semio_framework_artifact_reference::Dialect, semio_plugin::Fault, semio_plugin::NoConfig, semio_plugin::NoConfigMutation, semio_plugin::NoPresence, semio_plugin::NoPresenceMutation, semio_plugin::NoTransient, semio_plugin::NoTransientMutation, semio_plugin::ViewEmit};
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;

use crate::viewer::sourcing::*;

#[semio_framework_async_macros::async_test]
async fn create_sourcing_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_sourcing_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, SOURCING_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<SourcingViewer as ArtifactViewer>::DIALECT, SOURCING_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_quotes_the_cold_replay_owner_catalog_so_history_bearing_documents_load() {
    assert!(<SourcingViewer as ArtifactViewer>::document_store_owners_source_demands().is_ok(), "the viewer quotes no cold replay owner catalog");
}

#[semio_framework_async_macros::async_test]
async fn viewer_declares_the_rows_interaction_the_pool_selects_in_and_copies_the_editor_packet() {
    let def = create_sourcing_viewer();
    assert_eq!(def.interactions.iter().map(|interaction| interaction.id.as_str()).collect::<Vec<_>>(), vec!["rows"]);
    let pool_kind = def.window_kinds.iter().find(|kind| kind.id == pool::WINDOW_KIND_ID).expect("pool window kind");
    assert_eq!(pool_kind.interactions.iter().map(|interaction| interaction.as_str()).collect::<Vec<_>>(), vec!["rows"]);
    assert!(pool_kind.actions.is_empty());
    let document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    let history = semio_plugin::HistoryView::empty();
    let cfg = NoConfig {};
    let topology = <SourcingViewer as ArtifactViewer>::interaction_topology(&ArtifactView::new(&document, &history), &ConfigView { snapshot: &cfg, window: None }).expect("topology");
    assert_eq!(topology.domains["rows"].ordered.len(), crate::stock_of(&document).len());
    assert!(<SourcingViewer as ArtifactViewer>::clipboard_media_type().is_some());
}

/// ⚖️ LAW: the framework `ViewerClipboardWork` copy of the viewer writes the selected kinds onto the clipboard, refuses an empty selection with the shared fault, and never emits a document mutation.
#[semio_framework_async_macros::async_test]
async fn viewer_copy_writes_the_selection_refuses_an_empty_one_and_never_mutates() {
    use semio_plugin::app::viewer_copy_emit;
    use semio_plugin::kernel::Effect;
    let document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    let history = semio_plugin::HistoryView::empty();
    let cfg = NoConfig {};
    let view = ArtifactView::new(&document, &history);
    let config = ConfigView { snapshot: &cfg, window: None };
    let copy = |state: &semio_os_kernel::InteractionState| viewer_copy_emit::<SourcingViewer>(&view, &config, state);
    let refused = copy(&Default::default()).err().expect("an empty selection is refused");
    assert_eq!(refused.message, "clipboard.copy.empty-selection");
    let id = crate::stock_of(&document)[0].id.clone();
    let mut state = semio_os_kernel::InteractionState::default();
    state.selection.insert(crate::editor::sourcing::editor_vocabulary::SOURCING_ROWS_DOMAIN.into(), semio_os_kernel::DomainSelection { anchor_id: None, granularity: "object".into(), ids: vec![id] });
    let emit = copy(&state).expect("a selected row copies");
    assert!(emit.artifact_mutations.is_empty(), "a viewer copy must not mutate the document");
    assert!(emit.effects.iter().any(|effect| matches!(effect, Effect::ClipboardWrite { .. })), "the copy writes the clipboard");
}
