//! 🖐️ EN 1999 handcrafted drawing: the true cross-section profile of an aluminium member with the plates (flanges, webs, walls, legs) at their real positions and the heat-affected zone of every weld shaded over its b_haz extent (EN 1999-1-1, 6.1.6.3). A pure `Diagram2d` with its table twin, drawn from the document alone; the strength factors ρ_haz, the weld runs and the classification come from the shared diagram set.
//!
//! 🔗️ Used by the HAZ window of `crate::handcrafted` in the editor and the viewer.

use super::facts;
use super::kit;
use super::model::{AluminiumMember, AluminiumSection, En1999Snapshot, PlateElement, SectionKind};
use super::scene::projection_kit::diagram_parts::{column, stroke};
use super::scene::projection_kit::loc;
use super::scene::{Axis, AxisScale, DataTable, Dash, Diagram2d, DiagramNote, EntityKind, EntityRef, Fill, Hatch, Interval, QuantityKind, Series, TickRule, Tone, Vec2};

const MM: f64 = 1000.0;

/// 🧱️ One plate of the section on its centreline: from the junction `from` (the weld position is measured from here) to the free end or the next junction `to`, with its thickness and whether it is an outstand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plate {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub thickness: f64,
    pub outstand: bool,
}

impl Plate {
    /// 📏️ Length of the centreline in metres.
    pub fn length(&self) -> f64 {
        (self.to.0 - self.from.0).hypot(self.to.1 - self.from.1)
    }

    fn point(&self, at: f64) -> (f64, f64) {
        let length = self.length().max(f64::EPSILON);
        (self.from.0 + (self.to.0 - self.from.0) * at / length, self.from.1 + (self.to.1 - self.from.1) * at / length)
    }

    /// 🔲️ The corners of the strip `[a, b]` along the plate (metres from the junction), as wide as the plate is thick.
    pub fn strip(&self, a: f64, b: f64) -> [(f64, f64); 4] {
        let length = self.length().max(f64::EPSILON);
        let normal = (-(self.to.1 - self.from.1) / length * self.thickness / 2.0, (self.to.0 - self.from.0) / length * self.thickness / 2.0);
        let (p, q) = (self.point(a), self.point(b));
        [(p.0 - normal.0, p.1 - normal.1), (q.0 - normal.0, q.1 - normal.1), (q.0 + normal.0, q.1 + normal.1), (p.0 + normal.0, p.1 + normal.1)]
    }
}

fn plate(from: (f64, f64), to: (f64, f64), thickness: f64, outstand: bool) -> Plate {
    Plate { from, to, thickness, outstand }
}

/// 🧱️ The plates of a parametric section in a frame with the origin at its bottom-left corner: the flanges as outstands from the web, the web between them, the four walls of a box, the two legs of an angle; none for a tube or a section without usable wall data.
pub fn section_plates(section: &AluminiumSection) -> Vec<Plate> {
    let (h, b) = (section.height, section.width);
    let (tf, tw) = (section.flange_thickness, section.web_thickness);
    let usable = tf > 0.0 && tw > 0.0 && 2.0 * tf < h && tw < b;
    match section.kind {
        SectionKind::ExtrudedI if usable => vec![
            plate((b / 2.0 - tw / 2.0, h - tf / 2.0), (0.0, h - tf / 2.0), tf, true),
            plate((b / 2.0 + tw / 2.0, h - tf / 2.0), (b, h - tf / 2.0), tf, true),
            plate((b / 2.0 - tw / 2.0, tf / 2.0), (0.0, tf / 2.0), tf, true),
            plate((b / 2.0 + tw / 2.0, tf / 2.0), (b, tf / 2.0), tf, true),
            plate((b / 2.0, tf), (b / 2.0, h - tf), tw, false),
        ],
        SectionKind::Channel if usable => vec![plate((tw, h - tf / 2.0), (b, h - tf / 2.0), tf, true), plate((tw, tf / 2.0), (b, tf / 2.0), tf, true), plate((tw / 2.0, 0.0), (tw / 2.0, h), tw, false)],
        SectionKind::Rhs | SectionKind::Box if usable && 2.0 * tw < b => vec![
            plate((0.0, h - tf / 2.0), (b, h - tf / 2.0), tf, false),
            plate((0.0, tf / 2.0), (b, tf / 2.0), tf, false),
            plate((tw / 2.0, tf), (tw / 2.0, h - tf), tw, false),
            plate((b - tw / 2.0, tf), (b - tw / 2.0, h - tf), tw, false),
        ],
        SectionKind::Angle if tf.max(tw) > 0.0 && tf.max(tw) < b.min(h) => {
            let t = tf.max(tw);
            vec![plate((t, t / 2.0), (b, t / 2.0), t, true), plate((t / 2.0, t), (t / 2.0, h), t, true)]
        }
        _ => Vec::new(),
    }
}

/// 🔗️ The plates a model element stands for: one-to-one when the section has as many plates of its class (outstand or internal) as elements of it, else every plate of its class (a symmetric section lists one flange element for all its flanges).
pub fn plates_of(section: &AluminiumSection, plates: &[Plate], index: usize) -> Vec<Plate> {
    let element = &section.elements[index];
    let same = |outstand: bool| plates.iter().filter(move |plate| plate.outstand == outstand).copied().collect::<Vec<_>>();
    let candidates = same(element.outstand);
    let rank = section.elements.iter().take(index).filter(|other| other.outstand == element.outstand).count();
    let elements = section.elements.iter().filter(|other| other.outstand == element.outstand).count();
    if candidates.len() == elements { candidates.get(rank).copied().into_iter().collect() } else { candidates }
}

/// 🆔️ Id of the HAZ drawing of a member.
pub fn haz_section_id(member_id: &str) -> String {
    format!("haz-section:{member_id}")
}

/// 🌡️ The part of a plate covered by the heat-affected zone, `[from, to]` in metres from the junction: a weld at `weld_position` heats `b_haz` to both sides, clipped to the plate of `length`; `None` for a plate without weld.
pub fn haz_interval(element: &PlateElement, length: f64) -> Option<(f64, f64)> {
    element.welded.then(|| {
        let reach = facts::haz_extent(element.thickness);
        ((element.weld_position - reach).max(0.0), (element.weld_position + reach).min(length))
    })
}

fn axis(en: &str, de: &str, domain: (f64, f64)) -> Axis {
    Axis { label: loc(en, de), quantity: QuantityKind::Length, unit: "mm".to_owned(), scale: AxisScale::Linear, domain: Some(Interval::new(domain.0, domain.1)), ticks: TickRule::Auto }
}

fn ring(points: &[(f64, f64)], shift: (f64, f64)) -> Vec<Vec2> {
    points.iter().map(|(y, z)| Vec2::new((y + shift.0) * MM, (z + shift.1) * MM)).collect()
}

/// 🛠️ The cross-section of the member's section as drawn by the model (outline polygon with holes), the plates at their real positions and the heat-affected zone of every welded plate hatched over its b_haz extent; the table twin lists, per welded plate, its length, thickness, weld position, b_haz and the interval of the zone (mm).
pub fn haz_section(document: &En1999Snapshot, member: &AluminiumMember) -> Option<Diagram2d> {
    let section: &AluminiumSection = document.sections.iter().find(|section| section.id == member.section_id)?;
    let polygon = kit::section_shape_of(document, section).outline().ok()?.into_iter().next()?;
    let outer: Vec<(f64, f64)> = polygon.outer.points.iter().map(|q| (q.x, q.y)).collect();
    let (y0, z0) = (outer.iter().map(|q| q.0).fold(f64::INFINITY, f64::min), outer.iter().map(|q| q.1).fold(f64::INFINITY, f64::min));
    let (y1, z1) = (outer.iter().map(|q| q.0).fold(f64::NEG_INFINITY, f64::max), outer.iter().map(|q| q.1).fold(f64::NEG_INFINITY, f64::max));
    let shift = (y0, z0);
    let free = !super::checks::rings(&document.outline_vertices, &section.id).is_empty();
    let plates = if free { Vec::new() } else { section_plates(section) };
    let mut series = vec![Series::Polygon { id: "section".to_owned(), label: loc(&format!("Section {}", section.id), &format!("Querschnitt {}", section.id)), ring: ring(&outer, (0.0, 0.0)), fill: Fill { tone: Tone::Info, opacity: 0.3 }, hatch: None }];
    for (index, hole) in polygon.holes.iter().enumerate() {
        let points: Vec<(f64, f64)> = hole.points.iter().map(|q| (q.x, q.y)).chain(hole.points.first().map(|q| (q.x, q.y))).collect();
        series.push(Series::Polyline { id: format!("hole-{}", index + 1), label: loc(&format!("Hollow {}", index + 1), &format!("Hohlraum {}", index + 1)), points: ring(&points, (0.0, 0.0)), style: stroke(Tone::Neutral, 1.5, Dash::Solid) });
    }
    let (mut elements, mut lengths, mut thicknesses, mut positions, mut reaches, mut froms, mut tos) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut notes = Vec::new();
    for (index, element) in section.elements.iter().enumerate().filter(|(_, element)| element.welded) {
        for (k, plate) in plates_of(section, &plates, index).into_iter().enumerate() {
            let length = plate.length();
            let Some((from, to)) = haz_interval(element, length) else { continue };
            let corners: Vec<(f64, f64)> = plate.strip(from, to).to_vec();
            let id = format!("haz-{}-{k}", element.id);
            series.push(Series::Polygon { id: id.clone(), label: loc(&format!("HAZ of {}", element.id), &format!("WEZ von {}", element.id)), ring: ring(&corners, shift), fill: Fill { tone: Tone::Warning, opacity: 0.7 }, hatch: Some(Hatch::Diagonal) });
            let middle = plate.point((from + to) / 2.0);
            notes.push(DiagramNote { id: format!("b-haz-{}-{k}", element.id), at: Vec2::new((middle.0 + shift.0) * MM, (middle.1 + shift.1) * MM), text: loc(&format!("b_haz = {:.0} mm", facts::haz_extent(element.thickness) * MM), &format!("b_haz = {:.0} mm", facts::haz_extent(element.thickness) * MM)), tone: Tone::Warning });
            elements.push((index + 1) as f64);
            lengths.push(length * MM);
            thicknesses.push(element.thickness * MM);
            positions.push(element.weld_position * MM);
            reaches.push(facts::haz_extent(element.thickness) * MM);
            froms.push(from * MM);
            tos.push(to * MM);
        }
    }
    let welded = section.elements.iter().filter(|element| element.welded).count();
    let pad = 0.05 * (y1 - y0).max(z1 - z0).max(1e-3);
    Some(Diagram2d {
        id: haz_section_id(&member.id),
        title: loc(&format!("Cross-section with heat-affected zones – {}", section.id), &format!("Querschnitt mit Wärmeeinflusszonen – {}", section.id)),
        description: loc(
            &format!("Section {} ({:.0} × {:.0} mm), {welded} welded plates: the heat-affected zone extends b_haz to both sides of each weld, measured from the plate junction, and lowers the strength to ρ_haz (EN 1999-1-1, 6.1.6.3, Table 3.2b){}.", section.id, (y1 - y0) * MM, (z1 - z0) * MM, if free { "; a free outline has no plate geometry, so no zone is placed" } else { "" }),
            &format!("Querschnitt {} ({:.0} × {:.0} mm), {welded} geschweißte Bleche: Die Wärmeeinflusszone reicht b_haz beidseits jeder Naht, ab dem Blechanschluss gemessen, und senkt die Festigkeit auf ρ_haz (EN 1999-1-1, 6.1.6.3, Tabelle 3.2b){}.", section.id, (y1 - y0) * MM, (z1 - z0) * MM, if free { "; ein freier Umriss hat keine Blechgeometrie, daher wird keine Zone gesetzt" } else { "" }),
        ),
        axes: vec![axis("Coordinate y", "Koordinate y", ((-pad) * MM, (y1 - y0 + pad) * MM)), axis("Coordinate z", "Koordinate z", ((-pad) * MM, (z1 - z0 + pad) * MM))],
        series,
        markers: Vec::new(),
        annotations: notes,
        focus: Some(EntityRef::new(EntityKind::Group, &section.id, format!("sections[id={}]", section.id))),
        legend: true,
        table_twin: DataTable {
            columns: vec![
                column("Plate element", "Blechelement", "1", elements),
                column("Plate length", "Blechlänge", "mm", lengths),
                column("Thickness", "Dicke", "mm", thicknesses),
                column("Weld position", "Nahtlage", "mm", positions),
                column("HAZ width b_haz", "WEZ-Breite b_haz", "mm", reaches),
                column("HAZ from", "WEZ von", "mm", froms),
                column("HAZ to", "WEZ bis", "mm", tos),
            ],
        },
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
