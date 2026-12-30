//! 🖐️ EN 1990 handcrafted workspace: the modes Combinations, Reliability and Fatigue, their window trees per device class and the signature windows (combination matrix, reliability panel, fatigue spectra, actions). One source for the app and the read-only app: a window edits through the existing event-sourced commands when it is given a controller and only reads without one.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, handcrafted_panels, render_signature_window}`.

use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_plugin_norm_app_surface::blocks::{joined, mobile, one, tabs};
use semio_s_plugin_norm_app_surface::{Workspace, WorkspaceMode};

//#region 🔖️Ids
pub const VARIANT: &str = "en1990";
pub const MODE_COMBINATIONS: &str = "combinations";
pub const MODE_RELIABILITY: &str = "reliability";
pub const MODE_FATIGUE: &str = "fatigue";
pub const ROLE_ACTIONS: &str = "actions";
pub const ROLE_MATRIX: &str = "combination-matrix";
pub const ROLE_RELIABILITY: &str = "reliability";
pub const ROLE_FATIGUE: &str = "fatigue";
pub const BODY_ACTIONS: &str = "norm.en1990.play.actions";
pub const BODY_MATRIX: &str = "norm.en1990.play.combination-matrix";
pub const BODY_RELIABILITY: &str = "norm.en1990.play.reliability";
pub const BODY_FATIGUE: &str = "norm.en1990.play.fatigue";
//#endregion 🔖️Ids

//#region 📏️WindowBytes
/// 📏️ The bytes one window of this app aims to stay below: five eighths of what the page holds for a window ([`ui::UI_RESIDENT_SURFACE_BYTES`]). The shared diagrams window draws up to 48 nodes, about 4.6 MiB with its rows, whatever is spent here.
pub const WINDOW_BYTES: usize = ui::UI_RESIDENT_SURFACE_BYTES / 8 * 5;
/// 📏️ The most a window may take when a single card is larger than [`WINDOW_BYTES`].
pub const WINDOW_BYTES_MAX: usize = ui::UI_RESIDENT_SURFACE_BYTES / 16 * 15;

/// 🧮️ The bytes the page keeps for a built window: three copies of every record and half as much for their allocations; a text beyond one piece carries a table of fixed size, whatever its length. The row ledger counts records and items, not bytes.
pub fn window_bytes(node: &BuiltNode) -> usize {
    let own = std::mem::size_of::<BuiltNode>()
        + if node.children.is_empty() { 0 } else { ui::UI_BUILT_CHILDREN_MAX * std::mem::size_of::<usize>() }
        + if node.bindings.is_empty() { 0 } else { ui::UI_NODE_BINDINGS * std::mem::size_of::<ui::ActionBinding>() }
        + match &node.component {
            ui::Component::Text(props) if props.data_attributes.is_some() => ui::UI_FIXED_LIST_ITEMS * std::mem::size_of::<(ui::UiText, ui::UiText)>(),
            ui::Component::Surface(props) => props.doc.bytes.len(),
            _ => 0,
        };
    own * 9 / 2 + node.children.iter().map(window_bytes).sum::<usize>()
}

/// ✂️ Builds a window and, while it takes more than [`WINDOW_BYTES`], builds it again with fewer records to spend: it then shows fewer rows at once, and scrolling brings the others. Between a build that is too large and one without a card it halves the distance; a card larger than the aim is shown alone as soon as it stays below [`WINDOW_BYTES_MAX`].
pub fn within_window_bytes<'a>(windows: impl Fn() -> TreeWindows<'a>, build: impl Fn(&TreeWindows<'a>) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let (mut held, mut large, mut empty, mut smallest) = (0, 0, None::<usize>, (usize::MAX, 0));
    for _ in 0..BUILDS_MAX {
        let windows = windows();
        let node = if held == 0 { Some(build(&windows)?) } else if windows.try_debit_unreserved(held) { build(&windows).ok() } else { None };
        let size = node.as_ref().map(|node| (window_bytes(node), records(node)));
        let shown = size.filter(|(_, records)| held == 0 || *records > EMPTY_WINDOW_RECORDS);
        if let Some(node) = node {
            if shown.is_some_and(|(bytes, _)| bytes <= if empty.is_some() { WINDOW_BYTES_MAX } else { WINDOW_BYTES }) {
                return Ok(node);
            }
            semio_plugin::retire_unplaced(node);
        }
        let step = match shown {
            Some((bytes, records)) => {
                large = held;
                smallest = smallest.min((bytes, held));
                (records * bytes.saturating_sub(WINDOW_BYTES) / bytes).max(4)
            }
            None => {
                empty = Some(held);
                0
            }
        };
        held = empty.map_or(held + step, |empty| (large + empty) / 2);
        if empty.is_some() && held == large {
            break;
        }
    }
    let windows = windows();
    windows.try_debit_unreserved(smallest.1);
    build(&windows)
}

/// 🔁️ The number of builds one window may take.
const BUILDS_MAX: usize = 8;

/// 🪹️ A window with no more records than this shows its headings and no card.
const EMPTY_WINDOW_RECORDS: usize = 8;

fn records(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(records).sum::<usize>()
}
//#endregion 📏️WindowBytes

//#region 🔖️Rows
#[path = "../../../../../../🖐️handcrafted-rows/🦀️.rs"]
mod rows;
pub use rows::*;
//#endregion 🔖️Rows

//#region 🔖️Workspace
fn combinations(viewer: bool) -> WorkspaceMode {
    WorkspaceMode {
        id: MODE_COMBINATIONS,
        en: "Combinations",
        de: "Kombinationen",
        icon: "table",
        signature: vec![ROLE_MATRIX],
        desktop: joined(true, vec![
            (0.22, Some(joined(false, vec![(0.6, one(viewer, ROLE_ACTIONS)), (0.4, one(viewer, "properties"))]))),
            (0.46, Some(joined(false, vec![(0.62, one(viewer, ROLE_MATRIX)), (0.38, one(viewer, "diagrams"))]))),
            (0.32, Some(joined(false, vec![(0.5, one(viewer, "checks")), (0.5, tabs(viewer, &["viewport", "outliner"]))]))),
        ]),
        tablet: joined(true, vec![(0.58, tabs(viewer, &[ROLE_MATRIX, ROLE_ACTIONS])), (0.42, tabs(viewer, &["checks", "diagrams", "viewport", "properties", "outliner"]))]),
        mobile: mobile(viewer, &[ROLE_MATRIX, ROLE_ACTIONS, "checks", "diagrams", "viewport", "properties", "outliner"], ROLE_MATRIX),
    }
}

fn reliability(viewer: bool) -> WorkspaceMode {
    WorkspaceMode {
        id: MODE_RELIABILITY,
        en: "Reliability",
        de: "Zuverlässigkeit",
        icon: "shield-check",
        signature: vec![ROLE_RELIABILITY],
        desktop: joined(true, vec![
            (0.30, Some(joined(false, vec![(0.62, one(viewer, ROLE_RELIABILITY)), (0.38, one(viewer, "properties"))]))),
            (0.38, one(viewer, "diagrams")),
            (0.32, Some(joined(false, vec![(0.55, one(viewer, "checks")), (0.45, tabs(viewer, &["viewport", "outliner"]))]))),
        ]),
        tablet: joined(true, vec![(0.55, tabs(viewer, &[ROLE_RELIABILITY, "diagrams"])), (0.45, tabs(viewer, &["checks", "properties", "viewport", "outliner"]))]),
        mobile: mobile(viewer, &[ROLE_RELIABILITY, "diagrams", "checks", "properties", "viewport", "outliner"], ROLE_RELIABILITY),
    }
}

fn fatigue(viewer: bool) -> WorkspaceMode {
    WorkspaceMode {
        id: MODE_FATIGUE,
        en: "Fatigue",
        de: "Ermüdung",
        icon: "activity",
        signature: vec![ROLE_FATIGUE],
        desktop: joined(true, vec![
            (0.32, Some(joined(false, vec![(0.65, one(viewer, ROLE_FATIGUE)), (0.35, tabs(viewer, &["properties", "outliner"]))]))),
            (0.38, Some(joined(false, vec![(0.6, one(viewer, "diagrams")), (0.4, one(viewer, "viewport"))]))),
            (0.30, one(viewer, "checks")),
        ]),
        tablet: joined(true, vec![(0.6, tabs(viewer, &[ROLE_FATIGUE, "diagrams"])), (0.4, tabs(viewer, &["checks", "viewport", "properties", "outliner"]))]),
        mobile: mobile(viewer, &[ROLE_FATIGUE, "diagrams", "checks", "viewport", "properties", "outliner"], ROLE_FATIGUE),
    }
}

/// 🖐️ The workspace of the app (`viewer` false) or of the read-only app (`viewer` true, without the outliner and properties windows it does not declare).
pub fn workspace(viewer: bool) -> Workspace {
    Workspace { variant: VARIANT, modes: vec![combinations(viewer), reliability(viewer), fatigue(viewer)] }
}

/// 🪟️ The window kinds of the signature windows, labelled in the vocabulary of the standard.
pub fn window_definitions() -> Vec<WindowKindDefinition> {
    semio_s_plugin_norm_app_surface::blocks::window_definitions(
        VARIANT,
        false,
        &[
            (ROLE_ACTIONS, ("Actions", "Einwirkungen"), "weight"),
            (ROLE_MATRIX, ("Combination matrix", "Kombinationsmatrix"), "table"),
            (ROLE_RELIABILITY, ("Reliability (CC, RC, β, K_FI)", "Zuverlässigkeit (CC, RC, β, K_FI)"), "shield-check"),
            (ROLE_FATIGUE, ("Fatigue spectra", "Ermüdungskollektive"), "activity"),
        ],
    )
}

/// 🔎️ Whether a body key is one of the signature windows.
pub fn is_body(key: &str) -> bool {
    matches!(key, BODY_ACTIONS | BODY_MATRIX | BODY_RELIABILITY | BODY_FATIGUE)
}

/// 🖼️ The body of a signature window; an unknown key renders nothing but the shared unknown-body notice.
pub fn render(key: &str, cx: &Cx, document: &semio_s_artifact_norm_en1990_model::En1990Snapshot, report: &semio_s_plugin_norm_compliance::CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    match key {
        BODY_ACTIONS => actions::render(cx, document, windows),
        BODY_MATRIX => combination_matrix::render(cx, document, report, windows),
        BODY_RELIABILITY => reliability_panel::render(cx, document, report, windows),
        BODY_FATIGUE => fatigue_spectra::render(cx, document, report, windows),
        other => semio_s_plugin_norm_app_surface::render_unknown_body(other, cx.locale),
    }
}
//#endregion 🔖️Workspace

#[path = "⚓️actions/🦀️.rs"]
pub mod actions;
#[path = "🧮️combination-matrix/🦀️.rs"]
pub mod combination_matrix;
#[path = "🔄️fatigue-spectra/🦀️.rs"]
pub mod fatigue_spectra;
#[path = "🛡️reliability-panel/🦀️.rs"]
pub mod reliability_panel;
