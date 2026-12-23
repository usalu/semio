//! 🧭️ Vector algebra on the shared `point` and `vector` values with x, y and z.

use super::declaration::{channel, coordinates, number, Declaration, COORDINATES, NUMBER};
use super::output::read_coordinates;
use flow_extension_sdk::authoring::{number as scalar, outputs, read_number};
use flow_extension_sdk::immediate_operator;
use neural_engine::{Atom, ChannelSpec, Dictionary, EvalError, Registry, Value};

/// ➕️ Sum of two vectors.
pub(super) fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// ➖️ Difference of two vectors.
pub(super) fn subtract(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: [f64; 3], factor: f64) -> [f64; 3] {
    a.map(|component| component * factor)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: [f64; 3]) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}

fn unit(a: [f64; 3], name: &str) -> Result<[f64; 3], EvalError> {
    let largest = a.iter().fold(0.0_f64, |largest, component| largest.max(component.abs()));
    if largest == 0.0 {
        return Err(EvalError::InvalidInput(format!("{name} has no direction")));
    }
    let scaled = a.map(|component| component / largest);
    let length = length(scaled);
    Ok(scaled.map(|component| component / length))
}

fn rotate(vector: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (sine, cosine) = angle.sin_cos();
    add(add(scale(vector, cosine), scale(cross(axis, vector), sine)), scale(axis, dot(axis, vector) * (1.0 - cosine)))
}

fn structured(schema: &str, value: [f64; 3]) -> Result<Value, EvalError> {
    if value.iter().any(|component| !component.is_finite()) {
        return Err(EvalError::InvalidInput("the result is not a finite number".into()));
    }
    Ok(Value::Dictionary(Dictionary::with_schema(schema).insert("x", Value::Atom(Atom::Decimal(value[0]))).insert("y", Value::Atom(Atom::Decimal(value[1]))).insert("z", Value::Atom(Atom::Decimal(value[2])))))
}

immediate_operator!(
    /// 🧩️ Splits a point or vector into x, y and z.
    Components, |input| {
        let (_, [x, y, z]) = read_coordinates(input, "vector")?;
        Ok(outputs([("x", scalar(x)?), ("y", scalar(y)?), ("z", scalar(z)?)]))
    }
);
immediate_operator!(
    /// 🔍️ Multiplies a vector by a number.
    Scale, |input| {
        let (schema, vector) = read_coordinates(input, "vector")?;
        let factor = read_number(input, "factor")?;
        Ok(outputs([("scaled", structured(schema, scale(vector, factor))?)]))
    }
);
immediate_operator!(
    /// ⏺️ Dot product.
    Dot, |input| {
        let ((_, a), (_, b)) = (read_coordinates(input, "a")?, read_coordinates(input, "b")?);
        Ok(outputs([("dot", scalar(dot(a, b))?)]))
    }
);
immediate_operator!(
    /// ❌️ Cross product.
    Cross, |input| {
        let ((_, a), (_, b)) = (read_coordinates(input, "a")?, read_coordinates(input, "b")?);
        Ok(outputs([("cross", structured("vector", cross(a, b))?)]))
    }
);
immediate_operator!(
    /// 📏️ Length of a vector.
    Length, |input| {
        let (_, vector) = read_coordinates(input, "vector")?;
        Ok(outputs([("length", scalar(length(vector))?)]))
    }
);
immediate_operator!(
    /// 🧭️ Vector of length one with the same direction.
    Normalize, |input| {
        let (_, vector) = read_coordinates(input, "vector")?;
        Ok(outputs([("normalized", structured("vector", unit(vector, "vector")?)?)]))
    }
);
immediate_operator!(
    /// ↔️ Distance between two points.
    Distance, |input| {
        let ((_, a), (_, b)) = (read_coordinates(input, "a")?, read_coordinates(input, "b")?);
        Ok(outputs([("distance", scalar(length(subtract(a, b)))?)]))
    }
);
immediate_operator!(
    /// 📐️ Angle between two vectors in radians.
    Angle, |input| {
        let ((_, a), (_, b)) = (read_coordinates(input, "a")?, read_coordinates(input, "b")?);
        let (a, b) = (unit(a, "a")?, unit(b, "b")?);
        Ok(outputs([("angle", scalar(length(cross(a, b)).atan2(dot(a, b)))?)]))
    }
);
immediate_operator!(
    /// 🎚️ Blends two points or vectors.
    VectorLerp, |input| {
        let ((schema, a), (_, b)) = (read_coordinates(input, "a")?, read_coordinates(input, "b")?);
        let t = read_number(input, "t")?;
        Ok(outputs([("interpolated", structured(schema, add(scale(a, 1.0 - t), scale(b, t)))?)]))
    }
);
immediate_operator!(
    /// 🔄️ Turns a point or vector about an axis through the origin by radians.
    Rotate, |input| {
        let (schema, vector) = read_coordinates(input, "vector")?;
        let (_, axis) = read_coordinates(input, "axis")?;
        let angle = read_number(input, "angle")?;
        Ok(outputs([("rotated", structured(schema, rotate(vector, unit(axis, "axis")?, angle))?)]))
    }
);

fn vector_in(x: f64, y: f64, z: f64) -> ChannelSpec {
    coordinates("V", "Vec", "vector", "Vector", "vector", [x, y, z])
}

fn pair() -> Vec<ChannelSpec> {
    vec![coordinates("A", "A", "a", "First", "vector", [1.0, 0.0, 0.0]), coordinates("B", "B", "b", "Second", "vector", [0.0, 1.0, 0.0])]
}

fn number_out(code: &str, abbreviation: &str, name: &str, full_name: &str) -> Vec<ChannelSpec> {
    vec![channel(code, abbreviation, name, full_name, NUMBER)]
}

fn vector_out(code: &str, abbreviation: &str, name: &str, full_name: &str, types: &[&str]) -> Vec<ChannelSpec> {
    vec![channel(code, abbreviation, name, full_name, types)]
}

const ONE: &[&[&str]] = &[&["vector"], &["point"]];
const TWO: &[&[&str]] = &[&["vector", "vector"], &["point", "point"], &["point", "vector"], &["vector", "point"]];

/// 📦️ Registers the vector operators.
pub(super) fn register(registry: &mut Registry) {
    let declare = |id: &'static str, name: &'static str, abbreviation: &'static str, icon: &'static str, summary: &'static str| Declaration { id, name, abbreviation, icon, group: "Vector", summary };
    declare("math.vector.components", "Components", "XYZ", "🧩️", "Splits a point or vector into x, y and z.")
        .register(registry, vec![vector_in(0.0, 0.0, 0.0)], vec![channel("X", "X", "x", "X", NUMBER), channel("Y", "Y", "y", "Y", NUMBER), channel("Z", "Z", "z", "Z", NUMBER)], ONE, NUMBER, || Box::new(Components));
    declare("math.vector.scale", "Scale Vector", "Scl", "🔍️", "Multiplies a point or vector by a number.").register(
        registry,
        vec![vector_in(0.0, 0.0, 0.0), number("F", "Fac", "factor", "Factor", 1.0)],
        vector_out("S", "Scld", "scaled", "Scaled", COORDINATES),
        &[&["vector", "number"], &["point", "number"]],
        COORDINATES,
        || Box::new(Scale),
    );
    declare("math.vector.dot", "Dot Product", "Dot", "⏺️", "Dot product of two vectors.").register(registry, pair(), number_out("D", "Dot", "dot", "Dot Product"), TWO, NUMBER, || Box::new(Dot));
    declare("math.vector.cross", "Cross Product", "Crs", "⚔️", "Vector at right angles to two vectors.").register(registry, pair(), vector_out("C", "Crs", "cross", "Cross Product", &["vector"]), TWO, &["vector"], || Box::new(Cross));
    declare("math.vector.length", "Vector Length", "Len", "🧵️", "Length of a vector.").register(registry, vec![vector_in(1.0, 0.0, 0.0)], number_out("L", "Len", "length", "Length"), ONE, NUMBER, || Box::new(Length));
    declare("math.vector.normalize", "Normalize", "Unit", "🪡️", "Vector of length one in the same direction.")
        .register(registry, vec![vector_in(1.0, 0.0, 0.0)], vector_out("U", "Unit", "normalized", "Normalized", &["vector"]), ONE, &["vector"], || Box::new(Normalize));
    declare("math.vector.distance", "Distance", "Dist", "👣️", "Distance between two points.").register(registry, pair(), number_out("D", "Dist", "distance", "Distance"), TWO, NUMBER, || Box::new(Distance));
    declare("math.vector.angle", "Vector Angle", "VAng", "🪃️", "Angle in radians between two vectors.").register(registry, pair(), number_out("An", "Ang", "angle", "Angle"), TWO, NUMBER, || Box::new(Angle));
    declare("math.vector.lerp", "Vector Lerp", "VLrp", "🪄️", "Blends from one point or vector to another by a fraction.").register(
        registry,
        pair().into_iter().chain([number("P", "At", "t", "Fraction", 0.5)]).collect(),
        vector_out("I", "Lerp", "interpolated", "Interpolated", COORDINATES),
        &[&["vector", "vector", "number"], &["point", "point", "number"]],
        COORDINATES,
        || Box::new(VectorLerp),
    );
    declare("math.vector.rotate", "Rotate Vector", "Rot", "⚙️", "Turns a point or vector about an axis by an angle in radians.").register(
        registry,
        vec![vector_in(1.0, 0.0, 0.0), coordinates("Ax", "Axis", "axis", "Axis", "vector", [0.0, 0.0, 1.0]), number("An", "Ang", "angle", "Angle", 0.0)],
        vector_out("R", "Rot", "rotated", "Rotated", COORDINATES),
        &[&["vector", "vector", "number"], &["point", "vector", "number"]],
        COORDINATES,
        || Box::new(Rotate),
    );
}
