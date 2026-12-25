//! ⌨️ Typed values: where a bare number goes, the direct distance entry of `interaction.lengthEntry` and the value rows
//! a state offers the engagement panel.
//! @see [`super::parse_repl_line_for`]

use super::{apply_event_compiled, compiled_by_id, keyed_transitions, line, parse_vec3, scene, vec3_json, AttachedScene, CadEngagementScratch, Compiled};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_interaction_spec::{evaluate_expr, DefinitionPass, Effect, EventHandlerSpec, Expr, ExprEnv, ExprPathRoot, ExprPathSegment, LengthEntrySpec, ScalarEntrySpec};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use std::collections::HashMap;

/// ⌨️ Where a bare typed number goes in a state.
pub(super) enum TypedEntry {
    Event(String),
    Withheld,
    Undeclared,
}

/// 🚪️ Whether a row's `when` guard holds.
fn offered(compiled: &Compiled<'_>, session: &CadEngagementScratch, when: Option<&str>) -> bool {
    let env = ExprEnv { context: &session.context.0, event: None, definitions: None, result: session.result.record() };
    when.is_none_or(|guard| compiled.guard(guard, &env))
}

/// 🎚️ The `scalarEntry` rows of the current state whose guard holds, in authored order.
pub(super) fn offered_scalar_entries<'s>(compiled: &Compiled<'s>, session: &CadEngagementScratch) -> Vec<&'s ScalarEntrySpec> {
    compiled.spec.interaction.scalar_entry.iter().filter(|row| row.state == session.state && offered(compiled, session, row.when.as_deref())).collect()
}

/// 📏️ The first `lengthEntry` row of the current state whose guard holds.
fn offered_length_entry<'s>(compiled: &Compiled<'s>, session: &CadEngagementScratch) -> Option<&'s LengthEntrySpec> {
    compiled.spec.interaction.length_entry.iter().find(|row| row.state == session.state && offered(compiled, session, row.when.as_deref()))
}

/// 🔢️ The marked value of the state (by default the first offered one), else nothing for a state whose values are all
/// withheld, else `Undeclared`.
pub(super) fn typed_entry(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> TypedEntry {
    if let Some(value) = values(compiled, session).into_iter().find(|value| value.marked) {
        TypedEntry::Event(value.event)
    } else if compiled.spec.interaction.scalar_entry.iter().all(|row| row.state != session.state) && compiled.spec.interaction.length_entry.iter().all(|row| row.state != session.state) {
        TypedEntry::Undeclared
    } else {
        TypedEntry::Withheld
    }
}

/// 🧭️ The point a dotted context path such as `points.@last` names.
fn context_point(session: &CadEngagementScratch, path: &str) -> Option<[f64; 3]> {
    let mut segments = path.split('.');
    let mut value = session.context.0.get(segments.next()?)?;
    for segment in segments {
        value = match value.as_array() {
            Some(items) if segment == "@last" => items.last()?,
            Some(items) => items.get(segment.parse::<usize>().ok()?)?,
            None => value.get(segment)?,
        };
    }
    parse_vec3(value)
}

/// 📍️ Where the segment the current state draws starts: the anchor of its first `lengthEntry` row that has one.
pub(super) fn anchor_point(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> Option<[f64; 3]> {
    compiled.spec.interaction.length_entry.iter().filter(|row| row.state == session.state).find_map(|row| context_point(session, &row.anchor))
}

/// 📐️ The anchor of a row, the unit direction from it toward the row's field and the distance already spanned. A
/// `direction` in the context is the axis the distance runs along; without any direction the world x axis is taken.
fn reach(session: &CadEngagementScratch, row: &LengthEntrySpec) -> Option<([f64; 3], [f64; 3], Option<f64>)> {
    let anchor = context_point(session, &row.anchor)?;
    let span = context_point(session, &row.field).map(|toward| scene::sub(toward, anchor));
    let axis = session.context.0.get("direction").and_then(parse_vec3).and_then(scene::unit);
    let (direction, distance) = match (axis, span) {
        (Some(axis), span) => {
            let along = span.map_or(0.0, |span| scene::dot(span, axis));
            (scene::scale(axis, if along < 0.0 { -1.0 } else { 1.0 }), span.map(|_| along.abs()))
        }
        (None, Some(span)) => (scene::unit(span).unwrap_or([1.0, 0.0, 0.0]), Some(scene::norm(span))),
        (None, None) => ([1.0, 0.0, 0.0], None),
    };
    Some((anchor, direction, distance))
}

/// 📏️ `set.length` in a state without a handler of its own: places the point at the typed distance from the row's
/// anchor toward the cursor, clamped to the row's range, then fires the row's `commit` event (`pointer.down` where the
/// state takes it, else `confirm`). The scene is detached meanwhile, so no snap moves a typed distance.
pub(super) fn enter_length(compiled: &Compiled<'_>, session: &mut CadEngagementScratch, payload: Option<&DslValue>) -> bool {
    let Some(row) = offered_length_entry(compiled, session) else { return false };
    let typed = payload.and_then(|value| value.get("value").unwrap_or(value).as_f64());
    let Some(length) = typed.filter(|length| length.is_finite() && *length > 0.0) else { return false };
    let length = length.max(row.min.unwrap_or(0.0)).min(row.max.unwrap_or(f64::INFINITY));
    let Some((anchor, direction, _)) = reach(session, row) else { return false };
    let point = vec3_json(scene::add(anchor, scene::scale(direction, length)));
    let picks = compiled.state(&session.state).is_some_and(|state| state.on.iter().any(|handler| handler.event == "pointer.down"));
    let commit = row.commit.clone().unwrap_or_else(|| if picks { "pointer.down" } else { "confirm" }.to_string());
    let attached = std::mem::replace(&mut session.scene, AttachedScene::default());
    let moved = apply_event_compiled(compiled, session, "pointer.move", Some(&point), 0);
    let committed = apply_event_compiled(compiled, session, &commit, (commit == "pointer.down").then_some(&point), 0);
    session.scene = attached;
    moved || committed
}

/// 🏷️ The localized name of the value a `set.` event sets.
pub fn value_title(event: &str, terminology: Terminology, locale: Locale) -> String {
    value_label(event.strip_prefix("set.").unwrap_or(event), event).resolve(terminology, locale).to_string()
}

/// 🎛️ One value a state takes by typing, as the engagement panel shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferedValue {
    pub event: String,
    pub label: LocalizedLabel,
    pub value: Option<f64>,
    pub unit: String,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    /// ⌨️ The folded names a typed line reaches the value by.
    pub names: Vec<String>,
    /// 📌️ Whether a bare number sets this value.
    pub marked: bool,
}

impl OfferedValue {
    /// 🪧️ `label: value unit (range)`, decimals by locale; a lower bound of zero alone says nothing and is left out.
    pub fn text(&self, terminology: Terminology, locale: Locale) -> String {
        let number = |value: f64| {
            let fixed = format!("{value:.3}");
            let short = fixed.trim_end_matches('0').trim_end_matches('.');
            match locale {
                Locale::De => short.replace('.', ","),
                _ => short.to_string(),
            }
        };
        let unit = if self.unit.is_empty() { String::new() } else { format!(" {}", self.unit) };
        let value = self.value.map_or_else(|| "—".to_string(), |value| format!("{}{unit}", number(value)));
        let range = match (self.minimum.filter(|low| *low != 0.0 || self.maximum.is_some()), self.maximum) {
            (Some(low), Some(high)) => format!(" ({}–{}{unit})", number(low), number(high)),
            (Some(low), None) => format!(" (≥ {}{unit})", number(low)),
            (None, Some(high)) => format!(" (≤ {}{unit})", number(high)),
            (None, None) => String::new(),
        };
        format!("{}: {value}{range}", self.label.resolve(terminology, locale))
    }
}

/// 🏷️ The names of the values the tools take, by context field or `set.` event suffix.
const VALUE_NAMES: &[(&str, &str, &str)] = &[
    ("angle", "Angle", "Winkel"),
    ("breadth", "Breadth", "Raumtiefe"),
    ("capital", "Capital", "Kapitell"),
    ("columns", "Columns", "Spalten"),
    ("innerRadius", "Inner radius", "Innenradius"),
    ("rows", "Rows", "Zeilen"),
    ("sides", "Sides", "Seiten"),
    ("text", "Text", "Text"),
    ("topRadius", "Top radius", "Oberer Radius"),
    ("inner", "Inner radius", "Innenradius"),
    ("tubeRadius", "Tube radius", "Rohrradius"),
    ("turns", "Turns", "Windungen"),
    ("clear", "Clear height", "Lichte Höhe"),
    ("count", "Count", "Anzahl"),
    ("depth", "Depth", "Tiefe"),
    ("diameter", "Diameter", "Durchmesser"),
    ("distance", "Distance", "Abstand"),
    ("divisions", "Divisions", "Unterteilungen"),
    ("eave", "Eave height", "Traufhöhe"),
    ("elevation", "Elevation", "Höhenlage"),
    ("factor", "Factor", "Faktor"),
    ("floorDepth", "Floor build-up above", "Deckenaufbau darüber"),
    ("footprint", "Footprint", "Grundfläche"),
    ("going", "Going", "Auftritt"),
    ("gvalue", "g-value", "g-Wert"),
    ("height", "Height", "Höhe"),
    ("insulation", "Insulation", "Dämmung"),
    ("length", "Length", "Länge"),
    ("level", "Level", "Ebene"),
    ("offset", "Offset", "Versatz"),
    ("overhang", "Overhang", "Überstand"),
    ("pitch", "Pitch", "Neigung"),
    ("pressure", "Soil pressure", "Bodenpressung"),
    ("projection", "Projection", "Auskragung"),
    ("radius", "Radius", "Radius"),
    ("ratio", "Ratio", "Verhältnis"),
    ("rise", "Rise", "Steigung"),
    ("sill", "Sill height", "Brüstungshöhe"),
    ("slab", "Slab", "Decke"),
    ("spacing", "Spacing", "Achsabstand"),
    ("steps", "Steps", "Stufen"),
    ("storeyHeight", "Storey height", "Geschosshöhe"),
    ("storeys", "Storeys", "Geschosse"),
    ("thickness", "Thickness", "Dicke"),
    ("uvalue", "U-value", "U-Wert"),
    ("width", "Width", "Breite"),
];

/// 🏷️ The localized name of a value: its field's, else its event's; an unnamed one shows the authored word.
pub(super) fn value_label(field: &str, event: &str) -> LocalizedLabel {
    let suffix = event.strip_prefix("set.").unwrap_or(event);
    [field, suffix].iter().find_map(|key| VALUE_NAMES.iter().find(|(name, ..)| name == key)).map_or_else(|| LocalizedLabel::data(suffix.to_string()), |(_, english, german)| LocalizedLabel::native(*english, *german))
}

/// 🔤️ A typed or authored name reduced to what is compared: lower case, without accents, spaces and punctuation.
pub fn fold_name(text: &str) -> String {
    text.to_lowercase().replace('ß', "ss").chars().filter(|character| character.is_alphanumeric()).map(|character| match character {
        'ä' | 'à' | 'á' | 'â' | 'ã' | 'å' => 'a',
        'ö' | 'ò' | 'ó' | 'ô' | 'õ' => 'o',
        'ü' | 'ù' | 'ú' | 'û' => 'u',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    }).collect()
}

/// 🏷️ The folded names of a value: its label and its event's label in both languages, and the authored word.
pub fn value_names(field: &str, event: &str) -> Vec<String> {
    let suffix = event.strip_prefix("set.").unwrap_or(event);
    let named = |key: &str| VALUE_NAMES.iter().find(|(name, ..)| *name == key).map(|(_, english, german)| [*english, *german]);
    named(field).or_else(|| named(suffix)).into_iter().chain(named(suffix)).flatten().chain([suffix]).map(fold_name).collect()
}

/// 🔎️ What a typed name means among named values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NamedValue {
    One(String),
    Ambiguous(Vec<String>),
    Unknown,
}

/// 🔎️ The value with exactly that name, else the only one a name of which starts with it.
pub fn named_value(values: &[(&str, &[String])], typed: &str) -> NamedValue {
    let typed = fold_name(typed);
    if typed.is_empty() {
        return NamedValue::Unknown;
    }
    let matching = |matches: &dyn Fn(&str) -> bool| values.iter().filter(|(_, names)| names.iter().any(|name| matches(name))).map(|(event, _)| (*event).to_string()).collect::<Vec<_>>();
    let mut found = matching(&|name| name == typed);
    if found.is_empty() {
        found = matching(&|name| name.starts_with(&typed));
    }
    match found.len() {
        0 => NamedValue::Unknown,
        1 => NamedValue::One(found.remove(0)),
        _ => NamedValue::Ambiguous(found),
    }
}

/// ⌨️ A typed `name number` line.
#[derive(Clone, Debug, PartialEq)]
pub enum TypedValue {
    Set(String, f64),
    Ambiguous(Vec<String>),
}

/// ⌨️ Reads `name number`: the name is the key of a current `set.*` transition, else a name or unique name prefix of a
/// value the state takes, in either language.
pub fn typed_value(session: &CadEngagementScratch, input: &str) -> Option<TypedValue> {
    let (name, number) = input.trim().rsplit_once(char::is_whitespace)?;
    let (name, number) = (name.trim(), line::parse_number(number)?);
    if let Some(transition) = keyed_transitions(session).into_iter().find(|transition| transition.event_kind.starts_with("set.") && transition.key.eq_ignore_ascii_case(name)) {
        return Some(TypedValue::Set(transition.event_kind, number));
    }
    let offered = offered_values(session);
    let named: Vec<(&str, &[String])> = offered.iter().map(|value| (value.event.as_str(), value.names.as_slice())).collect();
    match named_value(&named, name) {
        NamedValue::One(event) => Some(TypedValue::Set(event, number)),
        NamedValue::Ambiguous(events) => Some(TypedValue::Ambiguous(events)),
        NamedValue::Unknown => None,
    }
}

/// 🗃️ The context field of the value a bare number sets.
pub(super) const MARKED_VALUE: &str = "markedValue";

/// 📌️ Keeps `event` as the value a bare number sets, in this state and in every later one that offers it.
pub fn remember_value(session: &mut CadEngagementScratch, event: &str) {
    session.context.0.insert(MARKED_VALUE.to_string(), DslValue::String(event.to_string()));
}

/// 📌️ Marks the offered value `event`; `false` when the state does not offer it.
pub fn mark_value(session: &mut CadEngagementScratch, event: &str) -> bool {
    let offered = offered_values(session).iter().any(|value| value.event == event);
    if offered {
        remember_value(session, event);
    }
    offered
}

/// ↕️ Moves the mark `step` rows, around the ends.
pub fn step_value(session: &mut CadEngagementScratch, step: isize) -> bool {
    let offered = offered_values(session);
    let Some(marked) = offered.iter().position(|value| value.marked) else { return false };
    let next = (marked as isize + step).rem_euclid(offered.len() as isize) as usize;
    remember_value(session, &offered[next].event);
    true
}

/// 📝️ The context field a `set.` handler writes the typed number to.
fn written_field(handler: &EventHandlerSpec) -> Option<&str> {
    handler.transitions.iter().flat_map(|transition| transition.effects.iter()).find_map(|effect| {
        let Effect::Assign { target, value } = effect else { return None };
        let typed = matches!(value, Expr::Definition { name, .. } if name == "typedValue" || name == "enteredValue") || matches!(value, Expr::Path { root: ExprPathRoot::Event, .. });
        match target.segments.first() {
            Some(ExprPathSegment::Field { name }) if typed => Some(name.as_str()),
            _ => None,
        }
    })
}

/// 🔢️ What a value without an authored row holds now: the field the handler writes, the definition or field of its
/// name, and for a diameter twice the radius.
fn held_value(compiled: &Compiled<'_>, session: &CadEngagementScratch, suffix: &str, handler: &EventHandlerSpec) -> Option<f64> {
    let field = |name: &str| session.context.0.get(name).and_then(DslValue::as_f64);
    let defined = |name: &str| {
        let index = u32::try_from(compiled.spec.definitions.iter().position(|definition| definition.name == name)?).ok()?;
        let pass = DefinitionPass::new(&compiled.spec.definitions);
        let env = ExprEnv { context: &session.context.0, event: None, definitions: Some(&pass), result: session.result.record() };
        evaluate_expr(&Expr::Definition { name: name.to_string(), index }, &env, &HashMap::new()).as_f64()
    };
    written_field(handler)
        .and_then(field)
        .or_else(|| (suffix != "angle").then(|| defined(suffix)).flatten())
        .or_else(|| field(suffix))
        .or_else(|| (suffix == "diameter").then(|| defined("radius").or_else(|| field("radius")).map(|radius| radius * 2.0)).flatten())
        .filter(|value| value.is_finite())
}

/// 📏️ The unit a value is shown in: the authored one, else that of a row of the same event, else the event's own.
fn unit_of(compiled: &Compiled<'_>, event: &str, authored: Option<&str>) -> String {
    let authored = authored.or_else(|| compiled.spec.interaction.scalar_entry.iter().filter(|row| row.event == event).find_map(|row| row.unit.as_deref()));
    match (authored, event) {
        (Some("-"), _) => "",
        (Some(unit), _) => unit,
        (None, "set.angle" | "set.pitch") => "°",
        (None, "set.count" | "set.steps" | "set.divisions" | "set.storeys" | "set.factor" | "set.ratio" | "set.gvalue" | "set.sides" | "set.columns" | "set.rows" | "set.turns") => "",
        (None, "set.uvalue") => "W/(m²K)",
        (None, "set.pressure") => "kN/m²",
        (None, _) => "m",
    }
    .to_string()
}

/// 🎛️ Every value the state takes, its guarded scalar rows first, then its own `set.` handlers no withheld row names,
/// then its direct distance entry; one of them is marked.
fn values(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> Vec<OfferedValue> {
    let length = offered_length_entry(compiled, session);
    let offered = |event: &str, field: &str, value: Option<f64>, unit: Option<&str>, minimum: Option<f64>, maximum: Option<f64>| OfferedValue { event: event.to_string(), label: value_label(field, event), value, unit: unit_of(compiled, event, unit), minimum, maximum, names: value_names(field, event), marked: false };
    let spanned = |row: &LengthEntrySpec| offered("set.length", "length", reach(session, row).and_then(|(.., distance)| distance).or(row.default), row.unit.as_deref(), row.min, row.max);
    let mut rows: Vec<OfferedValue> = Vec::new();
    for row in offered_scalar_entries(compiled, session) {
        if rows.iter().all(|known| known.event != row.event) {
            rows.push(offered(&row.event, &row.field, session.context.0.get(&row.field).and_then(DslValue::as_f64).or(row.default), row.unit.as_deref(), row.min, row.max));
        }
    }
    let withheld: Vec<&str> = compiled.spec.interaction.scalar_entry.iter().filter(|row| row.state == session.state).map(|row| row.event.as_str()).collect();
    for handler in compiled.state(&session.state).into_iter().flat_map(|state| state.on.iter()) {
        let event = handler.event.as_str();
        let Some(suffix) = event.strip_prefix("set.") else { continue };
        if withheld.contains(&event) || rows.iter().any(|known| known.event == event) {
            continue;
        }
        match length.filter(|_| event == "set.length") {
            Some(row) => rows.push(spanned(row)),
            None => rows.push(offered(event, suffix, held_value(compiled, session, suffix, handler), None, None, None)),
        }
    }
    if let Some(row) = length.filter(|_| rows.iter().all(|known| known.event != "set.length")) {
        rows.push(spanned(row));
    }
    let remembered = session.context.0.get(MARKED_VALUE).and_then(DslValue::as_str);
    let marked = rows.iter().position(|value| Some(value.event.as_str()) == remembered).unwrap_or(0);
    if let Some(value) = rows.get_mut(marked) {
        value.marked = true;
    }
    rows
}

/// 🎛️ The offered value rows of the session's state.
pub fn offered_values(session: &CadEngagementScratch) -> Vec<OfferedValue> {
    compiled_by_id(&session.interaction_id).map_or_else(Vec::new, |compiled| values(compiled, session))
}
