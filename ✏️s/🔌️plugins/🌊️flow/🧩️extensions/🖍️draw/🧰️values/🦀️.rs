//! 🧰️ Checked readers and builders of the values draw operators exchange.

use super::geometry::{self, Flat, Leaf};
use flow_extension_sdk::authoring::{atom_of, list, number, read_integer, read_items, read_number, read_text};
use flow_extension_sdk::{DrawingHandle, DrawingKernel, DrawingKind, DrawingStore};
use neural_engine::{channel_output, Atom, Dictionary, EvalError, Value};
use semio_framework_2d::{DrawingError, PathSegment, Vec2};
use semio_framework_expression::AngleUnit;

pub use flow_extension_sdk::with_drawing_kernel as with_kernel;

/// 🧯️ Turns a kernel refusal into the error shown on the node.
pub fn kernel(error: DrawingError) -> EvalError {
    EvalError::InvalidInput(error.to_string())
}

/// 🚫️ A refusal in English and German, with no default language.
pub fn refuse(english: impl std::fmt::Display, german: impl std::fmt::Display) -> EvalError {
    EvalError::InvalidInput(format!("{english} / {german}"))
}

/// 📐️ Reads an angle port: degrees, positive counter-clockwise on the y-down page, as the kernel's radians.
pub fn radians(input: &Dictionary, key: &str) -> Result<f64, EvalError> {
    Ok(-AngleUnit::Degree.to_si(read_number(input, key)?))
}

/// ❓️ The value of an input that is connected or has a default.
pub fn optional<'a>(input: &'a Dictionary, key: &str) -> Option<&'a Value> {
    input.get(key).filter(|value| !value.is_null())
}

/// 🔢️ Reads several finite numbers.
pub fn numbers<const N: usize>(input: &Dictionary, keys: [&str; N]) -> Result<[f64; N], EvalError> {
    let mut values = [0.0; N];
    for (value, key) in values.iter_mut().zip(keys) {
        *value = read_number(input, key)?;
    }
    Ok(values)
}

/// ➕️ Reads a number that must not be negative.
pub fn size(input: &Dictionary, key: &str) -> Result<f64, EvalError> {
    let value = read_number(input, key)?;
    if value < 0.0 { Err(refuse(format!("{key} must not be negative"), format!("{key} darf nicht negativ sein"))) } else { Ok(value) }
}

/// 🔟️ Reads a whole number within bounds.
pub fn count(input: &Dictionary, key: &str, low: i64, high: i64) -> Result<usize, EvalError> {
    let value = read_integer(input, key)?;
    if (low..=high).contains(&value) { Ok(value as usize) } else { Err(refuse(format!("{key} must be between {low} and {high}"), format!("{key} muss zwischen {low} und {high} liegen"))) }
}

/// 🗳️ Reads a text that must be one of the listed words.
pub fn choice<T: Copy>(input: &Dictionary, key: &str, options: &[(&str, T)]) -> Result<T, EvalError> {
    let word = read_text(input, key)?;
    options.iter().find(|(name, _)| *name == word).map(|(_, value)| *value).ok_or_else(|| {
        let words = options.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        refuse(format!("{key} must be one of {words}"), format!("{key} muss eines von {words} sein"))
    })
}

fn field(dictionary: &Dictionary, key: &str) -> Option<f64> {
    dictionary.get(key).and_then(atom_of).and_then(Atom::as_f64).filter(|value| value.is_finite())
}

/// 📍️ Reads a point or vector value.
pub fn point_of(value: &Value, what: &str) -> Result<Vec2, EvalError> {
    let dictionary = value.as_dictionary();
    dictionary.and_then(|dictionary| Some([field(dictionary, "x")?, field(dictionary, "y")?])).ok_or_else(|| refuse(format!("{what} must be a point"), format!("{what} muss ein Punkt sein")))
}

/// 📍️ Reads a list of points.
pub fn points(input: &Dictionary, key: &str) -> Result<Vec<Vec2>, EvalError> {
    let items = read_items(input, key)?;
    if items.len() > geometry::MAX_POINTS {
        return Err(refuse(format!("{key} holds more than {} points", geometry::MAX_POINTS), format!("{key} enthält mehr als {} Punkte", geometry::MAX_POINTS)));
    }
    items.into_iter().enumerate().map(|(index, value)| point_of(value, &format!("{key}[{index}]"))).collect()
}

/// 📍️ Reads a list of at least `least` points for the named shape.
pub fn corners_of(input: &Dictionary, key: &str, least: usize, english: &str, german: &str) -> Result<Vec<Vec2>, EvalError> {
    let through = points(input, key)?;
    if through.len() < least {
        return Err(refuse(format!("{english} needs at least {least} points"), format!("{german} braucht mindestens {least} Punkte")));
    }
    Ok(through)
}

/// 🎨️ Reads a color: the `color` value when connected, else the four channel numbers. All parts lie in 0..1.
pub fn color(input: &Dictionary, value_key: &str, prefix: &str, fallback: [f64; 4]) -> Result<[f64; 4], EvalError> {
    let mut parts = fallback;
    match optional(input, value_key) {
        Some(value) => {
            let dictionary = value.as_dictionary().ok_or_else(|| refuse(format!("{value_key} expects a color"), format!("{value_key} erwartet eine Farbe")))?;
            for (part, name) in parts.iter_mut().zip(["red", "green", "blue", "alpha"]) {
                *part = field(dictionary, name).ok_or_else(|| refuse(format!("{value_key} expects a color"), format!("{value_key} erwartet eine Farbe")))?;
            }
        }
        None => {
            for (part, suffix) in parts.iter_mut().zip(["R", "G", "B", "A"]) {
                let key = format!("{prefix}{suffix}");
                if optional(input, &key).is_some() {
                    *part = read_number(input, &key)?;
                }
            }
        }
    }
    if parts.iter().all(|part| (0.0..=1.0).contains(part)) { Ok(parts) } else { Err(refuse(format!("{value_key} parts must be between 0 and 1"), format!("die Anteile von {value_key} müssen zwischen 0 und 1 liegen"))) }
}

/// 🖊️ A drawing as it arrives on a wire.
pub struct Drawing {
    pub handle: DrawingHandle,
    pub name: Option<String>,
}

/// 🖊️ Reads a drawing value.
pub fn drawing_of(value: &Value, what: &str) -> Result<Drawing, EvalError> {
    let dictionary = value.as_dictionary().ok_or_else(|| refuse(format!("{what} must be a drawing"), format!("{what} muss eine Zeichnung sein")))?;
    let text = |key: &str| dictionary.get(key).and_then(atom_of).and_then(Atom::as_str);
    let handle = text("handle").ok_or_else(|| EvalError::MissingInput(format!("{what}.handle")))?;
    Ok(Drawing { handle: DrawingHandle(handle.to_string()), name: text("name").map(str::to_string) })
}

/// 🖊️ Reads a drawing input.
pub fn drawing(input: &Dictionary, key: &str) -> Result<Drawing, EvalError> {
    drawing_of(optional(input, key).ok_or_else(|| EvalError::MissingInput(key.into()))?, key)
}

/// 🗂️ Reads a non-empty list of drawings.
pub fn drawings(input: &Dictionary, key: &str) -> Result<Vec<Drawing>, EvalError> {
    let items = read_items(input, key)?;
    if items.is_empty() || items.len() > 1000 {
        return Err(refuse(format!("{key} needs between 1 and 1000 drawings"), format!("{key} braucht 1 bis 1000 Zeichnungen")));
    }
    items.into_iter().enumerate().map(|(index, value)| drawing_of(value, &format!("{key}[{index}]"))).collect()
}

/// 🌐️ World-space leaves of a drawing.
pub fn leaves(store: &DrawingStore, handle: &DrawingHandle) -> Result<Vec<Leaf>, EvalError> {
    Ok(geometry::leaves(&store.flatten_scene(handle).map_err(kernel)?))
}

/// 〰️ Flattened contours of segments, refusing oversized drawings.
pub fn flat(segments: &[PathSegment]) -> Result<Vec<Flat>, EvalError> {
    geometry::flatten(segments).ok_or_else(|| refuse(format!("the drawing is too detailed to measure (more than {} points)", geometry::MAX_POINTS), format!("die Zeichnung ist zu detailliert zum Messen (mehr als {} Punkte)", geometry::MAX_POINTS)))
}

/// 〰️ Flattened contours of every leaf of a drawing.
pub fn flat_leaves(store: &DrawingStore, handle: &DrawingHandle) -> Result<Vec<(Vec<Flat>, bool)>, EvalError> {
    let mut total = 0;
    leaves(store, handle)?
        .into_iter()
        .map(|leaf| {
            let flats = flat(&leaf.segments)?;
            total += flats.iter().map(|flat| flat.points.len()).sum::<usize>();
            if total > geometry::MAX_POINTS * 4 {
                return Err(refuse("the drawing is too detailed to measure", "die Zeichnung ist zu detailliert zum Messen"));
            }
            Ok((flats, leaf.text))
        })
        .collect()
}

fn kind_label(kind: DrawingKind) -> &'static str {
    match kind {
        DrawingKind::Rect => "rect",
        DrawingKind::Ellipse => "ellipse",
        DrawingKind::Circle => "circle",
        DrawingKind::Line => "line",
        DrawingKind::Polygon => "polygon",
        DrawingKind::Path => "path",
        DrawingKind::Text => "text",
        DrawingKind::Group => "group",
    }
}

/// 🖊️ The drawing value of a handle.
pub fn drawing_dict(store: &DrawingStore, handle: &DrawingHandle, name: Option<&str>) -> Result<Dictionary, EvalError> {
    let kind = store.kind(handle).map_err(kernel)?;
    let projection = flow_extension_sdk::encode_rectangle_projection(store.rectangle_projection(handle));
    let value = |text: &str| Value::Atom(Atom::String(text.to_string()));
    let dictionary = Dictionary::with_schema("draw.drawing").insert("handle", value(handle.as_str())).insert("kind", value(kind_label(kind))).insert("projection", value(&projection));
    Ok(match name {
        Some(name) => dictionary.insert("name", value(name)),
        None => dictionary,
    })
}

/// 📤️ The output of an operator that produces one drawing.
pub fn emit(store: &DrawingStore, handle: &DrawingHandle, name: Option<&str>) -> Result<Dictionary, EvalError> {
    Ok(channel_output("draw.drawing", drawing_dict(store, handle, name)?))
}

/// 🛤️ Creates a path drawing and emits it.
pub fn emit_path(segments: &[PathSegment]) -> Result<Dictionary, EvalError> {
    if segments.len() < 2 {
        return Err(refuse("the result is empty", "das Ergebnis ist leer"));
    }
    with_kernel(|store| {
        let handle = store.path(segments).map_err(kernel)?;
        emit(store, &handle, None)
    })
}

/// 📍️ A point or vector value; callers check finiteness first with [`finite`].
pub fn coordinates(schema: &str, point: Vec2) -> Value {
    let value = |number: f64| Value::Atom(Atom::Decimal(number));
    Value::Dictionary(Dictionary::with_schema(schema).insert("x", value(point[0])).insert("y", value(point[1])).insert("z", value(0.0)))
}

/// ♾️ Refuses results that are not finite numbers.
pub fn finite(values: &[f64]) -> Result<(), EvalError> {
    if values.iter().all(|value| value.is_finite()) { Ok(()) } else { Err(refuse("the result is not a finite number", "das Ergebnis ist keine endliche Zahl")) }
}

/// 📃️ A list of point or vector values.
pub fn coordinate_list(schema: &str, points: &[Vec2]) -> Result<Value, EvalError> {
    finite(points.concat().as_slice())?;
    Ok(list(points.iter().map(|point| coordinates(schema, *point))))
}

/// 🔢️ A checked whole-number value.
pub fn tally(value: usize) -> Result<Value, EvalError> {
    number(value as f64)
}
