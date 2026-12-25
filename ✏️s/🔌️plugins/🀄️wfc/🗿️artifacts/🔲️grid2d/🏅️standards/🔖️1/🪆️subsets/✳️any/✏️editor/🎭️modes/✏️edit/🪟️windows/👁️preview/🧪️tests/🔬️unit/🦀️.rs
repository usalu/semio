//! 🧪️ The preview pane draws the SOLVED assignment when one is cached and the bare cell grid when
//! it is not — and never reads the assignment from the document, which does not hold one.

use crate::schema::inferences::Grid2dInferenceCommit;
use crate::schema::snapshot::Grid2dSnapshot;
use semio_plugin::SurfaceKind;
use serde_json::Value;
use crate::editor::grid2d::modes::edit::windows::preview::*;
use crate::editor::grid2d::window::Grid2dWindowConfig;
use crate::host::inferences::solve_with_clock;

fn cached_json(document: &Grid2dSnapshot, commit: Grid2dInferenceCommit) -> String {
    semio_framework_pack_json::to_json_string(&crate::editor::grid2d::modes::edit::tools::fill::Grid2dCachedSolve::pack(document, &commit, [0; 32]))
}

fn drawn(document: &Grid2dSnapshot, solve_json: &str, payload: Option<&crate::editor::grid2d::modes::edit::tools::fill::Grid2dFillPayload>) -> String {
    layers_json(document, solve_json, payload, Some([0; 32]), Default::default(), 1.0)
}

fn layers(document: &Grid2dSnapshot, solve_json: &str) -> Vec<Value> {
    serde_json::from_str(&drawn(document, solve_json, None)).expect("layers are real json")
}

fn cell_layers(rendered: &[Value]) -> Vec<&Value> {
    rendered.iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("cell-") && id.matches('-').count() == 2)).collect()
}

fn tile_layers(rendered: &[Value]) -> Vec<&Value> {
    rendered.iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.contains("-tile"))).collect()
}

#[test]
fn the_window_declares_a_canvas_surface_with_a_registered_icon() {
    let window = definition();
    assert_eq!(window.id, WINDOW_KIND_ID);
    assert_eq!(window.surface_kind, SurfaceKind::Canvas2d);
    assert_eq!(window.icon_id, semio_plugin::IconName::Preview);
    assert!(window.utilities.is_empty(), "the preview pane accepts no pointer utility");
}

#[test]
fn an_unsolved_pane_draws_one_ground_per_cell() {
    let document = crate::examples::grid2d::pipes::document();
    let rendered = layers(&document, "");
    let grounds = cell_layers(&rendered);
    assert_eq!(grounds.len(), 36);
    assert!(grounds.iter().all(|layer| layer.get("width").is_some() && layer.get("height").is_some()), "every bounds layer needs explicit extents or it silently draws nothing");
}

#[test]
fn a_solved_vector_pane_draws_one_path_layer_per_connector() {
    let document = crate::examples::grid2d::pipes::document();
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the example solves");
    let config = cached_json(&document, commit.clone());
    let rendered = layers(&document, &config);
    assert!(!rendered.is_empty());
    assert!(rendered.iter().any(|layer| layer.get("segments").is_some()), "a vector tile must reach the canvas as a real path");
    for layer in &rendered {
        if let Some(transform) = layer.get("transform") {
            assert_eq!(transform.as_array().expect("transform is a 6-tuple").len(), 6);
        }
    }
}

/// 🧱️ A solved bitmap board stays inside the pane's whole-surface budget. Drawing all 64 cells at
/// 4×4 pixels each encoded to 87 337 bytes and the host refused the WHOLE surface
/// (`ui.fixed-capacity`) — the solve ran and the pane stayed blank — so a board over budget draws
/// one averaged swatch per cell instead.
#[test]
fn a_solved_bitmap_pane_stays_inside_the_surface_budget() {
    let document = crate::examples::grid2d::terrain::document();
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the example solves");
    let config = cached_json(&document, commit.clone());
    let rendered = layers(&document, &config);
    let swatches = tile_layers(&rendered);
    assert_eq!(swatches.len(), 64, "64 assigned cells, one swatch each — the 1 024-rect form overflows the surface");
    assert!(swatches.iter().all(|layer| layer["color"].as_str().is_some_and(|color| color.starts_with('#'))), "a bounds layer's colour must be a css hex or the host falls back to a hue ramp");
    let distinct: std::collections::BTreeSet<&str> = swatches.iter().filter_map(|layer| layer["color"].as_str()).collect();
    assert!(distinct.len() > 1, "a solved board is not one flat colour: {distinct:?}");
    assert!(drawn(&document, &config, None).len() < 65_536, "the published surface must fit the host's fixed capacity");
}

/// 🎨️ A small board still draws real pixels: the per-tile ceiling only degrades once the BOARD
/// budget is the binding one.
#[test]
fn a_small_bitmap_board_still_draws_one_rect_per_pixel() {
    let mut document = crate::examples::grid2d::terrain::document();
    document.width = 2;
    document.height = 2;
    document.pinned.retain(|cell| cell.x < 2 && cell.y < 2);
    document.masked.retain(|cell| cell.x < 2 && cell.y < 2);
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the trimmed example solves");
    let config = cached_json(&document, commit.clone());
    assert_eq!(tile_layers(&layers(&document, &config)).len(), 4 * 16, "4 cells × a 4×4 bitmap each");
}

#[test]
fn a_cached_commit_that_contradicts_falls_back_to_the_bare_grid() {
    let document = crate::examples::grid2d::pipes::document();
    let contradicted = Grid2dInferenceCommit { assignments: Vec::new(), contradiction: true, entropy: Vec::new() };
    let config = cached_json(&document, contradicted);
    assert_eq!(layers(&document, &config), layers(&document, ""));
}

#[test]
fn a_malformed_cache_is_ignored_rather_than_failing_the_render() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::grid2d::pipes::document();
    let config = String::from("not json");
    assert!(cached_commit(&document, &config, Some([0; 32])).is_none());
    render(&document, &Grid2dWindowConfig::default(), &config, None, Some([0; 32]), Default::default(), semio_ui_locale::Locale::En).expect("the pane still renders");
    assert!(layers(&document, &config).len() > 1, "a malformed cache falls back to the bare grid, not to nothing");
}

/// 🧊️ The cache lives in app transient state and the document can be replaced under it (the navbar
/// example switcher), so a commit that does not belong to the document in front of the pane must be
/// dropped — otherwise the pipes assignment paints over the terrain grid as "unknown tile" boxes.
#[test]
fn a_cache_from_another_document_is_dropped_rather_than_painted() {
    let pipes = crate::examples::grid2d::pipes::document();
    let terrain = crate::examples::grid2d::terrain::document();
    let solved = solve_with_clock(&pipes, semio_framework_job::logical_now_us).expect("pipes solves");
    let config = cached_json(&pipes, solved);
    assert!(cached_commit(&pipes, &config, Some([0; 32])).is_some(), "its own document keeps the cache");
    assert!(cached_commit(&terrain, &config, Some([1; 32])).is_none(), "a foreign document drops it");
    let painted = layers(&terrain, &config);
    assert_eq!(painted, layers(&terrain, ""), "a foreign cache paints nothing");
}

#[test]
fn the_rendered_surface_is_non_empty_for_every_example() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for source in crate::examples::grid2d::sources() {
        let document = <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&source.document()).expect("example parses");
        render(&document, &Grid2dWindowConfig::default(), "", None, Some([0; 32]), Default::default(), semio_ui_locale::Locale::En).unwrap_or_else(|error| panic!("{}: the preview pane must render: {error:?}", source.id()));
        assert!(scene(&document, &Grid2dWindowConfig::default(), "", None, Some([0; 32]), Default::default()).layers_json.len() > 64, "{}: the canvas carries no layers", source.id());
    }
}

#[test]
fn a_partial_fill_preview_differs_from_empty_and_finished() {
    use crate::editor::grid2d::modes::edit::tools::fill::Grid2dFillPayload;
    let document = crate::examples::grid2d::pipes::document();
    let oracle = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("pipes solves");
    let half = (oracle.assignments.len() / 2).max(1);
    assert!(half < oracle.assignments.len());
    let empty = drawn(&document, "", Some(&Grid2dFillPayload::decided(&document, &[], false)));
    let finished = drawn(&document, "", Some(&Grid2dFillPayload::decided(&document, &oracle.assignments, true)));
    let mid = drawn(&document, "", Some(&Grid2dFillPayload::decided(&document, &oracle.assignments[..half], false)));
    assert_ne!(mid, empty, "a partial board must not look empty");
    assert_ne!(mid, finished, "a partial board must not look finished");
}

#[test]
fn cached_and_live_previews_obey_the_portable_source_revision_contract() {
    use crate::editor::grid2d::modes::edit::tools::fill::{Grid2dCachedSolve, Grid2dFillPayload};
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};
    let cases: Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).expect("revision cases");
    let document = crate::examples::grid2d::pipes::document();
    for case in cases["cases"].as_array().expect("cases") {
        let source_revision: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).expect("source");
        let current: Option<[u8; 32]> = serde_json::from_value(case["currentRevision"].clone()).expect("current");
        let commit = Grid2dInferenceCommit { assignments: vec![(0, 0, document.tiles[0].id.clone())], contradiction: false, entropy: Vec::new() };
        let cache = Grid2dCachedSolve { source_revision: source_revision.clone(), ..Grid2dCachedSolve::pack(&document, &commit, [0; 32]) };
        let config = semio_framework_pack_json::to_json_string(&cache);
        let visible = case["visible"].as_bool().expect("visibility");
        assert_eq!(cached_commit(&document, &config, current).is_some(), visible, "cache {}", case["id"]);
        if let Ok(source) = <[u8; 32]>::try_from(source_revision.as_slice()) {
            let mut run = semio_plugin::ToolRunView::new("fill", ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 9 }, source), ToolRunState::Running);
            run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(Grid2dFillPayload::decided(&document, &[(0, 0, document.tiles[0].id.clone())], false).encode()));
            assert_eq!(select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref().unwrap()),current).is_some(), visible, "live {}", case["id"]);
            retire_run(run);
        }
    }
}

#[test]
fn completed_assignments_override_trace_history_through_the_live_run_adapter() {
    use crate::editor::grid2d::modes::edit::tools::fill::{Grid2dFillPayload, Grid2dFillUndone};
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️completed-preview/🔣️.json")).expect("completed preview cases");
    let document = crate::examples::grid2d::pipes::document();
    for case in fixture["cases"].as_array().expect("cases") {
        let traced = case["traced"].as_u64().unwrap() as usize;
        let expected = case["expected"].as_u64().unwrap() as usize;
        let done = case["done"].as_bool().unwrap();
        let mut payload = Grid2dFillPayload::decided(&document, &[(0, 0, document.tiles[expected].id.clone())], done);
        if case["discarded"].as_bool().unwrap() {
            payload.undone = vec![Grid2dFillUndone { cell: 0, tile: traced as u32 }];
        }
        let mut run = semio_plugin::ToolRunView::new("fill", ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]), if done { ToolRunState::Complete } else { ToolRunState::Running });
        run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(payload.encode()));
        let decoded = select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref().unwrap()),Some([0;32]));
        let painted = paint_commit_from_payload(&document, "", decoded, Some([0; 32])).expect("live assignment");
        assert_eq!(painted.assignments, vec![(0, 0, document.tiles[expected].id.clone())], "{}", case["id"]);
        let (_, activity) = board_state(&document, "", Some(&payload), Some([0; 32]));
        assert_eq!(activity.undone.contains(&0), case["showDiscard"].as_bool().unwrap(), "{}", case["id"]);
        retire_run(run);
    }
}

#[test]
fn finalized_fill_keeps_its_complete_payload_until_transient_handoff() {
    use crate::editor::grid2d::modes::edit::tools::fill::Grid2dFillPayload;
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};
    let revision = [7; 32];
    for (state, done, visible) in [(ToolRunState::Finalized, true, true), (ToolRunState::Finalized, false, false), (ToolRunState::Aborted, true, false), (ToolRunState::Faulted, true, false), (ToolRunState::Aborting, false, false)] {
        let payload = Grid2dFillPayload { done, ..Default::default() };
        let mut run = semio_plugin::ToolRunView::new("fill", ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, revision), state);
        run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(payload.encode()));
        assert_eq!(select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref().unwrap()),Some(revision)).is_some(), visible, "{state:?}");
        retire_run(run);
    }
}

#[test]
fn streamed_grid_payload_matches_the_native_codec() {
    use crate::editor::grid2d::modes::edit::tools::fill::Grid2dFillPayload;
    use semio_framework_tool_run::ToolRunState;
    let document = crate::examples::grid2d::pipes::document();
    let payload = Grid2dFillPayload::decided(&document, &[(1, 2, document.tiles[0].id.clone())], true);
    let bytes = payload.encode();
    assert_eq!(select_fill_payload("fill",ToolRunState::Finalized,&[7;32],std::io::Cursor::new(&bytes),Some([7;32])), Grid2dFillPayload::decode(&bytes));
}

/// ♻️ Retires the run's cold shared storages (its provisional entities and payload) so no original alias drops live.
fn retire_run(run: semio_plugin::ToolRunView) {
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    let semio_plugin::ToolRunView { provisional_entities, payload, .. } = run;
    if let SharedOriginalRelease::Original(mut original) = provisional_entities.retire() {
        drop(original.take_value());
    }
    if let Some(storage) = payload {
        if let SharedOriginalRelease::Original(mut original) = storage.retire() {
            drop(original.take_value());
        }
    }
}

/// 📐️ The area a path's closed subpaths cover, by the shoelace formula: the oracle for the joined runs.
fn path_area(layer: &Value) -> f64 {
    let (mut total, mut corners) = (0.0, Vec::<(f64, f64)>::new());
    for segment in layer["segments"].as_array().expect("segments") {
        match segment["kind"].as_str() {
            Some("close") => {
                total += corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>().abs() / 2.0;
                corners.clear();
            }
            _ => corners.push((segment["to"][0].as_f64().expect("x"), segment["to"][1].as_f64().expect("y"))),
        }
    }
    total
}

#[test]
fn a_board_too_large_to_draw_cell_by_cell_stays_inside_the_surface_budget_and_covers_the_grid() {
    let mut document = crate::examples::grid2d::pipes::document();
    document.masked.clear();
    let tile = document.tiles.iter().find(|tile| tile.id == "pipe-h").expect("the horizontal pipe").id.clone();
    for (side, pinned) in [(32, false), (32, true), (64, false), (64, true), (128, true)] {
        (document.width, document.height) = (side, side);
        document.pinned = if pinned { (0..side).flat_map(|y| (0..side).map(move |x| (x, y))).map(|(x, y)| crate::schema::snapshot::WfcPinnedCell2d { x, y, tile_id: tile.clone() }).collect() } else { Vec::new() };
        let selected = (0..side).flat_map(|y| (0..side).map(move |x| (x, y))).collect();
        let drawn = layers_json(&document, "", None, Some([0; 32]), selected, 1.0);
        assert!(drawn.len() <= crate::editor::grid2d::board::BOARD_LAYERS_BUDGET_BYTES + 256, "{side} pinned {pinned}: {} bytes", drawn.len());
        let rendered: Vec<Value> = serde_json::from_str(&drawn).expect("layers");
        assert!(rendered.len() < 1500, "{side} pinned {pinned}: {} layers", rendered.len());
        let area: f64 = rendered.iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("board-ground-"))).map(path_area).sum();
        assert!((area - f64::from(side * side) * document.cell_width * document.cell_height).abs() < 1e-6, "{side} pinned {pinned}: the grounds cover {area}");
    }
}
