//! 🧾️ The table surface and the parts, containers and report rows both apps show.

use super::*;
use semio_framework_pack_json::Value;
use semio_plugin::{scene_surface, BuiltNode, TableScene, UiAssemblyResult};
use semio_ui_locale::Locale;

/// 🔤️ The parts columns.
pub const PART_COLUMNS: [(&str, &str, &str); 9] = [("part", "Part", "Teil"), ("quantity", "Quantity", "Anzahl"), ("placed", "Placed", "Platziert"), ("size", "Size (mm)", "Größe (mm)"), ("mass", "Mass (kg)", "Masse (kg)"), ("orientation", "Orientation", "Ausrichtung"), ("stackable", "Stackable", "Stapelbar"), ("fragile", "Fragile", "Zerbrechlich"), ("unload", "Unload order", "Entladefolge")];
/// 🔤️ The containers columns.
pub const CONTAINER_COLUMNS: [(&str, &str, &str); 6] = [("container", "Container", "Behälter"), ("size", "Size (mm)", "Größe (mm)"), ("used", "Used", "Belegt"), ("cost", "Cost", "Kosten"), ("maxMass", "Max mass (kg)", "Höchstmasse (kg)"), ("door", "Loading side", "Ladeseite")];
/// 🔤️ The report's column headers.
pub const REPORT_COLUMNS: [(&str, &str, &str); 2] = [("figure", "Figure", "Kennzahl"), ("value", "Value", "Wert")];

fn text(value: impl Into<String>) -> Value {
    Value::String(value.into())
}

/// 🧱️ One table surface: columns are `(id, English, German)`, a row is its id and one text per column. A picked row selects in `selection` `(domain, granularity)` when given.
pub fn table(window: &str, locale: Locale, name: (&'static str, &'static str), columns: &[(&str, &'static str, &'static str)], rows: Vec<(String, Vec<String>)>, selection: Option<(&str, &str)>) -> UiAssemblyResult<BuiltNode> {
    let columns_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(columns.iter().map(|(id, en, de)| semio_framework_pack_json::object([("id".into(), text(*id)), ("label".into(), text(semio_plugin::surface_name(locale, en, de)))])).collect::<Vec<_>>()));
    let rows_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(rows.into_iter().map(|(id, cells)| {
        let mut members = vec![("id".to_string(), text(id))];
        members.extend(columns.iter().zip(cells).map(|((column, _, _), cell)| ((*column).to_string(), text(cell))));
        semio_framework_pack_json::object(members)
    }).collect::<Vec<_>>()));
    let mut scene = TableScene::base(columns_json, rows_json);
    if let Some((domain, granularity)) = selection {
        scene.domain_id = Some(domain.into());
        scene.domain_granularity_id = Some(granularity.into());
    }
    scene_surface(window, semio_ui_contract::SurfaceKind::Table, &scene, semio_plugin::surface_name(locale, name.0, name.1), None)
}

fn size(bounds: (V3, V3)) -> String {
    let (min, max) = bounds;
    format!("{:.0} × {:.0} × {:.0}", max[0] - min[0], max[1] - min[1], max[2] - min[2])
}

/// 📇️ One row per part, selecting the part.
pub fn part_rows(document: &Nest3dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    let yes = |value: bool| semio_plugin::surface_name(locale, if value { "yes" } else { "no" }, if value { "ja" } else { "nein" }).to_string();
    document.parts.iter().map(|part| {
        let placed = document.placements.iter().filter(|row| row.part_id == part.id).count();
        (format!("part:{}", part.id), vec![part.label.clone().unwrap_or_else(|| part.id.clone()), part.quantity.to_string(), format!("{placed}/{}", part.quantity), size(part_bounds(part)), part.mass.to_string(), words::orientation(&part.orientation, locale).into(), yes(part.stackable), yes(part.fragile), part.unload_order.map(|order| order.to_string()).unwrap_or_default()])
    }).collect()
}

/// 📇️ One row per container, selecting the container.
pub fn container_rows(document: &Nest3dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    document.containers.iter().map(|container| {
        let used: BTreeSet<u32> = document.placements.iter().filter(|row| row.container_id == container.id).map(|row| row.container_copy).collect();
        let (en, de) = match container.loading_side {
            crate::schema::snapshot::LoadingSide::Top => ("top", "oben"),
            crate::schema::snapshot::LoadingSide::PlusX => ("+x", "+x"),
            crate::schema::snapshot::LoadingSide::MinusX => ("-x", "-x"),
            crate::schema::snapshot::LoadingSide::PlusY => ("+y", "+y"),
            crate::schema::snapshot::LoadingSide::MinusY => ("-y", "-y"),
        };
        (format!("container:{}", container.id), vec![container.label.clone().unwrap_or_else(|| container.id.clone()), size(container_bounds(container)), format!("{}/{}", used.len(), container.quantity), container.cost.to_string(), container.max_mass.map(|mass| mass.to_string()).unwrap_or_default(), semio_plugin::surface_name(locale, en, de).into()])
    }).collect()
}

/// 📇️ The totals, one block per used container copy, then one row per broken rule.
pub fn report_rows(document: &Nest3dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    let figures = figures(document);
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de).to_string();
    let mut rows = vec![
        ("placed".to_string(), vec![say("Placed copies", "Platzierte Stücke"), figures.placed.to_string()]),
        ("unplaced".to_string(), vec![say("Unplaced copies", "Nicht platzierte Stücke"), figures.unplaced.to_string()]),
        ("containers".to_string(), vec![say("Used containers", "Belegte Behälter"), figures.cargo.len().to_string()]),
        ("mass".to_string(), vec![say("Total mass", "Gesamtmasse"), format!("{:.1} kg", figures.mass)]),
    ];
    for cargo in &figures.cargo {
        let name = format!("{} #{}", cargo.container_id, cargo.copy + 1);
        let centre = cargo.centre_of_mass.map(|c| format!("{:.0}, {:.0}, {:.0} mm", c[0], c[1], c[2])).unwrap_or_default();
        for (id, en, de, value) in [
            ("fill", "fill rate", "Füllgrad", format!("{:.1} %", cargo.fill * 100.0)),
            ("height", "height", "Höhe", format!("{:.0} mm", cargo.height)),
            ("mass", "mass", "Masse", format!("{:.1} kg{}", cargo.mass, if cargo.overweight { say(" ! over the limit", " ! über der Höchstmasse") } else { String::new() })),
            ("centre", "centre of mass", "Schwerpunkt", centre),
        ] {
            rows.push((format!("cargo:{name}:{id}"), vec![format!("{name} {}", say(en, de)), value]));
        }
    }
    for (index, violation) in violations(document).iter().enumerate() {
        let keys = violation.instances.iter().map(key_id).collect::<Vec<_>>().join(", ");
        rows.push((format!("violation:{index}"), vec![format!("! {}", words::violation(&violation.kind, locale)), keys]));
    }
    rows
}
