//! 🖼️ A state's display items evaluated once into typed elements, then read three ways: as display values, as the
//! primitives the world viewport draws (preview items plus annotations) and as the readout rows of the engagement panel.
//! A missing operand hides its item or row.

use super::{CadEngagementScratch, Compiled};
pub use super::parts::PartBox;
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_interaction_spec::{as_point, evaluate_expr, DefinitionPass, DisplayItemSpec, DisplayQuantity, Expr, ExprEnv};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use std::collections::HashMap;

type Point = [f64; 3];

/// 🎨️ How a value reads: fine, to check or blocking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Good,
    Warning,
    Error,
}

impl Tone {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "neutral" => Some(Self::Neutral),
            "good" => Some(Self::Good),
            "warning" => Some(Self::Warning),
            "error" => Some(Self::Error),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Good => "good",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    /// 🎨️ The theme token the viewport paints the tone in.
    pub fn token(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Good => "success",
            Self::Warning => "warning",
            Self::Error => "danger",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Reading {
    Number(f64),
    Text(String),
    Flag(bool),
    Words { en: String, de: String },
}

/// 🔢️ One displayed quantity.
#[derive(Clone, Debug, PartialEq)]
struct Amount {
    reading: Reading,
    quantity: DisplayQuantity,
    precision: usize,
}

impl Amount {
    fn new(value: &DslValue, quantity: DisplayQuantity, precision: Option<u32>) -> Option<Self> {
        let reading = match value {
            DslValue::String(text) if quantity == DisplayQuantity::Plain => Reading::Text(text.clone()),
            DslValue::Bool(flag) if quantity == DisplayQuantity::Plain => Reading::Flag(*flag),
            DslValue::Object(_) if quantity == DisplayQuantity::Plain => {
                let words = |language: &str| value.get(language).and_then(DslValue::as_str).map(str::to_string);
                Reading::Words { en: words("en")?, de: words("de")? }
            }
            _ => Reading::Number(value.as_f64().filter(|number| number.is_finite())?),
        };
        let precision = precision.map_or(
            match quantity {
                DisplayQuantity::Count | DisplayQuantity::Energy => 0,
                DisplayQuantity::Angle | DisplayQuantity::Slope => 1,
                DisplayQuantity::Length | DisplayQuantity::Area | DisplayQuantity::Volume | DisplayQuantity::Ratio | DisplayQuantity::Plain => 2,
            },
            |precision| precision.min(9) as usize,
        );
        Some(Self { reading, quantity, precision })
    }

    fn text(&self, locale: Locale) -> String {
        let value = match &self.reading {
            Reading::Number(value) => value,
            Reading::Text(text) => return text.clone(),
            Reading::Flag(flag) => return if *flag { "✓" } else { "✗" }.to_string(),
            Reading::Words { en, de } => {
                return match locale {
                    Locale::En => en.clone(),
                    Locale::De => de.clone(),
                }
            }
        };
        let (value, unit) = match self.quantity {
            DisplayQuantity::Length => (*value, " m"),
            DisplayQuantity::Angle => (value.to_degrees(), "°"),
            DisplayQuantity::Area => (*value, " m²"),
            DisplayQuantity::Volume => (*value, " m³"),
            DisplayQuantity::Slope => (*value * 100.0, " %"),
            DisplayQuantity::Energy => (*value, " kWh"),
            DisplayQuantity::Count | DisplayQuantity::Ratio | DisplayQuantity::Plain => (*value, ""),
        };
        let mut digits = format!("{value:.*}", self.precision);
        if digits.starts_with('-') && digits.chars().all(|character| matches!(character, '-' | '0' | '.')) {
            digits.remove(0);
        }
        match locale {
            Locale::En => format!("{digits}{unit}"),
            Locale::De => format!("{}{unit}", digits.replace('.', ",")),
        }
    }

    fn value(&self) -> DslValue {
        match &self.reading {
            Reading::Number(number) => DslValue::float(*number),
            Reading::Text(text) => DslValue::String(text.clone()),
            Reading::Flag(flag) => DslValue::Bool(*flag),
            Reading::Words { en, de } => DslValue::object([("en".to_string(), DslValue::String(en.clone())), ("de".to_string(), DslValue::String(de.clone()))]),
        }
    }

    fn quantity_name(&self) -> DslValue {
        semio_framework_value::ToValue::to_value(&self.quantity)
    }
}

struct Row<'s> {
    id: &'s str,
    label: &'s LocalizedLabel,
    amount: Amount,
    tone: Option<Tone>,
}

enum Element<'s> {
    Point { position: Point },
    Label { text: &'s LocalizedLabel, values: Vec<(&'s str, Amount)>, position: Point, tone: Option<Tone> },
    Segment { from: Point, to: Point },
    Handle { axis: Point, origin: Point },
    Dimension { from: Point, to: Point, offset: Point, authored: DslValue, amount: Amount },
    Angle { center: Point, from: Point, to: Point, amount: Amount, shown: Amount, sweep: Option<f64> },
    Polyline { points: Vec<Point>, closed: bool, filled: bool, tone: Option<Tone> },
    Parts { parts: Vec<PartBox>, tone: Option<Tone> },
    Outline { lines: Vec<Vec<Point>>, tone: Option<Tone> },
    Readout { rows: Vec<Row<'s>> },
    Markers { tags: Vec<(Point, Amount)> },
    Highlight { entity_kind: &'s str, ids: DslValue },
    Snap { position: Point, kind: String },
    Plain { fields: Vec<(String, DslValue)> },
}

struct Shown<'s> {
    id: &'s str,
    kind: &'static str,
    role: &'s Option<String>,
    element: Element<'s>,
}

pub(super) fn point_value(point: Point) -> DslValue {
    DslValue::Array(point.iter().map(|component| DslValue::float(*component)).collect())
}

fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn plus(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn size(a: Point) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn angle_between(a: Point, b: Point) -> Option<f64> {
    let scale = size(a) * size(b);
    (scale > 1e-12).then(|| ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / scale).clamp(-1.0, 1.0).acos())
}

/// 🔄️ `arm` turned by `angle` radians, counter-clockwise in plan.
fn turned(arm: Point, angle: f64) -> Point {
    let (sine, cosine) = angle.sin_cos();
    [arm[0] * cosine - arm[1] * sine, arm[0] * sine + arm[1] * cosine, arm[2]]
}

/// ↔️ A vector offset as given; a scalar one is measured perpendicular to the dimension in plan.
fn dimension_offset(value: &DslValue, from: Point, to: Point) -> Option<Point> {
    if let Some(vector) = as_point(value) {
        return Some(vector);
    }
    let distance = value.as_f64()?;
    let direction = minus(to, from);
    let plan = direction[0].hypot(direction[1]);
    Some(if plan > 1e-9 { [-direction[1] / plan * distance, direction[0] / plan * distance, 0.0] } else { [distance, 0.0, 0.0] })
}

fn element<'s>(item: &'s DisplayItemSpec, env: &ExprEnv<'_>, session: &CadEngagementScratch) -> Option<Shown<'s>> {
    let none = HashMap::new();
    let value = |expr: &Expr| evaluate_expr(expr, env, &none);
    let at = |expr: &Expr| as_point(&value(expr));
    let tone = |expr: &Option<Expr>| expr.as_ref().and_then(|expr| value(expr).as_str().and_then(Tone::parse));
    let text = |text: &str| DslValue::String(text.to_string());
    let (id, kind, role, element) = match item {
        DisplayItemSpec::Point { id, role, position } => (id, "point", role, Element::Point { position: at(position)? }),
        DisplayItemSpec::Label { id, role, text, position, values, tone: tint, .. } => {
            let mut amounts: Vec<(&str, Amount)> = values.iter().map(|(name, spec)| Some((name.as_str(), Amount::new(&value(&spec.value), spec.quantity, spec.precision)?))).collect::<Option<_>>()?;
            amounts.sort_by(|a, b| a.0.cmp(b.0));
            (id, "label", role, Element::Label { text, values: amounts, position: at(position)?, tone: tone(tint) })
        }
        DisplayItemSpec::Segment { id, role, from, to } => (id, "segment", role, Element::Segment { from: at(from)?, to: at(to)? }),
        DisplayItemSpec::LinearHandle { id, role, axis, origin } => (id, "linear-handle", role, Element::Handle { axis: *axis, origin: at(origin)? }),
        DisplayItemSpec::Dimension { id, role, from, to, offset, value: measured, quantity, precision } => {
            let (from, to) = (at(from)?, at(to)?);
            let measured = measured.as_ref().map_or_else(|| DslValue::float(size(minus(to, from))), |expr| value(expr));
            let amount = Amount::new(&measured, quantity.unwrap_or(DisplayQuantity::Length), *precision)?;
            let authored = value(offset);
            (id, "dimension", role, Element::Dimension { from, to, offset: dimension_offset(&authored, from, to)?, authored, amount })
        }
        DisplayItemSpec::Angle { id, role, center, from, to, sweep } => {
            let (center, from) = (at(center)?, at(from)?);
            let sweep = match sweep {
                Some(expr) => Some(value(expr).as_f64().filter(|turn| turn.abs() <= std::f64::consts::TAU + 1e-9)?),
                None => None,
            };
            let to = match sweep {
                Some(turn) => plus(center, turned(minus(from, center), turn)),
                None => at(to)?,
            };
            let between = angle_between(minus(from, center), minus(to, center))?;
            let measured = sweep.unwrap_or(between);
            let of = |angle: f64| Amount::new(&DslValue::float(angle), DisplayQuantity::Angle, None);
            (id, "angle", role, Element::Angle { center, from, to, amount: of(measured)?, shown: of(measured.abs())?, sweep })
        }
        DisplayItemSpec::Polyline { id, role, points, closed, filled, tone: tint } => {
            let points: Vec<Point> = value(points).as_array()?.iter().map(as_point).collect::<Option<_>>()?;
            if points.len() < 2 {
                return None;
            }
            (id, "polyline", role, Element::Polyline { points, closed: *closed, filled: *filled, tone: tone(tint) })
        }
        DisplayItemSpec::Parts { id, role, parts, height, tone: tint } => {
            let mut parts: Vec<PartBox> = value(parts).as_array()?.iter().map(PartBox::read).collect::<Option<_>>()?;
            if let Some(height) = height {
                let height = value(height).as_f64().filter(|height| height.is_finite() && *height > 1e-6)?;
                parts.iter_mut().for_each(|part| part.extent[2] = height);
            }
            if parts.is_empty() {
                return None;
            }
            (id, "parts", role, Element::Parts { parts, tone: tone(tint) })
        }
        DisplayItemSpec::Readout { id, role, rows } => {
            let rows: Vec<Row<'_>> = rows.iter().filter_map(|row| Some(Row { id: &row.id, label: &row.label, amount: Amount::new(&value(&row.value), row.quantity, row.precision)?, tone: tone(&row.tone) })).collect();
            if rows.is_empty() {
                return None;
            }
            (id, "readout", role, Element::Readout { rows })
        }
        DisplayItemSpec::Markers { id, role, items } => {
            let tags: Vec<(Point, Amount)> = value(items).as_array()?.iter().filter_map(|row| {
                let number = row.get("value")?;
                let quantity = if number.as_f64()?.fract() == 0.0 { DisplayQuantity::Count } else { DisplayQuantity::Plain };
                Some((as_point(row.get("position")?)?, Amount::new(number, quantity, None)?))
            }).collect();
            if tags.is_empty() {
                return None;
            }
            (id, "markers", role, Element::Markers { tags })
        }
        DisplayItemSpec::BlendOutline { id, role, selection, shape, size, tone: tint } => {
            let ids: Vec<String> = value(selection).as_array()?.iter().filter_map(super::target_id).collect();
            let blend = session.scene.0.as_ref()?.blend(&super::edge_blends::blend_key(&ids, *shape))?;
            let lines = blend.as_ref().as_ref().ok()?.outline(value(size).as_f64()?)?;
            (id, "blend-outline", role, Element::Outline { lines, tone: tone(tint) })
        }
        DisplayItemSpec::Result { id, role } => {
            let (lines, stale) = session.result.lines()?;
            let lines = lines.iter().map(|line| line.to_vec()).collect();
            (id, "result", role, Element::Outline { lines, tone: stale.then_some(Tone::Warning) })
        }
        DisplayItemSpec::Snap { id, role, position, snap_kind } => {
            let kind = value(snap_kind).as_str().filter(|kind| *kind != "none")?.to_string();
            (id, "snap", role, Element::Snap { position: at(position)?, kind })
        }
        DisplayItemSpec::BoxPreview { id, role, corner_a, corner_b, height, yaw } => {
            let (corner_a, corner_b) = (value(corner_a), value(corner_b));
            if corner_a.is_null() || corner_b.is_null() {
                return None;
            }
            let mut fields = vec![("cornerA".to_string(), corner_a), ("cornerB".to_string(), corner_b), ("height".to_string(), value(height))];
            if let Some(yaw) = yaw.as_ref().map(value).filter(|yaw| !yaw.is_null()) {
                fields.push(("yaw".to_string(), yaw));
            }
            (id, "box-preview", role, Element::Plain { fields })
        }
        DisplayItemSpec::EntityHighlight { id, role, geometry_entity_kind, entity_id } => {
            let listed = |id: &DslValue| id.as_str().map_or(!id.is_null(), |text| !text.is_empty());
            let ids = match value(entity_id) {
                DslValue::Array(ids) => {
                    let ids: Vec<DslValue> = ids.into_iter().filter(listed).collect();
                    (!ids.is_empty()).then_some(DslValue::Array(ids))
                }
                id => listed(&id).then_some(id),
            }?;
            (id, "entity-highlight", role, Element::Highlight { entity_kind: geometry_entity_kind, ids })
        }
        DisplayItemSpec::Curve { id, role } => (id, "curve", role, Element::Plain { fields: Vec::new() }),
        DisplayItemSpec::Mesh { id, role } => (id, "mesh", role, Element::Plain { fields: Vec::new() }),
        DisplayItemSpec::Preview { id, role, preview_kind, params } => {
            let mut evaluated: Vec<(String, DslValue)> = params.iter().map(|(key, expr)| (key.clone(), value(expr))).collect();
            evaluated.sort_by(|a, b| a.0.cmp(&b.0));
            let preview_kind = preview_kind.as_deref().map_or(DslValue::Null, text);
            (id, "preview", role, Element::Plain { fields: vec![("previewKind".to_string(), preview_kind), ("params".to_string(), DslValue::Object(evaluated))] })
        }
    };
    Some(Shown { id, kind, role, element })
}

fn shown<'s>(compiled: &Compiled<'s>, session: &CadEngagementScratch) -> Vec<Shown<'s>> {
    let pass = DefinitionPass::new(compiled.definitions());
    let env = ExprEnv { context: &session.context.0, event: None, definitions: Some(&pass), result: session.result.record() };
    let mut prompted = false;
    let mut offered = |item: &DisplayItemSpec| match item {
        DisplayItemSpec::Label { role, when, values, .. } if role.as_deref() == Some("prompt") => {
            let holds = when.as_ref().is_none_or(|guard| compiled.guard(guard, &env));
            let repeated = holds && values.is_empty() && std::mem::replace(&mut prompted, true);
            holds && !repeated
        }
        _ => true,
    };
    compiled.display(&session.state).iter().filter(|item| offered(item)).filter_map(|item| element(item, &env, session)).collect()
}

fn filled_text(label: &LocalizedLabel, values: &[(&str, Amount)], terminology: Terminology, locale: Locale) -> String {
    values.iter().fold(label.resolve(terminology, locale).to_string(), |text, (name, amount)| text.replace(&format!("{{{name}}}"), &amount.text(locale)))
}

pub(crate) fn display_values(compiled: &Compiled<'_>, session: &CadEngagementScratch, terminology: Terminology, locale: Locale) -> Vec<DslValue> {
    let text = |text: String| DslValue::String(text);
    shown(compiled, session)
        .into_iter()
        .map(|shown| {
            let mut fields = vec![("id".to_string(), text(shown.id.to_string())), ("kind".to_string(), text(shown.kind.to_string())), ("role".to_string(), shown.role.clone().map_or(DslValue::Null, DslValue::String))];
            let mut push = |key: &str, value: DslValue| fields.push((key.to_string(), value));
            match shown.element {
                Element::Point { position } => push("position", point_value(position)),
                Element::Label { text: label, values, position, tone } => {
                    push("text", text(filled_text(label, &values, terminology, locale)));
                    push("position", point_value(position));
                    if let Some(tone) = tone {
                        push("tone", text(tone.as_str().into()));
                    }
                }
                Element::Segment { from, to } => {
                    push("from", point_value(from));
                    push("to", point_value(to));
                }
                Element::Handle { axis, origin } => {
                    push("axis", point_value(axis));
                    push("origin", point_value(origin));
                }
                Element::Dimension { from, to, authored, amount, .. } => {
                    push("from", point_value(from));
                    push("to", point_value(to));
                    push("offset", authored);
                    push("value", amount.value());
                    push("quantity", amount.quantity_name());
                    push("text", text(amount.text(locale)));
                }
                Element::Angle { center, from, to, amount, shown, sweep } => {
                    push("center", point_value(center));
                    push("from", point_value(from));
                    push("to", point_value(to));
                    push("value", amount.value());
                    push("text", text(shown.text(locale)));
                    if let Some(sweep) = sweep {
                        push("sweep", DslValue::float(sweep));
                    }
                }
                Element::Polyline { points, closed, filled, tone } => {
                    push("points", DslValue::Array(points.into_iter().map(point_value).collect()));
                    push("closed", DslValue::Bool(closed));
                    push("filled", DslValue::Bool(filled));
                    if let Some(tone) = tone {
                        push("tone", text(tone.as_str().into()));
                    }
                }
                Element::Parts { parts, tone } => {
                    push("parts", DslValue::Array(parts.iter().map(PartBox::value).collect()));
                    if let Some(tone) = tone {
                        push("tone", text(tone.as_str().into()));
                    }
                }
                Element::Outline { lines, tone } => {
                    push("lines", DslValue::Array(lines.into_iter().map(|line| DslValue::Array(line.into_iter().map(point_value).collect())).collect()));
                    if let Some(tone) = tone {
                        push("tone", text(tone.as_str().into()));
                    }
                }
                Element::Readout { rows } => {
                    let rows = rows
                        .into_iter()
                        .map(|row| {
                            let mut fields = vec![
                                ("id".to_string(), text(row.id.to_string())),
                                ("label".to_string(), text(row.label.resolve(terminology, locale).to_string())),
                                ("value".to_string(), row.amount.value()),
                                ("quantity".to_string(), row.amount.quantity_name()),
                                ("precision".to_string(), DslValue::uint(row.amount.precision as u64)),
                                ("text".to_string(), text(row.amount.text(locale))),
                            ];
                            fields.extend(row.tone.map(|tone| ("tone".to_string(), text(tone.as_str().into()))));
                            DslValue::Object(fields)
                        })
                        .collect();
                    push("rows", DslValue::Array(rows));
                }
                Element::Markers { tags } => push("items", DslValue::Array(tags.into_iter().map(|(position, amount)| DslValue::object([("position".to_string(), point_value(position)), ("value".to_string(), amount.value()), ("text".to_string(), text(amount.text(locale)))])).collect())),
                Element::Highlight { entity_kind, ids } => {
                    push("geometryEntityKind", text(entity_kind.to_string()));
                    push("entityId", ids);
                }
                Element::Snap { position, kind } => {
                    push("position", point_value(position));
                    push("snapKind", text(kind));
                }
                Element::Plain { fields: extra } => extra.into_iter().for_each(|(key, value)| push(&key, value)),
            }
            DslValue::Object(fields)
        })
        .collect()
}

/// 🚩️ The mark a snap is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Dot,
    Cross,
    Ring,
}

/// 📏️ One annotation the viewport draws, its texts as `[en, de]`.
#[derive(Clone, Debug, PartialEq)]
pub enum PreviewAnnotation {
    Label { id: String, anchor: Point, text: [String; 2], tone: Tone },
    Dimension { id: String, from: Point, to: Point, offset: Point, text: [String; 2] },
    Angle { id: String, vertex: Point, direction_a: Point, direction_b: Point, text: [String; 2] },
    Snap { id: String, position: Point, mark: Mark, text: [String; 2] },
}

/// 🌍️ What the world viewport draws for a state: `engagementPreview` items and annotation-layer entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewportPreview {
    pub items: Vec<DslValue>,
    pub annotations: Vec<PreviewAnnotation>,
}

const HATCH_LINES: usize = 12;

/// 🌙️ The turn one chord of a drawn arc covers.
const ARC_STEP: f64 = std::f64::consts::PI / 36.0;

/// ▨ Hatch segments filling a planar polygon, scanned in the plane it is flattest against.
fn hatch(points: &[Point]) -> Vec<(Point, Point)> {
    let normal = points.iter().zip(points.iter().cycle().skip(1)).fold([0.0; 3], |sum, (a, b)| plus(sum, [(a[1] - b[1]) * (a[2] + b[2]), (a[2] - b[2]) * (a[0] + b[0]), (a[0] - b[0]) * (a[1] + b[1])]));
    let Some(drop) = (0..3).filter(|axis| normal[*axis].abs() > 1e-9).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())) else { return Vec::new() };
    let (u, v) = ((drop + 1) % 3, (drop + 2) % 3);
    let (low, high) = points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| (low.min(p[v]), high.max(p[v])));
    let lift = |x: f64, y: f64| {
        let mut point = [0.0; 3];
        point[u] = x;
        point[v] = y;
        point[drop] = points[0][drop] - (normal[u] * (x - points[0][u]) + normal[v] * (y - points[0][v])) / normal[drop];
        point
    };
    let mut segments = Vec::new();
    for line in 1..=HATCH_LINES {
        let y = low + (high - low) * line as f64 / (HATCH_LINES + 1) as f64;
        let mut crossings: Vec<f64> = points.iter().zip(points.iter().cycle().skip(1)).filter(|(a, b)| (a[v] > y) != (b[v] > y)).map(|(a, b)| a[u] + (b[u] - a[u]) * (y - a[v]) / (b[v] - a[v])).collect();
        crossings.sort_by(f64::total_cmp);
        segments.extend(crossings.chunks_exact(2).map(|pair| (lift(pair[0], y), lift(pair[1], y))));
    }
    segments
}

fn snap_text(kind: &str) -> (Mark, [String; 2]) {
    let (mark, en, de) = match kind {
        "endpoint" => (Mark::Dot, "Endpoint", "Endpunkt"),
        "midpoint" => (Mark::Cross, "Midpoint", "Mittelpunkt"),
        "center" => (Mark::Ring, "Center", "Zentrum"),
        "intersection" => (Mark::Cross, "Intersection", "Schnittpunkt"),
        "quadrant" => (Mark::Dot, "Quadrant", "Quadrant"),
        "perpendicular" => (Mark::Cross, "Perpendicular", "Lotpunkt"),
        "tangent" => (Mark::Ring, "Tangent", "Tangentenpunkt"),
        "nearest" => (Mark::Cross, "Nearest", "Nächster Punkt"),
        "edge" => (Mark::Cross, "Edge", "Kante"),
        "grid" => (Mark::Cross, "Grid", "Raster"),
        _ => (Mark::Ring, "Snap", "Fang"),
    };
    (mark, [en.into(), de.into()])
}

pub(super) fn preview_item(kind: &str, role: &Option<String>, tone: Option<Tone>, fields: impl IntoIterator<Item = (&'static str, DslValue)>) -> DslValue {
    let mut entries = vec![("kind".to_string(), DslValue::String(kind.into())), ("role".to_string(), role.clone().map_or(DslValue::Null, DslValue::String))];
    if let Some(tone) = tone.filter(|tone| *tone != Tone::Neutral) {
        entries.push(("tone".to_string(), DslValue::String(tone.token().into())));
    }
    entries.extend(fields.into_iter().map(|(key, value)| (key.to_string(), value)));
    DslValue::Object(entries)
}

pub(crate) fn viewport(compiled: &Compiled<'_>, session: &CadEngagementScratch, terminology: Terminology) -> ViewportPreview {
    let mut preview = ViewportPreview::default();
    if let Some((origin, axis)) = super::pointer_axis_of(compiled, session) {
        preview.items.push(preview_item("pointer-axis", &None, None, [("origin", point_value(origin)), ("axis", point_value(axis)), ("revision", DslValue::float(f64::from(super::axis_revision(origin, axis))))]));
    }
    let both = |amount: &Amount| [amount.text(Locale::En), amount.text(Locale::De)];
    for Shown { id, kind, role, element } in shown(compiled, session) {
        let (id_text, id) = (id, id.to_string());
        let segment = |from: Point, to: Point, tone: Option<Tone>| preview_item("segment", role, tone, [("from", point_value(from)), ("to", point_value(to))]);
        match element {
            Element::Point { position } => preview.items.push(preview_item("point", role, None, [("position", point_value(position))])),
            Element::Label { text, values, position, tone } => {
                if !values.is_empty() || role.as_deref() != Some("prompt") {
                    preview.annotations.push(PreviewAnnotation::Label { id, anchor: position, text: [filled_text(text, &values, terminology, Locale::En), filled_text(text, &values, terminology, Locale::De)], tone: tone.unwrap_or(Tone::Neutral) });
                }
            }
            Element::Segment { from, to } => preview.items.push(segment(from, to, None)),
            Element::Handle { axis, origin } => preview.items.push(preview_item("linear-handle", role, None, [("axis", point_value(axis)), ("origin", point_value(origin))])),
            Element::Dimension { from, to, offset, amount, .. } => {
                if size(minus(to, from)) > 1e-6 {
                    preview.annotations.push(PreviewAnnotation::Dimension { id, from, to, offset, text: both(&amount) });
                }
            }
            Element::Angle { center, from, to, shown, sweep, .. } => match sweep.filter(|turn| turn.abs() >= std::f64::consts::PI - 1e-3) {
                None => preview.annotations.push(PreviewAnnotation::Angle { id, vertex: center, direction_a: minus(from, center), direction_b: minus(to, center), text: both(&shown) }),
                Some(turn) => {
                    let arm = minus(from, center);
                    let steps = (turn.abs() / ARC_STEP).ceil() as usize;
                    let on = |part: f64| plus(center, turned(arm, turn * part));
                    preview.items.push(segment(center, from, None));
                    preview.items.push(segment(center, to, None));
                    preview.items.extend((0..steps).map(|step| segment(on(step as f64 / steps as f64), on((step + 1) as f64 / steps as f64), None)));
                    preview.annotations.push(PreviewAnnotation::Label { id, anchor: on(0.5), text: both(&shown), tone: Tone::Neutral });
                }
            },
            Element::Polyline { points, closed, filled, tone } => {
                preview.items.extend(points.windows(2).map(|pair| segment(pair[0], pair[1], tone)));
                if closed && points.len() > 2 {
                    preview.items.push(segment(points[points.len() - 1], points[0], tone));
                }
                if filled {
                    preview.items.extend(hatch(&points).into_iter().map(|(from, to)| segment(from, to, tone)));
                }
            }
            Element::Parts { parts, tone } => {
                for part in &parts {
                    if part.round {
                        let (center, radius, top) = (part.axis(), part.extent[0] * 0.5, [0.0, 0.0, part.extent[2]]);
                        let steps = (std::f64::consts::TAU / ARC_STEP).ceil() as usize;
                        let on = |step: usize| plus(center, turned([radius, 0.0, 0.0], std::f64::consts::TAU * step as f64 / steps as f64));
                        preview.items.extend((0..steps).flat_map(|step| [segment(on(step), on(step + 1), tone), segment(plus(on(step), top), plus(on(step + 1), top), tone)]));
                        preview.items.extend((0..4).map(|quarter| segment(on(quarter * steps / 4), plus(on(quarter * steps / 4), top), tone)));
                    } else if part.rise == 0.0 && part.mitre == [0.0; 2] {
                        let opposite = [part.origin[0] + part.extent[0], part.origin[1] + part.extent[1], part.origin[2]];
                        preview.items.push(preview_item("box-preview", role, tone, [("cornerA", point_value(part.origin)), ("cornerB", point_value(opposite)), ("height", DslValue::float(part.extent[2])), ("yaw", DslValue::float(part.yaw))]));
                    } else {
                        let corners = part.corners();
                        preview.items.extend((0..4).flat_map(|at| [(at, (at + 1) % 4), (at + 4, (at + 1) % 4 + 4), (at, at + 4)]).map(|(from, to)| segment(corners[from], corners[to], tone)));
                    }
                }
            }
            Element::Outline { lines, tone } => preview.items.extend(lines.iter().flat_map(|line| line.windows(2)).map(|pair| segment(pair[0], pair[1], tone))),
            Element::Readout { .. } => {}
            Element::Markers { tags } => preview.annotations.extend(tags.iter().enumerate().map(|(at, (position, amount))| PreviewAnnotation::Label { id: format!("{id}-{at}"), anchor: *position, text: both(amount), tone: Tone::Neutral })),
            Element::Highlight { ids, .. } => {
                if let Some(index) = session.scene.0.as_ref() {
                    let listed = ids.as_array().unwrap_or_else(|| std::slice::from_ref(&ids));
                    preview.items.extend(listed.iter().filter_map(DslValue::as_str).flat_map(|entity| index.outline(entity.split('#').next().unwrap_or(entity))).map(|&(from, to)| segment(from, to, None)));
                }
            }
            Element::Snap { position, kind } => {
                let (mark, text) = snap_text(&kind);
                preview.annotations.push(PreviewAnnotation::Snap { id, position, mark, text });
            }
            Element::Plain { fields } => {
                let mut entries = vec![("id".to_string(), DslValue::String(id_text.to_string())), ("kind".to_string(), DslValue::String(kind.into())), ("role".to_string(), role.clone().map_or(DslValue::Null, DslValue::String))];
                entries.extend(fields);
                preview.items.push(DslValue::Object(entries));
            }
        }
    }
    super::ghost::draw(compiled, session, &mut preview);
    preview
}

/// 📋️ One row of the live information panel.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadoutRow {
    pub id: String,
    pub label: String,
    pub value: String,
    pub tone: Tone,
}

pub(crate) fn readout(compiled: &Compiled<'_>, session: &CadEngagementScratch, terminology: Terminology, locale: Locale) -> Vec<ReadoutRow> {
    shown(compiled, session)
        .into_iter()
        .filter_map(|shown| match shown.element {
            Element::Readout { rows } => Some(rows),
            _ => None,
        })
        .flatten()
        .map(|row| ReadoutRow { id: row.id.to_string(), label: row.label.resolve(terminology, locale).to_string(), value: row.amount.text(locale), tone: row.tone.unwrap_or(Tone::Neutral) })
        .collect()
}
