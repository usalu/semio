//! 🧊️ ISO 16757-2 7.1 solid volume and bounds of a CSG geometry tree: exact primitive volumes, rigid transforms (`rotationDeg` is intrinsic about the local origin, `R = Rz * Ry * Rx`, applied before `translation`), exact world bounds and boolean volumes. Disjoint operands are summed exactly; overlapping operands are integrated by adaptive Simpson quadrature over exact per-line interval sets (every primitive is convex, so a line meets it in one interval); the reported error is the quadrature estimate; above `MAX_RELATIVE_ERROR` times the bounding volume there is no result. Work, nesting and dimensions have fixed limits ([`Effort`]). See [ISO 16757-2](https://www.iso.org/standard/70011.html).

use super::{BooleanOperator, BoundingBox, GeometryCatalogue, GeometryNode};
use std::cell::Cell;

/// 🎯️ Relative quadrature tolerance (of the bounding volume) for overlapping booleans.
pub const SIMPSON_RELATIVE_TOLERANCE: f64 = 1e-7;
const MAX_DEPTH: u32 = 26;
const SPLITS: usize = 8;
const MAX_RELATIVE_ERROR: f64 = 1e-6;

/// 🚧️ The nodes of one shape with every reference expanded. This and the next limits belong to this application; ISO 16757-2 gives none.
pub const MAX_SHAPE_NODES: usize = 10_000;
/// 🚧️ The nodes of all shapes one pass over a catalogue resolves.
pub const MAX_CATALOGUE_NODES: usize = 200_000;
/// 🚧️ The nesting of one shape, references included.
pub const MAX_SHAPE_DEPTH: usize = 128;
/// 🚧️ The largest dimension or shift in metres.
pub const MAX_COORDINATE_M: f64 = 1e6;
const MAX_SHAPE_CHORDS: usize = 50_000_000;
const MAX_CATALOGUE_CHORDS: usize = 100_000_000;
const MAX_DRAWN_NODES: usize = 20_000;

/// ⏳️ The work left for resolving shapes: nodes visited, and lines cut with primitives for a volume. A referenced shape counts at every occurrence, so shapes that reference each other twice cannot multiply without a bound.
#[derive(Clone, Debug)]
pub struct Effort {
    nodes: usize,
    chords: usize,
}

impl Effort {
    /// 🧊️ The work for one shape.
    pub fn shape() -> Self {
        Self { nodes: MAX_SHAPE_NODES, chords: MAX_SHAPE_CHORDS }
    }

    /// 📚️ The work for one pass over all shapes of a catalogue; each shape also keeps its own limit.
    pub fn catalogue() -> Self {
        Self { nodes: MAX_CATALOGUE_NODES, chords: MAX_CATALOGUE_CHORDS }
    }

    /// 🎬️ The work for one drawing of a catalogue.
    pub fn drawing() -> Self {
        Self { nodes: MAX_DRAWN_NODES, chords: 0 }
    }
}

/// 🚫️ Reasons a geometry tree has no solid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolidError {
    Missing(&'static str),
    UnknownKind,
    EmptyBoolean,
    Unresolved,
    Cycle,
    OutsideModel,
}

impl SolidError {
    /// 🗣️ The cause in English and German, as a part of a sentence.
    pub fn words(self) -> (String, String) {
        let both = |en: &str, de: &str| (en.to_owned(), de.to_owned());
        match self {
            Self::Missing(name) => {
                let (dimension, abmessung) = super::words::dimension(name).unwrap_or((name, name));
                (format!("the dimension '{dimension}' is missing"), format!("die Abmessung '{abmessung}' fehlt"))
            }
            Self::UnknownKind => both("this application does not compute the primitive", "diese Anwendung berechnet das Primitiv nicht"),
            Self::EmptyBoolean => both("a boolean node has no children", "ein boolescher Knoten hat keine Kinder"),
            Self::Unresolved => both("a reference leads to no shape", "ein Verweis führt zu keiner Form"),
            Self::Cycle => both("the references form a cycle", "die Verweise bilden einen Kreis"),
            Self::OutsideModel => both("outside the range of our model", "außerhalb des Bereichs unseres Modells"),
        }
    }
}

/// 🧮️ Solid volume with the quadrature error estimate (`exact` when closed forms sufficed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidVolume {
    pub volume_m3: f64,
    pub error_m3: f64,
    pub exact: bool,
}

/// 📐️ A point or extent in metres.
pub type V3 = [f64; 3];
/// 🔄️ A row-major rotation matrix.
pub type M3 = [[f64; 3]; 3];
type Spans = Vec<(f64, f64)>;

const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// 🧱️ A schema primitive with its dimensions: box (width x, height y, depth z, spanning `[0, size]`), cylinder (axis y, radius about `(r, ., r)`) and sphere (centre `(r, r, r)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Box(V3),
    Cylinder(f64, f64),
    Sphere(f64),
}

impl Shape {
    /// 🏷️ The schema primitive kind id of this shape.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Box(_) => "box",
            Self::Cylinder(..) => "cylinder",
            Self::Sphere(_) => "sphere",
        }
    }
}

/// 📍️ A primitive in its world frame: `world = rot * local + origin`; the single definition of the axis convention shared by checks and scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Primitive {
    pub shape: Shape,
    pub rot: M3,
    pub origin: V3,
}

enum Solid {
    Leaf(Primitive),
    Combine(BooleanOperator, Vec<Solid>),
}

fn mul(a: &M3, b: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn apply(m: &M3, v: V3) -> V3 {
    [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

fn rotation(deg: V3) -> M3 {
    let [a, b, g] = deg.map(f64::to_radians);
    let (sa, ca, sb, cb, sg, cg) = (a.sin(), a.cos(), b.sin(), b.cos(), g.sin(), g.cos());
    let rx = [[1.0, 0.0, 0.0], [0.0, ca, -sa], [0.0, sa, ca]];
    let ry = [[cb, 0.0, sb], [0.0, 1.0, 0.0], [-sb, 0.0, cb]];
    let rz = [[cg, -sg, 0.0], [sg, cg, 0.0], [0.0, 0.0, 1.0]];
    mul(&rz, &mul(&ry, &rx))
}

/// 🚧️ Whether every dimension or coordinate is finite and at most [`MAX_COORDINATE_M`].
pub fn within_model(values: &[f64]) -> bool {
    values.iter().all(|value| value.abs() <= MAX_COORDINATE_M)
}

fn parameter(parameters: &crate::IdMap<f64>, key: &'static str) -> Result<f64, SolidError> {
    let value = parameters.get(key).copied().ok_or(SolidError::Missing(key))?;
    within_model(&[value]).then_some(value).ok_or(SolidError::OutsideModel)
}

fn primitive_shape(kind: &str, parameters: &crate::IdMap<f64>) -> Result<Shape, SolidError> {
    match kind {
        "box" => Ok(Shape::Box([parameter(parameters, "width")?, parameter(parameters, "height")?, parameter(parameters, "depth")?])),
        "cylinder" => Ok(Shape::Cylinder(parameter(parameters, "radius")?, parameter(parameters, "height")?)),
        "sphere" => Ok(Shape::Sphere(parameter(parameters, "radius")?)),
        _ => Err(SolidError::UnknownKind),
    }
}

fn compose_frame(rot: M3, origin: V3, translation: V3, rotation_deg: V3) -> (M3, V3) {
    let moved = apply(&rot, translation);
    (mul(&rot, &rotation(rotation_deg)), [0, 1, 2].map(|i| origin[i] + moved[i]))
}

/// 📏️ Checks whether a static primitive or union of primitives lies on the catalogue XY plane.
/// A one-picometre numerical tolerance absorbs rotation round-off. Returns no verdict for
/// unsupported, missing, invalid or over-budget geometry, nor for a flat primitive without an area, whose dimensions of 0 may be forgotten.
pub fn static_symbolic_xy(node: &GeometryNode) -> Option<bool> {
    const Z_ROUND_OFF_M: f64 = 1e-12;
    let mut pending = vec![(node, IDENTITY, [0.0; 3])];
    let mut remaining = MAX_SHAPE_NODES;
    let (mut planar, mut area) = (true, true);
    while let Some((node, rot, origin)) = pending.pop() {
        remaining = remaining.checked_sub(1)?;
        match node {
            GeometryNode::Primitive { kind, parameters } => {
                if parameters.values().any(|value| !value.is_finite() || *value < 0.0) {
                    return None;
                }
                let shape = primitive_shape(kind, parameters).ok()?;
                let bounds = Primitive { shape, rot, origin }.bounds();
                if !bounds.min.into_iter().chain(bounds.max).all(f64::is_finite) {
                    return None;
                }
                area &= match shape {
                    Shape::Box(size) => size.iter().filter(|side| **side > 0.0).count() >= 2,
                    Shape::Cylinder(radius, _) | Shape::Sphere(radius) => radius > 0.0,
                };
                planar &= bounds.min[2].abs() <= Z_ROUND_OFF_M && bounds.max[2].abs() <= Z_ROUND_OFF_M;
            }
            GeometryNode::Transform { translation, rotation_deg, child } => {
                let (rot, origin) = compose_frame(rot, origin, *translation, *rotation_deg);
                pending.push((child, rot, origin));
            }
            GeometryNode::Boolean { operator: BooleanOperator::Union, children }
                if !children.is_empty() && children.len() <= remaining.saturating_sub(pending.len()) =>
            {
                pending.extend(children.iter().map(|child| (child, rot, origin)));
            }
            _ => return None,
        }
    }
    (area || !planar).then_some(planar)
}

fn build<'a>(node: &'a GeometryNode, catalogue: &'a GeometryCatalogue, rot: M3, origin: V3, path: &mut Vec<&'a str>, depth: usize, nodes: &mut usize) -> Result<Solid, SolidError> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(SolidError::OutsideModel);
    }
    *nodes = nodes.checked_sub(1).ok_or(SolidError::OutsideModel)?;
    match node {
        GeometryNode::Primitive { kind, parameters } => {
            let shape = primitive_shape(kind, parameters)?;
            Ok(Solid::Leaf(Primitive { shape, rot, origin }))
        }
        GeometryNode::Transform { translation, rotation_deg, child } => {
            if !within_model(translation) || !rotation_deg.iter().all(|angle| angle.is_finite()) {
                return Err(SolidError::OutsideModel);
            }
            let (rot, origin) = compose_frame(rot, origin, *translation, *rotation_deg);
            build(child, catalogue, rot, origin, path, depth + 1, nodes)
        }
        GeometryNode::Boolean { operator, children } => {
            if children.is_empty() {
                return Err(SolidError::EmptyBoolean);
            }
            children.iter().map(|c| build(c, catalogue, rot, origin, path, depth + 1, nodes)).collect::<Result<Vec<_>, _>>().map(|c| Solid::Combine(*operator, c))
        }
        GeometryNode::Reference { geometry_id } => {
            if path.contains(&geometry_id.as_str()) {
                return Err(SolidError::Cycle);
            }
            let shape = catalogue.objects.get(geometry_id).and_then(|o| o.shape.as_ref()).ok_or(SolidError::Unresolved)?;
            path.push(geometry_id);
            let solid = build(shape, catalogue, rot, origin, path, depth + 1, nodes);
            path.pop();
            solid
        }
    }
}

fn resolve(node: &GeometryNode, catalogue: &GeometryCatalogue, effort: &mut Effort) -> Result<Solid, SolidError> {
    let granted = effort.nodes.min(MAX_SHAPE_NODES);
    let mut left = granted;
    let solid = build(node, catalogue, IDENTITY, [0.0; 3], &mut Vec::new(), 0, &mut left);
    effort.nodes -= granted - left;
    solid
}

fn spend(chords: &mut usize, work: usize) -> Result<(), SolidError> {
    *chords = chords.checked_sub(work).ok_or(SolidError::OutsideModel)?;
    Ok(())
}

impl Primitive {
    pub fn volume(&self) -> f64 {
        match self.shape {
            Shape::Box(s) => s[0] * s[1] * s[2],
            Shape::Cylinder(r, h) => std::f64::consts::PI * r * r * h,
            Shape::Sphere(r) => 4.0 / 3.0 * std::f64::consts::PI * r * r * r,
        }
    }

    pub fn local_center(&self) -> V3 {
        match self.shape {
            Shape::Box(s) => [s[0] / 2.0, s[1] / 2.0, s[2] / 2.0],
            Shape::Cylinder(r, h) => [r, h / 2.0, r],
            Shape::Sphere(r) => [r, r, r],
        }
    }

    pub fn bounds(&self) -> BoundingBox {
        let c = apply(&self.rot, self.local_center());
        let mut b = BoundingBox { min: [0.0; 3], max: [0.0; 3] };
        for i in 0..3 {
            let half = match self.shape {
                Shape::Box(s) => (0..3).map(|j| self.rot[i][j].abs() * s[j] / 2.0).sum(),
                Shape::Cylinder(r, h) => {
                    let [x, y, z] = self.rot[i];
                    y.abs() * h / 2.0 + r * x.hypot(z)
                }
                Shape::Sphere(r) => r,
            };
            b.min[i] = self.origin[i] + c[i] - half;
            b.max[i] = self.origin[i] + c[i] + half;
        }
        b
    }

    fn chord(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let p = [x - self.origin[0], y - self.origin[1], -self.origin[2]];
        let o = [0, 1, 2].map(|j| (0..3).map(|i| self.rot[i][j] * p[i]).sum::<f64>());
        let d = self.rot[2];
        match self.shape {
            Shape::Box(s) => slab(o, d, [0.0; 3], s, (f64::NEG_INFINITY, f64::INFINITY)),
            Shape::Sphere(r) => {
                let oc = [o[0] - r, o[1] - r, o[2] - r];
                let b = oc[0] * d[0] + oc[1] * d[1] + oc[2] * d[2];
                let disc = b * b - (oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - r * r);
                (disc > 0.0).then(|| (-b - disc.sqrt(), -b + disc.sqrt()))
            }
            Shape::Cylinder(r, h) => {
                let oc = [o[0] - r, o[1] - h / 2.0, o[2] - r];
                let a = d[0] * d[0] + d[2] * d[2];
                let b = oc[0] * d[0] + oc[2] * d[2];
                let c = oc[0] * oc[0] + oc[2] * oc[2] - r * r;
                let ring = if a < 1e-24 {
                    (c < 0.0).then_some((f64::NEG_INFINITY, f64::INFINITY))
                } else {
                    let disc = b * b - a * c;
                    (disc > 0.0).then(|| ((-b - disc.sqrt()) / a, (-b + disc.sqrt()) / a))
                }?;
                slab([0.0, oc[1], 0.0], [0.0, d[1], 0.0], [0.0, -h / 2.0, 0.0], [0.0, h, 0.0], ring)
            }
        }
    }
}

fn slab(o: V3, d: V3, lo: V3, size: V3, mut span: (f64, f64)) -> Option<(f64, f64)> {
    for j in 0..3 {
        if d[j].abs() < 1e-14 {
            if o[j] < lo[j] || o[j] > lo[j] + size[j] {
                return None;
            }
            continue;
        }
        let (t1, t2) = ((lo[j] - o[j]) / d[j], (lo[j] + size[j] - o[j]) / d[j]);
        span = (span.0.max(t1.min(t2)), span.1.min(t1.max(t2)));
    }
    (span.0 < span.1).then_some(span)
}

fn hull(a: BoundingBox, b: BoundingBox) -> BoundingBox {
    BoundingBox { min: [0, 1, 2].map(|i| a.min[i].min(b.min[i])), max: [0, 1, 2].map(|i| a.max[i].max(b.max[i])) }
}

fn separated(a: &BoundingBox, b: &BoundingBox) -> bool {
    (0..3).any(|i| a.max[i] <= b.min[i] || b.max[i] <= a.min[i])
}

impl Solid {
    fn bounds(&self) -> BoundingBox {
        match self {
            Solid::Leaf(p) => p.bounds(),
            Solid::Combine(BooleanOperator::Union, c) => c.iter().map(Solid::bounds).reduce(hull).unwrap_or(BoundingBox { min: [0.0; 3], max: [0.0; 3] }),
            Solid::Combine(BooleanOperator::Difference, c) => c[0].bounds(),
            Solid::Combine(BooleanOperator::Intersection, c) => {
                let mut acc = c[0].bounds();
                for b in c[1..].iter().map(Solid::bounds) {
                    for i in 0..3 {
                        acc.min[i] = acc.min[i].max(b.min[i]);
                        acc.max[i] = acc.max[i].min(b.max[i]).max(acc.min[i]);
                    }
                }
                acc
            }
        }
    }

    fn leaves<'a>(&'a self, out: &mut Vec<&'a Primitive>) {
        match self {
            Solid::Leaf(p) => out.push(p),
            Solid::Combine(_, c) => c.iter().for_each(|s| s.leaves(out)),
        }
    }

    fn exact(&self, chords: &mut usize) -> Result<Option<f64>, SolidError> {
        let (operator, c) = match self {
            Solid::Leaf(p) => return Ok(Some(p.volume())),
            Solid::Combine(operator, c) => (operator, c),
        };
        let bounds: Vec<_> = c.iter().map(Solid::bounds).collect();
        let pairs = if *operator == BooleanOperator::Difference { c.len() } else { c.len() * (c.len() - 1) / 2 };
        spend(chords, pairs)?;
        match operator {
            BooleanOperator::Union => {
                if !(0..c.len()).all(|i| (i + 1..c.len()).all(|j| separated(&bounds[i], &bounds[j]))) {
                    return Ok(None);
                }
                let mut total = 0.0;
                for child in c {
                    let Some(volume) = child.exact(chords)? else { return Ok(None) };
                    total += volume;
                }
                Ok(Some(total))
            }
            BooleanOperator::Intersection => Ok((0..c.len()).any(|i| (i + 1..c.len()).any(|j| separated(&bounds[i], &bounds[j]))).then_some(0.0)),
            BooleanOperator::Difference if bounds[1..].iter().all(|b| separated(&bounds[0], b)) => c[0].exact(chords),
            BooleanOperator::Difference => Ok(None),
        }
    }

    fn spans(&self, x: f64, y: f64) -> Spans {
        match self {
            Solid::Leaf(p) => p.chord(x, y).into_iter().collect(),
            Solid::Combine(op, c) => {
                let mut parts = c.iter().map(|s| s.spans(x, y));
                match op {
                    BooleanOperator::Union => union(parts.flatten().collect()),
                    BooleanOperator::Intersection => {
                        let first = parts.next().unwrap_or_default();
                        parts.fold(first, |a, b| intersect(&a, &b))
                    }
                    BooleanOperator::Difference => {
                        let first = parts.next().unwrap_or_default();
                        subtract(&first, &union(parts.flatten().collect()))
                    }
                }
            }
        }
    }
}

fn union(mut a: Spans) -> Spans {
    a.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut out: Spans = Vec::new();
    for s in a {
        match out.last_mut() {
            Some(last) if s.0 <= last.1 => last.1 = last.1.max(s.1),
            _ => out.push(s),
        }
    }
    out
}

fn intersect(a: &Spans, b: &Spans) -> Spans {
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() && j < b.len() {
        let common = (a[i].0.max(b[j].0), a[i].1.min(b[j].1));
        if common.0 < common.1 {
            out.push(common);
        }
        if a[i].1 < b[j].1 { i += 1 } else { j += 1 }
    }
    out
}

fn subtract(a: &Spans, b: &Spans) -> Spans {
    let (mut next, mut out) = (0, Vec::new());
    for &(lo, hi) in a {
        let mut cursor = lo;
        while next < b.len() && b[next].1 <= lo {
            next += 1;
        }
        for &(l, h) in b[next..].iter().take_while(|s| s.0 < hi) {
            if l > cursor {
                out.push((cursor, l));
            }
            cursor = cursor.max(h);
        }
        if cursor < hi {
            out.push((cursor, hi));
        }
    }
    out
}

fn adaptive(f: &mut dyn FnMut(f64) -> Option<f64>, a: f64, b: f64, fa: f64, fm: f64, fb: f64, whole: f64, tol: f64, depth: u32, err: &mut f64) -> Option<f64> {
    let m = (a + b) / 2.0;
    let (flm, frm) = (f((a + m) / 2.0)?, f((m + b) / 2.0)?);
    let left = (m - a) / 6.0 * (fa + 4.0 * flm + fm);
    let right = (b - m) / 6.0 * (fm + 4.0 * frm + fb);
    let delta = left + right - whole;
    if depth == 0 || delta.abs() <= 15.0 * tol {
        *err += delta.abs() / 15.0;
        return Some(left + right + delta / 15.0);
    }
    Some(adaptive(f, a, m, fa, flm, fm, left, tol / 2.0, depth - 1, err)? + adaptive(f, m, b, fm, frm, fb, right, tol / 2.0, depth - 1, err)?)
}

/// ∫️ The integral over all knots, or nothing once `f` has no work left.
fn integrate(f: &mut dyn FnMut(f64) -> Option<f64>, knots: &[f64], tol: f64, err: &mut f64) -> Option<f64> {
    let mut total = 0.0;
    let span = knots[knots.len() - 1] - knots[0];
    for w in knots.windows(2) {
        let share = (w[1] - w[0]) / span;
        for k in 0..SPLITS {
            let a = w[0] + (w[1] - w[0]) * k as f64 / SPLITS as f64;
            let b = w[0] + (w[1] - w[0]) * (k + 1) as f64 / SPLITS as f64;
            let (fa, fm, fb) = (f(a)?, f((a + b) / 2.0)?, f(b)?);
            let whole = (b - a) / 6.0 * (fa + 4.0 * fm + fb);
            total += adaptive(f, a, b, fa, fm, fb, whole, tol * share / SPLITS as f64, MAX_DEPTH, err)?;
        }
    }
    Some(total)
}

fn knots(solid: &Solid, axis: usize, lo: f64, hi: f64) -> Vec<f64> {
    let mut leaves = Vec::new();
    solid.leaves(&mut leaves);
    let mut k: Vec<f64> = leaves.iter().flat_map(|p| {
        let b = p.bounds();
        [b.min[axis], b.max[axis]]
    }).filter(|v| *v > lo && *v < hi).chain([lo, hi]).collect();
    k.sort_by(f64::total_cmp);
    k.dedup();
    k
}

fn numeric(solid: &Solid, chords: &mut usize) -> Result<SolidVolume, SolidError> {
    let b = solid.bounds();
    let ext = [0, 1, 2].map(|i| b.max[i] - b.min[i]);
    if ext.iter().any(|e| !(*e > 0.0)) {
        return Ok(SolidVolume { volume_m3: 0.0, error_m3: 0.0, exact: true });
    }
    let (kx, ky) = (knots(solid, 0, b.min[0], b.max[0]), knots(solid, 1, b.min[1], b.max[1]));
    let mut leaves = Vec::new();
    solid.leaves(&mut leaves);
    let (primitives, left) = (leaves.len(), Cell::new(*chords));
    let inner_error = Cell::new(0.0f64);
    let box_volume = ext[0] * ext[1] * ext[2];
    let tol = SIMPSON_RELATIVE_TOLERANCE * box_volume;
    let mut outer_error = 0.0;
    let mut column = |y: f64| {
        let mut err = 0.0;
        let mut length = |x: f64| {
            left.set(left.get().checked_sub(primitives)?);
            Some(solid.spans(x, y).iter().map(|s| s.1 - s.0).sum::<f64>())
        };
        let area = integrate(&mut length, &kx, tol / ext[1], &mut err)?;
        inner_error.set(inner_error.get().max(err));
        Some(area)
    };
    let volume = integrate(&mut column, &ky, tol, &mut outer_error);
    *chords = left.get();
    let error_m3 = outer_error + inner_error.get() * ext[1];
    volume.filter(|_| error_m3 <= MAX_RELATIVE_ERROR * box_volume).map(|volume_m3| SolidVolume { volume_m3, error_m3, exact: false }).ok_or(SolidError::OutsideModel)
}

/// 📦️ Exact world bounds of the tree (rotations applied; union = hull, intersection = overlap, difference = minuend).
pub fn bounding_box(node: &GeometryNode, catalogue: &GeometryCatalogue) -> Result<BoundingBox, SolidError> {
    bounding_box_within(node, catalogue, &mut Effort::shape())
}

/// 📦️ [`bounding_box`] paid from `effort`.
pub fn bounding_box_within(node: &GeometryNode, catalogue: &GeometryCatalogue, effort: &mut Effort) -> Result<BoundingBox, SolidError> {
    resolve(node, catalogue, effort).map(|s| s.bounds())
}

/// 🧊️ Solid volume of the tree in cubic metres.
pub fn solid_volume(node: &GeometryNode, catalogue: &GeometryCatalogue) -> Result<SolidVolume, SolidError> {
    solid_volume_within(node, catalogue, &mut Effort::shape())
}

/// 🧊️ [`solid_volume`] paid from `effort`; a volume the work does not suffice for, or that does not converge, is no result.
pub fn solid_volume_within(node: &GeometryNode, catalogue: &GeometryCatalogue, effort: &mut Effort) -> Result<SolidVolume, SolidError> {
    let solid = resolve(node, catalogue, effort)?;
    let granted = effort.chords.min(MAX_SHAPE_CHORDS);
    let mut left = granted;
    let volume = match solid.exact(&mut left) {
        Ok(Some(volume_m3)) => Ok(SolidVolume { volume_m3, error_m3: 0.0, exact: true }),
        Ok(None) => numeric(&solid, &mut left),
        Err(error) => Err(error),
    };
    effort.chords -= granted - left;
    volume
}

/// 🧱️ Every primitive of the tree in its world frame, rotations and translations applied, references resolved.
pub fn placed_primitives(node: &GeometryNode, catalogue: &GeometryCatalogue) -> Result<Vec<Primitive>, SolidError> {
    placed_primitives_within(node, catalogue, &mut Effort::shape())
}

/// 🧱️ [`placed_primitives`] paid from `effort`.
pub fn placed_primitives_within(node: &GeometryNode, catalogue: &GeometryCatalogue, effort: &mut Effort) -> Result<Vec<Primitive>, SolidError> {
    let solid = resolve(node, catalogue, effort)?;
    let mut found = Vec::new();
    solid.leaves(&mut found);
    Ok(found.into_iter().copied().collect())
}
