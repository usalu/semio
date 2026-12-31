//! 📊️ The report table: fill, mass and balance per container and every broken rule.

use super::super::tools::nest::Nest3dVolumeMeasurement;
use crate::scene::tables::{report_rows_with_children, table, REPORT_COLUMNS};
use crate::Nest3dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-report";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.report";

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

fn range_text(lower: f64, upper: f64) -> String {
    if upper >= 1.0 { return format!("{:.0}–{:.0}", lower.floor(), upper.ceil()); }
    let lower = (lower * 1000.0).next_down().floor().max(0.0) / 1000.0;
    let upper = if upper == 0.0 { 0.0 } else { (upper * 1000.0).next_up().ceil() / 1000.0 };
    format!("{lower:.3}–{upper:.3}")
}

/// 📊️ Published live counts and best-layout figures without recomputing the saved document.
pub fn run_rows(run: &super::super::tools::nest::Nest3dRunView, locale: Locale) -> Vec<(String, Vec<String>)> {
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de).to_string();
    let total = u64::from(run.placed) + u64::from(run.unplaced);
    let live = run.live.len() as u64;
    let mut rows = vec![
        ("live-placed".into(), vec![say("Live placed copies", "Aktuell platzierte Stücke"), live.to_string()]),
        ("live-unplaced".into(), vec![say("Live unplaced copies", "Aktuell nicht platzierte Stücke"), total.saturating_sub(live).to_string()]),
        ("best-placed".into(), vec![say("Best placed copies", "Bestes Ergebnis: platzierte Stücke"), run.placed.to_string()]),
        ("best-unplaced".into(), vec![say("Best unplaced copies", "Bestes Ergebnis: nicht platzierte Stücke"), run.unplaced.to_string()]),
        ("best-containers".into(), vec![say("Best used containers", "Bestes Ergebnis: belegte Behälter"), run.used_containers.to_string()]),
        ("best-mass".into(), vec![say("Best total mass", "Bestes Ergebnis: Gesamtmasse"), format!("{:.1} kg", run.containers.iter().map(|cargo| cargo.mass).sum::<f64>())]),
    ];
    if let Some(target) = run.target_volume {
        rows.insert(0, ("subset-volume".into(), vec![say("Best packed volume / target", "Bestes Packvolumen / Ziel"), format!("{:.2} / {target:.2} mm³", run.packed_volume)]));
    }
    for volume in &run.held_box_volumes {
        let key = crate::scene::key_id(&volume.instance);
        let value = match volume.measurement {
            Nest3dVolumeMeasurement::Exact { volume: inside } => format!("{inside:.2} / {:.2} mm³", volume.total),
            Nest3dVolumeMeasurement::Bounds { lower, upper } => format!("{} / {:.2} mm³ ({})", range_text(lower, upper), volume.total, say("bounds", "Grenzen")),
            Nest3dVolumeMeasurement::Unavailable => say("Measurement unavailable", "Messung nicht verfügbar"),
        };
        rows.push((format!("held-box:{key}"), vec![
            format!("{} · {} #{}", say("Held box inside container", "Gehaltenes Stück im Behälter"), volume.instance.part_id, u64::from(volume.instance.copy) + 1),
            value,
        ]));
    }
    for cargo in &run.containers {
        let name = format!("{} #{}", cargo.container_id, u64::from(cargo.container_copy) + 1);
        let centre = match cargo.centre_of_mass.as_slice() {
            [x, y, z] => format!("{x:.0}, {y:.0}, {z:.0} mm"),
            _ => String::new(),
        };
        for (id, en, de, value) in [
            ("fill", "fill rate", "Füllgrad", format!("{:.1} %", cargo.fill * 100.0)),
            ("height", "height", "Höhe", format!("{:.0} mm", cargo.height)),
            ("mass", "mass", "Masse", format!("{:.1} kg", cargo.mass)),
            ("centre", "centre of mass", "Schwerpunkt", centre),
        ] {
            rows.push((format!("cargo:{name}:{id}"), vec![format!("{} {name} {}", say("Best", "Bestes Ergebnis:"), say(en, de)), value]));
        }
    }
    if !run.overlapping.is_empty() {
        rows.push(("live-overlap".into(), vec![say("Live overlapping copies", "Aktuell überlappende Stücke"), run.overlapping.iter().map(crate::scene::key_id).collect::<Vec<_>>().join(", ")]));
    }
    for (index, violation) in run.conflicts.iter().enumerate() {
        let keys = violation.instances.iter().map(crate::scene::key_id).collect::<Vec<_>>().join(", ");
        rows.push((format!("violation:{index}"), vec![format!("! {} {}", say("Pinned or held:", "Fixiert oder gehalten:"), crate::scene::words::violation(&violation.kind, locale)), keys]));
    }
    rows
}

/// 🖼️ The table.
pub fn render(document: &Nest3dSnapshot, run: Option<&super::super::tools::nest::Nest3dRunView>, locale: Locale, children: Option<&crate::scene::ViewerChildMeshes>) -> UiAssemblyResult<BuiltNode> {
    let mut rows = match run { Some(run) => run_rows(run, locale), None => report_rows_with_children(document, locale, children) };
    if !document.waiting_reservations.is_empty() {
        let label = semio_plugin::surface_name(locale, "Waiting pins", "Fixierte wartende Stücke");
        rows.insert(0, ("waiting-pins".into(), vec![label.to_string(), document.waiting_reservations.len().to_string()]));
    }
    table(WINDOW, locale, ("Packing report", "Packbericht"), &REPORT_COLUMNS, rows, None)
}
