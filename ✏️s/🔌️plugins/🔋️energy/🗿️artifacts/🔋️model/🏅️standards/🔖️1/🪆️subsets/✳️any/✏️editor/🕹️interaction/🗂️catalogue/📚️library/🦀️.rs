//! 📚️ Sourced constructions, materials, schedules, loads and ideal-loads HVAC that can be inserted into a model.
//! Every item of `🔣️.json` records where its values come from; inserting reuses identical entries already there.

use super::*;

/// 🧱️ One entity an item creates, with `@key` values naming earlier objects of the same item and `@zone` the zone.
#[derive(Debug, FromValueDerive)]
pub struct Object {
    pub key: String,
    pub family: String,
    #[value(default)]
    pub name: Option<Text>,
    pub values: DslValue,
}

/// 📦️ One insertable library entry.
#[derive(Debug, FromValueDerive)]
pub struct Item {
    pub item: String,
    pub category: String,
    pub label: Text,
    pub source: String,
    #[value(default)]
    pub note: Option<Text>,
    pub zone: bool,
    pub objects: Vec<Object>,
}

#[derive(Debug, FromValueDerive)]
struct Library {
    items: Vec<Item>,
}

pub fn items() -> &'static [Item] {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    &LIBRARY.get_or_init(|| semio_framework_pack_json::from_json_str(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the energy library is valid")).items
}

pub fn item(key: &str) -> Option<&'static Item> {
    items().iter().find(|item| item.item == key)
}

/// ⏱️ Hourly values from `[until hour, value]` pairs.
fn hours(pairs: &DslValue) -> Vec<DslValue> {
    let mut from = 0;
    let mut values = Vec::with_capacity(24);
    for pair in pairs.as_array().unwrap_or(&[]) {
        let Some([until, value]) = pair.as_array() else { continue };
        let until = until.as_u64().unwrap_or(0) as usize;
        values.extend((from..until).map(|_| value.clone()));
        from = until;
    }
    values
}

fn expanded(values: &DslValue, made: &[(String, u32)]) -> Vec<(String, DslValue)> {
    let resolve = |value: &DslValue| match value.as_str().and_then(|text| text.strip_prefix('@')) {
        Some(key) => made.iter().find(|(other, _)| other == key).map_or_else(|| value.clone(), |(_, id)| uint(*id)),
        None => value.clone(),
    };
    let mut inputs: Vec<(String, DslValue)> = Vec::new();
    for (key, value) in values.as_object().unwrap_or(&[]) {
        match (key.as_str(), value) {
            ("day", pairs) => inputs.extend([entry("hourlyValues", DslValue::Array(hours(pairs))), entry("interpolation", DslValue::String("Discrete".into())), entry("limitsMin", DslValue::Null), entry("limitsMax", DslValue::Null)]),
            (_, DslValue::Array(list)) => inputs.push((key.clone(), DslValue::Array(list.iter().map(resolve).collect()))),
            (_, value) => inputs.push((key.clone(), resolve(value))),
        }
    }
    inputs
}

fn same(left: &DslValue, right: &DslValue) -> bool {
    match (left, right) {
        (DslValue::Array(left), DslValue::Array(right)) => left.len() == right.len() && left.iter().zip(right).all(|(left, right)| same(left, right)),
        (DslValue::Number(left), DslValue::Number(right)) => left.as_f64() == right.as_f64(),
        (left, right) => left == right,
    }
}

/// ♻️ The id of a catalogue row that already holds exactly these values under this name.
fn existing(view: &EnergyModelView<'_>, family: &str, name: Option<&Text>, inputs: &[(String, DslValue)]) -> Option<u32> {
    let space = &super::family(family)?.id_space;
    if !(matches!(family, "materials" | "glazing_materials" | "gas_materials" | "constructions") || space == "schedule") {
        return None;
    }
    (0..count(view, family)).find_map(|index| {
        let row = row(view, family, index)?;
        let named = name.is_none_or(|name| value_of(&row, "name").and_then(DslValue::as_str).is_some_and(|text| text == name.en || text == name.de));
        let equal = inputs.iter().all(|(key, value)| *value == DslValue::Null || row.iter().find(|(field, _)| camel(field) == *key).is_some_and(|(_, stored)| same(stored, value)));
        (named && equal).then(|| number_of(&row, "id")).flatten()
    })
}

/// 📥️ The mutations inserting a library item. `parent` names the zone an item with loads or HVAC goes into.
pub fn insert(view: &EnergyModelView<'_>, key: &str, parent: &str, locale: Locale) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let item = item(key).ok_or_else(|| unknown(key))?;
    let mut draft = Draft::new(view);
    let mut made: Vec<(String, u32)> = Vec::new();
    if item.zone {
        let zone = parent.parse::<u32>().ok().filter(|id| ids(view, "zones").any(|other| other == *id));
        let zone = zone.ok_or_else(|| Refusal::new("Select the zone to insert into.", "Die Zone auswählen, in die eingefügt werden soll."))?;
        made.push(("zone".into(), zone));
    }
    for object in &item.objects {
        let inputs = expanded(&object.values, &made);
        let reused = existing(view, &object.family, object.name.as_ref(), &inputs);
        let id = match reused {
            Some(id) => id,
            None => {
                let mut inputs = inputs;
                if let Some(name) = &object.name {
                    inputs.push(entry("name", DslValue::String(name.get(locale).to_string())));
                }
                draft.add(&object.family, "", "", &inputs)?
            }
        };
        made.push((object.key.clone(), id));
    }
    if draft.steps.is_empty() {
        return Err(Refusal::new("Everything of this entry is already in the model.", "Alles aus diesem Eintrag ist bereits im Modell."));
    }
    Ok(draft.steps)
}
