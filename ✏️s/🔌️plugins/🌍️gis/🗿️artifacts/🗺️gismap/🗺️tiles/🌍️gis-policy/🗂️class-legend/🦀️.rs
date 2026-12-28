//! 🗂️ The class legend of a map whose features carry their own colours: read off the document, never stored. Law:
//! `../🧪️tests/🧫️fixtures/🗂️class-legend`.

use super::gis_map_is_style_color;
use crate::{GisMapSnapshot, MapFeature};
use semio_framework_value::DslValue;
use std::collections::BTreeMap;

/// 🔢️ The most colours, and the most listed values, one legend explains.
const CLASS_LIMIT: usize = 12;
/// 🙈️ The entries that name, place or style a feature and so never classify it.
const UNCLASSED: [&str; 10] = ["id", "label", "name", "lon", "lat", "points", "ring", "color", "stroke_width", "opacity"];

/// 🧾️ One scalar attribute value.
#[derive(Clone, Copy)]
enum Scalar<'a> {
    Number(f64),
    Flag(bool),
    Text(&'a str),
}

impl<'a> Scalar<'a> {
    /// 🔎️ A non-empty text, a yes/no or a finite number; anything else is absent.
    fn of(value: &'a DslValue) -> Option<Self> {
        match value {
            DslValue::String(text) => (!text.is_empty()).then_some(Self::Text(text)),
            DslValue::Bool(flag) => Some(Self::Flag(*flag)),
            value => value.as_f64().filter(|number| number.is_finite()).map(Self::Number),
        }
    }

    /// 🔢️ The number it is or spells; a leading zero before another digit keeps it text.
    fn number(self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(number),
            Self::Text(text) => {
                let text = text.trim();
                let digits = text.strip_prefix(['-', '+']).unwrap_or(text).as_bytes();
                let padded = digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit();
                text.parse::<f64>().ok().filter(|number| !padded && number.is_finite())
            }
            Self::Flag(_) => None,
        }
    }

    /// 🔤️ The value as written text.
    fn written(self) -> String {
        match self {
            Self::Number(number) => number.to_string(),
            Self::Flag(flag) => flag.to_string(),
            Self::Text(text) => text.to_string(),
        }
    }

    /// ↕️ Numbers by size before everything else by lower-case text.
    fn order(self, other: Self) -> std::cmp::Ordering {
        match (self.number(), other.number()) {
            (Some(left), Some(right)) => left.total_cmp(&right),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => self.written().to_lowercase().cmp(&other.written().to_lowercase()).then_with(|| self.written().cmp(&other.written())),
        }
    }

    /// 📨️ The value as the descriptor carries it.
    fn value(self) -> DslValue {
        match self {
            Self::Number(number) => number_value(number),
            Self::Flag(flag) => DslValue::Bool(flag),
            Self::Text(text) => DslValue::String(text.to_string()),
        }
    }
}

/// 🔢️ A whole number without a fraction.
fn number_value(number: f64) -> DslValue {
    if number.fract() == 0.0 && number.abs() < 9.0e15 {
        DslValue::int(number as i64)
    } else {
        DslValue::float(number)
    }
}

/// 👥️ Every feature of every collection.
fn features(document: &GisMapSnapshot) -> impl Iterator<Item = &MapFeature> {
    document.positions.iter().chain(&document.routes).chain(&document.regions)
}

/// 🗂️ Every attribute that classifies some feature, most used first, then by name.
pub fn gis_map_attribute_names(document: &GisMapSnapshot) -> Vec<&str> {
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    for feature in features(document) {
        for (key, value) in feature.data.as_object().into_iter().flatten() {
            if !UNCLASSED.contains(&key.as_str()) && Scalar::of(value).is_some() {
                *used.entry(key).or_default() += 1;
            }
        }
    }
    let mut names: Vec<(&str, usize)> = used.into_iter().collect();
    names.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));
    names.into_iter().map(|(name, _)| name).collect()
}

/// 🎨️ The rows explaining `colors` by `name`: value ranges that do not overlap, else at most 12 values each of one colour.
/// `None` as soon as neither holds, or when the features with the attribute show fewer than two colours.
fn rows(name: &str, colored: &[(&MapFeature, usize)], colors: &[&str]) -> Option<Vec<DslValue>> {
    let mut ranges: [Option<(f64, f64)>; CLASS_LIMIT] = [None; CLASS_LIMIT];
    let mut values: BTreeMap<String, (usize, Scalar<'_>)> = BTreeMap::new();
    let (mut ranged, mut listed, mut shown) = (true, true, 0u16);
    for (feature, color) in colored {
        let Some(value) = feature.data.get(name).and_then(Scalar::of) else { continue };
        shown |= 1 << color;
        if ranged {
            match value.number() {
                Some(number) => {
                    let (low, high) = ranges[*color].map_or((number, number), |(low, high)| (low.min(number), high.max(number)));
                    ranges[*color] = Some((low, high));
                    ranged = ranges.iter().enumerate().all(|(other, range)| other == *color || range.is_none_or(|(from, to)| high < from || low > to));
                }
                None => ranged = false,
            }
        }
        if listed {
            let room = values.len() < CLASS_LIMIT;
            match values.entry(value.written()) {
                std::collections::btree_map::Entry::Occupied(held) => listed = held.get().0 == *color,
                std::collections::btree_map::Entry::Vacant(free) if room => {
                    free.insert((*color, value));
                }
                std::collections::btree_map::Entry::Vacant(_) => listed = false,
            }
        }
        if !ranged && !listed {
            return None;
        }
    }
    if shown.count_ones() < 2 {
        return None;
    }
    let row = |color: usize, entries: Vec<(String, DslValue)>| DslValue::Object([("color".to_string(), DslValue::String(colors[color].to_ascii_lowercase()))].into_iter().chain(entries).collect());
    if ranged {
        let mut held: Vec<(usize, (f64, f64))> = ranges.iter().enumerate().filter_map(|(color, range)| Some((color, (*range)?))).collect();
        held.sort_by(|left, right| left.1 .0.total_cmp(&right.1 .0));
        return Some(held.into_iter().map(|(color, (low, high))| row(color, vec![("min".to_string(), number_value(low)), ("max".to_string(), number_value(high))])).collect());
    }
    let mut ordered: Vec<(usize, Scalar<'_>)> = values.into_values().collect();
    ordered.sort_by(|left, right| left.1.order(right.1));
    let mut classes: Vec<(usize, Vec<DslValue>)> = Vec::new();
    for (color, value) in ordered {
        match classes.iter_mut().find(|(held, _)| *held == color) {
            Some((_, held)) => held.push(value.value()),
            None => classes.push((color, vec![value.value()])),
        }
    }
    Some(classes.into_iter().map(|(color, held)| row(color, vec![("values".to_string(), DslValue::Array(held))])).collect())
}

/// 🗂️ `{attribute, rows}` for the first attribute, in [`gis_map_attribute_names`] order, the features' own colours are a
/// function of. One pass finds the colours; without two, or with more than 12, nothing else is read.
pub fn gis_map_class_legend(document: &GisMapSnapshot) -> Option<DslValue> {
    let mut colors: Vec<&str> = Vec::new();
    let mut colored: Vec<(&MapFeature, usize)> = Vec::new();
    for feature in features(document) {
        let Some(color) = feature.data.get("color").and_then(DslValue::as_str).filter(|color| gis_map_is_style_color(color)) else { continue };
        let at = match colors.iter().position(|held| held.eq_ignore_ascii_case(color)) {
            Some(at) => at,
            None if colors.len() < CLASS_LIMIT => {
                colors.push(color);
                colors.len() - 1
            }
            None => return None,
        };
        colored.push((feature, at));
    }
    if colors.len() < 2 {
        return None;
    }
    gis_map_attribute_names(document).into_iter().find_map(|name| {
        let rows = rows(name, &colored, &colors)?;
        Some(DslValue::Object(vec![("attribute".to_string(), DslValue::String(name.to_string())), ("rows".to_string(), DslValue::Array(rows))]))
    })
}
