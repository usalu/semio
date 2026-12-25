//! 🧪️ The grid pane renders a real, non-empty canvas for every bundled example, one cell layer per
//! cell at the authored cell size, and inverts a pointer sample back onto exactly that cell.

use crate::editor::grid2d::window::effective_camera;
use crate::schema::snapshot::Grid2dSnapshot;
use semio_plugin::SurfaceKind;
use crate::editor::grid2d::modes::edit::windows::grid::*;
use crate::editor::grid2d::window::Grid2dWindowConfig;
use serde_json::Value;

fn selected_layers(document: &Grid2dSnapshot, selected: &[(u32, u32)]) -> Vec<Value> {
    serde_json::from_str(&layers_json(document, selected.iter().copied().collect(), 1.0)).expect("the layer list is real json")
}

fn layers(document: &Grid2dSnapshot) -> Vec<Value> {
    selected_layers(document, &[])
}

fn has(layers: &[Value], id: &str) -> bool {
    layers.iter().any(|layer| layer["id"] == id)
}

#[test]
fn the_window_declares_a_canvas_surface_with_a_registered_icon() {
    let window = definition();
    assert_eq!(window.id, WINDOW_KIND_ID);
    assert_eq!(window.body_key, BODY_KEY);
    assert_eq!(window.surface_kind, SurfaceKind::Canvas2d, "Board2d needs a per-app wasm board session no wfc app ships");
    assert_eq!(window.icon_id, semio_plugin::IconName::LayoutGrid);
}

/// 🖱️ Every verb `Canvas2dHost` dispatches on its own is declared, or the shell drops it with
/// `refused: undeclared-action` and every hover becomes a console fault.
#[test]
fn the_window_declares_every_canvas_verb_the_host_dispatches() {
    let window = definition();
    for action in CANVAS_ACTIONS {
        assert!(window.actions.iter().any(|declared| declared.id == action), "{action} is not declared");
    }
    assert!(!window.actions.iter().any(|declared| declared.id == "setActiveExample"), "the navbar example switcher is the app command, never a window action");
    assert!(commands().iter().any(|declared| declared.id == "setActiveExample"), "the navbar example switcher has no declaring command");
}

/// 🪪️ The React host renames a scene node to `window:<window-kind-id>`, so both spellings of this
/// pane's surface must be recognised — and the sibling preview pane must never be.
#[test]
fn this_pane_owns_both_spellings_of_its_surface() {
    assert!(owns_surface(SURFACE_ID));
    assert!(owns_surface(&format!("window:{WINDOW_KIND_ID}")));
    assert!(!owns_surface("window:wfc-grid2d-preview"));
    assert!(!owns_surface(crate::editor::grid2d::modes::edit::windows::preview::SURFACE_ID));
}

#[test]
fn every_bundled_example_renders_one_ground_layer_per_cell() {
    for source in crate::examples::grid2d::sources() {
        let document = <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&source.document()).expect("example parses");
        let rendered = layers(&document);
        for y in 0..document.height {
            for x in 0..document.width {
                assert_eq!(rendered.iter().filter(|layer| layer["id"] == format!("cell-{x}-{y}")).count(), 1, "{} ({x}, {y})", source.id());
            }
        }
    }
}

/// 🔺️ Every state has its own shape, so none is told by colour alone, and a pin is not a selection.
#[test]
fn pinned_masked_and_selected_cells_carry_their_own_marks() {
    let document = crate::examples::grid2d::pipes::document();
    let rendered = layers(&document);
    assert!(has(&rendered, "cell-0-0-pin") && !has(&rendered, "cell-0-0-mask") && !has(&rendered, "cell-0-0-selected"));
    assert!(has(&rendered, "cell-5-5-mask") && !has(&rendered, "cell-5-5-pin"));
    assert!(!has(&rendered, "cell-3-3-pin") && !has(&rendered, "cell-3-3-mask"));
    assert!(has(&selected_layers(&document, &[(3, 3)]), "cell-3-3-selected"));
}

#[test]
fn only_the_select_utility_drags_a_marquee() {
    let document = crate::examples::grid2d::pipes::document();
    let published = |utility| scene(&document, &Grid2dWindowConfig::default(), utility, Default::default()).layers_json;
    assert!(published(UTILITY_SELECT).contains("\"localDrag\":\"rectangle\""));
    assert!(!published(UTILITY_PIN).contains("localDrag"));
}

/// 🎥️ An untouched camera centres on the grid, so the pane's own centre pixel is the grid's centre
/// cell rather than its top-left corner.
#[test]
fn a_pointer_sample_inverts_onto_exactly_one_cell() {
    let document = crate::examples::grid2d::pipes::document();
    let config = Grid2dWindowConfig::default();
    let (viewport_w, viewport_h) = (800.0, 600.0);
    let centre = cell_at(&document, &config, viewport_w * 0.5, viewport_h * 0.5, viewport_w, viewport_h).expect("the pane centre is inside the grid");
    assert_eq!(centre, (document.width / 2, document.height / 2));
    let half_w = f64::from(document.width) * document.cell_width * 0.5;
    let half_h = f64::from(document.height) * document.cell_height * 0.5;
    let origin = cell_at(&document, &config, viewport_w * 0.5 - half_w + 1.0, viewport_h * 0.5 - half_h + 1.0, viewport_w, viewport_h);
    assert_eq!(origin, Some((0, 0)));
    assert_eq!(cell_at(&document, &config, 0.0, 0.0, viewport_w, viewport_h), None, "a sample outside the grid picks nothing rather than clamping");
    assert_eq!(cell_at(&document, &config, viewport_w * 0.5, viewport_h * 0.5, 0.0, 0.0), None, "an unmeasured viewport picks nothing");
}

#[test]
fn the_scene_camera_is_the_one_the_pick_inverts() {
    let document = crate::examples::grid2d::pipes::document();
    let published = scene(&document, &Grid2dWindowConfig::default(), UTILITY_PIN, Default::default());
    let (camera_x, camera_y, zoom) = effective_camera(&document, &Grid2dWindowConfig::default());
    assert_eq!((published.camera_x, published.camera_y, published.zoom), (camera_x, camera_y, zoom));
    let panned = Grid2dWindowConfig { camera_x: 12.0, camera_y: 34.0, camera_zoom: 2.0, ..Default::default() };
    let moved = scene(&document, &panned, UTILITY_PIN, Default::default());
    assert_eq!((moved.camera_x, moved.camera_y, moved.zoom), (12.0, 34.0, 2.0), "a written camera is honoured verbatim");
}

#[test]
fn the_rendered_surface_is_non_empty_for_every_example() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for source in crate::examples::grid2d::sources() {
        let document = <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&source.document()).expect("example parses");
        render(&document, &Grid2dWindowConfig::default(), UTILITY_SELECT, Default::default(), semio_ui_locale::Locale::En).unwrap_or_else(|error| panic!("{}: the grid pane must render: {error:?}", source.id()));
        let published = scene(&document, &Grid2dWindowConfig::default(), UTILITY_SELECT, Default::default());
        assert!(published.layers_json.len() > 64, "{}: the canvas carries no cells", source.id());
        assert!(published.layers_json.contains("cell-0-0"), "{}: the canvas carries no addressed cell", source.id());
    }
}

/// ⚡️ The largest grid is drawn as runs of one path per colour, within what a surface can publish.
#[test]
fn a_large_grid_draws_runs_within_the_surface_budget() {
    let mut large = crate::examples::grid2d::pipes::document();
    large.width = 128;
    large.height = 128;
    let rendered = layers(&large);
    assert!(rendered.iter().any(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("board-ground-"))), "the grid is drawn");
    assert!(layers_json(&large, Default::default(), 1.0).len() <= crate::editor::grid2d::board::BOARD_LAYERS_BUDGET_BYTES);
}
