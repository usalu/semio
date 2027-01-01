//! 📊️ The report table: the figures of the layout and every broken rule.

use crate::editor::nest2d::tools::nest::Nest2dRunView;
use crate::scene::tables::{report_rows, table, REPORT_COLUMNS};
use crate::Nest2dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest2d-report";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.report";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Report", "Bericht"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "table".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}

/// 🖼️ The report table.
pub fn render(document: &Nest2dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_live(document, None, locale)
}

/// 📡️ Reports published solver metrics during a run and the document report when idle.
pub fn render_live(document: &Nest2dSnapshot, run: Option<&Nest2dRunView>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let rows = run.map_or_else(|| report_rows(document, locale), |run| live_rows(document, run, locale));
    table(WINDOW, locale, ("Nesting report", "Verschachtelungsbericht"), &REPORT_COLUMNS, rows, None)
}

pub(super) fn live_rows(document: &Nest2dSnapshot, run: &Nest2dRunView, locale: Locale) -> Vec<(String, Vec<String>)> {
    let say = |en, de| semio_plugin::surface_name(locale, en, de).to_string();
    let phase = match run.phase.as_str() {
        _ if run.refusal.as_deref() == Some("curve-tolerance-budget") => say(
            "Increase the curve tolerance or simplify the outline",
            "Kurventoleranz erhöhen oder Kontur vereinfachen",
        ),
        _ if run.refusal.is_some() => say("Input needs attention", "Eingaben prüfen"),
        "preparing" => say("Preparing shapes", "Formen werden vorbereitet"),
        "warming" => say("Preparing placements", "Platzierungen werden vorbereitet"),
        "constructing" => say("Placing parts", "Teile werden platziert"),
        "improving" => say("Improving layout", "Anordnung wird verbessert"),
        "compressing" => say("Compacting layout", "Anordnung wird verdichtet"),
        "done" => say("Finished", "Fertig"),
        _ => say("Preparing", "Vorbereitung"),
    };
    if let Some(plan) = document.rules.linear.as_ref() {
        let preparing = matches!(run.phase.as_str(), "preparing" | "warming");
        let work = if preparing { run.work_units.to_string() } else { format!("{} / {}", run.work_units, plan.elements.len()) };
        let label = if preparing { say("Prepared rows", "Vorbereitete Zeilen") } else { say("Processed elements", "Verarbeitete Elemente") };
        let mut rows = vec![
            ("phase".into(), vec![say("Solver status", "Status der Optimierung"), phase]),
            ("work".into(), vec![label, work]),
        ];
        if let Some(frame) = run.linear.as_ref() {
            rows.extend(crate::scene::tables::linear_report_rows(plan, Some(frame), locale));
        }
        return rows;
    }
    let work = match document.rules.work_limit {
        None => run.work_units.to_string(),
        Some(limit) => format!("{} / {limit}", run.work_units),
    };
    [
        ("phase", say("Solver status", "Status der Optimierung"), phase),
        ("work", say("Work units", "Arbeitsschritte"), work),
        ("placed", say("Best placed copies", "Platzierte Stücke im besten Ergebnis"), run.placed.to_string()),
        ("unplaced", say("Unplaced copies", "Nicht platzierte Stücke"), run.unplaced.to_string()),
        ("used-stock", say("Used sheets", "Belegte Tafeln"), run.used_stock.to_string()),
        ("utilisation", say("Best utilisation", "Beste Auslastung"), format!("{:.1} %", run.utilisation * 100.0)),
        ("used-length", say("Used length", "Genutzte Länge"), format!("{:.1} mm", run.used_length)),
        ("conflicts", say("Active conflicts", "Aktuelle Konflikte"), run.conflicts.len().to_string()),
    ].into_iter().map(|(id, name, value)| (id.to_string(), vec![name, value])).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
