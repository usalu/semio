//! 📐️ Dimensions: their anonymous block when present, else constructed from the definition points; leaders.
//! [Dimension definition points](https://help.autodesk.com/view/OARX/2024/ENU/?guid=GUID-239A1BDD-7459-4BB9-8DD7-08EC79BF1EB0)

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgDimensionEntityCommon, DwgLeaderEntity};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgDimensionStyleTableRecord, DwgTableRecordBody};

use crate::scene::curves::Curve;
use crate::scene::math::*;
use crate::scene::project::{Context, Projector, Style};
use crate::scene::text::text_runs;
use crate::scene::{DwgGripKind, DwgTextAlign};

/// 📏️ What a dimension measures, by its definition points (WCS).
pub enum Measure {
    Linear { first: P3, second: P3, on: P3, angle: Option<f64> },
    Angle { vertex: P3, first: P3, second: P3, arc: P3 },
    Radius { center: P3, chord: P3 },
    Diameter { first: P3, second: P3 },
    Ordinate { origin: P3, feature: P3, end: P3, along_x: bool },
}

struct Look {
    arrow: f64,
    height: f64,
    gap: f64,
    overshoot: f64,
    factor: f64,
    decimals: usize,
    angle_decimals: usize,
}

impl Look {
    fn new(record: Option<&DwgDimensionStyleTableRecord>) -> Self {
        let positive = |value: f64, fallback: f64| if value > 0.0 { value } else { fallback };
        let scale = record.map_or(1.0, |r| positive(r.geometry.scale, 1.0));
        let decimals = record.map_or(4, |r| usize::from(r.units.decimal_places.min(12)));
        Self {
            arrow: record.map_or(0.18, |r| positive(r.geometry.arrow_size, 0.18)) * scale,
            height: record.map_or(0.18, |r| positive(r.text.height, 0.18)) * scale,
            gap: record.map_or(0.0625, |r| r.geometry.extension_origin_offset.max(0.0)) * scale,
            overshoot: record.map_or(0.18, |r| r.geometry.extension_line_extension.max(0.0)) * scale,
            factor: record.map_or(1.0, |r| if r.text.linear_scale == 0.0 { 1.0 } else { r.text.linear_scale.abs() }),
            decimals,
            angle_decimals: record.map_or(0, |r| match r.units.alternate_decimal_places as i16 {
                places if places < 0 => decimals,
                places => usize::from(places.unsigned_abs().min(12)),
            }),
        }
    }
}

struct Picture {
    curves: Vec<Curve>,
    arrows: Vec<(P, P)>,
    value: String,
    text_angle: f64,
}

fn flat(point: P3) -> P {
    [point[0], point[1]]
}

fn angle_of(vector: P) -> f64 {
    vector[1].atan2(vector[0])
}

/// ➡️ A filled arrow head with its tip at `tip`, pointing back along `inward`.
fn head(tip: P, inward: P, size: f64) -> [P; 3] {
    let tail = add(tip, mul(inward, size));
    let side = mul(left(inward), size / 6.0);
    [tip, add(tail, side), sub(tail, side)]
}

fn picture(measure: &Measure, look: &Look, text_at: P) -> Picture {
    let number = |value: f64| format!("{:.*}", look.decimals, value * look.factor);
    let extension = |curves: &mut Vec<Curve>, from: P, to: P| {
        let towards = sub(to, from);
        if length(towards) > look.gap {
            curves.push(Curve::Segment(add(from, mul(unit(towards), look.gap)), add(to, mul(unit(towards), look.overshoot))));
        }
    };
    match *measure {
        Measure::Linear { first, second, on, angle } => {
            let (first, second, on) = (flat(first), flat(second), flat(on));
            let direction = match angle {
                Some(angle) => polar(angle, 1.0),
                None => unit(sub(second, first)),
            };
            let foot = |p: P| add(on, mul(direction, dot(sub(p, on), direction)));
            let (a, b) = (foot(first), foot(second));
            let mut curves = vec![Curve::Segment(a, b)];
            extension(&mut curves, first, a);
            extension(&mut curves, second, b);
            let along = unit(sub(b, a));
            Picture { curves, arrows: vec![(a, along), (b, mul(along, -1.0))], value: number(distance(a, b)), text_angle: angle_of(direction) }
        }
        Measure::Angle { vertex, first, second, arc } => {
            let (vertex, first, second, arc) = (flat(vertex), flat(first), flat(second), flat(arc));
            let radius = distance(vertex, arc);
            let (mut start, end) = (angle_of(sub(first, vertex)), angle_of(sub(second, vertex)));
            let mut sweep = (end - start).rem_euclid(TAU);
            if (angle_of(sub(arc, vertex)) - start).rem_euclid(TAU) > sweep {
                start = end;
                sweep = TAU - sweep;
            }
            let dimension = Curve::Conic { center: vertex, u: [radius, 0.0], v: [0.0, radius], start, sweep };
            let mut curves = vec![dimension];
            for point in [first, second] {
                let on = add(vertex, mul(unit(sub(point, vertex)), radius));
                if distance(vertex, point) < radius {
                    extension(&mut curves, point, on);
                }
            }
            let arrows = vec![(dimension.start(), unit(dimension.derivative(0.0))), (dimension.end(), mul(unit(dimension.derivative(1.0)), -1.0))];
            Picture { curves, arrows, value: format!("{:.*}°", look.angle_decimals, sweep.to_degrees()), text_angle: angle_of(sub(arc, vertex)) - FRAC_PI_2 }
        }
        Measure::Radius { center, chord } => {
            let (center, chord) = (flat(center), flat(chord));
            let inward = unit(sub(center, chord));
            let curves = vec![Curve::Segment(center, chord), Curve::Segment(chord, text_at)];
            Picture { curves, arrows: vec![(chord, inward)], value: format!("R{}", number(distance(center, chord))), text_angle: angle_of(inward) }
        }
        Measure::Diameter { first, second } => {
            let (first, second) = (flat(first), flat(second));
            let along = unit(sub(second, first));
            Picture { curves: vec![Curve::Segment(first, second)], arrows: vec![(first, along), (second, mul(along, -1.0))], value: format!("Ø{}", number(distance(first, second))), text_angle: angle_of(along) }
        }
        Measure::Ordinate { origin, feature, end, along_x } => {
            let (origin, feature, end) = (flat(origin), flat(feature), flat(end));
            let value = if along_x { feature[0] - origin[0] } else { feature[1] - origin[1] };
            Picture { curves: vec![Curve::Segment(feature, end)], arrows: Vec::new(), value: number(value), text_angle: if along_x { FRAC_PI_2 } else { 0.0 } }
        }
    }
}

impl Projector<'_> {
    fn dimension_style(&mut self, handle: u64) -> Look {
        self.depend(handle);
        Look::new(match self.record(handle) {
            Some(DwgTableRecordBody::DimensionStyle(record)) => Some(record),
            _ => None,
        })
    }

    pub(crate) fn dimension(&mut self, handle: u64, entity: &DwgDimensionEntityCommon, measure: Measure, style: &Style, context: &Context) {
        let ocs = Affine::object(&entity.extrusion);
        let stored = p3(&entity.text_midpoint);
        let text_at = ocs.point([stored[0], stored[1], entity.elevation]);
        let (z, points) = match measure {
            Measure::Linear { first, second, on, .. } => (on[2], vec![first, second, on]),
            Measure::Angle { vertex, first, second, arc } => (arc[2], vec![vertex, first, second, arc]),
            Measure::Radius { center, chord } => (center[2], vec![center, chord]),
            Measure::Diameter { first, second } => (first[2], vec![first, second]),
            Measure::Ordinate { origin, feature, end, .. } => (end[2], vec![origin, feature, end]),
        };
        for (i, point) in points.iter().enumerate() {
            self.grip(context, DwgGripKind::Vertex(i), context.transform.point(*point));
        }
        self.grip(context, DwgGripKind::Insertion, context.transform.point([text_at[0], text_at[1], z]));
        if let Some(block) = entity.dimension_block_handle {
            self.depend(block);
            let before = self.out.items.len();
            self.expand(block, Self::inherit(context, style, context.transform));
            if self.out.items.len() > before {
                return;
            }
        }
        let look = self.dimension_style(entity.dimension_style_handle);
        let picture = picture(&measure, &look, text_at);
        let place = |p: P| context.transform.point([p[0], p[1], z]);
        let placed = |curve: &Curve| match *curve {
            Curve::Segment(a, b) => Curve::Segment(place(a), place(b)),
            Curve::Conic { center, u, v, start, sweep } => Self::arc(&context.transform, [center[0], center[1], z], [u[0], u[1], 0.0], [v[0], v[1], 0.0], start, sweep),
            Curve::Cubic(c) => Curve::Cubic(c.map(place)),
        };
        self.stroke(handle, style, picture.curves.iter().map(placed).collect(), false);
        let heads: Vec<Vec<Curve>> = picture
            .arrows
            .iter()
            .map(|&(tip, inward)| {
                let ring = head(tip, inward, look.arrow).map(place);
                (0..3).map(|i| Curve::Segment(ring[i], ring[(i + 1) % 3])).collect()
            })
            .collect();
        if !heads.is_empty() {
            self.area(handle, style, heads, Vec::new());
        }
        let value = if entity.user_text.is_empty() { picture.value } else { entity.user_text.replace("<>", &picture.value) };
        let angle = picture.text_angle.rem_euclid(TAU);
        let angle = if angle > FRAC_PI_2 + 1e-9 && angle <= 3.0 * FRAC_PI_2 + 1e-9 { angle - PI } else { angle } + entity.text_rotation;
        let anchor = [text_at[0] + angle.sin() * look.height / 2.0, text_at[1] - angle.cos() * look.height / 2.0, z];
        let line = self.line_of_text(&context.transform, anchor, angle, look.height, 1.0, 0.0, DwgTextAlign::Center, None, [false, false], text_runs(value.trim()));
        self.texts(handle, style, line.into_iter().collect(), place(text_at));
    }

    pub(crate) fn leader(&mut self, handle: u64, leader: &DwgLeaderEntity, style: &Style, context: &Context) {
        let stored: Vec<P3> = leader.points.chunks_exact(3).map(p3).collect();
        let points: Vec<P> = stored.iter().map(|point| context.transform.point(*point)).collect();
        points.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Vertex(i), *point));
        self.stroke(handle, style, points.windows(2).map(|pair| Curve::Segment(pair[0], pair[1])).collect(), false);
        if leader.arrowhead && points.len() > 1 {
            let size = self.dimension_style(leader.dimension_style_handle).arrow * context.transform.magnification();
            let ring = head(points[0], unit(sub(points[1], points[0])), size);
            self.area(handle, style, vec![(0..3).map(|i| Curve::Segment(ring[i], ring[(i + 1) % 3])).collect()], Vec::new());
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
