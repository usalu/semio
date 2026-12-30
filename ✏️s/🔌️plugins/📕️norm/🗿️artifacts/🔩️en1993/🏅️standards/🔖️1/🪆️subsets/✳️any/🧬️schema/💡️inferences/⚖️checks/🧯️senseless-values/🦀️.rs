//! 🧯️ The last pass over the checks of a row, once the bounds of its entries are known: a check that rests on an entry outside its bound does not count as met, and a check without a usable number shows none.

use super::input_bounds::violations_of;
use super::loc;
use semio_s_artifact_norm_en1993_model::{En1993Snapshot, MemberForceBasis};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};
use std::collections::HashMap;

type Field = (String, &'static str, &'static str);

/// 🧾️ Checks about the entries themselves; they name the value they refuse.
const ENTRY_CHECKS: [&str; 4] = ["en1993.input.", "en1993.integrity.", "en1993.unchecked.", "en1993.empty"];

fn usable(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// 📍️ Where a text prints `word` as a number; the index of a factor such as `γ_G,inf` is a name.
fn printed(text: &str, word: &str) -> Option<usize> {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).map(|(at, _)| at).find(|at| !text[..*at].ends_with(|c| part(c) || c == ',') && !text[at + word.len()..].starts_with(part))
}

/// 🔢️ Whether a text prints a number that is none.
pub fn prints_no_number(text: &str) -> bool {
    ["NaN", "inf"].iter().any(|word| printed(text, word).is_some())
}

/// 🔤️ The text with words in the place of numbers that are none.
fn in_words(text: &str, undefined: &str, unlimited: &str) -> String {
    let mut out = text.to_owned();
    for (word, name) in [("NaN", undefined), ("inf", unlimited)] {
        while let Some(at) = printed(&out, word) {
            out.replace_range(at..at + word.len(), name);
        }
    }
    out
}

fn finite(quantity: &Quantity) -> bool {
    quantity.value.is_finite()
}

fn legible(text: &LocalizedCopy) -> bool {
    !prints_no_number(&text.en) && !prints_no_number(&text.de)
}

fn sound(remedy: &Remedy) -> bool {
    finite(&remedy.current) && finite(&remedy.required) && legible(&remedy.action)
}

/// 🧯️ Whether a check carries a number no reader can use: not finite, a negative utilisation or an offer that rests on such a number.
pub fn senseless(check: &CheckResult) -> bool {
    !usable(check.utilization) || !finite(&check.computed) || !finite(&check.limit) || !check.stations.iter().all(|station| usable(station.utilization)) || !check.remedies.iter().all(sound)
}

/// 🪪️ Collection and row id of a field path such as `sections[id=s1].tf`.
fn owner(path: &str) -> Option<(&str, &str)> {
    let (collection, rest) = path.split_once("[id=")?;
    Some((collection, rest.split_once(']')?.0))
}

/// 🔗️ The member a row of `collection` belongs to, for the collections whose units declare the members they read.
fn member_of<'d>(d: &'d En1993Snapshot, collection: &str, id: &str) -> Option<&'d str> {
    let joint = |id: &str| d.joints.iter().find(|j| j.id == id).map(|j| j.member_id.as_str());
    match collection {
        "members" => d.members.iter().find(|r| r.id == id).map(|r| r.id.as_str()),
        "joints" => joint(id),
        "jointPlates" => d.joint_plates.iter().find(|r| r.id == id).and_then(|r| joint(&r.joint_id)),
        "foundationBlocks" => d.foundation_blocks.iter().find(|r| r.id == id).and_then(|r| joint(&r.joint_id)),
        "fireExposures" => d.fire_exposures.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "bridgeFatigue" => d.bridge_fatigue.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "towerLegs" => d.tower_legs.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "restraints" => d.restraints.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "storeys" => d.storeys.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "craneRunways" => d.crane_runways.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "frameBars" => d.frame_bars.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "bucklingLengths" => d.buckling_lengths.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
        "fatigueStresses" => d.fatigue_stresses.iter().find(|r| r.id == id).and_then(|r| d.fatigue_details.iter().find(|x| x.id == r.detail_id)).map(|x| x.member_id.as_str()),
        _ => None,
    }
}

/// 🔗️ The rows whose entries a check about the row `(collection, id)` of the entity `entity` rests on: the row itself, its member with section, material and frame loads, its joint with the bolt rows and every other row it names.
fn rows_read(d: &En1993Snapshot, collection: &str, id: &str, entity: &str) -> Vec<(String, String)> {
    let mut rows = vec![(collection.to_owned(), id.to_owned())];
    let shared = matches!(collection, "sections" | "materials");
    let member = if shared && entity != id { member_of(d, "members", entity) } else { member_of(d, collection, id) };
    if let Some(m) = member.and_then(|id| d.members.iter().find(|m| m.id == id)) {
        rows.extend([("members", &m.id), ("sections", &m.section_id), ("materials", &m.material_id)].map(|(c, i)| (c.to_owned(), i.clone())));
    }
    let framed = member.is_some_and(|id| d.frame_member_bases.iter().any(|b| b.member_id == id && b.basis == MemberForceBasis::FrameDerived));
    if framed || matches!(collection, "frameBars" | "storeys") {
        rows.extend(d.frame_actions.iter().map(|a| ("frameActions".to_owned(), a.id.clone())));
    }
    let mut with = |collection: &str, id: &str| rows.push((collection.to_owned(), id.to_owned()));
    let mut joint = None;
    match collection {
        "joints" => joint = Some(id.to_owned()),
        "jointRows" => joint = d.joint_rows.iter().find(|r| r.id == id).map(|r| r.joint_id.clone()),
        "jointPlates" => joint = d.joint_plates.iter().find(|r| r.id == id).map(|r| r.joint_id.clone()),
        "foundationBlocks" => joint = d.foundation_blocks.iter().find(|r| r.id == id).map(|r| r.joint_id.clone()),
        "piles" => d.piles.iter().filter(|r| r.id == id).for_each(|r| {
            with("sections", &r.section_id);
            with("materials", &r.material_id);
        }),
        "fastenedJoints" => d.fastened_joints.iter().filter(|r| r.id == id).for_each(|r| with("coldFormedMembers", &r.member_id)),
        "formingGains" => d.forming_gains.iter().filter(|r| r.id == id).for_each(|r| with("coldFormedMembers", &r.member_id)),
        "materialDuctility" => d.material_ductility.iter().filter(|r| r.id == id).for_each(|r| with("materials", &r.material_id)),
        "parametricSections" => d.parametric_sections.iter().filter(|r| r.id == id).for_each(|r| with("sections", &r.section_id)),
        _ => {}
    }
    if let Some(joint) = joint {
        with("joints", &joint);
        if matches!(collection, "joints" | "jointRows") {
            d.joint_rows.iter().filter(|r| r.joint_id == joint).for_each(|r| with("jointRows", &r.id));
        }
    }
    rows
}

fn violated(d: &En1993Snapshot, check: &CheckResult) -> Vec<Field> {
    let Some((collection, id)) = owner(&check.subject.path) else { return Vec::new() };
    let rows = rows_read(d, collection, id, &check.subject.entity_id);
    let mut fields: Vec<Field> = Vec::new();
    for field in violations_of(d, &|c, i| rows.iter().any(|(rc, ri)| rc == c && ri == i)).into_iter().flat_map(|found| found.fields) {
        if fields.iter().all(|(path, ..)| *path != field.0) {
            fields.push(field);
        }
    }
    fields
}

/// 🧹️ Takes the unusable numbers and sentences off a check; a failure keeps its verdict, its readable reason and its sound remedies.
fn strip(check: &mut CheckResult) {
    let failed = check.status == CheckStatus::Fail;
    if !finite(&check.computed) || !finite(&check.limit) || !usable(check.utilization) {
        let none = Quantity::new(QuantityKind::Dimensionless, 0.0);
        (check.computed, check.limit) = (none.clone(), none);
    }
    if !usable(check.utilization) {
        check.utilization = if failed { 1.0 } else { 0.0 };
    }
    if !check.stations.iter().all(|station| usable(station.utilization)) {
        check.stations.clear();
        check.station_field.clear();
    }
    check.remedies.retain(sound);
}

/// 🧯️ Puts words in the place of numbers that are none and opens every check of `report` from index `from` on that rests on an entry outside its bound or has no usable number; a failure stays a failure.
pub fn apply(report: &mut CheckReport, from: usize, document: &En1993Snapshot) {
    let mut known: HashMap<(String, String), Vec<Field>> = HashMap::new();
    for check in report.checks.iter_mut().skip(from).filter(|check| check.status != CheckStatus::NotApplicable && !ENTRY_CHECKS.iter().any(|family| check.id.starts_with(family))) {
        let key = (check.subject.path.split(']').next().unwrap_or_default().to_owned(), check.subject.entity_id.clone());
        let fields = known.entry(key).or_insert_with(|| violated(document, check)).as_slice();
        let undefined = [&check.explanation.en, &check.explanation.de].iter().any(|text| printed(text, "NaN").is_some());
        let senseless = senseless(check) || undefined;
        if !legible(&check.explanation) {
            check.explanation = loc(&in_words(&check.explanation.en, "not defined", "unlimited"), &in_words(&check.explanation.de, "nicht bestimmbar", "unbegrenzt"));
        }
        if !senseless && (fields.is_empty() || check.status == CheckStatus::Fail) {
            continue;
        }
        if senseless {
            strip(check);
        }
        let failed = check.status == CheckStatus::Fail;
        if !failed {
            check.status = CheckStatus::UnverifiedBasis;
        }
        if fields.is_empty() {
            if failed && !check.remedies.is_empty() {
                continue;
            }
            let row = check.subject.path.split_once(']').map_or_else(|| check.subject.path.clone(), |(row, _)| format!("{row}].id"));
            check.remedies.push(Remedy::advisory(SubjectRef::new(&check.subject.entity_id, row, loc("Row", "Zeile")), loc("Check the entries of this row: together they give no usable result.", "Eingaben dieser Zeile prüfen: Zusammen ergeben sie kein verwertbares Ergebnis.")));
            continue;
        }
        let list = |german: bool| fields.iter().map(|(path, en, de)| format!("{} ({})", if german { de } else { en }, owner(path).map_or("", |(_, row)| row))).collect::<Vec<_>>().join(", ");
        check.explanation = loc(&format!("{} Not a result to rely on, because an entry is not possible: {}.", check.explanation.en, list(false)), &format!("{} Kein belastbares Ergebnis, weil eine Eingabe nicht möglich ist: {}.", check.explanation.de, list(true)));
        let wanted = if failed { std::mem::take(&mut check.remedies) } else { Vec::new() };
        check.remedies = fields.iter().map(|(path, en, de)| Remedy::advisory(SubjectRef::new(&check.subject.entity_id, path.clone(), loc(en, de)), loc(&format!("Correct the input: {en}."), &format!("Eingabe korrigieren: {de}.")))).chain(wanted).collect();
    }
}
