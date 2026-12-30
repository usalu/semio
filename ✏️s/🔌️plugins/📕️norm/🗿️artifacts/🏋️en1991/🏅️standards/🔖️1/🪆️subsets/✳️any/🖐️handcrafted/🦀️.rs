//! 🖐️ EN 1991 handcrafted workspace: the modes Imposed, Snow, Wind and Thermal and accidental, their window trees per device class and the signature windows (imposed category table, snow roof with μ₁/μ₂ and zone, wind pressure zones A–J with c_pe, thermal and accidental actions). One source for the app and the read-only app: a window edits through the existing event-sourced commands when it is given a controller and only reads without one.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, handcrafted_panels, render_signature_window}`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_plugin_norm_app_surface::blocks::{joined, mobile, one, tabs};
use semio_s_plugin_norm_app_surface::{named_entries, signature_entry, ui_error, SignatureSection, Workspace, WorkspaceMode};

//#region 🔖️Ids
pub const VARIANT: &str = "en1991";
pub const MODE_IMPOSED: &str = "imposed";
pub const MODE_SNOW: &str = "snow";
pub const MODE_WIND: &str = "wind";
pub const MODE_THERMAL: &str = "thermal-accidental";
pub const ROLE_IMPOSED: &str = "imposed-categories";
pub const ROLE_SNOW: &str = "snow-roof";
pub const ROLE_WIND: &str = "wind-zones";
pub const ROLE_THERMAL: &str = "thermal-accidental";
pub const BODY_IMPOSED: &str = "norm.en1991.play.imposed-categories";
pub const BODY_SNOW: &str = "norm.en1991.play.snow-roof";
pub const BODY_WIND: &str = "norm.en1991.play.wind-zones";
pub const BODY_THERMAL: &str = "norm.en1991.play.thermal-accidental";
//#endregion 🔖️Ids

//#region 🔖️Rows
#[path = "../../../../../../🖐️handcrafted-rows/🦀️.rs"]
mod rows;
pub use rows::*;

/// 🧱️ One row of a list entry, built only when the window shows it.
pub type EntryRow<'r> = Box<dyn Fn() -> UiAssemblyResult<BuiltNode> + 'r>;

/// 🗂️ One entry of a document list as a disclosure over its `rows`; the first entry starts open.
pub fn list_entry(windows: &TreeWindows<'_>, id: &str, title: String, index: usize, rows: &[EntryRow<'_>]) -> UiAssemblyResult<BuiltNode> {
    signature_entry(windows, id, title, index == 0, rows.len(), |slot| rows[slot]())
}

/// 📜️ The scrolling list of all `total` entries of a document list, followed by the row that inserts one while the window edits.
pub fn listing<'r>(cx: &Cx, key: &str, title: String, total: usize, entry: impl Fn(usize) -> UiAssemblyResult<BuiltNode> + 'r, add: impl Fn() -> UiAssemblyResult<Option<BuiltNode>> + 'r) -> SignatureSection<'r> {
    let rows = total + usize::from(cx.controller.is_some());
    SignatureSection::listed(key.to_owned(), title, rows, move |index| if index < total { entry(index) } else { present(add()?) })
}

/// ➕️ The node of a row that exists only while the window edits.
pub fn present(row: Option<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    row.ok_or_else(|| ui_error("ui.node.child"))
}

/// ↔️ The rows that step the text at `path` to the previous and the next value; none while the window only reads.
pub fn step_rows<'r>(cx: &'r Cx, id: String, path: String, (before, after): (Option<String>, Option<String>)) -> Vec<EntryRow<'r>> {
    let step = |before: Option<String>, after: Option<String>| -> EntryRow<'r> {
        let (id, path) = (id.clone(), path.clone());
        Box::new(move || present(action_pair(cx, &id, &path, before.clone(), after.clone())?.pop()))
    };
    if cx.controller.is_none() { return Vec::new(); }
    [before.map(|value| step(Some(value), None)), after.map(|value| step(None, Some(value)))].into_iter().flatten().collect()
}

/// 📝️ The first entries of a list in words and how many more the window lists; a dash for an empty list.
pub fn listed_words(cx: &Cx, total: usize, entry: impl Fn(usize) -> String) -> String {
    if total == 0 { "–".to_owned() } else { named_entries(total, "; ", ("in the list below", "in der Liste unten"), cx.locale, entry) }
}
//#endregion 🔖️Rows

//#region 🔖️Workspace
/// 📈️ Every diagram of the document, memoised per document revision like the diagrams window; the signature windows pick their drawings out of it.
pub fn diagram_set(document: &semio_s_artifact_norm_en1991_model::En1991Snapshot, report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<semio_s_plugin_norm_structural_scene::Diagram2d> {
    semio_s_plugin_norm_structural_scene::projection::memo_diagrams(VARIANT, document, report, "\u{0}", || semio_s_artifact_norm_en1991_scene::diagrams(document, report, None)).to_vec()
}

fn imposed(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::new(
        MODE_IMPOSED, "Imposed loads", "Nutzlasten", "layers", &[ROLE_IMPOSED],
        joined(true, vec![
            (0.40, Some(joined(false, vec![(0.65, one(viewer, ROLE_IMPOSED)), (0.35, one(viewer, "properties"))]))),
            (0.30, Some(joined(false, vec![(0.55, one(viewer, "diagrams")), (0.45, one(viewer, "viewport"))]))),
            (0.30, Some(joined(false, vec![(0.6, one(viewer, "checks")), (0.4, one(viewer, "outliner"))]))),
        ]),
        joined(true, vec![(0.6, tabs(viewer, &[ROLE_IMPOSED, "diagrams"])), (0.4, tabs(viewer, &["checks", "properties", "viewport", "outliner"]))]),
        mobile(viewer, &[ROLE_IMPOSED, "checks", "diagrams", "properties", "viewport", "outliner"], ROLE_IMPOSED),
    )
}

fn snow(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::new(
        MODE_SNOW, "Snow", "Schnee", "snowflake", &[ROLE_SNOW],
        joined(true, vec![
            (0.34, Some(joined(false, vec![(0.7, one(viewer, ROLE_SNOW)), (0.3, one(viewer, "properties"))]))),
            (0.40, Some(joined(false, vec![(0.6, one(viewer, "diagrams")), (0.4, one(viewer, "viewport"))]))),
            (0.26, Some(joined(false, vec![(0.6, one(viewer, "checks")), (0.4, one(viewer, "outliner"))]))),
        ]),
        joined(false, vec![(0.55, tabs(viewer, &[ROLE_SNOW, "diagrams"])), (0.45, tabs(viewer, &["checks", "viewport", "properties", "outliner"]))]),
        mobile(viewer, &[ROLE_SNOW, "diagrams", "checks", "viewport", "properties", "outliner"], ROLE_SNOW),
    )
}

fn wind(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::new(
        MODE_WIND, "Wind", "Wind", "wind", &[ROLE_WIND],
        joined(true, vec![
            (0.30, Some(joined(false, vec![(0.7, one(viewer, ROLE_WIND)), (0.3, one(viewer, "properties"))]))),
            (0.42, Some(joined(false, vec![(0.55, one(viewer, "viewport")), (0.45, one(viewer, "diagrams"))]))),
            (0.28, Some(joined(false, vec![(0.6, one(viewer, "checks")), (0.4, one(viewer, "outliner"))]))),
        ]),
        joined(true, vec![(0.55, tabs(viewer, &[ROLE_WIND, "viewport", "diagrams"])), (0.45, tabs(viewer, &["checks", "properties", "outliner"]))]),
        mobile(viewer, &[ROLE_WIND, "viewport", "diagrams", "checks", "properties", "outliner"], ROLE_WIND),
    )
}

fn thermal(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::new(
        MODE_THERMAL, "Thermal and accidental", "Temperatur und außergewöhnlich", "flame", &[ROLE_THERMAL],
        joined(true, vec![
            (0.36, Some(joined(false, vec![(0.7, one(viewer, ROLE_THERMAL)), (0.3, tabs(viewer, &["properties", "outliner"]))]))),
            (0.34, Some(joined(false, vec![(0.65, one(viewer, "diagrams")), (0.35, one(viewer, "viewport"))]))),
            (0.30, one(viewer, "checks")),
        ]),
        joined(true, vec![(0.6, tabs(viewer, &[ROLE_THERMAL, "diagrams"])), (0.4, tabs(viewer, &["checks", "viewport", "properties", "outliner"]))]),
        mobile(viewer, &[ROLE_THERMAL, "diagrams", "checks", "viewport", "properties", "outliner"], ROLE_THERMAL),
    )
}

/// 🖐️ The workspace of the app (`viewer` false) or of the read-only app (`viewer` true, without the outliner and properties windows it does not declare).
pub fn workspace(viewer: bool) -> Workspace {
    Workspace { variant: VARIANT, modes: vec![imposed(viewer), snow(viewer), wind(viewer), thermal(viewer)] }
}

/// 🪟️ The window kinds of the signature windows, labelled in the vocabulary of the standard.
pub fn window_definitions() -> Vec<WindowKindDefinition> {
    semio_s_plugin_norm_app_surface::blocks::window_definitions(
        VARIANT,
        false,
        &[
            (ROLE_IMPOSED, ("Imposed load categories", "Nutzlastkategorien"), "layers"),
            (ROLE_SNOW, ("Snow on the roof", "Schnee auf dem Dach"), "snowflake"),
            (ROLE_WIND, ("Wind pressure zones", "Winddruckzonen"), "wind"),
            (ROLE_THERMAL, ("Thermal and accidental actions", "Temperatur und außergewöhnliche Einwirkungen"), "flame"),
        ],
    )
}

/// 🔎️ Whether a body key is one of the signature windows.
pub fn is_body(key: &str) -> bool {
    matches!(key, BODY_IMPOSED | BODY_SNOW | BODY_WIND | BODY_THERMAL)
}

/// 🖼️ The body of a signature window; an unknown key renders the shared unknown-body notice.
pub fn render(key: &str, cx: &Cx, document: &semio_s_artifact_norm_en1991_model::En1991Snapshot, report: &semio_s_plugin_norm_compliance::CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    match key {
        BODY_IMPOSED => imposed_categories::render(cx, document, report, windows),
        BODY_SNOW => snow_roof::render(cx, document, report, windows),
        BODY_WIND => wind_zones::render(cx, document, report, windows),
        BODY_THERMAL => thermal_accidental::render(cx, document, report, windows),
        other => semio_s_plugin_norm_app_surface::render_unknown_body(other, cx.locale),
    }
}
//#endregion 🔖️Workspace

//#region 🪢️Mounts
#[path = "🏢️imposed-categories/🦀️.rs"]
pub mod imposed_categories;
#[path = "❄️snow-roof/🦀️.rs"]
pub mod snow_roof;
#[path = "🌬️wind-zones/🦀️.rs"]
pub mod wind_zones;
#[path = "🌡️thermal-accidental/🦀️.rs"]
pub mod thermal_accidental;
//#endregion 🪢️Mounts
