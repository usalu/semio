//! 🗂️ The entity catalogue: every persisted collection of the energy model as one family, driven by the family table
//! (`🔣️.json`) and by the payload schemas of the mutations themselves. It lists, resolves, creates, edits and deletes
//! entities without a hand-written path per collection, and answers every operation with native mutations.

use crate::coverage::{self, CollectionCoverage, CoverageLevel, DECLARATION};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::state::EnergyModelView;
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework_value_derive::FromValue as FromValueDerive;
use semio_ui_locale::Locale;
use std::sync::OnceLock;

#[path = "🔎️problems/🦀️.rs"]
pub mod problems;

#[path = "📚️library/🦀️.rs"]
pub mod library;

#[path = "🚨️findings/🦀️.rs"]
pub mod findings;

#[path = "🎁️bundles/🦀️.rs"]
pub mod bundles;

//#region 🔖️Table
/// 🗣️ One text in both authored languages.
#[derive(Clone, Debug, Default, PartialEq, FromValueDerive)]
pub struct Text {
    pub en: String,
    pub de: String,
}

impl Text {
    pub fn get(&self, locale: Locale) -> &str {
        if locale == Locale::De {
            &self.de
        } else {
            &self.en
        }
    }
}

/// 🧺️ A heading the families are listed under.
#[derive(Debug, FromValueDerive)]
pub struct Group {
    pub group: String,
    pub label: Text,
}

/// 👪️ One persisted collection of the model.
#[derive(Debug, FromValueDerive)]
#[value(rename_all = "camelCase")]
pub struct Family {
    pub family: String,
    pub granularity: String,
    pub group: String,
    pub icon: String,
    pub label: Text,
    pub plural: Text,
    pub id_space: String,
    pub key_field: String,
    #[value(default)]
    pub reference_kind: Option<String>,
    #[value(default)]
    pub cascade: Option<Vec<String>>,
    /// 🕳️ Fields whose stored zero the engine reads as "none", although a newly authored row must be positive.
    #[value(default)]
    pub zero_allowed: Option<Vec<String>>,
    pub create: DslValue,
}

#[derive(Debug, FromValueDerive)]
struct Table {
    groups: Vec<Group>,
    families: Vec<Family>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| semio_framework_pack_json::from_json_str(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the energy entity catalogue is valid"))
}

pub fn groups() -> &'static [Group] {
    &table().groups
}

pub fn families() -> &'static [Family] {
    &table().families
}

pub fn family(key: &str) -> Option<&'static Family> {
    families().iter().find(|entry| entry.family == key)
}
//#endregion 🔖️Table

//#region 🔖️Leaves
/// ⌨️ The value shape one mutation input takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputType {
    Text,
    Number,
    Integer,
    Boolean,
    Choice,
    Array,
}

/// 🎛️ One payload input of a mutation leaf, as its schema declares it.
#[derive(Clone, Debug)]
pub struct Input {
    pub key: String,
    pub ty: InputType,
    pub optional: bool,
    pub label: Text,
    pub unit: String,
    pub factor: f64,
    pub references: Vec<String>,
    pub options: Vec<(String, Text)>,
    pub minimum: Option<(f64, bool)>,
    pub maximum: Option<(f64, bool)>,
    pub default: Option<DslValue>,
}

impl Input {
    /// 🌱️ The value a created row starts with when the catalogue names none: the schema's default, else the
    /// plainest admissible value of the input's shape.
    fn starting(&self) -> Option<DslValue> {
        if let Some(default) = &self.default {
            return Some(default.clone());
        }
        Some(match self.ty {
            InputType::Boolean => DslValue::Bool(false),
            InputType::Choice => DslValue::String(self.options.first()?.0.clone()),
            InputType::Integer => uint(self.minimum.map_or(0.0, |(bound, exclusive)| if exclusive { bound + 1.0 } else { bound }).max(0.0) as u64),
            InputType::Number => DslValue::float(match (self.minimum, self.maximum) {
                (Some((bound, false)), _) => bound,
                (Some((bound, true)), Some((top, _))) => top.min(bound + 1.0),
                (Some((bound, true)), None) => bound + 1.0,
                _ => 0.0,
            }),
            InputType::Array => DslValue::Array(Vec::new()),
            InputType::Text => return None,
        })
    }
}

/// 🍃️ One mutation kind: its wire tag, what it does to which collection, and its inputs.
#[derive(Debug)]
pub struct Leaf {
    pub tag: String,
    pub category: String,
    pub collection: String,
    pub field: String,
    pub intent: String,
    pub inputs: Vec<Input>,
}

impl Leaf {
    pub fn input(&self, key: &str) -> Option<&Input> {
        self.inputs.iter().find(|input| input.key == key)
    }
}

fn string_of<'a>(value: &'a DslValue, key: &str) -> &'a str {
    value.get(key).and_then(DslValue::as_str).unwrap_or("")
}

fn text_of(value: Option<&DslValue>, fallback: &str) -> Text {
    value.and_then(|value| Text::from_value(value.clone()).ok()).unwrap_or_else(|| Text { en: fallback.to_string(), de: fallback.to_string() })
}

fn input_of(key: &str, schema: &DslValue) -> Input {
    let ui = schema.get("x-semio-ui").cloned().unwrap_or(DslValue::Null);
    let types: Vec<&str> = match schema.get("type") {
        Some(DslValue::String(one)) => vec![one.as_str()],
        Some(DslValue::Array(many)) => many.iter().filter_map(DslValue::as_str).collect(),
        _ => Vec::new(),
    };
    let choices: Vec<String> = schema.get("enum").and_then(DslValue::as_array).map(|values| values.iter().filter_map(DslValue::as_str).map(str::to_string).collect()).unwrap_or_default();
    let ty = match types.first().copied() {
        _ if !choices.is_empty() => InputType::Choice,
        Some("number") => InputType::Number,
        Some("integer") => InputType::Integer,
        Some("boolean") => InputType::Boolean,
        Some("array") => InputType::Array,
        _ => InputType::Text,
    };
    let references = ui.get("ref").map(|reference| match reference.get("kind") {
        Some(DslValue::Array(kinds)) => kinds.iter().filter_map(DslValue::as_str).map(str::to_string).collect(),
        Some(DslValue::String(kind)) => vec![kind.clone()],
        _ => Vec::new(),
    });
    let options = choices.iter().map(|choice| (choice.clone(), text_of(ui.get("options").and_then(|options| options.get(choice)), choice))).collect();
    let bound = |inclusive: &str, exclusive: &str| schema.get(exclusive).and_then(DslValue::as_f64).map(|value| (value, true)).or_else(|| schema.get(inclusive).and_then(DslValue::as_f64).map(|value| (value, false)));
    let display_unit = string_of(&ui, "displayUnit");
    Input {
        key: key.to_string(),
        ty,
        optional: types.contains(&"null"),
        label: text_of(ui.get("label"), key),
        unit: if display_unit.is_empty() { string_of(&ui, "unit").to_string() } else { display_unit.to_string() },
        factor: ui.get("displayFactor").and_then(DslValue::as_f64).unwrap_or(1.0),
        references: references.unwrap_or_default(),
        options,
        minimum: bound("minimum", "exclusiveMinimum"),
        maximum: bound("maximum", "exclusiveMaximum"),
        default: schema.get("default").cloned(),
    }
}

pub fn leaves() -> &'static [Leaf] {
    static LEAVES: OnceLock<Vec<Leaf>> = OnceLock::new();
    LEAVES.get_or_init(|| {
        let descriptors = <EnergyModelMutation as protocol::Mutation<EnergyModelSnapshot>>::DESCRIPTORS;
        let schemas = <EnergyModelMutation as protocol::Mutation<EnergyModelSnapshot>>::INPUT_SCHEMAS;
        descriptors
            .iter()
            .zip(schemas)
            .filter_map(|(descriptor, source)| {
                let schema: DslValue = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
                let operation = schema.get("x-semio-energy-operation")?;
                let properties = schema.get("properties").and_then(DslValue::as_object)?;
                let mut tag = descriptor.aggregate_variant.to_string();
                tag[..1].make_ascii_lowercase();
                let scope = string_of(operation, "collection");
                let intent = ["intent", "adjacency", "membership", "scheduleAction", "facet"].iter().map(|key| string_of(operation, key)).find(|value| !value.is_empty()).unwrap_or("");
                Some(Leaf {
                    tag,
                    category: string_of(operation, "category").to_string(),
                    collection: if scope.is_empty() { string_of(operation, "scope").to_string() } else { scope.to_string() },
                    field: string_of(operation, "field").to_string(),
                    intent: intent.to_string(),
                    inputs: properties.iter().filter(|(key, _)| key != "mutation").map(|(key, schema)| input_of(key, schema)).collect(),
                })
            })
            .collect()
    })
}

fn leaf_of(collection: &str, matches: impl Fn(&Leaf) -> bool) -> Option<&'static Leaf> {
    leaves().iter().find(|leaf| leaf.collection == collection && matches(leaf))
}

pub fn create_leaf(family: &str) -> Option<&'static Leaf> {
    leaf_of(family, |leaf| leaf.category == "create-row" || (leaf.category == "adjacency-row" && leaf.intent == "connect") || (leaf.category == "output-variable-row" && leaf.intent == "insert"))
}

pub fn delete_leaf(family: &str) -> Option<&'static Leaf> {
    leaf_of(family, |leaf| leaf.category == "delete-row" || (leaf.category == "adjacency-row" && leaf.intent == "disconnect") || (leaf.category == "output-variable-row" && leaf.intent == "remove"))
}

/// 🐫️ The payload spelling of one stored field name.
pub fn camel(field: &str) -> String {
    let mut parts = field.split('_');
    let mut out = parts.next().unwrap_or("").to_string();
    for part in parts {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn new_key(field: &str) -> String {
    camel(&format!("new_{field}"))
}
//#endregion 🔖️Leaves

//#region 🔖️Rows
macro_rules! with_list {
    ($view:expr, $family:expr, $list:ident => $body:expr, $missing:expr) => {
        match $family {
            "zones" => { let $list = $view.zones; $body }
            "spaces" => { let $list = $view.spaces; $body }
            "surfaces" => { let $list = $view.surfaces; $body }
            "fenestrations" => { let $list = $view.fenestrations; $body }
            "shading_surfaces" => { let $list = $view.shading_surfaces; $body }
            "space_lists" => { let $list = $view.space_lists; $body }
            "thermal_enclosures" => { let $list = $view.thermal_enclosures; $body }
            "adjacency_pairs" => { let $list = $view.adjacency_pairs; $body }
            "materials" => { let $list = $view.materials; $body }
            "glazing_materials" => { let $list = $view.glazing_materials; $body }
            "gas_materials" => { let $list = $view.gas_materials; $body }
            "constructions" => { let $list = $view.constructions; $body }
            "people" => { let $list = $view.people; $body }
            "lighting" => { let $list = $view.lighting; $body }
            "equipment" => { let $list = $view.equipment; $body }
            "infiltrations" => { let $list = $view.infiltrations; $body }
            "mechanical_ventilations" => { let $list = $view.mechanical_ventilations; $body }
            "daylight_zones" => { let $list = $view.daylight_zones; $body }
            "room_air_models" => { let $list = $view.room_air_models; $body }
            "thermostats" => { let $list = $view.thermostats; $body }
            "humidistats" => { let $list = $view.humidistats; $body }
            "setpoint_managers" => { let $list = $view.setpoint_managers; $body }
            "ideal_loads" => { let $list = $view.ideal_loads; $body }
            "zone_equipment" => { let $list = $view.zone_equipment; $body }
            "air_loops" => { let $list = $view.air_loops; $body }
            "plant_loops" => { let $list = $view.plant_loops; $body }
            "outdoor_air_systems" => { let $list = $view.outdoor_air_systems; $body }
            "electrical_load_centers" => { let $list = $view.electrical_load_centers; $body }
            "pv_systems" => { let $list = $view.pv_systems; $body }
            "battery_storage" => { let $list = $view.battery_storage; $body }
            "shw_systems" => { let $list = $view.shw_systems; $body }
            "solar_thermal_systems" => { let $list = $view.solar_thermal_systems; $body }
            "refrigeration_systems" => { let $list = $view.refrigeration_systems; $body }
            "water_systems" => { let $list = $view.water_systems; $body }
            "faults" => { let $list = $view.faults; $body }
            "sizing_objects" => { let $list = $view.sizing_objects; $body }
            "output_variables" => { let $list = $view.output_variables; $body }
            "constants" => { let $list = &$view.schedules.constants; $body }
            "daily" => { let $list = &$view.schedules.daily; $body }
            "weekly" => { let $list = &$view.schedules.weekly; $body }
            "annual" => { let $list = &$view.schedules.annual; $body }
            "time_series" => { let $list = &$view.schedules.time_series; $body }
            _ => $missing,
        }
    };
}

pub fn count(view: &EnergyModelView<'_>, family: &str) -> usize {
    with_list!(view, family, list => list.len(), 0)
}

/// 📖️ One stored row as a value, with nested unions and records spread into flat fields.
pub fn row(view: &EnergyModelView<'_>, family: &str, index: usize) -> Option<Vec<(String, DslValue)>> {
    let value = with_list!(view, family, list => list.get(index).map(ToValue::to_value), None)?;
    let DslValue::Object(entries) = value else { return None };
    let mut fields = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        match value {
            DslValue::Object(inner) if inner.len() == 1 && inner[0].0.starts_with(char::is_uppercase) => {
                let (tag, payload) = inner.into_iter().next()?;
                fields.push((key, DslValue::String(tag.clone())));
                match payload {
                    DslValue::Object(payload) => fields.extend(payload),
                    other => fields.push((format!("{}_surface_id", tag.to_ascii_lowercase()), other)),
                }
            }
            DslValue::Object(inner) => fields.extend(inner.into_iter().map(|(name, value)| (format!("{key}_{name}"), value))),
            DslValue::Null if key == "limits" => fields.extend([("limits_min".to_string(), DslValue::Null), ("limits_max".to_string(), DslValue::Null)]),
            value => fields.push((key, value)),
        }
    }
    Some(fields)
}

pub fn value_of<'a>(row: &'a [(String, DslValue)], field: &str) -> Option<&'a DslValue> {
    row.iter().find(|(key, _)| key == field).map(|(_, value)| value)
}

fn number_of(row: &[(String, DslValue)], field: &str) -> Option<u32> {
    value_of(row, field).and_then(DslValue::as_u64).map(|value| value as u32)
}

/// 🆔️ The interaction target id of the row at `index`, unique across every family.
pub fn target_id(family: &Family, row: &[(String, DslValue)], index: usize) -> String {
    let key = number_of(row, &family.key_field).unwrap_or(0);
    match family.id_space.as_str() {
        "schedule" => format!("s{key}"),
        "zoneKey" => format!("r{key}"),
        "pair" => format!("a{key}-{}", number_of(row, "surface_b_id").unwrap_or(0)),
        "index" => format!("o{index}"),
        _ => key.to_string(),
    }
}

/// 🔎️ The family and position a target id addresses.
pub fn resolve(view: &EnergyModelView<'_>, target: &str) -> Option<(&'static Family, usize)> {
    let space = match target.chars().next()? {
        's' => "schedule",
        'r' => "zoneKey",
        'a' => "pair",
        'o' => "index",
        _ => "entity",
    };
    let rest = if space == "entity" { target } else { &target[1..] };
    families().iter().filter(|family| family.id_space == space).find_map(|family| {
        let key = family.family.as_str();
        match space {
            "index" => rest.parse::<usize>().ok().filter(|index| *index < count(view, key)).map(|index| (family, index)),
            "entity" | "schedule" => {
                let id = rest.parse::<u32>().ok()?;
                ids(view, key).position(|other| other == id).map(|index| (family, index))
            }
            _ => (0..count(view, key)).find(|index| row(view, key, *index).is_some_and(|row| target_id(family, &row, *index) == target)).map(|index| (family, index)),
        }
    })
}

/// 🔢️ The numeric ids of an id-carrying family, read from the native rows without projecting them.
pub fn ids<'a>(view: &EnergyModelView<'a>, family: &str) -> Box<dyn Iterator<Item = u32> + 'a> {
    macro_rules! entity {
        ($list:expr) => {
            Box::new($list.iter().map(|row| row.id.0))
        };
    }
    match family {
        "zones" => entity!(view.zones),
        "spaces" => entity!(view.spaces),
        "surfaces" => entity!(view.surfaces),
        "fenestrations" => entity!(view.fenestrations),
        "shading_surfaces" => entity!(view.shading_surfaces),
        "space_lists" => entity!(view.space_lists),
        "thermal_enclosures" => entity!(view.thermal_enclosures),
        "materials" => entity!(view.materials),
        "glazing_materials" => entity!(view.glazing_materials),
        "gas_materials" => entity!(view.gas_materials),
        "constructions" => entity!(view.constructions),
        "people" => entity!(view.people),
        "lighting" => entity!(view.lighting),
        "equipment" => entity!(view.equipment),
        "infiltrations" => entity!(view.infiltrations),
        "mechanical_ventilations" => entity!(view.mechanical_ventilations),
        "daylight_zones" => entity!(view.daylight_zones),
        "thermostats" => entity!(view.thermostats),
        "humidistats" => entity!(view.humidistats),
        "setpoint_managers" => entity!(view.setpoint_managers),
        "ideal_loads" => entity!(view.ideal_loads),
        "zone_equipment" => entity!(view.zone_equipment),
        "air_loops" => entity!(view.air_loops),
        "plant_loops" => entity!(view.plant_loops),
        "outdoor_air_systems" => entity!(view.outdoor_air_systems),
        "electrical_load_centers" => entity!(view.electrical_load_centers),
        "pv_systems" => entity!(view.pv_systems),
        "battery_storage" => entity!(view.battery_storage),
        "shw_systems" => entity!(view.shw_systems),
        "solar_thermal_systems" => entity!(view.solar_thermal_systems),
        "refrigeration_systems" => entity!(view.refrigeration_systems),
        "water_systems" => entity!(view.water_systems),
        "faults" => entity!(view.faults),
        "sizing_objects" => entity!(view.sizing_objects),
        "constants" => entity!(view.schedules.constants),
        "daily" => entity!(view.schedules.daily),
        "weekly" => entity!(view.schedules.weekly),
        "annual" => entity!(view.schedules.annual),
        "time_series" => entity!(view.schedules.time_series),
        _ => Box::new(std::iter::empty()),
    }
}

fn next_id(view: &EnergyModelView<'_>, space: &str) -> u32 {
    let declared = families().iter().filter(|family| family.id_space == space).flat_map(|family| ids(view, &family.family)).max().unwrap_or(0);
    let named = if space == "entity" {
        [("plant_loops", "equipment_ids"), ("electrical_load_centers", "generator_ids")]
            .iter()
            .flat_map(|(family, field)| (0..count(view, family)).filter_map(|index| row(view, family, index)).flat_map(|row| value_of(&row, field).and_then(DslValue::as_array).map(|values| values.iter().filter_map(DslValue::as_u64).map(|id| id as u32).collect::<Vec<_>>()).unwrap_or_default()).collect::<Vec<_>>())
            .max()
            .unwrap_or(0)
    } else {
        0
    };
    declared.max(named).saturating_add(1)
}

/// 🆕️ The next free `EntityId`: one id space spans every entity collection.
pub fn next_entity_id(view: &EnergyModelView<'_>) -> u32 {
    next_id(view, "entity")
}

/// 🆕️ The next free `ScheduleId`: one id space spans the five schedule collections.
pub fn next_schedule_id(view: &EnergyModelView<'_>) -> u32 {
    next_id(view, "schedule")
}

/// 🏷️ How a row reads in a list: its name, else its family and id, followed by the zone it belongs to.
pub fn title(view: &EnergyModelView<'_>, family: &Family, row: &[(String, DslValue)], index: usize, locale: Locale) -> String {
    let base = match value_of(row, "name").and_then(DslValue::as_str) {
        Some(name) if family.id_space == "index" => {
            let frequency = value_of(row, "reporting_frequency").and_then(DslValue::as_str).unwrap_or("");
            let cadence = create_leaf(&family.family).and_then(|leaf| leaf.input("reportingFrequency")).and_then(|input| input.options.iter().find(|(id, _)| id == frequency)).map_or(frequency, |(_, label)| label.get(locale));
            if cadence.is_empty() { format!("{name} · {}", value_of(row, "key").and_then(DslValue::as_str).unwrap_or("")) } else { format!("{name} · {} · {cadence}", value_of(row, "key").and_then(DslValue::as_str).unwrap_or("")) }
        },
        Some(name) => name.to_string(),
        None if family.id_space == "pair" => format!("{} {} ↔ {}", family.label.get(locale), number_of(row, "surface_a_id").unwrap_or(0), number_of(row, "surface_b_id").unwrap_or(0)),
        None => format!("{} {}", family.label.get(locale), number_of(row, &family.key_field).map_or(index as u32 + 1, |id| id)),
    };
    let zone = number_of(row, "zone_id").and_then(|id| view.zones.iter().find(|zone| zone.id.0 == id)).map(|zone| zone.name.get().clone());
    match zone {
        Some(zone) if value_of(row, "name").is_none() => format!("{base} · {zone}"),
        _ => base,
    }
}

/// 🎯️ Whether a reference of `kind` may point into `family`.
fn accepts(kind: &str, family: &Family) -> bool {
    family.reference_kind.as_deref() == Some(kind) || (kind == "schedule" && family.id_space == "schedule")
}

/// 🎯️ Every `(target id, title)` a reference of one of `kinds` may name.
pub fn targets(view: &EnergyModelView<'_>, kinds: &[String], locale: Locale) -> Vec<(String, String)> {
    families()
        .iter()
        .filter(|family| kinds.iter().any(|kind| accepts(kind, family)))
        .flat_map(|family| (0..count(view, &family.family)).filter_map(move |index| row(view, &family.family, index).map(|row| (target_id(family, &row, index), title(view, family, &row, index, locale)))).collect::<Vec<_>>())
        .collect()
}
//#endregion 🔖️Rows

/// 🧩️ The name of a component that is only known by its id.
pub fn component_label(id: &str, locale: Locale) -> String {
    format!("{} {id}", if locale == Locale::De { "Komponente" } else { "Component" })
}

/// 🧩️ What a member list of ids without a catalogue family can take: every component some row of `family` already names
/// and `held` does not, then a new one under the next free id.
pub fn component_choices(view: &EnergyModelView<'_>, family: &str, field: &str, held: &[String], locale: Locale) -> Vec<(String, String)> {
    let known: std::collections::BTreeSet<u64> = (0..count(view, family)).filter_map(|index| row(view, family, index)).flat_map(|row| value_of(&row, field).and_then(DslValue::as_array).map(|values| values.iter().filter_map(DslValue::as_u64).collect::<Vec<_>>()).unwrap_or_default()).collect();
    let mut choices: Vec<(String, String)> = known.into_iter().map(|id| id.to_string()).filter(|id| !held.contains(id)).map(|id| (id.clone(), component_label(&id, locale))).collect();
    let next = next_entity_id(view).to_string();
    let new = format!("{}: {}", if locale == Locale::De { "Neu" } else { "New" }, component_label(&next, locale));
    choices.push((next, new));
    choices
}

//#region 🔖️Coverage
/// 🚦️ What a simulation run does with a family, as the engine declares it (`None`: not declared, such as schedules).
pub fn coverage_of(family: &str) -> Option<&'static CollectionCoverage> {
    DECLARATION.iter().find(|entry| entry.collection == family)
}

/// 🚦️ The note a family carries while a run does not take all of it at face value.
pub fn family_note(family: &str, locale: Locale) -> Option<&'static str> {
    let text = match coverage_of(family)?.level {
        CoverageLevel::Honoured => return None,
        CoverageLevel::Approximated => ("Only partly used by the simulation", "Von der Simulation nur teilweise verwendet"),
        CoverageLevel::Ignored => ("Not yet used by the simulation", "Noch nicht von der Simulation verwendet"),
    };
    Some(if locale == Locale::De { text.1 } else { text.0 })
}

/// 🚦️ The note one field of a honoured or approximated family carries.
pub fn field_note(family: &str, field: &str, locale: Locale) -> Option<&'static str> {
    let entry = coverage_of(family)?;
    let (en, de) = if entry.ignored.contains(&field) && entry.level != CoverageLevel::Ignored {
        ("not used by the simulation", "von der Simulation nicht verwendet")
    } else if entry.approximated.contains(&field) {
        ("approximated by the simulation", "von der Simulation angenähert")
    } else {
        return None;
    };
    Some(if locale == Locale::De { de } else { en })
}
//#endregion 🔖️Coverage


//#region 🔖️Fields
/// 🧩️ One field of a stored row and the input that describes it.
pub struct Field {
    pub name: String,
    pub input: Option<Input>,
    pub value: DslValue,
    pub editable: bool,
    pub members: bool,
}

fn setter_of(family: &str, field: &str) -> Option<(&'static Leaf, &'static Input)> {
    let scalar = |leaf: &&Leaf| matches!(leaf.category.as_str(), "scalar-row" | "reference-row" | "name-row" | "enum-row" | "facet-row" | "owned-row" | "fixed-row");
    let own = leaves().iter().filter(|leaf| leaf.collection == family && leaf.field == field).filter(scalar).find_map(|leaf| {
        let key = new_key(field);
        let input = leaf.input(&key).or_else(|| {
            let mut rest = leaf.inputs.iter().filter(|input| !matches!(input.key.as_str(), "id" | "zoneId" | "index") || (input.key == "zoneId" && family != "room_air_models"));
            rest.next().filter(|_| rest.next().is_none())
        })?;
        Some((leaf, input))
    });
    own.or_else(|| {
        let key = new_key(field);
        leaves().iter().filter(|leaf| leaf.collection == family).filter(scalar).find_map(|leaf| leaf.input(&key).map(|input| (leaf, input)))
    })
}

fn membership_of(family: &str, field: &str, verb: &str) -> Option<&'static Leaf> {
    let intent = if verb == "add" { "insert" } else { verb };
    leaf_of(family, |leaf| leaf.field == field && leaf.category == "membership-row" && leaf.intent.starts_with(intent))
}

fn member_input(leaf: &'static Leaf) -> Option<&'static Input> {
    leaf.inputs.iter().find(|input| !matches!(input.key.as_str(), "id" | "index"))
}

/// 📋️ The fields of one row in stored order.
pub fn fields(family: &Family, row: &[(String, DslValue)]) -> Vec<Field> {
    let key = family.family.as_str();
    row.iter()
        .filter(|(name, _)| name != "id" && !(family.id_space == "zoneKey" && *name == family.key_field))
        .map(|(name, value)| {
            let created = create_leaf(key).and_then(|leaf| leaf.input(&camel(name))).cloned();
            let setter = setter_of(key, name);
            let members = membership_of(key, name, "add").and_then(member_input).cloned();
            let listed = members.is_some();
            let editable = setter.is_some() || family.id_space == "index" || (key == "weekly" && name == "daily_schedule_ids");
            Field { name: name.clone(), input: members.or_else(|| setter.map(|(_, input)| input.clone())).or(created), value: value.clone(), editable, members: listed }
        })
        .collect()
}
//#endregion 🔖️Fields

//#region 🔖️Operations
/// ⛔️ Why an operation was not carried out, in both authored languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub en: String,
    pub de: String,
}

impl Refusal {
    pub fn new(en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { en: en.into(), de: de.into() }
    }
}

fn unknown(what: &str) -> Refusal {
    Refusal::new(format!("'{what}' does not exist in this model."), format!("'{what}' gibt es in diesem Modell nicht."))
}

/// 🧬️ One native mutation from its wire tag and inputs.
pub fn mutation(tag: &str, inputs: Vec<(String, DslValue)>) -> Result<EnergyModelMutation, Refusal> {
    let mut entries = vec![("mutation".to_string(), DslValue::String(tag.to_string()))];
    entries.extend(inputs);
    EnergyModelMutation::from_value(DslValue::Object(entries)).map_err(|error| Refusal::new(format!("The value is not valid: {error}"), format!("Der Wert ist ungültig: {error}")))
}

fn entry(key: &str, value: DslValue) -> (String, DslValue) {
    (key.to_string(), value)
}

fn uint(value: impl Into<u64>) -> DslValue {
    DslValue::uint(value.into())
}

/// 🧾️ A batch of creations against one unchanged document: ids and list positions advance with every step.
pub struct Draft<'v, 'a> {
    view: &'v EnergyModelView<'a>,
    entity: u32,
    schedule: u32,
    added: Vec<(String, usize)>,
    constants: Vec<(f64, u32)>,
    pub steps: Vec<EnergyModelMutation>,
}

impl<'v, 'a> Draft<'v, 'a> {
    pub fn new(view: &'v EnergyModelView<'a>) -> Self {
        Self { view, entity: next_entity_id(view), schedule: next_schedule_id(view), added: Vec::new(), constants: Vec::new(), steps: Vec::new() }
    }

    fn position(&mut self, family: &str) -> usize {
        let base = count(self.view, family);
        match self.added.iter_mut().find(|(key, _)| key == family) {
            Some((_, added)) => {
                *added += 1;
                base + *added - 1
            }
            None => {
                self.added.push((family.to_string(), 1));
                base
            }
        }
    }

    fn allocate(&mut self, family: &Family) -> u32 {
        let next = if family.id_space == "schedule" { &mut self.schedule } else { &mut self.entity };
        let id = *next;
        *next = next.saturating_add(1);
        id
    }

    /// 🗓️ The constant schedule holding `value`, created on demand next to what already exists.
    fn constant_schedule(&mut self, value: f64) -> Result<u32, Refusal> {
        if let Some(found) = self.view.schedules.constants.iter().find(|schedule| schedule.value == value) {
            return Ok(found.id.0);
        }
        if let Some((_, id)) = self.constants.iter().find(|(other, _)| *other == value) {
            return Ok(*id);
        }
        let family = family("constants").ok_or_else(|| unknown("constants"))?;
        let id = self.allocate(family);
        let index = self.position("constants");
        self.steps.push(mutation("createConstantSchedule", vec![entry("index", uint(index as u64)), entry("id", uint(id)), entry("value", DslValue::float(value))])?);
        self.constants.push((value, id));
        Ok(id)
    }

    /// ➕️ Adds one entity of `family`: `values` first, then the catalogue's starting values, then the first valid
    /// target of each reference, preferring `parent`. Returns the new id.
    pub fn add(&mut self, family_key: &str, name: &str, parent: &str, values: &[(String, DslValue)]) -> Result<u32, Refusal> {
        let view = self.view;
        let family = family(family_key).ok_or_else(|| unknown(family_key))?;
        let leaf = create_leaf(family_key).ok_or_else(|| unknown(family_key))?;
        if family.id_space == "pair" {
            let (a, b) = adjacency_candidate(view, parent).ok_or_else(|| Refusal::new("Two surfaces that are not yet adjacent are needed.", "Es werden zwei noch nicht benachbarte Flächen benötigt."))?;
            let index = self.position(family_key);
            self.steps.push(mutation(&leaf.tag, vec![entry("index", uint(index as u64)), entry("surfaceAId", uint(a)), entry("surfaceBId", uint(b))])?);
            return Ok(a);
        }
        let mut inputs = Vec::new();
        let mut id = 0;
        for input in &leaf.inputs {
            let given = values.iter().find(|(key, _)| *key == input.key).map(|(_, value)| value);
            let default = family.create.get(&input.key);
            let stated = stated_presence(&input.key, values);
            let given = stated.as_ref().or(given.filter(|value| input.optional || **value != DslValue::Null));
            let value = match (input.key.as_str(), given.or(default)) {
                ("index", _) => uint(self.position(family_key) as u64),
                ("id", _) => {
                    id = self.allocate(family);
                    uint(id)
                }
                ("name", None) => {
                    let base = if name.is_empty() { family.label.en.as_str() } else { name };
                    DslValue::String(format!("{base} {id}"))
                }
                (_, Some(DslValue::Object(constant))) if constant.first().is_some_and(|(key, _)| key == "constant") => uint(self.constant_schedule(constant[0].1.as_f64().unwrap_or(0.0))?),
                (_, Some(DslValue::Array(entries))) if entries.iter().any(|value| value.as_str().is_some_and(|text| text.starts_with('@'))) => {
                    let mut resolved = Vec::with_capacity(entries.len());
                    for value in entries {
                        let other = value.as_str().and_then(|text| text.strip_prefix('@')).unwrap_or("");
                        resolved.push(uint(ids(view, other).next().ok_or_else(|| missing_reference(family, &input.references))?));
                    }
                    DslValue::Array(resolved)
                }
                (_, Some(value)) => value.clone(),
                _ if input.optional => DslValue::Null,
                _ if !input.references.is_empty() => uint(first_of(view, &input.references, parent).ok_or_else(|| missing_reference(family, &input.references))?),
                _ => input.starting().ok_or_else(|| unknown(&input.key))?,
            };
            inputs.push((input.key.clone(), value));
        }
        self.steps.push(mutation(&leaf.tag, inputs)?);
        Ok(id)
    }
}

fn first_of(view: &EnergyModelView<'_>, kinds: &[String], parent: &str) -> Option<u32> {
    let inside = |family: &Family| kinds.iter().any(|kind| accepts(kind, family));
    if let Some((family, index)) = resolve(view, parent) {
        if inside(family) {
            return ids(view, &family.family).nth(index);
        }
    }
    families().iter().filter(|family| inside(family)).find_map(|family| ids(view, &family.family).next())
}

fn missing_reference(family: &Family, kinds: &[String]) -> Refusal {
    let needed: Vec<&Family> = families().iter().filter(|other| kinds.iter().any(|kind| accepts(kind, other))).collect();
    let en = needed.iter().map(|other| other.label.en.as_str()).collect::<Vec<_>>().join(" or ");
    let de = needed.iter().map(|other| other.label.de.as_str()).collect::<Vec<_>>().join(" oder ");
    Refusal::new(format!("Create a {en} first; a {} needs one.", family.label.en), format!("Zuerst {de} anlegen; {} braucht einen solchen Eintrag.", family.label.de))
}

/// ➕️ Creates one entity of `family` with the catalogue's starting values. `parent` is the target id a reference
/// should prefer (the zone a load is added to), `name` the display name of a named entity.
pub fn create(view: &EnergyModelView<'_>, family_key: &str, name: &str, parent: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let mut draft = Draft::new(view);
    draft.add(family_key, name, parent, &[])?;
    Ok(draft.steps)
}

fn adjacency_candidate(view: &EnergyModelView<'_>, parent: &str) -> Option<(u32, u32)> {
    let surfaces: Vec<u32> = ids(view, "surfaces").collect();
    let paired = |a: u32, b: u32| view.adjacency_pairs.iter().any(|pair| (pair.surface_a_id.0 == a && pair.surface_b_id.0 == b) || (pair.surface_a_id.0 == b && pair.surface_b_id.0 == a));
    let first = parent.parse::<u32>().ok().filter(|id| surfaces.contains(id));
    let starts: Vec<u32> = first.map_or_else(|| surfaces.clone(), |id| vec![id]);
    starts.iter().find_map(|a| surfaces.iter().find(|b| *b != a && !paired(*a, **b)).map(|b| (*a, *b)))
}

/// 🔗️ The rows that still name the row at `index`, leaving out what the delete mutation removes with it.
pub fn referencers(view: &EnergyModelView<'_>, family: &Family, index: usize, locale: Locale) -> Vec<String> {
    if !matches!(family.id_space.as_str(), "entity" | "schedule") {
        return Vec::new();
    }
    let Some(id) = ids(view, &family.family).nth(index) else { return Vec::new() };
    let mut named = Vec::new();
    for other in families() {
        if family.cascade.as_ref().is_some_and(|cascade| cascade.contains(&other.family)) {
            continue;
        }
        for at in 0..count(view, &other.family) {
            let Some(row) = row(view, &other.family, at) else { continue };
            let names = row.iter().any(|(field, value)| {
                field != "id" && reference_kinds(&other.family, field).iter().any(|kind| accepts(kind, family)) && match value {
                    DslValue::Array(values) => values.iter().any(|value| value.as_u64() == Some(u64::from(id))) || values.iter().any(|value| rule_names(value, id)),
                    value => value.as_u64() == Some(u64::from(id)),
                }
            });
            if names {
                named.push(title(view, other, &row, at, locale));
            }
        }
    }
    if family.family == "zones" && view.airflow_network.is_some_and(|network| network.zone_node_ids.get().iter().any(|(zone, _)| zone.0 == id)) {
        named.push(if locale == Locale::De { "Luftströmungsnetz" } else { "Airflow network" }.to_string());
    }
    named
}

fn rule_names(value: &DslValue, id: u32) -> bool {
    value.get("daily_schedule_id").and_then(DslValue::as_u64) == Some(u64::from(id))
}

/// 🧭️ The reference kinds the field `field` of `family` holds, as its mutation schemas declare them.
pub fn reference_kinds(family: &str, field: &str) -> Vec<String> {
    if family == "annual" && field == "rules" {
        return vec!["schedule".to_string()];
    }
    if let Some(input) = membership_of(family, field, "add").and_then(member_input) {
        return input.references.clone();
    }
    if let Some(input) = create_leaf(family).and_then(|leaf| leaf.input(&camel(field))) {
        return input.references.clone();
    }
    setter_of(family, field).map(|(_, input)| input.references.clone()).unwrap_or_default()
}

/// 🗑️ Deletes the row a target id addresses, refused with the rows that still name it.
pub fn delete(view: &EnergyModelView<'_>, target: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let (family, index) = resolve(view, target).ok_or_else(|| unknown(target))?;
    let leaf = delete_leaf(&family.family).ok_or_else(|| unknown(&family.family))?;
    let row = row(view, &family.family, index).ok_or_else(|| unknown(target))?;
    let en = referencers(view, family, index, Locale::En);
    if !en.is_empty() {
        let de = referencers(view, family, index, Locale::De);
        let name_en = title(view, family, &row, index, Locale::En);
        let name_de = title(view, family, &row, index, Locale::De);
        return Err(Refusal::new(
            format!("{name_en} is still used by {}. Delete or reassign these first.", listed(&en)),
            format!("{name_de} wird noch verwendet von {}. Diese zuerst löschen oder umhängen.", listed(&de)),
        ));
    }
    let inputs = leaf.inputs.iter().filter(|input| input.key != "index").map(|input| {
        let value = match input.key.as_str() {
            "id" => value_of(&row, "id"),
            other => row.iter().find(|(field, _)| camel(field) == other).map(|(_, value)| value),
        };
        (input.key.clone(), value.cloned().unwrap_or(DslValue::Null))
    });
    Ok(vec![mutation(&leaf.tag, inputs.collect())?])
}

fn listed(names: &[String]) -> String {
    let shown = names.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    match names.len() {
        0..=5 => shown,
        more => format!("{shown} (+{})", more - 5),
    }
}

fn parse_number(text: &str) -> Result<f64, Refusal> {
    text.trim().replace('−', "-").parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| Refusal::new(format!("'{text}' is not a number."), format!("'{text}' ist keine Zahl.")))
}

fn numbers(text: &str) -> Result<Vec<DslValue>, Refusal> {
    text.split([',', ' ', '\n']).filter(|part| !part.is_empty()).map(|part| parse_number(part).map(DslValue::float)).collect()
}

fn parse_reference(text: &str) -> Result<u32, Refusal> {
    text.trim().trim_start_matches('s').parse::<u32>().map_err(|_| unknown(text))
}

/// 🔤️ One typed input value from the text a control carries, in the unit the control shows.
pub fn parse(input: &Input, text: &str) -> Result<DslValue, Refusal> {
    let text_is_empty = text.trim().is_empty();
    if text_is_empty && input.optional {
        return Ok(DslValue::Null);
    }
    Ok(match input.ty {
        InputType::Text => DslValue::String(text.to_string()),
        InputType::Boolean => DslValue::Bool(text.trim().parse::<bool>().map_err(|_| Refusal::new(format!("'{text}' is not yes or no."), format!("'{text}' ist weder ja noch nein.")))?),
        InputType::Choice => {
            if !input.options.iter().any(|(value, _)| value == text) {
                return Err(unknown(text));
            }
            DslValue::String(text.to_string())
        }
        InputType::Integer if !input.references.is_empty() => uint(parse_reference(text)?),
        InputType::Integer => uint(text.trim().parse::<u64>().map_err(|_| Refusal::new(format!("'{text}' is not a whole number."), format!("'{text}' ist keine ganze Zahl.")))?),
        InputType::Number => DslValue::float(parse_number(text)? / input.factor),
        InputType::Array => {
            if text.contains(';') {
                DslValue::Array(text.split(';').filter(|part| !part.trim().is_empty()).map(|part| numbers(part).map(DslValue::Array)).collect::<Result<Vec<_>, _>>()?)
            } else {
                DslValue::Array(numbers(text)?)
            }
        }
    })
}

/// 🌬️ Checks the displayed fan efficiency using its schema-defined conversion.
pub fn fan_efficiency_admissible(text: &str) -> bool {
    setter_of("mechanical_ventilations", "fan_total_efficiency")
        .and_then(|(_, input)| parse(input, text).ok())
        .and_then(|value| value.as_f64())
        .is_some_and(|value| value > 0.0 && value <= 1.0)
}

/// ✏️ Changes one field of the row a target id addresses. `field` is a stored field name, `add:<list>` or
/// `remove:<list>` for a member of a list, or `<list>:<slot>` for one slot of a weekly schedule.
pub fn set(view: &EnergyModelView<'_>, target: &str, field: &str, text: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    match target {
        GROUND_TARGET => return set_ground(field, text),
        NETWORK_TARGET => return set_network(view, text),
        _ => {}
    }
    let (family, index) = resolve(view, target).ok_or_else(|| unknown(target))?;
    let key = family.family.as_str();
    let row = row(view, key, index).ok_or_else(|| unknown(target))?;
    let id = || entry("id", value_of(&row, "id").cloned().unwrap_or(DslValue::Null));
    if key == "surfaces" && field == "add:adjacent" {
        let surface = value_of(&row, "id").cloned().unwrap_or(DslValue::Null);
        return Ok(vec![mutation("connectSurfaces", vec![entry("index", uint(count(view, "adjacency_pairs") as u64)), entry("surfaceAId", surface), entry("surfaceBId", uint(parse_reference(text)?))])?]);
    }
    if let Some((verb, list)) = field.split_once(':').filter(|(verb, _)| matches!(*verb, "add" | "remove")) {
        return set_member(view, key, &row, verb, list, text);
    }
    if key == "weekly" {
        if let Some((_, slot)) = field.split_once(':') {
            let day = slot.parse::<u64>().map_err(|_| unknown(field))?;
            return Ok(vec![mutation("changeWeeklyScheduleDay", vec![id(), entry("dayIndex", uint(day)), entry("newDailyScheduleId", uint(parse_reference(text)?))])?]);
        }
    }
    if family.id_space == "index" {
        return set_output_variable(&row, index, field, text);
    }
    if key == "fenestrations" && field == "glazing_construction_id" {
        let step = if text.is_empty() { mutation("clearFenestrationGlazingConstruction", vec![id()])? } else { mutation("bindFenestrationGlazingConstruction", vec![id(), entry("constructionId", uint(parse_reference(text)?))])? };
        return Ok(vec![step]);
    }
    if key == "daily" && matches!(field, "limits_min" | "limits_max") {
        return set_limits(&row, id(), field == "limits_min", text);
    }
    if let Some(hour) = field.strip_prefix("hourly_values:").filter(|_| key == "daily") {
        let hour = hour.parse::<usize>().map_err(|_| unknown(field))?;
        let mut values = value_of(&row, "hourly_values").and_then(DslValue::as_array).ok_or_else(|| unknown(field))?.to_vec();
        let value = values.get_mut(hour).ok_or_else(|| unknown(field))?;
        *value = DslValue::float(parse_number(text)?);
        return Ok(vec![mutation("replaceDailyScheduleHourlyValues", vec![id(), entry("newHourlyValues", DslValue::Array(values))])?]);
    }
    let (leaf, edited) = setter_of(key, field).ok_or_else(|| unknown(field))?;
    let mut inputs = Vec::new();
    let present = leaf.inputs.iter().any(|input| input.key.ends_with("Present"));
    for input in &leaf.inputs {
        let value = if input.key == edited.key {
            match (present && text.trim().is_empty(), input.ty) {
                (true, InputType::Integer) => uint(0u32),
                (true, _) => DslValue::float(0.0),
                _ => parse(input, text)?,
            }
        } else if input.key.ends_with("Present") {
            DslValue::Bool(!text.trim().is_empty())
        } else {
            let stem = input.key.strip_prefix("new").map(|rest| rest[..1].to_ascii_lowercase() + &rest[1..]).unwrap_or_else(|| input.key.clone());
            let current = row.iter().find(|(name, _)| camel(name) == stem).map(|(_, value)| value.clone()).filter(|value| *value != DslValue::Null);
            let fallback = family.create.get("variants").and_then(|variants| variants.get(text)).and_then(|variant| variant.get(&stem)).cloned();
            current.or(fallback).unwrap_or(if input.optional { DslValue::Null } else if input.ty == InputType::Number { DslValue::float(0.0) } else { uint(0u32) })
        };
        inputs.push((input.key.clone(), value));
    }
    Ok(vec![mutation(&leaf.tag, inputs)?])
}

/// 🏷️ Whether a copied entity holds the optional value the flag `key` announces; `None` for every other input and where the flag is given itself.
fn stated_presence(key: &str, values: &[(String, DslValue)]) -> Option<DslValue> {
    let stem = key.strip_suffix("Present")?;
    if values.iter().any(|(other, _)| other == key) {
        return None;
    }
    values.iter().find(|(other, _)| other.starts_with(stem)).map(|(_, value)| DslValue::Bool(*value != DslValue::Null))
}

/// 📏️ Sets one limit of a daily schedule. The document holds both or none: the other one starts at the extreme of the hourly
/// values that is still in order with the typed one, and an emptied limit takes both away.
fn set_limits(row: &[(String, DslValue)], id: (String, DslValue), lower: bool, text: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let stored = |name: &str| value_of(row, name).and_then(DslValue::as_f64);
    let (minimum, maximum) = if text.trim().is_empty() {
        (DslValue::Null, DslValue::Null)
    } else {
        let typed = parse_number(text)?;
        let hourly = value_of(row, "hourly_values").and_then(DslValue::as_array).unwrap_or_default().iter().filter_map(DslValue::as_f64);
        let (minimum, maximum) = if lower { (typed, stored("limits_max").unwrap_or_else(|| hourly.fold(typed, f64::max))) } else { (stored("limits_min").unwrap_or_else(|| hourly.fold(typed, f64::min)), typed) };
        if minimum > maximum {
            return Err(Refusal::new(format!("The lower limit {minimum} is above the upper limit {maximum}."), format!("Die untere Grenze {minimum} liegt über der oberen Grenze {maximum}.")));
        }
        (DslValue::float(minimum), DslValue::float(maximum))
    };
    Ok(vec![mutation("changeDailyScheduleLimits", vec![id, entry("newLimitsMin", minimum), entry("newLimitsMax", maximum)])?])
}

/// 🌡️ The target id of the model's ground temperatures.
pub const GROUND_TARGET: &str = "ground";
/// 🌬️ The target id of the model's one airflow network.
pub const NETWORK_TARGET: &str = "airflow";

fn set_ground(field: &str, text: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let value = DslValue::float(parse_number(text)?);
    let step = match field.split_once(':') {
        None if field == "deep" => mutation("changeGroundDeep", vec![entry("newTemperatureC", value)])?,
        Some((slot, month)) => {
            let month = entry("month", uint(month.parse::<u64>().map_err(|_| unknown(field))?));
            let tag = match slot {
                "building" => "changeGroundBuilding",
                "shallow" => "changeGroundShallow",
                _ => return Err(unknown(field)),
            };
            mutation(tag, vec![month, entry("newTemperatureC", value)])?
        }
        None => return Err(unknown(field)),
    };
    Ok(vec![step])
}

/// 🌬️ Attaches a network with one node per zone and an outdoor node, or detaches it.
fn set_network(view: &EnergyModelView<'_>, text: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let present = text == "true";
    let zones: Vec<u32> = if present { ids(view, "zones").collect() } else { Vec::new() };
    let nodes = zones.len() as u64;
    let list = |values: Vec<DslValue>| DslValue::Array(values);
    Ok(vec![mutation(
        "replaceAirflowNetwork",
        vec![
            entry("present", DslValue::Bool(present)),
            entry("zoneIds", list(zones.into_iter().map(uint).collect())),
            entry("nodeIds", list((1..=nodes).map(uint).collect())),
            entry("outdoorNodeId", uint(if present { nodes + 1 } else { 0 })),
            entry("linkIds", list(Vec::new())),
        ],
    )?])
}

fn set_output_variable(row: &[(String, DslValue)], index: usize, field: &str, text: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let current = |name: &str| value_of(row, name).cloned().unwrap_or(DslValue::Null);
    let next = |name: &str| if name == field { DslValue::String(text.to_string()) } else { current(name) };
    Ok(vec![
        mutation("removeOutputVariable", vec![entry("name", current("name")), entry("key", current("key")), entry("reportingFrequency", current("reporting_frequency"))])?,
        mutation("addOutputVariable", vec![entry("index", uint(index as u64)), entry("name", next("name")), entry("key", next("key")), entry("reportingFrequency", next("reporting_frequency"))])?,
    ])
}

fn set_member(view: &EnergyModelView<'_>, family: &str, row: &[(String, DslValue)], verb: &str, list: &str, text: &str) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let id = value_of(row, "id").cloned().ok_or_else(|| unknown(list))?;
    let length = value_of(row, list).and_then(DslValue::as_array).map_or(0, <[DslValue]>::len);
    if family == "annual" {
        let daily = || first_of(view, &["dailySchedule".to_string()], "").ok_or_else(|| Refusal::new("Create a daily schedule first.", "Zuerst einen Tageszeitplan anlegen."));
        return Ok(vec![match (list, verb) {
            ("rules", "add") => {
                let daily = if text.is_empty() { daily()? } else { parse_reference(text)? };
                mutation("insertAnnualScheduleRule", vec![entry("id", id), entry("index", uint(length as u64)), entry("startMonth", uint(1u32)), entry("startDay", uint(1u32)), entry("endMonth", uint(12u32)), entry("endDay", uint(31u32)), entry("dailyScheduleId", uint(daily))])?
            }
            ("rules", _) => mutation("removeAnnualScheduleRule", vec![entry("id", id), entry("index", uint(parse_reference(text)?))])?,
            (_, verb) => {
                let mut parts = text.trim().split('-').map(|part| part.parse::<u64>().ok());
                let (Some(Some(year)), Some(Some(month)), Some(Some(day))) = (parts.next(), parts.next(), parts.next()) else {
                    return Err(Refusal::new("A holiday is written as year-month-day.", "Ein Feiertag wird als Jahr-Monat-Tag geschrieben."));
                };
                let mut inputs = vec![entry("id", id), entry("year", uint(year)), entry("month", uint(month)), entry("day", uint(day))];
                if verb == "add" {
                    inputs.insert(1, entry("index", uint(length as u64)));
                }
                mutation(if verb == "add" { "addAnnualScheduleHoliday" } else { "removeAnnualScheduleHoliday" }, inputs)?
            }
        }]);
    }
    let leaf = membership_of(family, list, verb).ok_or_else(|| unknown(list))?;
    let by_position = leaf.inputs.iter().all(|input| matches!(input.key.as_str(), "id" | "index"));
    let mut inputs = vec![entry("id", id)];
    if by_position {
        inputs.push(entry("index", uint(text.parse::<u64>().map_err(|_| unknown(text))?)));
    } else {
        let member = member_input(leaf).ok_or_else(|| unknown(list))?;
        if leaf.input("index").is_some() {
            inputs.push(entry("index", uint(length as u64)));
        }
        inputs.push(entry(&member.key, uint(parse_reference(text)?)));
    }
    Ok(vec![mutation(&leaf.tag, inputs)?])
}
//#endregion 🔖️Operations

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
