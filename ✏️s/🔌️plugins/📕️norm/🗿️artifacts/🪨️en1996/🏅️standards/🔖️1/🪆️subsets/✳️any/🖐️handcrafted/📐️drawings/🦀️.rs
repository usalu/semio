//! 🖐️ EN 1996 handcrafted drawing: the elevation of a wall panel with its openings and its supports (EN 1996-1-1, 5.5.1.2 and 6.1.2). A pure `Diagram2d` with its table twin, drawn from the document alone; the eccentricity at top, middle and bottom and the reduction factor Φ come from the shared diagram set.
//!
//! 🔗️ Used by the elevation window of `crate::handcrafted` in the editor and the viewer.

use crate::model::{En1996Snapshot, MasonryWall};
use crate::scene::projection_kit::diagram_parts::column;
use crate::scene::projection_kit::loc;
use crate::scene::{Axis, AxisScale, DataTable, Diagram2d, DiagramNote, EntityKind, EntityRef, Fill, Hatch, Interval, QuantityKind, Series, TickRule, Tone, Vec2};

fn axis(en: &str, de: &str, domain: (f64, f64)) -> Axis {
    Axis { label: loc(en, de), quantity: QuantityKind::Length, unit: "m".to_owned(), scale: AxisScale::Linear, domain: Some(Interval::new(domain.0, domain.1)), ticks: TickRule::Auto }
}

fn polygon(id: &str, en: &str, de: &str, rect: [f64; 4], tone: Tone, opacity: f64, hatch: Option<Hatch>) -> Series {
    let [x0, y0, x1, y1] = rect;
    Series::Polygon { id: id.to_owned(), label: loc(en, de), ring: vec![Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)], fill: Fill { tone, opacity }, hatch }
}

fn note(id: &str, at: (f64, f64), text: &str) -> DiagramNote {
    DiagramNote { id: id.to_owned(), at: Vec2::new(at.0, at.1), text: loc(text, &semio_s_plugin_norm_compliance::german_number(text)), tone: Tone::Neutral }
}

/// 🆔️ Id of the elevation drawing of a wall.
pub fn elevation_id(wall_id: &str) -> String {
    format!("elevation:{wall_id}")
}

/// 🧱️ The sides a wall is held on: the base and the head always (floor slabs), the left edge from three, the right edge from four held sides.
pub fn held_edges(wall: &MasonryWall) -> (bool, bool) {
    (wall.support_sides >= 3, wall.support_sides >= 4)
}

/// 🧱️ Elevation of the wall panel `length × height`: the masonry, every opening hatched at its sill height and position, the floor bearings at the head and the base with the bearing depth, the held vertical edges and the slenderness `h/t`; the table twin lists the openings.
pub fn wall_elevation(_document: &En1996Snapshot, wall: &MasonryWall) -> Diagram2d {
    let (length, height) = (wall.length_m.max(0.01), wall.height_m.max(0.01));
    let bearing = wall.slab_bearing_depth_m.min(wall.thickness_m).max(0.0);
    let strip = (height * 0.04).max(0.02);
    let mut series = vec![polygon("wall", "Masonry", "Mauerwerk", [0.0, 0.0, length, height], Tone::Info, 0.3, None)];
    for opening in &wall.openings {
        let (x0, y0) = (opening.position_m.clamp(0.0, length), opening.sill_height_m.clamp(0.0, height));
        let (x1, y1) = ((opening.position_m + opening.width_m).clamp(0.0, length), (opening.sill_height_m + opening.height_m).clamp(0.0, height));
        series.push(polygon(&format!("opening-{}", opening.id), &format!("Opening {}", opening.id), &format!("Öffnung {}", opening.id), [x0, y0, x1, y1], Tone::Warning, 0.5, Some(Hatch::Diagonal)));
    }
    series.push(polygon("support-base", "Support at the base", "Auflager am Fuß", [0.0, -strip, length, 0.0], Tone::Neutral, 0.6, Some(Hatch::Diagonal)));
    series.push(polygon("support-head", "Floor bearing at the head", "Deckenauflager am Kopf", [0.0, height, length, height + strip], Tone::Neutral, 0.6, Some(Hatch::Diagonal)));
    let (left, right) = held_edges(wall);
    if left {
        series.push(polygon("support-left", "Held left edge", "Gehaltener linker Rand", [-strip, 0.0, 0.0, height], Tone::Neutral, 0.6, Some(Hatch::Diagonal)));
    }
    if right {
        series.push(polygon("support-right", "Held right edge", "Gehaltener rechter Rand", [length, 0.0, length + strip, height], Tone::Neutral, 0.6, Some(Hatch::Diagonal)));
    }
    let openings = match wall.openings.len() {
        1 => ("1 opening".to_owned(), "1 Öffnung".to_owned()),
        n => (format!("{n} openings"), format!("{n} Öffnungen")),
    };
    let slenderness = if wall.thickness_m > 0.0 { height / wall.thickness_m } else { 0.0 };
    Diagram2d {
        id: elevation_id(&wall.id),
        title: loc(&format!("Wall elevation – {}", wall.label_en), &format!("Wandansicht – {}", wall.label_de)),
        description: loc(
            &format!("Wall of {length:.2} m × {height:.2} m and {:.0} mm thickness held on {} sides with {} and a floor bearing of {:.0} mm; h/t = {slenderness:.1} (EN 1996-1-1, 5.5.1.2, 6.1.2).", wall.thickness_m * 1000.0, wall.support_sides, openings.0, bearing * 1000.0),
            &format!("Wand {} m × {} m mit {:.0} mm Dicke, an {} Seiten gehalten, mit {} und {:.0} mm Deckenauflager; h/t = {} (EN 1996-1-1, 5.5.1.2, 6.1.2).", semio_s_plugin_norm_compliance::german_number(format_args!("{length:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{height:.2}")), wall.thickness_m * 1000.0, wall.support_sides, openings.1, bearing * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{slenderness:.1}"))),
        ),
        axes: vec![axis("Length x", "Länge x", (-strip, length + strip)), axis("Height z", "Höhe z", (-strip, height + strip))],
        series,
        markers: Vec::new(),
        annotations: vec![note("h", (length / 2.0, height / 2.0), &format!("h = {height:.2} m, t = {:.0} mm", wall.thickness_m * 1000.0)), note("slenderness", (length / 2.0, height * 0.9), &format!("h/t = {slenderness:.1}"))],
        focus: Some(EntityRef::new(EntityKind::Group, &wall.id, format!("walls[id={}]", wall.id))),
        legend: true,
        table_twin: DataTable {
            columns: vec![
                column("Opening number", "Nummer der Öffnung", "1", (1..=wall.openings.len()).map(|n| n as f64).collect()),
                column("Width", "Breite", "m", wall.openings.iter().map(|o| o.width_m).collect()),
                column("Height", "Höhe", "m", wall.openings.iter().map(|o| o.height_m).collect()),
                column("Sill height", "Brüstungshöhe", "m", wall.openings.iter().map(|o| o.sill_height_m).collect()),
                column("Position from the left edge", "Lage ab linkem Rand", "m", wall.openings.iter().map(|o| o.position_m).collect()),
            ],
        },
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
