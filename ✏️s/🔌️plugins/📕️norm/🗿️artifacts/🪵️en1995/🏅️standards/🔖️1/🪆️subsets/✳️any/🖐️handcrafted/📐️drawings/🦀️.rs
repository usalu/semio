//! 🖐️ EN 1995 handcrafted drawings: the member with its end notch (EN 1995-1-1, 6.5.2), the plan of a dowel-type connection with its spacings (EN 1995-1-1, 8.3) and the charred cross-section (EN 1995-1-2, 4.2). Each is a pure `Diagram2d` with its table twin, drawn from the document alone; the signature windows of the editor and the viewer show them next to the typed fields that edit them.

use crate::facts;
use crate::model::{En1995Snapshot, TimberConnection, TimberMember};
use crate::scene::projection_kit::diagram_parts::{column, stroke};
use crate::scene::projection_kit::loc;
use crate::scene::{Axis, AxisScale, DataTable, Dash, Diagram2d, DiagramNote, EntityKind, EntityRef, Fill, Hatch, Interval, QuantityKind, ScatterPoint, Series, TickRule, Tone, Vec2};

const MM: f64 = 1000.0;

fn axis(en: &str, de: &str, unit: &str, domain: (f64, f64)) -> Axis {
    Axis { label: loc(en, de), quantity: QuantityKind::Length, unit: unit.to_owned(), scale: AxisScale::Linear, domain: Some(Interval::new(domain.0, domain.1)), ticks: TickRule::Auto }
}

fn ring(points: &[(f64, f64)]) -> Vec<Vec2> {
    points.iter().map(|(x, y)| Vec2::new(*x, *y)).collect()
}

fn polygon(id: &str, en: &str, de: &str, points: &[(f64, f64)], tone: Tone, opacity: f64, hatch: Option<Hatch>) -> Series {
    Series::Polygon { id: id.to_owned(), label: loc(en, de), ring: ring(points), fill: Fill { tone, opacity }, hatch }
}

fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> [(f64, f64); 4] {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

fn note(id: &str, at: (f64, f64), text: String) -> DiagramNote {
    DiagramNote { id: id.to_owned(), at: Vec2::new(at.0, at.1), text: loc(&text, &text), tone: Tone::Neutral }
}

/// 🪵️ Id of the notch drawing of a member.
pub fn notch_id(member_id: &str) -> String {
    format!("notch:{member_id}")
}

/// 🔩️ Id of the plan drawing of a connection.
pub fn plan_id(connection_id: &str) -> String {
    format!("plan:{connection_id}")
}

/// 🔥️ Id of the charred-section drawing of a member.
pub fn char_id(member_id: &str) -> String {
    format!("char-section:{member_id}")
}

/// 🪵️ Elevation of a member along its span with the end notch cut out of the bottom edge (reach `l/2 + x`, depth `h_e`, residual depth `h_ef = h − h_e`), the typed notches of the member hatched, and the quotient `α = h_ef/h` of the shear check 6.5.2 in the table twin (lengths in mm).
pub fn notch_elevation(document: &En1995Snapshot, member: &TimberMember) -> Diagram2d {
    let (length, height) = (member.span_m * MM, member.h_m * MM);
    let depth = (member.notch_depth_m * MM).clamp(0.0, height);
    let reach = ((member.bearing_length_m / 2.0 + member.notch_distance_m) * MM).clamp(0.0, length);
    let outline: Vec<(f64, f64)> = if depth > 0.0 && reach > 0.0 { vec![(0.0, depth), (reach, depth), (reach, 0.0), (length, 0.0), (length, height), (0.0, height)] } else { rectangle(0.0, 0.0, length, height).to_vec() };
    let mut series = vec![polygon("member", &format!("Member {}", member.label_en), &format!("Bauteil {}", member.label_de), &outline, Tone::Info, 0.3, None)];
    if depth > 0.0 && reach > 0.0 {
        series.push(polygon("end-notch", "End notch", "Endausklinkung", &rectangle(0.0, 0.0, reach, depth), Tone::Neutral, 0.5, Some(Hatch::Diagonal)));
    }
    for cutout in document.cutouts.iter().filter(|cutout| cutout.member_id == member.id && matches!(cutout.kind, crate::model::CutoutKind::Notch)) {
        let (x0, x1, deep) = (cutout.distance_m * MM, (cutout.distance_m + cutout.length_m) * MM, cutout.depth_m * MM);
        let (y0, y1) = if matches!(cutout.face, crate::model::CutoutFace::Top) { (height - deep, height) } else { (0.0, deep) };
        series.push(polygon(&format!("notch-{}", cutout.id), &format!("Notch {}", cutout.id), &format!("Ausklinkung {}", cutout.id), &rectangle(x0, y0, x1.min(length), y1), Tone::Warning, 0.5, Some(Hatch::Diagonal)));
    }
    let residual = height - depth;
    let alpha = if height > 0.0 { residual / height } else { 0.0 };
    Diagram2d {
        id: notch_id(&member.id),
        title: loc(&format!("Member with end notch – {}", member.label_en), &format!("Bauteil mit Endausklinkung – {}", member.label_de)),
        description: loc(
            &format!("Elevation of the member over its span: h = {height:.0} mm, notch depth {depth:.0} mm at {reach:.0} mm from the support end, residual depth h_ef = {residual:.0} mm, α = h_ef/h = {alpha:.2} (EN 1995-1-1, 6.5.2)."),
            &format!("Ansicht des Bauteils über der Spannweite: h = {height:.0} mm, Ausklinkungstiefe {depth:.0} mm im Abstand {reach:.0} mm vom Auflagerende, Resthöhe h_ef = {residual:.0} mm, α = h_ef/h = {alpha:.2} (EN 1995-1-1, 6.5.2)."),
        ),
        axes: vec![axis("Position along the span x", "Lage entlang der Spannweite x", "mm", (0.0, length.max(1.0))), axis("Height", "Höhe", "mm", (0.0, height.max(1.0)))],
        series,
        markers: Vec::new(),
        annotations: vec![note("h", (length / 2.0, height / 2.0), format!("h = {height:.0} mm")), note("h-ef", (reach, (height + depth) / 2.0), format!("h_ef = {residual:.0} mm"))],
        focus: Some(EntityRef::new(EntityKind::Member, &member.id, format!("members[id={}]", member.id))),
        legend: true,
        table_twin: DataTable { columns: vec![column("Depth h", "Höhe h", "mm", vec![height]), column("Notch depth", "Ausklinkungstiefe", "mm", vec![depth]), column("Residual depth h_ef", "Resthöhe h_ef", "mm", vec![residual]), column("Notch reach from the support end", "Ausklinkungslänge ab Auflagerende", "mm", vec![reach]), column("Ratio α = h_ef/h", "Verhältnis α = h_ef/h", "1", vec![alpha])] },
    }
}

/// 🔩️ The fastener positions of a connection in mm from the member end and the bottom edge: the explicit positions of its pattern, else the regular grid of the pattern or of the connection itself (`number` fasteners in `rows` rows at a₁, end distance a₃,t, edge distance a₄,t).
pub fn fastener_points(document: &En1995Snapshot, connection: &TimberConnection) -> (Vec<(f64, f64)>, f64, f64, f64, f64) {
    let pattern = document.fasteners.iter().find(|pattern| pattern.connection_id == connection.id);
    let (columns, lines, a1, a2, a3, a4) = match pattern {
        Some(pattern) => (pattern.columns.max(1), pattern.lines.max(1), pattern.spacing_parallel_m, pattern.spacing_perpendicular_m, pattern.end_distance_m, pattern.edge_distance_m),
        None => {
            let rows = connection.rows.max(1);
            (connection.number.div_ceil(rows).max(1), rows, connection.spacing_m, connection.spacing_m, connection.end_distance_m, connection.edge_distance_m)
        }
    };
    let points = match pattern.filter(|pattern| !pattern.positions.is_empty()) {
        Some(pattern) => pattern.positions.iter().map(|position| (position.x_m * MM, position.y_m * MM)).collect(),
        None => (0..lines).flat_map(|line| (0..columns).map(move |column| ((a3 + f64::from(column) * a1) * MM, (a4 + f64::from(line) * a2) * MM))).collect(),
    };
    (points, a1 * MM, a2 * MM, a3 * MM, a4 * MM)
}

/// 🔩️ Plan of a dowel-type connection: the timber outline, every fastener as a point and the spacings a₁, a₂, a₃,t, a₄,t as notes; the table twin lists the fastener coordinates in mm.
pub fn fastener_plan(document: &En1995Snapshot, connection: &TimberConnection) -> Diagram2d {
    let (points, a1, a2, a3, a4) = fastener_points(document, connection);
    let right = points.iter().map(|p| p.0).fold(0.0, f64::max) + a3;
    let top = points.iter().map(|p| p.1).fold(0.0, f64::max) + a4;
    let (right, top) = (right.max(1.0), top.max(1.0));
    let first = points.first().copied().unwrap_or((a3, a4));
    let scatter = Series::Scatter { id: "fasteners".to_owned(), label: loc(&format!("{} d = {:.1} mm", connection.label_en, connection.diameter_m * MM), &format!("{} d = {:.1} mm", connection.label_de, connection.diameter_m * MM)), points: points.iter().enumerate().map(|(index, p)| ScatterPoint { at: Vec2::new(p.0, p.1), tone: Tone::Info, label: Some(loc(&format!("{}", index + 1), &format!("{}", index + 1))) }).collect() };
    Diagram2d {
        id: plan_id(&connection.id),
        title: loc(&format!("Fastener layout – {}", connection.label_en), &format!("Verbindungsmittelbild – {}", connection.label_de)),
        description: loc(
            &format!("Plan of {} fasteners of d = {:.1} mm: a₁ = {a1:.0} mm, a₂ = {a2:.0} mm, end distance a₃,t = {a3:.0} mm, edge distance a₄,t = {a4:.0} mm (EN 1995-1-1, 8.3, Tables 8.2 to 8.6).", points.len(), connection.diameter_m * MM),
            &format!("Draufsicht auf {} Verbindungsmittel mit d = {:.1} mm: a₁ = {a1:.0} mm, a₂ = {a2:.0} mm, Hirnholzabstand a₃,t = {a3:.0} mm, Randabstand a₄,t = {a4:.0} mm (EN 1995-1-1, 8.3, Tabellen 8.2 bis 8.6).", points.len(), connection.diameter_m * MM),
        ),
        axes: vec![axis("Position along the grain", "Lage in Faserrichtung", "mm", (0.0, right)), axis("Position across the grain", "Lage quer zur Faser", "mm", (0.0, top))],
        series: vec![polygon("timber", "Timber member", "Holzbauteil", &rectangle(0.0, 0.0, right, top), Tone::Neutral, 0.2, None), scatter],
        markers: Vec::new(),
        annotations: vec![note("a1", (first.0 + a1 / 2.0, first.1), format!("a₁ = {a1:.0} mm")), note("a3", (a3 / 2.0, top / 2.0), format!("a₃,t = {a3:.0} mm")), note("a4", (right / 2.0, a4 / 2.0), format!("a₄,t = {a4:.0} mm"))],
        focus: Some(EntityRef::new(EntityKind::Group, &connection.id, format!("connections[id={}]", connection.id))),
        legend: true,
        table_twin: DataTable { columns: vec![column("Fastener number", "Nummer des Verbindungsmittels", "1", (1..=points.len()).map(|n| n as f64).collect()), column("Position along the grain x", "Lage in Faserrichtung x", "mm", points.iter().map(|p| p.0).collect()), column("Position across the grain y", "Lage quer zur Faser y", "mm", points.iter().map(|p| p.1).collect())] },
    }
}

/// 🔥️ The cross-section after the fire duration of the member: the original rectangle hatched as the charred layer, the residual section b_fi × h_fi on top of it (EN 1995-1-2, 4.2.2), the charring depth in the table twin; `None` while the strength class has no catalogue row.
pub fn char_section(document: &En1995Snapshot, member: &TimberMember) -> Option<Diagram2d> {
    let props = facts::properties(member.strength_class.id())?;
    let after = facts::fire_after(document.annex, props.product, member.b_m, member.h_m, member.fire_duration_s);
    let (width, height) = (member.b_m * MM, member.h_m * MM);
    let (b_fi, h_fi) = (after.b_fi * MM, after.h_fi * MM);
    let left = ((width - b_fi) / 2.0).max(0.0);
    Some(Diagram2d {
        id: char_id(&member.id),
        title: loc(&format!("Charred cross-section – {}", member.label_en), &format!("Abgebrannter Querschnitt – {}", member.label_de)),
        description: loc(
            &format!("After {:.0} min: charring rate β_n = {:.2} mm/min, char depth d_char = {:.1} mm, effective depth d_ef = {:.1} mm with the zero-strength layer, residual section {b_fi:.0} × {h_fi:.0} mm (EN 1995-1-2, 4.2.2).", after.minutes, after.beta_n * MM * 60.0, after.d_char * MM, after.d_ef * MM),
            &format!("Nach {:.0} min: Abbrandrate β_n = {:.2} mm/min, Abbrandtiefe d_char = {:.1} mm, wirksame Tiefe d_ef = {:.1} mm mit der Schicht ohne Festigkeit, Restquerschnitt {b_fi:.0} × {h_fi:.0} mm (EN 1995-1-2, 4.2.2).", after.minutes, after.beta_n * MM * 60.0, after.d_char * MM, after.d_ef * MM),
        ),
        axes: vec![axis("Width b", "Breite b", "mm", (0.0, width.max(1.0))), axis("Depth h", "Höhe h", "mm", (0.0, height.max(1.0)))],
        series: vec![
            polygon("charred", "Charred and zero-strength layer", "Abgebrannte Schicht und Schicht ohne Festigkeit", &rectangle(0.0, 0.0, width, height), Tone::Error, 0.35, Some(Hatch::Diagonal)),
            polygon("residual", "Residual section", "Restquerschnitt", &rectangle(left, height - h_fi, left + b_fi, height), Tone::Info, 0.6, None),
            Series::Polyline { id: "outline".to_owned(), label: loc("Original section", "Ursprünglicher Querschnitt"), points: ring(&[(0.0, 0.0), (width, 0.0), (width, height), (0.0, height), (0.0, 0.0)]), style: stroke(Tone::Neutral, 1.5, Dash::Dashed) },
        ],
        markers: Vec::new(),
        annotations: vec![note("d-char", (width / 2.0, after.d_char * MM / 2.0), format!("d_char = {:.1} mm", after.d_char * MM))],
        focus: Some(EntityRef::new(EntityKind::Member, &member.id, format!("members[id={}]", member.id))),
        legend: true,
        table_twin: DataTable { columns: vec![column("Fire duration", "Branddauer", "min", vec![after.minutes]), column("Char depth d_char", "Abbrandtiefe d_char", "mm", vec![after.d_char * MM]), column("Effective depth d_ef", "Wirksame Tiefe d_ef", "mm", vec![after.d_ef * MM]), column("Residual width b_fi", "Restbreite b_fi", "mm", vec![b_fi]), column("Residual depth h_fi", "Resthöhe h_fi", "mm", vec![h_fi])] },
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
