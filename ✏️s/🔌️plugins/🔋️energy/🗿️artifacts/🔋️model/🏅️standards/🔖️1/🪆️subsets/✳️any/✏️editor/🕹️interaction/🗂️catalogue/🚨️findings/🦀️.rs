//! 🚨️ Run findings with selectable entities: what a simulation run ignores or approximates, each entity text of
//! the engine resolved to interaction targets, laid out as flat rows whose selections fit one action argument.

use super::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[path = "🗃️cache/🦀️.rs"]
pub mod cache;

/// 📝️ One finding as the engine states it: its code, its treatment and the entity texts it concerns.
pub struct Note<'a> {
    pub code: &'a str,
    pub ignored: bool,
    pub entities: &'a [String],
}

/// 🎯️ One interaction target of the energy model domain.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub granularity: String,
    pub id: String,
}

/// 🧩️ One entity text of a finding and the targets it names (empty: not in the model).
#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
    pub label: String,
    pub picks: Vec<Pick>,
}

/// 🚦️ What the run does with the content of a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Treatment {
    Ignored,
    Approximated,
}

/// 🚨️ One finding in the language it was built for.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub text: String,
    pub treatment: Treatment,
    pub entities: Vec<Entity>,
}

/// 👆️ The `targets` argument of one `interactionSelect` and whether it adds to the selection.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub targets: String,
    pub additive: bool,
}

/// 📋️ One row of the findings list.
#[derive(Clone, Debug, PartialEq)]
pub struct FindingRow {
    pub label: String,
    pub description: String,
    pub selection: Option<Selection>,
}

fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    if locale == Locale::De {
        de
    } else {
        en
    }
}

/// 🔢️ The ids of `#3`, `#3 + #4` and `Office #12` (the last names the entity, not its zone).
fn numbered(text: &str) -> Vec<u32> {
    let id = |part: &str| part.strip_prefix('#').and_then(|digits| digits.parse::<u32>().ok());
    if text.starts_with('#') {
        text.split(" + ").map(id).collect::<Option<Vec<_>>>().unwrap_or_default()
    } else {
        text.rsplit_once(" #").and_then(|(_, digits)| digits.parse().ok()).into_iter().collect()
    }
}

struct Resolver<'v, 'a> {
    view: &'v EnergyModelView<'a>,
    names: HashMap<&'static str, HashMap<String, Vec<Pick>>>,
}

impl<'v, 'a> Resolver<'v, 'a> {
    fn new(view: &'v EnergyModelView<'a>) -> Self {
        Self { view, names: HashMap::new() }
    }

    fn named(&mut self, family: &'static Family, text: &str) -> &[Pick] {
        let view = self.view;
        let names = self.names.entry(family.family.as_str()).or_insert_with(|| {
            let mut names: HashMap<String, Vec<Pick>> = HashMap::new();
            for index in 0..count(view, &family.family) {
                let Some(row) = row(view, &family.family, index) else { continue };
                let Some(name) = value_of(&row, "name").and_then(DslValue::as_str) else { continue };
                let pick = Pick { granularity: family.granularity.clone(), id: target_id(family, &row, index) };
                if let Some(key) = value_of(&row, "key").and_then(DslValue::as_str) {
                    names.entry(format!("{name} [{key}]")).or_default().push(pick.clone());
                }
                names.entry(name.to_string()).or_default().push(pick);
            }
            names
        });
        names.get(text).map_or(&[], Vec::as_slice)
    }

    /// 🔎️ The hinted collection's names first, then zone names, then every other name, then `#` ids.
    fn picks(&mut self, collection: Option<&str>, text: &str) -> Vec<Pick> {
        for key in collection.into_iter().chain(["zones"]) {
            if let Some(family) = family(key) {
                let found = self.named(family, text);
                if !found.is_empty() {
                    return found.to_vec();
                }
            }
        }
        let anywhere: Vec<Pick> = families().iter().flat_map(|family| self.named(family, text).to_vec()).collect();
        if !anywhere.is_empty() {
            return anywhere;
        }
        numbered(text)
            .into_iter()
            .filter_map(|id| {
                let id = id.to_string();
                resolve(self.view, &id).map(|(family, _)| Pick { granularity: family.granularity.clone(), id })
            })
            .collect()
    }
}

/// 🎯️ The target ids one entity text of a finding names.
pub fn finding_targets(view: &EnergyModelView<'_>, text: &str) -> Vec<String> {
    Resolver::new(view).picks(None, text).into_iter().map(|pick| pick.id).collect()
}

/// 🧾️ The findings of a run or of a model: `hints` names the collection a code concerns, requested output
/// variables the run does not publish form one finding, and synthetic weather one without entities.
pub fn findings(view: &EnergyModelView<'_>, notes: &[Note<'_>], hints: &BTreeMap<String, String>, ignored_outputs: &[String], synthetic_weather: bool, locale: Locale) -> Vec<Finding> {
    let mut resolver = Resolver::new(view);
    let language = say(locale, "en", "de");
    let mut out = Vec::new();
    if synthetic_weather {
        out.push(Finding { text: say(locale, "No weather file: the run used synthetic weather.", "Keine Wetterdatei: Der Lauf verwendete synthetisches Wetter.").into(), treatment: Treatment::Approximated, entities: Vec::new() });
    }
    let mut entities = |collection: Option<&str>, texts: &[String]| texts.iter().map(|text| Entity { label: text.clone(), picks: resolver.picks(collection, text) }).collect::<Vec<_>>();
    for note in notes {
        out.push(Finding {
            text: coverage::coverage_text(note.code, language).map_or_else(|| note.code.to_string(), str::to_string),
            treatment: if note.ignored { Treatment::Ignored } else { Treatment::Approximated },
            entities: entities(hints.get(note.code).map(String::as_str), note.entities),
        });
    }
    if !ignored_outputs.is_empty() {
        out.push(Finding {
            text: say(locale, "Requested output variable is not published.", "Angeforderte Ausgabevariable wird nicht veröffentlicht.").into(),
            treatment: Treatment::Ignored,
            entities: entities(Some("output_variables"), ignored_outputs),
        });
    }
    out
}

/// ⚙️ The engine's own findings for the stored model, the source of collection hints and of the list before a run.
pub fn engine_findings(snapshot: &EnergyModelSnapshot) -> Vec<coverage::CoverageFinding> {
    crate::model::Model::from_value(snapshot.model.to_value()).map(|model| coverage::coverage_findings(&model)).unwrap_or_default()
}

/// 🧭️ The collection each finding code concerns.
pub fn hints(found: &[coverage::CoverageFinding]) -> BTreeMap<String, String> {
    found.iter().map(|finding| (finding.code.clone(), finding.collection.clone())).collect()
}

/// 🔮️ What a run of the stored model would not take at face value.
pub fn model_findings(snapshot: &EnergyModelSnapshot, found: &[coverage::CoverageFinding], locale: Locale) -> Vec<Finding> {
    let notes: Vec<Note<'_>> = found.iter().map(|finding| Note { code: &finding.code, ignored: finding.level == CoverageLevel::Ignored, entities: &finding.entities }).collect();
    findings(&snapshot.model.read(), &notes, &hints(found), &[], false, locale)
}

/// 🧱️ Consecutive picks whose JSON array stays within `max_bytes`, with the count of each batch.
fn batches(picks: &[&Pick], max_bytes: usize) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for pick in picks {
        let item = semio_framework_pack_json::to_json_string(&DslValue::object([("granularity".to_string(), DslValue::String(pick.granularity.clone())), ("id".to_string(), DslValue::String(pick.id.clone()))]));
        match out.last_mut() {
            Some((json, count)) if json.len() + item.len() + 2 <= max_bytes => {
                json.push(',');
                json.push_str(&item);
                *count += 1;
            }
            _ => out.push((format!("[{item}"), 1)),
        }
    }
    out.iter_mut().for_each(|(json, _)| json.push(']'));
    out
}

/// 🪧️ One row and, when one argument of `max_bytes` cannot hold all its picks, the rows that add the rest.
fn push(out: &mut Vec<FindingRow>, label: String, description: String, picks: &[&Pick], max_bytes: usize, locale: Locale) {
    let split = batches(picks, max_bytes);
    let mut shown = split.first().map_or(0, |(_, count)| *count);
    let description = if split.len() > 1 { format!("{description} · {} 1–{shown} {} {}", say(locale, "selects", "wählt"), say(locale, "of", "von"), picks.len()) } else { description };
    let mut split = split.into_iter();
    out.push(FindingRow { label, description, selection: split.next().map(|(targets, _)| Selection { targets, additive: false }) });
    for (targets, count) in split {
        let label = format!("{} {}–{} {} {} {}", say(locale, "Add objects", "Objekte"), shown + 1, shown + count, say(locale, "of", "von"), picks.len(), say(locale, "to the selection", "zur Auswahl hinzufügen"));
        out.push(FindingRow { label, description: String::new(), selection: Some(Selection { targets, additive: true }) });
        shown += count;
    }
}

/// 📋️ The findings as flat rows: each finding selects its entities, followed by one row per entity. Nothing is cut.
pub fn rows(found: &[Finding], max_bytes: usize, locale: Locale) -> Vec<FindingRow> {
    if found.is_empty() {
        return vec![FindingRow { label: say(locale, "No findings", "Keine Befunde").into(), description: String::new(), selection: None }];
    }
    let mut out = Vec::new();
    for finding in found {
        let mut seen = BTreeSet::new();
        let picks: Vec<&Pick> = finding.entities.iter().flat_map(|entity| &entity.picks).filter(|pick| seen.insert(pick.id.as_str())).collect();
        let treatment = match finding.treatment {
            Treatment::Ignored => say(locale, "Ignored", "Ignoriert"),
            Treatment::Approximated => say(locale, "Approximated", "Angenähert"),
        };
        let description = match finding.entities.len() {
            0 => treatment.to_string(),
            1 => format!("{treatment} · 1 {}", say(locale, "object", "Objekt")),
            count => format!("{treatment} · {count} {}", say(locale, "objects", "Objekte")),
        };
        push(&mut out, finding.text.clone(), description, &picks, max_bytes, locale);
        for entity in &finding.entities {
            let description = if entity.picks.is_empty() { say(locale, "Not found in the model", "Im Modell nicht gefunden") } else { "" };
            push(&mut out, format!("↳ {}", entity.label), description.to_string(), &entity.picks.iter().collect::<Vec<_>>(), max_bytes, locale);
        }
    }
    out
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
