//! 🧪️ Viewer laws — a read-only surface that boots the same scene the editor does.

use crate::viewer::grid2d::modes::view::windows::preview;
use crate::{Grid2dSnapshot, WFC_GRID2D_DIALECT};
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
use crate::viewer::grid2d::*;

#[test]
fn the_viewer_builds_a_definition_for_the_viewer_role() {
    let definition = create_grid2d_viewer();
    assert_eq!(definition.role, semio_plugin::AppRole::Viewer);
    assert_eq!(definition.dialect, WFC_GRID2D_DIALECT.into());
}

#[test]
fn the_viewer_declares_one_read_only_window() {
    let definition = create_grid2d_viewer();
    assert_eq!(definition.window_kinds.len(), 1);
    let window = definition.window_kinds.first();
    assert_eq!(window.id, preview::WINDOW_KIND_ID);
    assert!(
        window.actions.iter().all(|action| action.kind != semio_plugin::ActionKind::Mutation),
        "a viewer may carry framework-reserved rows but never a mutation verb"
    );
    assert!(window.utilities.is_empty());
}

#[test]
fn the_viewer_boots_the_same_committed_example_the_editor_does() {
    assert_eq!(<Grid2dViewer as ArtifactViewer>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), crate::examples::grid2d::pipes::document());
}

/// 👁️ Every row of the view command channel is a HOST-dispatched verb the window must declare —
/// the ids the shell's navbar picker and `Canvas2dHost` send — and each round trips its own wire.
#[test]
fn the_view_command_channel_carries_exactly_the_host_dispatched_verbs() {
    assert_eq!(GRID2D_VIEW_TOOL_IDS, <Grid2dViewCommand as protocol::OpBinary>::TOOL_JOB_IDS, "the proof catalog and the wire ids are one declaration");
    let definition = create_grid2d_viewer();
    let window = definition.window_kinds.first();
    for action in GRID2D_VIEW_TOOL_IDS {
        assert!(window.actions.iter().any(|declared| &declared.id == action), "{action} is dispatched at this pane but declared by no window");
        let command = <Grid2dViewer as ArtifactViewer>::command_from_action(action, &mut None, &mut None).unwrap_or_else(|error| panic!("{action}: {error:?}"));
        assert_eq!(grid2d_view_command_id(&command), *action);
        let bytes = <Grid2dViewCommand as protocol::OpBinary>::encode_op(&command).expect("encode");
        assert_eq!(<Grid2dViewCommand as protocol::OpBinary>::decode_op(&bytes).expect("decode"), command);
    }
    assert!(<Grid2dViewer as ArtifactViewer>::command_from_action("pin-cell", &mut None, &mut None).is_err(), "a mutation verb never reaches a read-only surface");
}

#[test]
fn every_bundled_example_renders_a_non_empty_read_only_canvas() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for source in crate::examples::grid2d::sources() {
        let document = <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&source.document()).expect("example parses");
        preview::render(&document, semio_ui_locale::Locale::En).unwrap_or_else(|error| panic!("{}: the viewer must render: {error:?}", source.id()));
        assert!(preview::scene(&document).layers_json.len() > 64, "{}: the read-only canvas carries no layers", source.id());
    }
}

#[test]
fn a_pinned_cell_draws_its_tile_media_while_a_masked_cell_draws_nothing() {
    let document = crate::examples::grid2d::pipes::document();
    let layers: Vec<serde_json::Value> = serde_json::from_str(&preview::layers_json(&document)).expect("layers are real json");
    assert!(layers.iter().any(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("pin-0-0"))), "the pinned cell draws its tile");
    assert!(!layers.iter().any(|layer| layer["id"] == "cell-5-5"), "the masked cell draws nothing");
}

/// ⚖️ LAW: `TOOL_IDS`, the per-tool publication-lane contracts and the `bounded_first_step_tool_proofs!`
/// rows are ONE roster. The framework joins all three at app registration and refuses the whole app with
/// `interactive-job.publication-contract` the moment they drift — and that refusal is a guest-side
/// `panic!`, so one missing lane row aborts the entire wfc component and EVERY wfc pane reaches
/// `data-shell-error` instead of `data-shell-ready`. That is exactly how `wfc2d`, `wfc3d` and `grid3d`
/// went red on 2026-09-22 when a new tool reached `TOOL_IDS` and the proofs but not the lane contracts.
#[test]
fn the_owned_factory_tool_ids_publication_contracts_and_proofs_are_one_exact_roster() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let tools: std::collections::BTreeSet<&str> = GRID2D_VIEW_TOOL_IDS.iter().copied().collect();
    assert_eq!(<Grid2dViewCommandJobFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS, GRID2D_VIEW_TOOL_IDS);
    let publication: std::collections::BTreeSet<&str> = <Grid2dViewCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(publication, tools, "every owned tool declares exactly one publication-lane contract");
    for contract in <Grid2dViewCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS {
        assert!(!contract.lanes.is_empty(), "tool {} declares no publication lane", contract.tool_id);
        assert!(
            !contract.lanes.contains(&semio_plugin::ArtifactToolPublicationLane::HostOnly) || contract.lanes.len() == 1,
            "tool {} mixes the HostOnly lane with a publishing lane",
            contract.tool_id
        );
    }
    let proofs: std::collections::BTreeSet<&str> = <Grid2dViewer as ArtifactViewer>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id()).collect();
    assert_eq!(proofs, tools, "every owned tool carries its owner-local bounded reducer proof");
}
