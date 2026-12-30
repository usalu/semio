//! 🧩️ The values the document checks put in place of entries that are empty or have no field: each says its value and where it comes from. A favourable value or one without a source keeps the result open, a cautious or cited one is only shown (EN 1997-1 2.4.3).

use super::*;
use crate::catalogue::{StandIn, R};
use semio_s_artifact_norm_en1997_model::field_labels::named;

/// 📝️ What is not entered, the value used and its source.
fn value_note(label: (&str, &str), value: (&str, &str), basis: (&str, &str)) -> LocalizedCopy {
    loc(&format!("Not entered: {}. Calculated with {}; {}.", label.0, value.0, basis.0), &format!("Nicht eingegeben: {}. Gerechnet mit {}; {}.", label.1, value.1, basis.1))
}

fn open_because(reason: (&str, &str)) -> Option<LocalizedCopy> {
    Some(loc(&format!("The result is not verified, because {}.", reason.0), &format!("Das Ergebnis ist nicht nachgewiesen, weil {}.", reason.1)))
}

/// 🧩️ An empty field whose value is favourable or has no source; the row names the field to enter.
pub fn missing_entry(path: String, label: (&str, &str), value: (&str, &str), basis: (&str, &str)) -> StandIn {
    let subject = missing_inputs::row_words(&path);
    let open = open_because((&format!("this entry is missing: {}{subject}", label.0), &format!("diese Eingabe fehlt: {}{subject}", label.1)));
    StandIn { note: value_note(label, value, basis), open, entry: Some((path, loc(label.0, label.1))) }
}

/// 🧩️ An input the document has no field for, with a value that is favourable or has no source.
pub fn without_field(label: (&str, &str), value: (&str, &str), basis: (&str, &str)) -> StandIn {
    StandIn { note: value_note(label, value, basis), open: open_because(("the document has no field for this input", "das Dokument für diese Eingabe kein Feld hat")), entry: None }
}

/// 🧩️ A gap of the method itself, as a clause after "because" and "weil".
pub fn method_gap(reason: (&str, &str)) -> StandIn {
    StandIn { note: loc("", ""), open: open_because(reason), entry: None }
}

/// 🧩️ A cautious or cited value: shown, the verdict stays.
pub fn shown(label: (&str, &str), value: (&str, &str), basis: (&str, &str)) -> StandIn {
    StandIn { note: value_note(label, value, basis), open: None, entry: None }
}

/// 🧩️ `outcomes` with `values` on every row.
pub fn standing_on(outcomes: R, values: &[StandIn]) -> R {
    outcomes.map(|rows| rows.into_iter().map(|mut row| { row.stand_ins.extend_from_slice(values); row }).collect())
}

/// 🧩️ `values` on the rows `keys` only.
pub fn standing_on_rows(outcomes: &mut [crate::catalogue::Outcome], keys: &[&str], values: &[StandIn]) {
    outcomes.iter_mut().filter(|row| keys.contains(&row.key.as_str())).for_each(|row| row.stand_ins.extend_from_slice(values));
}

/// ⛰️ The slope of the ground behind a wall and the batter of its back while they are not entered; a slope raises the height the thrust acts on.
pub fn level_ground(wall: &semio_s_artifact_norm_en1997_model::RetainingWall) -> Vec<StandIn> {
    let row = || format!("retainingWalls[id={}]", wall.id);
    let favourable = ("favourable, own assumption without a source", "günstig, eigene Annahme ohne Quelle");
    let mut values = Vec::new();
    match wall.backfill_slope_deg {
        None => values.push(missing_entry(row(), ("slope of the ground behind the wall", "Neigung des Geländes hinter der Wand"), ("0°, level ground", "0°, waagerechtem Gelände"), favourable)),
        Some(slope) if slope > 0.0 => values.push(shown(("height of the ground above the heel", "Höhe des Geländes über der Sohlhinterkante"), ("the wall height plus the rise of the ground over the base width", "der Wandhöhe und dem Anstieg des Geländes über die Sohlbreite"), ("cautious, the thrust acts on the full height", "vorsichtig, der Erddruck wirkt auf die ganze Höhe"))),
        Some(_) => {}
    }
    if wall.back_batter_deg.is_none() {
        values.push(missing_entry(row(), ("batter of the wall back", "Neigung der Wandrückseite"), ("0°, a vertical back", "0°, einer senkrechten Rückseite"), favourable));
    }
    values
}

/// 🪨️ The ground under the base of a wall while its friction angle is not entered.
pub fn base_friction(wall: &semio_s_artifact_norm_en1997_model::RetainingWall) -> Vec<StandIn> {
    missing_when(wall.base_friction_deg.is_none(), || missing_entry(format!("retainingWalls[id={}]", wall.id), ("friction angle of the ground under the base", "Reibungswinkel des Bodens unter der Sohle"), ("the friction angle of the backfill", "dem Reibungswinkel der Hinterfüllung"), ("favourable on weaker ground, own assumption without a source", "günstig bei schwächerem Baugrund, eigene Annahme ohne Quelle")))
}

/// ⚖️ The position of the wall weight while it is not entered.
pub fn weight_arm(wall: &semio_s_artifact_norm_en1997_model::RetainingWall) -> Vec<StandIn> {
    missing_when(wall.weight_arm.is_none(), || missing_entry(format!("retainingWalls[id={}]", wall.id), ("distance of the wall weight from the toe", "Abstand der Wandlast von der Sohlvorderkante"), ("half the base width", "der halben Sohlbreite"), ("own assumption without a source", "eigene Annahme ohne Quelle")))
}

/// 🏋️ The load on the crest of a slope while it is not entered.
pub fn crest_load(slope: &semio_s_artifact_norm_en1997_model::Slope) -> Vec<StandIn> {
    missing_when(slope.crest_load.is_none(), || missing_entry(format!("slopes[id={}]", slope.id), ("load on the crest of the slope", "Auflast auf der Böschungskrone"), ("0", "0"), ("favourable, own assumption without a source", "günstig, eigene Annahme ohne Quelle")))
}

/// 🏛️ The loads along the length of a footing while the load case or one of its variable actions leaves one of them empty; the row names those that are empty.
pub fn lengthwise_loads(footing_id: &str, lc: &FoundationLoadCase) -> Vec<StandIn> {
    let empty: Vec<(&str, &str)> = [
        ("footings[].loadCases[].horizontalPermanentLengthwise", lc.horizontal_permanent_lengthwise.is_none()),
        ("footings[].loadCases[].momentPermanentLengthwise", lc.moment_permanent_lengthwise.is_none()),
        ("footings[].loadCases[].variableActions[].horizontalLengthwise", lc.variable_actions.iter().any(|action| action.horizontal_lengthwise.is_none())),
        ("footings[].loadCases[].variableActions[].momentLengthwise", lc.variable_actions.iter().any(|action| action.moment_lengthwise.is_none())),
    ]
    .into_iter()
    .filter(|(_, empty)| *empty)
    .map(|(path, _)| named(path))
    .collect();
    let (en, de): (Vec<&str>, Vec<&str>) = empty.iter().copied().unzip();
    let (en, de) = (format!("loads along the length of the footing: {}", en.join(", ")), format!("Lasten in Längsrichtung des Fundaments: {}", de.join(", ")));
    missing_when(!empty.is_empty(), || missing_entry(format!("footings[id={footing_id}].loadCases[id={}]", lc.id), (&en, &de), ("0 for every empty field", "0 für jedes leere Feld"), ("favourable, own assumption without a source", "günstig, eigene Annahme ohne Quelle")))
}

fn missing_when(missing: bool, value: impl FnOnce() -> StandIn) -> Vec<StandIn> {
    if missing { vec![value()] } else { Vec::new() }
}

/// 📝️ The words of `values` after a space, to append to the steps of a check whose limit is `kept` or not.
pub fn notes(values: &[StandIn], kept: bool) -> LocalizedCopy {
    let words = crate::catalogue::stand_in_words(values, kept);
    loc(&format!(" {}", words.en), &format!(" {}", words.de))
}
