//! 🖐️ The handcrafted DIN EN 16798 workspace shared by the editor and the viewer: the modes Rooms (Räume), Comfort (Behaglichkeit) and Ventilation (Lüftung), the window tree of each mode and device class, and the three signature windows (room table by comfort category I to IV, adaptive comfort chart, ventilation rate calculator). The viewer passes no controller, so the same rows read as text.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, handcrafted_panels, render_signature_window}`; edits go through the `setField`, `insertItem`, `removeItem` and `applyRemedy` commands of the editor.

use semio_framework_value::{DslValue, ToValue};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, ViewModel};
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, ZoneDocument};
use semio_s_plugin_norm_app_surface::handcrafted_panels::status_word;
use semio_s_plugin_norm_app_surface::{blocks, NormFieldMetaFn, SignatureContext, Workspace};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, UnitSystem};
use semio_ui_locale::Locale;

//#region 🔖️Ids
pub const VARIANT: &str = "din16798";
pub const INTERACTION_DOMAIN: &str = "norm.din16798";
pub const MODE_ROOMS: &str = "rooms";
pub const MODE_COMFORT: &str = "comfort";
pub const MODE_VENTILATION: &str = "ventilation";
pub const ROOM_TABLE: &str = "room-table";
pub const COMFORT_CHART: &str = "comfort-chart";
pub const VENTILATION: &str = "ventilation";
const PROPERTIES: &str = "properties";
const OUTLINER: &str = "outliner";
const VIEWPORT: &str = "viewport";
const DIAGRAMS: &str = "diagrams";

/// 🪟️ The signature windows with their title and icon, in mode order.
pub const SIGNATURE: [(&str, (&str, &str), &str); 3] = [
    (ROOM_TABLE, ("Rooms by comfort category", "Räume nach Komfortkategorie"), "list-tree"),
    (COMFORT_CHART, ("Adaptive comfort chart", "Adaptives Komfortdiagramm"), "chart-line"),
    (VENTILATION, ("Ventilation rate calculator", "Lüftungsraten-Rechner"), "gauge"),
];
//#endregion 🔖️Ids

//#region 🔖️Workspace
/// 🧭️ The workspace of the editor (`editor`) or of the read-only viewer: rooms first, then their thermal comfort, then the ventilation that serves them.
pub fn workspace(editor: bool) -> Workspace {
    Workspace {
        variant: VARIANT,
        modes: vec![
            blocks::docked(!editor, MODE_ROOMS, "Rooms", "Räume", "layers", ROOM_TABLE, &[VIEWPORT], &[PROPERTIES, OUTLINER]),
            blocks::docked(!editor, MODE_COMFORT, "Comfort", "Behaglichkeit", "chart-line", COMFORT_CHART, &[], &[OUTLINER, PROPERTIES]),
            blocks::docked(!editor, MODE_VENTILATION, "Ventilation", "Lüftung", "gauge", VENTILATION, &[DIAGRAMS], &[PROPERTIES, OUTLINER]),
        ],
    }
}
//#endregion 🔖️Workspace

//#region 🔖️Render
/// 🎛️ What every signature window reads: the document, its settled report, the controller of the editor (`None` in the viewer), the field labels both apps share, the locale and the entity the windows follow.
#[derive(Clone, Copy)]
pub struct Cx<'a> {
    pub document: &'a Din16798Snapshot,
    pub report: &'a CheckReport,
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
    pub focus: Option<&'a str>,
}

fn base_of(id: &str) -> &str {
    id.split(['#', ':']).next().unwrap_or(id)
}

impl<'a> Cx<'a> {
    /// 🗣️ English or German text.
    pub fn say(&self, en: &str, de: &str) -> String {
        semio_s_plugin_norm_app_surface::chrome(en, de, self.locale)
    }

    /// 🔢️ A number to `precision` places in the decimal notation of the locale.
    pub fn num(&self, value: f64, precision: u16) -> String {
        semio_s_plugin_norm_app_surface::format_number(value, precision, self.locale)
    }

    /// 🧭️ The signature context over the document tree and the tree windows of the body.
    pub fn signature<'t>(&self, tree: &'t DslValue, windows: &'t TreeWindows<'t>) -> SignatureContext<'t> {
        SignatureContext { tree, controller: self.controller, meta_fn: self.meta_fn, locale: self.locale, system: UnitSystem::Engineering, windows }
    }

    /// 🎯️ The room the windows follow: the focused one, else the first.
    pub fn zone(&self) -> Option<&'a ZoneDocument> {
        let focused = self.focus.and_then(|id| self.document.zones.iter().find(|zone| zone.id == base_of(id)));
        focused.or_else(|| self.document.zones.first())
    }

    /// 🔎️ The check with `id`.
    pub fn check(&self, id: &str) -> Option<&'a CheckResult> {
        self.report.checks.iter().find(|check| check.id == id)
    }

    /// 🔎️ The checks of a room, the governing one first (see `verdict_cmp`).
    pub fn checks_of(&self, zone: &ZoneDocument) -> Vec<&'a CheckResult> {
        let mut found: Vec<&CheckResult> = self.report.checks.iter().filter(|check| check.subject.entity_id == zone.id).collect();
        found.sort_by(|a, b| b.verdict_cmp(a));
        found
    }

    /// ✅️ One verification line: status as glyph and word, the title and the utilisation in percent.
    pub fn check_line(&self, check: &CheckResult) -> String {
        let utilisation = check.rated_utilisation().map_or_else(String::new, |ratio| format!(" · {}", semio_s_plugin_norm_app_surface::utilisation_percent_text(ratio, self.locale)));
        format!("{} · {}{utilisation}", status_word(check.status, self.locale), check.title.resolve(&self.locale))
    }

    /// 🏷️ The expectation level of a comfort category number 1 to 4.
    pub fn expectation(&self, category: u8) -> String {
        match category {
            1 => self.say("high expectation", "hohe Erwartung"),
            2 => self.say("normal expectation", "normale Erwartung"),
            3 => self.say("moderate expectation", "mäßige Erwartung"),
            _ => self.say("low expectation", "geringe Erwartung"),
        }
    }
}

/// 📐️ The path of a field of the room `zone`.
pub fn zone_path(zone: &str, field: &str) -> String {
    format!("zones[id={zone}].{field}")
}

/// ⚖️ The verdict of one verification as a row with its status word, followed by its `applyRemedy` chips in the editor.
pub fn verdict_rows(cx: &Cx<'_>, base: &str, check: &CheckResult) -> UiAssemblyResult<Vec<BuiltNode>> {
    let id = format!("{base}.verdict.{}", check.id);
    let mut rows = vec![semio_s_plugin_norm_app_surface::signature_table_row(id.clone(), &check.title.resolve(&cx.locale), &[cx.check_line(check)])?];
    rows.extend(semio_s_plugin_norm_app_surface::remedy_chip_rows(&id, check, cx.locale, cx.controller, cx.meta_fn)?);
    Ok(rows)
}

/// 🪟️ The body of the signature window `body`, `None` when `body` is none of them.
pub fn render(editor: bool, body: &str, cx: &Cx<'_>, view: &ViewModel) -> Option<UiAssemblyResult<BuiltNode>> {
    let role = SIGNATURE.iter().map(|(role, ..)| *role).find(|role| blocks::body_key(VARIANT, !editor, role) == body)?;
    let tree = cx.document.to_value();
    let windows = TreeWindows::for_body(view, body);
    Some(match role {
        ROOM_TABLE => windows::room_table::render(cx, &tree, body, &windows),
        COMFORT_CHART => windows::comfort_chart::render(cx, &tree, body, &windows),
        _ => windows::ventilation::render(cx, &tree, body, &windows),
    })
}

/// 🪟️ Whether `body` is the body key of a signature window of the editor or the viewer.
pub fn is_signature_body(editor: bool, body: &str) -> bool {
    SIGNATURE.iter().any(|(role, ..)| blocks::body_key(VARIANT, !editor, role) == body)
}
//#endregion 🔖️Render

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    use super::{Cx, ZoneDocument};

    fn room_name(cx: &Cx<'_>, zone: &ZoneDocument) -> String {
        let name = semio_s_artifact_norm_din16798_scene::room_name(zone);
        cx.say(&name.en, &name.de)
    }

    #[path = "🪟️windows/🌡️comfort-chart/🦀️.rs"]
    pub mod comfort_chart;
    #[path = "🪟️windows/🏠️room-table/🦀️.rs"]
    pub mod room_table;
    #[path = "🪟️windows/🌬️ventilation/🦀️.rs"]
    pub mod ventilation;
}
//#endregion 🪢️Mounts

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
//#endregion 🧪️SelectionCases
