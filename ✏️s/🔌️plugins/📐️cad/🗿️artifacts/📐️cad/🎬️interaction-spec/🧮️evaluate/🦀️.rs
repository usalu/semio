//! 🧮️ The pure, total evaluator of `spatial://schema/json/expression`: a bad operand gives `null`, never a panic, and
//! paths resolve by reference so no evaluation copies the whole session context.
//! @see [`super::Expr`]

use semio_framework_3d_brep_engine::Brep;
use super::{DefinitionSpec, Expr, ExprBinding, ExprBinop, ExprFold, ExprFunction, ExprPathRoot, ExprPathSegment};
use semio_framework_value::DslValue;
use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::sync::OnceLock;

/// 🔢️ The largest list a `sequence` builds.
pub const SEQUENCE_LIMIT: f64 = 256.0;

/// 〰️ The most points one spline sampling call returns.
const SAMPLE_LIMIT: usize = 256;

/// ➕️ Evaluation environment for {@link Expr}: `context` is the engagement session's persistent
/// state, `event` is the payload of the event currently being handled (if any), `definitions` the running pass.
pub struct ExprEnv<'a> {
    pub context: &'a HashMap<String, DslValue>,
    pub event: Option<&'a DslValue>,
    pub definitions: Option<&'a DefinitionPass<'a>>,
    /// 🔮️ The result of the tool's commit as far as it is computed.
    pub result: Option<&'a DslValue>,
}

thread_local! {
    static DEFINITION_EVALUATIONS: Cell<u64> = const { Cell::new(0) };
}

/// 🔢️ How many definition values this thread has computed; a pass computes each referenced one once.
pub fn definition_evaluations() -> u64 {
    DEFINITION_EVALUATIONS.get()
}

/// 🎟️ The memo of one pass — one guard, effect, display evaluation or commit. It must not outlive a change of the
/// context or event it was evaluated against.
pub struct DefinitionPass<'a> {
    specs: &'a [DefinitionSpec],
    slots: Box<[OnceCell<DslValue>]>,
}

impl<'a> DefinitionPass<'a> {
    pub fn new(specs: &'a [DefinitionSpec]) -> Self {
        Self { specs, slots: specs.iter().map(|_| OnceCell::new()).collect() }
    }

    fn value<'v>(&'v self, index: usize, env: &ExprEnv<'v>) -> Option<&'v DslValue>
    where
        'a: 'v,
    {
        static NONE: OnceLock<HashMap<String, DslValue>> = OnceLock::new();
        let spec = self.specs.get(index)?;
        Some(self.slots.get(index)?.get_or_init(|| {
            DEFINITION_EVALUATIONS.set(DEFINITION_EVALUATIONS.get() + 1);
            eval(&spec.value, env, NONE.get_or_init(HashMap::new), None).into_owned()
        }))
    }
}

struct Scope<'s> {
    name: &'s str,
    value: &'s DslValue,
    parent: Option<&'s Scope<'s>>,
}

type Point = [f64; 3];

const EPSILON: f64 = 1e-9;
/// 📏️ Consecutive outline points closer than this are one.
const MERGE: f64 = 1e-6;
/// 📄️ How far a point may leave its outline's plane, metres.
const FLATNESS: f64 = 1e-4;

/// ⚙️ Evaluates an {@link Expr} against `env` and an outer binding scope (`vars`).
pub fn evaluate_expr(expr: &Expr, env: &ExprEnv<'_>, vars: &HashMap<String, DslValue>) -> DslValue {
    eval(expr, env, vars, None).into_owned()
}

/// ✅️ The truth of a value as guards, `if` and the boolean combinators read it.
pub fn truthy(value: &DslValue) -> bool {
    match value {
        DslValue::Null => false,
        DslValue::Bool(b) => *b,
        DslValue::Number(_) => value.as_f64().is_some_and(|v| v != 0.0),
        DslValue::String(s) => !s.is_empty(),
        DslValue::Bytes(b) => !b.is_empty(),
        DslValue::Array(a) => !a.is_empty(),
        DslValue::Object(o) => !o.is_empty(),
    }
}

/// 📍️ A `[x, y, z]` value of three finite numbers.
pub fn as_point(value: &DslValue) -> Option<Point> {
    match value.as_array()? {
        [x, y, z] => {
            let point = [x.as_f64()?, y.as_f64()?, z.as_f64()?];
            point.iter().all(|component| component.is_finite()).then_some(point)
        }
        _ => None,
    }
}

fn as_points(value: &DslValue) -> Option<Vec<Point>> {
    value.as_array()?.iter().map(as_point).collect()
}

fn walk<'v>(start: &'v DslValue, segments: &[ExprPathSegment]) -> Option<&'v DslValue> {
    segments.iter().try_fold(start, |current, segment| match segment {
        ExprPathSegment::Field { name } => current.get(name),
        ExprPathSegment::Index { index } => current.as_array()?.get(*index),
    })
}

fn resolve<'v>(env: &ExprEnv<'v>, root: ExprPathRoot, segments: &[ExprPathSegment]) -> Option<Cow<'v, DslValue>> {
    match root {
        ExprPathRoot::Context => match segments.split_first() {
            None => Some(Cow::Owned(DslValue::object(env.context.iter().map(|(k, v)| (k.clone(), v.clone()))))),
            Some((ExprPathSegment::Field { name }, rest)) => walk(env.context.get(name)?, rest).map(Cow::Borrowed),
            Some(_) => None,
        },
        ExprPathRoot::Event => walk(env.event?, segments).map(Cow::Borrowed),
        ExprPathRoot::Params => None,
        ExprPathRoot::Result => walk(env.result?, segments).map(Cow::Borrowed),
    }
}

fn not_empty(value: &DslValue) -> bool {
    match value {
        DslValue::Null => false,
        DslValue::Array(a) => !a.is_empty(),
        DslValue::Object(o) => !o.is_empty(),
        DslValue::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn equal(a: &DslValue, b: &DslValue) -> bool {
    match (a, b) {
        (DslValue::Number(a), DslValue::Number(b)) => a.as_f64() == b.as_f64(),
        (DslValue::Array(a), DslValue::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b)),
        (DslValue::Object(a), DslValue::Object(b)) => a.len() == b.len() && a.iter().all(|(key, value)| b.iter().any(|(other, found)| other == key && equal(value, found))),
        _ => a == b,
    }
}

fn number(value: f64) -> DslValue {
    if value.is_finite() {
        DslValue::float(value)
    } else {
        DslValue::Null
    }
}

fn point(value: Point) -> DslValue {
    if value.iter().all(|component| component.is_finite()) {
        DslValue::Array(value.iter().map(|component| DslValue::float(*component)).collect())
    } else {
        DslValue::Null
    }
}

fn eval_let<'v>(bindings: &'v [ExprBinding], body: &'v Expr, env: &ExprEnv<'v>, vars: &'v HashMap<String, DslValue>, scope: Option<&Scope<'_>>) -> Cow<'v, DslValue> {
    let Some((first, rest)) = bindings.split_first() else {
        return eval(body, env, vars, scope);
    };
    let value = eval(&first.value, env, vars, scope).into_owned();
    let inner = Scope { name: &first.name, value: &value, parent: scope };
    Cow::Owned(eval_let(rest, body, env, vars, Some(&inner)).into_owned())
}

fn lookup<'v>(name: &str, vars: &'v HashMap<String, DslValue>, mut scope: Option<&Scope<'_>>) -> Cow<'v, DslValue> {
    while let Some(current) = scope {
        if current.name == name {
            return Cow::Owned(current.value.clone());
        }
        scope = current.parent;
    }
    vars.get(name).map_or(Cow::Owned(DslValue::Null), Cow::Borrowed)
}

fn eval<'v>(expr: &'v Expr, env: &ExprEnv<'v>, vars: &'v HashMap<String, DslValue>, scope: Option<&Scope<'_>>) -> Cow<'v, DslValue> {
    let flag = |value: bool| Cow::Owned(DslValue::Bool(value));
    let holds = |arg: &'v Expr| truthy(&eval(arg, env, vars, scope));
    let scalar = |arg: &'v Expr| eval(arg, env, vars, scope).as_f64();
    let owned = |arg: &'v Expr| eval(arg, env, vars, scope).into_owned();
    match expr {
        Expr::Path { root, segments } => resolve(env, *root, segments).unwrap_or(Cow::Owned(DslValue::Null)),
        Expr::Const { value } => Cow::Borrowed(value),
        Expr::Var { name } => lookup(name, vars, scope),
        Expr::Let { bindings, body } => eval_let(bindings, body, env, vars, scope),
        Expr::Exists { target } => flag(resolve(env, target.root, &target.segments).is_some_and(|value| !value.is_null())),
        Expr::NotEmpty { target } => flag(resolve(env, target.root, &target.segments).is_some_and(|value| not_empty(&value))),
        Expr::All { args } => flag(args.iter().all(holds)),
        Expr::Any { args } => flag(args.iter().any(holds)),
        Expr::Not { arg } => flag(!holds(arg)),
        Expr::Abs { arg } => Cow::Owned(scalar(arg).map_or(DslValue::Null, |value| number(value.abs()))),
        Expr::Distance { a, b } => {
            let ends = as_point(&eval(a, env, vars, scope)).zip(as_point(&eval(b, env, vars, scope)));
            Cow::Owned(ends.map_or(DslValue::Null, |(a, b)| number(length(sub(a, b)))))
        }
        Expr::KernelCall { .. } => Cow::Owned(DslValue::Null),
        Expr::Binop { operation, left, right } => {
            let (left, right) = (eval(left, env, vars, scope), eval(right, env, vars, scope));
            let numbers = left.as_f64().zip(right.as_f64());
            let compare = |test: fn(f64, f64) -> bool| DslValue::Bool(numbers.is_some_and(|(a, b)| test(a, b)));
            let compute = |apply: fn(f64, f64) -> f64| numbers.map_or(DslValue::Null, |(a, b)| number(apply(a, b)));
            Cow::Owned(match operation {
                ExprBinop::Equal => DslValue::Bool(equal(&left, &right)),
                ExprBinop::NotEqual => DslValue::Bool(!equal(&left, &right)),
                ExprBinop::Greater => compare(|a, b| a > b),
                ExprBinop::Less => compare(|a, b| a < b),
                ExprBinop::GreaterEqual => compare(|a, b| a >= b),
                ExprBinop::LessEqual => compare(|a, b| a <= b),
                ExprBinop::Add => compute(|a, b| a + b),
                ExprBinop::Subtract => compute(|a, b| a - b),
                ExprBinop::Multiply => compute(|a, b| a * b),
                ExprBinop::Divide => compute(|a, b| a / b),
            })
        }
        Expr::Fold { operation, args } => {
            let values: Option<Vec<f64>> = args.iter().map(scalar).collect();
            let pick: fn(f64, f64) -> f64 = match operation {
                ExprFold::Min => f64::min,
                ExprFold::Max => f64::max,
            };
            Cow::Owned(values.and_then(|values| values.into_iter().reduce(pick)).map_or(DslValue::Null, number))
        }
        Expr::Vector { x, y, z } => {
            let components = scalar(x).zip(scalar(y)).zip(scalar(z));
            Cow::Owned(components.map_or(DslValue::Null, |((x, y), z)| point([x, y, z])))
        }
        Expr::If { condition, then, otherwise } => eval(if holds(condition) { then } else { otherwise }, env, vars, scope),
        Expr::List { items } => Cow::Owned(DslValue::Array(items.iter().map(owned).collect())),
        Expr::Object { fields } => {
            let mut entries: Vec<(String, DslValue)> = fields.iter().map(|(name, value)| (name.clone(), owned(value))).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Cow::Owned(DslValue::Object(entries))
        }
        Expr::Sequence { count, index, item } => {
            let Some(count) = scalar(count).filter(|count| count.is_finite()) else {
                return Cow::Owned(DslValue::Null);
            };
            let count = count.floor().clamp(0.0, SEQUENCE_LIMIT) as u32;
            let items = (0..count)
                .map(|position| {
                    let value = DslValue::float(f64::from(position));
                    let inner = Scope { name: index, value: &value, parent: scope };
                    eval(item, env, vars, Some(&inner)).into_owned()
                })
                .collect();
            Cow::Owned(DslValue::Array(items))
        }
        Expr::Definition { index, .. } => env.definitions.and_then(|pass| pass.value(*index as usize, env)).map_or(Cow::Owned(DslValue::Null), Cow::Borrowed),
        Expr::Call { function, args } => {
            let args: Vec<Cow<'v, DslValue>> = args.iter().map(|arg| eval(arg, env, vars, scope)).collect();
            Cow::Owned(call(*function, &args).unwrap_or(DslValue::Null))
        }
    }
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Point, factor: f64) -> Point {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: Point) -> f64 {
    dot(a, a).sqrt()
}

fn lerp(a: Point, b: Point, t: f64) -> Point {
    add(a, scale(sub(b, a), t))
}

fn parameter(p: Point, a: Point, b: Point) -> Option<f64> {
    let direction = sub(b, a);
    let squared = dot(direction, direction);
    (squared > EPSILON * EPSILON).then(|| (dot(sub(p, a), direction) / squared).clamp(0.0, 1.0))
}

fn polygon(value: &DslValue) -> Option<Vec<Point>> {
    as_points(value).filter(|points| points.len() >= 3)
}

fn index_of(value: f64) -> Option<usize> {
    (value >= 0.0 && value.fract() == 0.0).then_some(value as usize)
}

fn plan_area(points: &[Point]) -> f64 {
    let origin = points.first().copied().unwrap_or_default();
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| {
            let (a, b) = (sub(*a, origin), sub(*b, origin));
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        * 0.5
}

/// 🧭️ Twice the area of an outline along its plane's normal, by the triangle fan of its first point.
fn area_vector(points: &[Point]) -> Point {
    let origin = points.first().copied().unwrap_or_default();
    points.get(1..).unwrap_or_default().windows(2).fold([0.0; 3], |sum, pair| add(sum, cross(sub(pair[0], origin), sub(pair[1], origin))))
}

fn longer(best: Point, next: Point) -> Point {
    if length(next) > length(best) {
        next
    } else {
        best
    }
}

/// 🚧️ Why an outline bounds no area: `nonPlanar`, `selfIntersecting` or nothing.
fn polygon_defect(points: &[Point]) -> &'static str {
    let count = points.len();
    let ring: Vec<Point> = (0..count).filter(|at| length(sub(points[*at], points[(at + count - 1) % count])) > MERGE).map(|at| points[at]).collect();
    if ring.len() < 3 {
        return "";
    }
    let mut normal = area_vector(&ring);
    if length(normal) <= EPSILON {
        let arm = ring.iter().fold([0.0; 3], |best, p| longer(best, sub(*p, ring[0])));
        normal = ring.iter().fold([0.0; 3], |best, p| longer(best, cross(arm, sub(*p, ring[0]))));
    }
    if length(normal) <= EPSILON {
        return "";
    }
    let normal = scale(normal, 1.0 / length(normal));
    let centre = scale(ring.iter().fold([0.0; 3], |sum, p| add(sum, *p)), 1.0 / ring.len() as f64);
    if ring.iter().any(|p| dot(sub(*p, centre), normal).abs() > FLATNESS) {
        return "nonPlanar";
    }
    let drop = (1..3).fold(0, |best, axis| if normal[axis].abs() > normal[best].abs() { axis } else { best });
    let flat: Vec<[f64; 2]> = ring.iter().map(|p| if drop == 0 { [p[1], p[2]] } else if drop == 1 { [p[0], p[2]] } else { [p[0], p[1]] }).collect();
    let sides = flat.len();
    let crossing = (0..sides).any(|i| (i + 2..sides - usize::from(i == 0)).any(|j| segments_cross(flat[i], flat[(i + 1) % sides], flat[j], flat[(j + 1) % sides])));
    if crossing {
        "selfIntersecting"
    } else {
        ""
    }
}

/// ✖️ Whether the segments `ab` and `cd` pass through each other; touching does not count.
fn segments_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    side(a, b, c) * side(a, b, d) < -EPSILON * EPSILON && side(c, d, a) * side(c, d, b) < -EPSILON * EPSILON
}

fn plan_centroid(points: &[Point]) -> Option<Point> {
    let origin = *points.first()?;
    let height = points.iter().map(|p| p[2]).sum::<f64>() / points.len() as f64;
    let area = plan_area(points);
    if area.abs() <= EPSILON {
        return None;
    }
    let (mut x, mut y) = (0.0, 0.0);
    for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (a, b) = (sub(*a, origin), sub(*b, origin));
        let weight = a[0] * b[1] - b[0] * a[1];
        x += (a[0] + b[0]) * weight;
        y += (a[1] + b[1]) * weight;
    }
    Some([origin[0] + x / (6.0 * area), origin[1] + y / (6.0 * area), height])
}

/// 🚪️ The run starts left on `0..length - width`: every opening sharing height with `sill..head` blocks the open
/// interval `(from - width, to)`; an exact fit stays as an interval of zero length.
fn free_intervals(openings: &[DslValue], length: f64, width: f64, sill: f64, head: f64) -> Option<Vec<[f64; 2]>> {
    let mut blocked = Vec::with_capacity(openings.len());
    for opening in openings {
        let side = |key: &str| opening.get(key).and_then(DslValue::as_f64).filter(|side| side.is_finite());
        let (from, to, low, high) = (side("from")?, side("to")?, side("sill")?, side("head")?);
        if head.min(high) - sill.max(low) > 1e-6 && to > from - width {
            blocked.push([from - width, to]);
        }
    }
    if width > length + 1e-6 {
        return Some(Vec::new());
    }
    blocked.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let last = (length - width).max(0.0);
    let mut free = Vec::new();
    let mut cursor = 0.0_f64;
    for [low, high] in blocked {
        if low >= cursor - 1e-6 && cursor <= last + 1e-6 {
            let start = cursor.min(last);
            free.push([start, low.min(last).max(start)]);
        }
        cursor = cursor.max(high);
    }
    if cursor <= last + 1e-6 {
        free.push([cursor.min(last), last]);
    }
    Some(free)
}

/// 〰️ `count` points at even parameter steps of the spline the commit builds from `points`: over them as control points with
/// a `degree`, without one through them; a closed curve ends on its start. `None` where the commit refuses.
fn spline_points(points: &[Point], degree: Option<usize>, closed: bool, count: usize) -> Option<DslValue> {
    if !(2..=SAMPLE_LIMIT).contains(&count) || degree.is_some_and(|degree| !(1..=5).contains(&degree)) {
        return None;
    }
    let same = |left: &Point, right: &Point| left.iter().zip(right).all(|(a, b)| (a - b).abs() <= 1e-9);
    if degree.is_none() && (points.windows(2).any(|pair| same(&pair[0], &pair[1])) || closed && points.first().zip(points.last()).is_some_and(|(first, last)| same(first, last))) {
        return None;
    }
    let mut kernel = Brep::new();
    let (curve, _) = match degree {
        Some(degree) => kernel.control_point_curve_sync(points, degree, closed),
        None => kernel.smooth_curve_sync(points, closed),
    }
    .ok()?;
    let piece = kernel.spline_piece_sync(&curve).ok()?;
    let last = count - 1;
    let mut samples: Vec<Point> = (0..count).map(|step| piece.point(step as f64 / last as f64)).collect();
    if closed {
        samples[last] = samples[0];
    }
    Some(DslValue::Array(samples.into_iter().map(point).collect()))
}

fn call(function: ExprFunction, args: &[Cow<'_, DslValue>]) -> Option<DslValue> {
    use ExprFunction as F;
    let arity = match function {
        F::Min | F::Max => args.len().max(1),
        F::Sqrt | F::Sin | F::Cos | F::Tan | F::Round | F::Floor | F::Ceil | F::Sign | F::Radians | F::Degrees | F::Length | F::Normalize | F::Perpendicular2d | F::Count | F::Last | F::Flatten | F::PolygonArea | F::PolygonPerimeter | F::PolygonCentroid | F::PolygonDefect | F::Sum => 1,
        F::Atan2 | F::Field | F::SnapTo | F::Add | F::Sub | F::Scale | F::Dot | F::Cross | F::Distance | F::Midpoint | F::Component | F::RotateZ | F::Angle2d | F::Item | F::NearestInterval => 2,
        F::Clamp | F::Lerp | F::ProjectOnSegment | F::ParameterOnSegment => 3,
        F::Overlaps | F::FreeIntervals => 5,
        F::BsplinePoints => 4,
        F::InterpolatedPoints => 3,
    };
    if args.len() != arity {
        return None;
    }
    let n = |index: usize| args[index].as_f64().filter(|value| value.is_finite());
    let v = |index: usize| as_point(&args[index]);
    let list = |index: usize| args[index].as_array();
    let numbers = || (0..args.len()).map(n).collect::<Option<Vec<f64>>>();
    Some(match function {
        F::Sqrt => number(n(0)?.sqrt()),
        F::Sin => number(n(0)?.sin()),
        F::Cos => number(n(0)?.cos()),
        F::Tan => number(n(0)?.tan()),
        F::Atan2 => number(n(0)?.atan2(n(1)?)),
        F::Round => number(n(0)?.round()),
        F::Floor => number(n(0)?.floor()),
        F::Ceil => number(n(0)?.ceil()),
        F::Sign => {
            let value = n(0)?;
            number(if value > 0.0 { 1.0 } else if value < 0.0 { -1.0 } else { 0.0 })
        }
        F::Min => number(numbers()?.into_iter().reduce(f64::min)?),
        F::Max => number(numbers()?.into_iter().reduce(f64::max)?),
        F::Clamp => {
            let (value, low, high) = (n(0)?, n(1)?, n(2)?);
            (low <= high).then(|| number(value.clamp(low, high)))?
        }
        F::Radians => number(n(0)?.to_radians()),
        F::Degrees => number(n(0)?.to_degrees()),
        F::SnapTo => {
            let (value, step) = (n(0)?, n(1)?);
            (step > 0.0).then(|| number((value / step).round() * step))?
        }
        F::Add => point(add(v(0)?, v(1)?)),
        F::Sub => point(sub(v(0)?, v(1)?)),
        F::Scale => point(scale(v(0)?, n(1)?)),
        F::Dot => number(dot(v(0)?, v(1)?)),
        F::Cross => point(cross(v(0)?, v(1)?)),
        F::Length => number(length(v(0)?)),
        F::Normalize => {
            let vector = v(0)?;
            let size = length(vector);
            (size > EPSILON).then(|| point(scale(vector, 1.0 / size)))?
        }
        F::Distance => number(length(sub(v(0)?, v(1)?))),
        F::Midpoint => point(lerp(v(0)?, v(1)?, 0.5)),
        F::Lerp => point(lerp(v(0)?, v(1)?, n(2)?)),
        F::Component => {
            let vector = v(0)?;
            number(*vector.get(index_of(n(1)?)?)?)
        }
        F::RotateZ => {
            let (vector, (sin, cos)) = (v(0)?, n(1)?.sin_cos());
            point([vector[0] * cos - vector[1] * sin, vector[0] * sin + vector[1] * cos, vector[2]])
        }
        F::Perpendicular2d => {
            let vector = v(0)?;
            point([-vector[1], vector[0], 0.0])
        }
        F::ProjectOnSegment => {
            let (p, a, b) = (v(0)?, v(1)?, v(2)?);
            point(lerp(a, b, parameter(p, a, b)?))
        }
        F::ParameterOnSegment => number(parameter(v(0)?, v(1)?, v(2)?)?),
        F::Angle2d => {
            let direction = sub(v(1)?, v(0)?);
            (direction[0].hypot(direction[1]) > EPSILON).then(|| number(direction[1].atan2(direction[0])))?
        }
        F::Field => {
            args[0].as_object()?;
            args[0].get(args[1].as_str()?)?.clone()
        }
        F::Count => number(list(0)?.len() as f64),
        F::Item => list(0)?.get(index_of(n(1)?)?)?.clone(),
        F::Last => list(0)?.last()?.clone(),
        F::Flatten => DslValue::Array(list(0)?.iter().flat_map(|item| item.as_array().map_or_else(|| std::slice::from_ref(item), |inner| inner)).cloned().collect()),
        F::PolygonArea => {
            let points = polygon(&args[0])?;
            number(polygon_defect(&points).is_empty().then(|| length(area_vector(&points)) * 0.5)?)
        }
        F::Sum => number(list(0)?.iter().map(|item| item.as_f64().filter(|value| value.is_finite())).sum::<Option<f64>>()?),
        F::FreeIntervals => {
            let free = free_intervals(list(0)?, n(1)?, n(2)?, n(3)?, n(4)?)?;
            DslValue::Array(free.into_iter().map(|[low, high]| DslValue::Array(vec![number(low), number(high)])).collect())
        }
        F::NearestInterval => {
            let value = n(1)?;
            let mut best: Option<(f64, f64, &DslValue)> = None;
            for interval in list(0)? {
                let [low, high] = interval.as_array()? else { return None };
                let (low, high) = (low.as_f64()?, high.as_f64()?);
                let away = (low - value).max(value - high).max(0.0);
                if best.is_none_or(|(known, lower, _)| away < known - 1e-9 || (away <= known + 1e-9 && low < lower)) {
                    best = Some((away, low, interval));
                }
            }
            best.map_or(DslValue::Null, |(_, _, interval)| interval.clone())
        }
        F::Overlaps => {
            let (from, to, sill, head) = (n(1)?, n(2)?, n(3)?, n(4)?);
            let mut met = false;
            for opening in list(0)? {
                let side = |key: &str| opening.get(key).and_then(DslValue::as_f64);
                let (start, end, low, high) = (side("from")?, side("to")?, side("sill")?, side("head")?);
                met |= to.min(end) - from.max(start) > 1e-6 && head.min(high) - sill.max(low) > 1e-6;
            }
            DslValue::Bool(met)
        }
        F::BsplinePoints => spline_points(&as_points(&args[0])?, Some(index_of(n(1)?)?), args[2].as_bool()?, index_of(n(3)?)?)?,
        F::InterpolatedPoints => spline_points(&as_points(&args[0])?, None, args[1].as_bool()?, index_of(n(2)?)?)?,
        F::PolygonDefect => DslValue::String(polygon_defect(&polygon(&args[0])?).into()),
        F::PolygonPerimeter => {
            let points = polygon(&args[0])?;
            number(points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| length(sub(*b, *a))).sum())
        }
        F::PolygonCentroid => point(plan_centroid(&polygon(&args[0])?)?),
    })
}
