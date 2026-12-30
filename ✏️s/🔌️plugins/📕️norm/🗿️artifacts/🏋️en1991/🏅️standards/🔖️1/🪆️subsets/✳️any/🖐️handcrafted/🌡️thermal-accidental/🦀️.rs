//! 🌡️ EN 1991-1-5 and 1-7 window: the shade air temperatures T_max, T_min and the initial temperature T₀, the thermal sections of the deck with their expansion length and depth, and the accidental impact actions with their mass and speed, rows added and removed through the event-sourced list commands.

use super::{diagram_set, insert_row, list_entry, listing, number_row, present, remove_row, row_value, table_row, Cx, EntryRow, BODY_THERMAL};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1991_model::{En1991Snapshot, ImpactAction, ThermalSection};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, SignatureSection, UnitDisplay, UnitId};
use semio_s_plugin_norm_compliance::CheckReport;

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

fn section_rows<'r>(cx: &'r Cx, index: usize, section: &'r ThermalSection) -> Vec<EntryRow<'r>> {
    let id = move |part: &str| format!("thermal.section.{}.{part}", section.id);
    let path = move |field: &str| format!("thermalSections[id={}].{field}", section.id);
    let mut rows: Vec<EntryRow<'r>> = vec![
        Box::new(move || number_row(cx, &id("deck"), &cx.say("Deck type (1 steel … 5 concrete beam)", "Überbauart (1 Stahl … 5 Betonbalken)"), &path("deckType"), f64::from(section.deck_type), &UnitDisplay::plain(), 0, Some((1.0, 5.0)))),
        Box::new(move || number_row(cx, &id("surfacing"), &cx.say("Surfacing (0 none … 4 150 mm)", "Belag (0 keiner … 4 150 mm)"), &path("surfacing"), f64::from(section.surfacing), &UnitDisplay::plain(), 0, Some((0.0, 4.0)))),
        Box::new(move || number_row(cx, &id("length"), &cx.say("Expansion length L [m]", "Dehnlänge L [m]"), &path("length"), section.length, &UnitDisplay::plain(), 1, Some((0.0, 2000.0)))),
        Box::new(move || number_row(cx, &id("depth"), &cx.say("Section depth h [m]", "Querschnittshöhe h [m]"), &path("depth"), section.depth, &UnitDisplay::plain(), 2, Some((0.0, 20.0)))),
    ];
    if cx.controller.is_some() {
        rows.push(Box::new(move || present(remove_row(cx, &id("remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), section.id), "thermalSections", index)?)));
    }
    rows
}

fn impact_rows<'r>(cx: &'r Cx, index: usize, impact: &'r ImpactAction) -> Vec<EntryRow<'r>> {
    let id = move |part: &str| format!("thermal.impact.{}.{part}", impact.id);
    let path = move |field: &str| format!("impactActions[id={}].{field}", impact.id);
    let mut rows: Vec<EntryRow<'r>> = vec![
        Box::new(move || number_row(cx, &id("mass"), &format!("m [kg] — {}", impact.id), &path("mass"), impact.mass, &UnitDisplay::plain(), 0, Some((0.0, 1.0e8)))),
        Box::new(move || number_row(cx, &id("speed"), &format!("v [m/s] — {}", impact.id), &path("speed"), impact.speed, &UnitDisplay::plain(), 1, Some((0.0, 100.0)))),
    ];
    if cx.controller.is_some() {
        rows.push(Box::new(move || present(remove_row(cx, &id("remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), impact.id), "impactActions", index)?)));
    }
    rows
}

fn add_section(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Option<BuiltNode>> {
    let section_id = fresh_id("thermal-section", |id| document.thermal_sections.iter().any(|section| section.id == id));
    let section = row_value(vec![("id", ui_value_text(&section_id)?), ("deckType", UiValue::Number(1.0)), ("surfacing", UiValue::Number(1.0)), ("length", UiValue::Number(1.0)), ("depth", UiValue::Number(1.0)), ("alphaMicro", UiValue::Number(12.0)), ("assumedRange", UiValue::Number(0.0))])?;
    insert_row(cx, "thermal.section.add", &cx.say("Add thermal section", "Temperaturquerschnitt hinzufügen"), "thermalSections", document.thermal_sections.len(), Some(section))
}

/// 🧱️ The sections of the window: the air temperatures, the list of all thermal sections and the list of all impact actions.
pub fn sections<'r>(cx: &'r Cx, document: &'r En1991Snapshot, windows: &'r TreeWindows<'_>) -> UiAssemblyResult<Vec<SignatureSection<'r>>> {
    let air = SignatureGroup { key: "thermal.air".into(), title: cx.say("Air temperatures (EN 1991-1-5, 5)", "Lufttemperaturen (EN 1991-1-5, 5)"), rows: air_rows(cx, document)? };
    let sections = listing(
        cx,
        "thermal.sections",
        cx.say("Thermal sections (6)", "Temperaturquerschnitte (6)"),
        document.thermal_sections.len(),
        move |index| {
            let section = &document.thermal_sections[index];
            list_entry(windows, &format!("thermal.section.{}", section.id), format!("{} {}", cx.say("Section", "Querschnitt"), section.id), index, &section_rows(cx, index, section))
        },
        move || add_section(cx, document),
    );
    let impacts = listing(
        cx,
        "thermal.impacts",
        cx.say("Accidental impact (EN 1991-1-7, 4)", "Außergewöhnlicher Anprall (EN 1991-1-7, 4)"),
        document.impact_actions.len(),
        move |index| {
            let impact = &document.impact_actions[index];
            list_entry(windows, &format!("thermal.impact.{}", impact.id), format!("{} {}", cx.say("Impact", "Anprall"), impact.id), index, &impact_rows(cx, index, impact))
        },
        move || insert_row(cx, "thermal.impact.add", &cx.say("Add impact action", "Anpralllast hinzufügen"), "impactActions", document.impact_actions.len(), None),
    );
    Ok(vec![air.into(), sections, impacts])
}

/// 🪟️ The thermal and accidental window body.
pub fn render(cx: &Cx, document: &En1991Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let counted = |count: usize, one: &str, many: &str| format!("{count} {}", if count == 1 { one } else { many });
    let (sections_held, impacts_held) = (document.thermal_sections.len(), document.impact_actions.len());
    let alternative = cx.say(
        &format!("Shade air temperatures from {} to {} °C, {} and {}.", cx.number(document.t_min, 1), cx.number(document.t_max, 1), counted(sections_held, "thermal section", "thermal sections"), counted(impacts_held, "impact action", "impact actions")),
        &format!("Lufttemperaturen im Schatten von {} bis {} °C, {} und {}.", cx.number(document.t_min, 1), cx.number(document.t_max, 1), counted(sections_held, "Temperaturquerschnitt", "Temperaturquerschnitte"), counted(impacts_held, "Anpralllast", "Anpralllasten")),
    );
    let drawings = pick_diagrams(&diagram_set(document, report), &["section:", "impact:", "fire:", "gas-explosion:"]);
    render_signature_window(BODY_THERMAL, &cx.say("Thermal and accidental actions", "Temperatur und außergewöhnliche Einwirkungen"), &alternative, sections(cx, document, windows)?, &drawings, cx.controller, windows, cx.locale)
}
