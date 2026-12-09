//! 🌡️ EN 1991-1-5 and 1-7 window: the shade air temperatures T_max, T_min and the initial temperature T₀, the thermal sections of the deck with their expansion length and depth, and the accidental impact actions with their mass and speed, rows added and removed through the event-sourced list commands.

use super::{diagram_set, insert_row, number_row, remove_row, row_value, table_row, Cx, BODY_THERMAL};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1991_model::{En1991Snapshot, ImpactAction, ThermalSection};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, UnitDisplay, UnitId};
use semio_s_plugin_norm_compliance::CheckReport;

const SECTION_CAP: usize = 4;
const IMPACT_CAP: usize = 4;

fn fresh_id(prefix: &str, taken: impl Fn(&str) -> bool) -> String {
    (1..).map(|n| format!("{prefix}-{n}")).find(|id| !taken(id)).unwrap_or_else(|| prefix.to_owned())
}

/// 🌡️ The uniform temperature range T_max − T_min of the shade air temperatures in K.
pub fn temperature_range(document: &En1991Snapshot) -> f64 {
    document.t_max - document.t_min
}

fn air_rows(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let celsius = UnitDisplay::between(UnitId::Celsius, UnitId::Celsius);
    Ok(vec![
        number_row(cx, "thermal.tmax", "T_max [°C]", "tMax", document.t_max, &celsius, 1, Some((-50.0, 80.0)))?,
        number_row(cx, "thermal.tmin", "T_min [°C]", "tMin", document.t_min, &celsius, 1, Some((-80.0, 50.0)))?,
        number_row(cx, "thermal.t0", "T₀ [°C]", "t0", document.t_0, &celsius, 1, Some((-20.0, 40.0)))?,
        table_row("thermal.range".into(), "T_max − T_min", &[format!("{} K", cx.number(temperature_range(document), 1))])?,
    ])
}

fn section_rows(cx: &Cx, index: usize, section: &ThermalSection) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let id = format!("thermal.section.{}", section.id);
    let path = format!("thermalSections[id={}]", section.id);
    let mut rows = vec![
        number_row(cx, &format!("{id}.deck"), &cx.say("Deck type (1 steel … 5 concrete beam)", "Überbauart (1 Stahl … 5 Betonbalken)"), &format!("{path}.deckType"), f64::from(section.deck_type), &plain, 0, Some((1.0, 5.0)))?,
        number_row(cx, &format!("{id}.surfacing"), &cx.say("Surfacing (0 none … 4 150 mm)", "Belag (0 keiner … 4 150 mm)"), &format!("{path}.surfacing"), f64::from(section.surfacing), &plain, 0, Some((0.0, 4.0)))?,
        number_row(cx, &format!("{id}.length"), &cx.say("Expansion length L [m]", "Dehnlänge L [m]"), &format!("{path}.length"), section.length, &plain, 1, Some((0.0, 2000.0)))?,
        number_row(cx, &format!("{id}.depth"), &cx.say("Section depth h [m]", "Querschnittshöhe h [m]"), &format!("{path}.depth"), section.depth, &plain, 2, Some((0.0, 20.0)))?,
    ];
    rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), section.id), "thermalSections", index)?);
    Ok(rows)
}

fn impact_rows(cx: &Cx, index: usize, impact: &ImpactAction) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let id = format!("thermal.impact.{}", impact.id);
    let path = format!("impactActions[id={}]", impact.id);
    let mut rows = vec![
        number_row(cx, &format!("{id}.mass"), &format!("m [kg] — {}", impact.id), &format!("{path}.mass"), impact.mass, &plain, 0, Some((0.0, 1.0e8)))?,
        number_row(cx, &format!("{id}.speed"), &format!("v [m/s] — {}", impact.id), &format!("{path}.speed"), impact.speed, &plain, 1, Some((0.0, 100.0)))?,
    ];
    rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), impact.id), "impactActions", index)?);
    Ok(rows)
}

/// 🧱️ The groups of the window: the air temperatures, the thermal sections, the impact actions.
pub fn groups(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let mut sections = Vec::new();
    for (index, section) in document.thermal_sections.iter().enumerate().take(SECTION_CAP) {
        sections.extend(section_rows(cx, index, section)?);
    }
    let section_id = fresh_id("thermal-section", |id| document.thermal_sections.iter().any(|section| section.id == id));
    let section = row_value(vec![("id", ui_value_text(&section_id)?), ("deckType", UiValue::Number(1.0)), ("surfacing", UiValue::Number(1.0)), ("length", UiValue::Number(1.0)), ("depth", UiValue::Number(1.0)), ("alphaMicro", UiValue::Number(1.0)), ("assumedRange", UiValue::Number(0.0))])?;
    sections.extend(insert_row(cx, "thermal.section.add", &cx.say("Add thermal section", "Temperaturquerschnitt hinzufügen"), "thermalSections", document.thermal_sections.len(), Some(section))?);
    let mut impacts = Vec::new();
    for (index, impact) in document.impact_actions.iter().enumerate().take(IMPACT_CAP) {
        impacts.extend(impact_rows(cx, index, impact)?);
    }
    impacts.extend(insert_row(cx, "thermal.impact.add", &cx.say("Add impact action", "Anpralllast hinzufügen"), "impactActions", document.impact_actions.len(), None)?);
    Ok(vec![
        SignatureGroup { key: "thermal.air".into(), title: cx.say("Air temperatures (EN 1991-1-5, 5)", "Lufttemperaturen (EN 1991-1-5, 5)"), rows: air_rows(cx, document)? },
        SignatureGroup { key: "thermal.sections".into(), title: cx.say("Thermal sections (6)", "Temperaturquerschnitte (6)"), rows: sections },
        SignatureGroup { key: "thermal.impacts".into(), title: cx.say("Accidental impact (EN 1991-1-7, 4)", "Außergewöhnlicher Anprall (EN 1991-1-7, 4)"), rows: impacts },
    ])
}

/// 🪟️ The thermal and accidental window body.
pub fn render(cx: &Cx, document: &En1991Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let alternative = cx.say(
        &format!("Shade air temperatures from {} to {} °C, {} thermal sections and {} impact actions.", cx.number(document.t_min, 1), cx.number(document.t_max, 1), document.thermal_sections.len(), document.impact_actions.len()),
        &format!("Lufttemperaturen im Schatten von {} bis {} °C, {} Temperaturquerschnitte und {} Anpralllasten.", cx.number(document.t_min, 1), cx.number(document.t_max, 1), document.thermal_sections.len(), document.impact_actions.len()),
    );
    let drawings = pick_diagrams(&diagram_set(document, report), &["section:", "impact:", "fire:", "gas-explosion:"]);
    render_signature_window(BODY_THERMAL, &cx.say("Thermal and accidental actions", "Temperatur und außergewöhnliche Einwirkungen"), &alternative, groups(cx, document)?, &drawings, cx.controller, windows, cx.locale)
}
