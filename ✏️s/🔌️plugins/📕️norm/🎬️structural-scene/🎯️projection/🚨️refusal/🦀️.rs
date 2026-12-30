//! 🚨️ Refusal: what the user reads when the validator refuses the live scene of a norm. The plain pass is drawn instead, with a note that names every faulty object and the reason in both languages; a label the viewport cannot place is left out, so the camera still finds the scene and the note.

use crate::tessellation::geometry_bounds;
use crate::{Aabb, Annotation, EntityRef, LocalizedCopy, StructuralScene, Tone, Validate, Vec3, Violation};
use std::collections::{BTreeMap, BTreeSet};

/// 🆔️ The id of the note among the annotations of the scene; it stands first and is drawn at every label density.
pub const REFUSAL_NOTE_ID: &str = "note:refused";
/// 📏️ The most faulty objects the note names, a bound of this program; the note counts the rest.
pub const MOST_NAMED: usize = 3;

/// 🏷️ `(collection, English name, German name)` of the entities of a norm; an entity of an unlisted collection is an object.
pub type KindName<'a> = (&'a str, &'a str, &'a str);

type Words = (String, String);
type Faults = BTreeMap<Option<usize>, BTreeSet<Words>>;

fn words(en: &str, de: &str) -> Words {
    (en.to_owned(), de.to_owned())
}

fn broken(rule: &str) -> Words {
    (format!("our drawing rule `{rule}` is not met"), format!("unsere Zeichenregel `{rule}` ist nicht erfüllt"))
}

fn reason(rule: &str) -> Words {
    match rule {
        "finite" | "finite-non-empty" => words("a size or position is not a finite number", "eine Größe oder Lage ist keine endliche Zahl"),
        "non-empty" | "unique-non-empty" => words("an id or a text is empty", "eine ID oder ein Text ist leer"),
        "layer-exists" => words("its layer is missing", "seine Ebene fehlt"),
        _ => broken(rule),
    }
}

fn label_reason(rule: &str) -> Words {
    match rule {
        "finite" => words("a label, for example of a connection, has no finite position and is not drawn", "eine Beschriftung, zum Beispiel eines Anschlusses, hat keine endliche Lage und ist nicht gezeichnet"),
        "non-empty" => words("a label without id or text is not drawn", "eine Beschriftung ohne ID oder Text ist nicht gezeichnet"),
        _ => reason(rule),
    }
}

fn row(path: &str, list: &str) -> Option<usize> {
    path.strip_prefix("$.")?.strip_prefix(list)?.strip_prefix('[')?.split_once(']')?.0.parse().ok()
}

fn repeated<'a>(ids: impl Iterator<Item = &'a str>) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    ids.filter(|id| !seen.insert(*id)).collect()
}

fn faults(scene: &StructuralScene, violations: &[Violation]) -> Faults {
    let mut out = Faults::new();
    let places: BTreeMap<&str, usize> = scene.entities.iter().enumerate().map(|(index, e)| (e.entity.path.as_str(), index)).collect();
    let mut owners = BTreeMap::<&str, BTreeSet<Option<usize>>>::new();
    for owned in &scene.owners {
        owners.entry(&owned.id).or_default().insert(places.get(owned.owner.path.as_str()).copied());
    }
    let twins = repeated(scene.entities.iter().map(|e| e.entity.id.as_str()));
    for violation in violations {
        let rule = violation.rule.as_str();
        if let Some(index) = row(&violation.path, "entities") {
            out.entry(Some(index)).or_default().insert(reason(rule));
        } else if let Some(index) = row(&violation.path, "annotations") {
            let held = scene.annotations.get(index).and_then(|a| owners.get(a.id()));
            for place in held.cloned().unwrap_or_else(|| BTreeSet::from([None])) {
                out.entry(place).or_default().insert(label_reason(rule));
            }
        } else if let Some(index) = row(&violation.path, "owners") {
            out.entry(scene.owners.get(index).and_then(|o| places.get(o.owner.path.as_str()).copied())).or_default().insert(reason(rule));
        } else if rule == "unique-entity-ids" {
            for (index, _) in scene.entities.iter().enumerate().filter(|(_, e)| twins.contains(e.entity.id.as_str())) {
                out.entry(Some(index)).or_default().insert(words("another object has the same id", "ein anderes Objekt hat dieselbe ID"));
            }
        } else if matches!(rule, "unique-annotation-ids" | "unique-owner-subjects") {
            for id in repeated(scene.annotations.iter().map(Annotation::id)) {
                for place in owners.get(id).cloned().unwrap_or_else(|| BTreeSet::from([None])) {
                    if !place.is_some_and(|index| twins.contains(scene.entities[index].entity.id.as_str())) {
                        out.entry(place).or_default().insert(words("two labels, for example two connections, have the same id", "zwei Beschriftungen, zum Beispiel zwei Anschlüsse, haben dieselbe ID"));
                    }
                }
            }
        } else if !violation.path.starts_with("$.bounds") {
            out.entry(None).or_default().insert(broken(rule));
        }
    }
    out
}

fn object(entity: &EntityRef, kinds: &[KindName]) -> Words {
    let (en, de) = kinds.iter().find(|kind| entity.path.starts_with(kind.0)).map_or(("Object", "Objekt"), |kind| (kind.1, kind.2));
    let place = entity.path.strip_suffix(']').and_then(|path| path.rsplit_once('[')).and_then(|(_, at)| at.parse::<usize>().ok()).map(|at| at + 1);
    let id = Some(entity.id.trim()).filter(|id| !id.is_empty()).map_or_else(String::new, |id| format!(" {id}"));
    let (at_en, at_de) = place.map_or_else(Default::default, |at| words(&format!(" (no. {at} in the list)"), &format!(" (Nr. {at} der Liste)")));
    (format!("{en}{id}{at_en}"), format!("{de}{id}{at_de}"))
}

fn text(scene: &StructuralScene, faults: &Faults, kinds: &[KindName]) -> LocalizedCopy {
    let (mut en, mut de) = (Vec::new(), Vec::new());
    let ordered = faults.iter().filter(|(place, _)| place.is_some()).chain(faults.iter().filter(|(place, _)| place.is_none()));
    for (place, reasons) in ordered.take(MOST_NAMED) {
        let name = place.map_or_else(|| words("the scene as a whole", "die Darstellung als Ganzes"), |index| object(&scene.entities[index].entity, kinds));
        let joined = |pick: fn(&Words) -> &str| reasons.iter().map(pick).collect::<Vec<_>>().join(", ");
        en.push(format!("{}: {}", name.0, joined(|w| &w.0)));
        de.push(format!("{}: {}", name.1, joined(|w| &w.1)));
    }
    match faults.len().saturating_sub(MOST_NAMED) {
        0 => {}
        1 => {
            en.push("and 1 more object".into());
            de.push("und 1 weiteres Objekt".into());
        }
        more => {
            en.push(format!("and {more} more objects"));
            de.push(format!("und {more} weitere Objekte"));
        }
    }
    LocalizedCopy::new(format!("Drawing fault, the scene may be wrong or incomplete. {}.", en.join("; ")), format!("Zeichenfehler, die Darstellung kann falsch oder unvollständig sein. {}.", de.join("; ")))
}

fn finite_bounds(scene: &StructuralScene) -> Aabb {
    let corners: Vec<Vec3> = scene.entities.iter().filter_map(|e| geometry_bounds(&e.geometry)).flat_map(|b| [b.min, b.max]).filter(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite()).collect();
    Aabb::of_points(&corners).unwrap_or_else(|| Aabb::new(Vec3::ZERO, Vec3::ZERO))
}

/// 🚨️ `scene`, the plain pass, with the note that says why the live scene was refused with `refused`. The objects are read from the rules `scene` itself breaks, since the rows of `refused` count the parts of the live scene; a refusal the plain pass does not share is told for the scene as a whole.
pub fn noted(mut scene: StructuralScene, refused: &[Violation], kinds: &[KindName]) -> StructuralScene {
    let mut found = faults(&scene, &scene.validate().err().unwrap_or_default());
    if found.is_empty() {
        found.insert(None, refused.iter().map(|violation| broken(&violation.rule)).collect());
    }
    let text = text(&scene, &found, kinds);
    scene.annotations.retain(|annotation| annotation.validate().is_ok());
    let kept: BTreeSet<&str> = scene.annotations.iter().map(Annotation::id).collect();
    scene.owners.retain(|owned| kept.contains(owned.id.as_str()));
    if scene.bounds.validate().is_err() {
        scene.bounds = finite_bounds(&scene);
    }
    let anchor = found.keys().flatten().find_map(|index| geometry_bounds(&scene.entities[*index].geometry)).filter(|b| b.validate().is_ok()).map_or_else(|| scene.bounds.max.clone(), |b| b.max);
    scene.description.en.push_str(&format!(" {}", text.en));
    scene.description.de.push_str(&format!(" {}", text.de));
    scene.annotations.insert(0, Annotation::Label { id: REFUSAL_NOTE_ID.into(), anchor, text, tone: Tone::Error });
    scene
}

#[cfg(test)]
#[path = "../🧪️tests/🚨️refusal/🦀️.rs"]
mod tests;
