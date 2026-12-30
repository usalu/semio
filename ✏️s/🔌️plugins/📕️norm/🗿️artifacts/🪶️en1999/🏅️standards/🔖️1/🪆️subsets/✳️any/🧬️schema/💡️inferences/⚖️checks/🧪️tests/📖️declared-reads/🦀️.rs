//! 📖️ Every EN 1999 unit declares the ids, references and choices it reads, so an edit in the editor re-runs it. The shared law changes text to a value no other row has and leaves choices alone; here a text takes the value of another row or another choice. See [`super`].

use super::*;
use dsl::{DslValue, FromValue, ToValue};
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, ChangedSet, EvaluationSession, ReadSet, UnitSource};
use std::collections::{BTreeMap, BTreeSet};

/// 👯️ The full showcase with a second row, `<id>-b`, in every collection that has only one.
fn document() -> En1999Snapshot {
    let DslValue::Object(fields) = En1999Snapshot::full_showcase().to_value() else { panic!("a document is an object") };
    let twin = |row: &DslValue| match row {
        DslValue::Object(entries) => DslValue::Object(entries.iter().map(|(key, value)| (key.clone(), match value { DslValue::String(id) if key == "id" => DslValue::String(format!("{id}-b")), other => other.clone() })).collect()),
        other => other.clone(),
    };
    let filled = fields.into_iter().map(|(key, value)| (key, match value { DslValue::Array(rows) if rows.len() == 1 => DslValue::Array(vec![rows[0].clone(), twin(&rows[0])]), other => other })).collect();
    En1999Snapshot::from_value(DslValue::Object(filled)).expect("the twin rows decode")
}

/// 🍃️ Every text of `value` with its path.
fn texts(value: &DslValue, path: &str, out: &mut Vec<(String, String)>) {
    let at = |key: &str| if path.is_empty() { key.to_owned() } else { format!("{path}.{key}") };
    match value {
        DslValue::Object(entries) => entries.iter().for_each(|(key, child)| texts(child, &at(key), out)),
        DslValue::Array(items) => items.iter().enumerate().for_each(|(index, child)| texts(child, &at(&index.to_string()), out)),
        DslValue::String(text) => out.push((path.to_owned(), text.clone())),
        _ => {}
    }
}

/// ✏️ `value` with `text` at `path`.
fn with_text(value: &DslValue, path: &[&str], text: &str) -> DslValue {
    let Some((head, rest)) = path.split_first() else { return DslValue::String(text.to_owned()) };
    match value {
        DslValue::Object(entries) => DslValue::Object(entries.iter().map(|(key, child)| (key.clone(), if key == head { with_text(child, rest, text) } else { child.clone() })).collect()),
        DslValue::Array(items) => DslValue::Array(items.iter().enumerate().map(|(index, child)| if index.to_string() == *head { with_text(child, rest, text) } else { child.clone() }).collect()),
        other => other.clone(),
    }
}

/// 🗂️ The lists of choices of the document schema.
fn choices() -> Vec<Vec<&'static str>> {
    include_str!("../../../../📸️snapshot/🔣️.json").split("\"enum\":[").skip(1).map(|rest| rest.split(']').next().expect("a list").split(',').map(|choice| choice.trim().trim_matches('"')).collect()).collect()
}

/// 🧾️ The edits of the test in rounds: in each round the first, or in another the last, text of every column takes one value of another row or one other choice.
fn rounds(value: &DslValue) -> Vec<Vec<(String, String)>> {
    let choices = choices();
    let mut leaves = Vec::new();
    texts(value, "", &mut leaves);
    let mut columns: BTreeMap<String, Vec<&(String, String)>> = BTreeMap::new();
    leaves.iter().for_each(|leaf| columns.entry(column(&leaf.0)).or_default().push(leaf));
    let mut rounds: BTreeMap<(bool, usize), Vec<(String, String)>> = BTreeMap::new();
    for cells in columns.values() {
        for (is_last, (path, text)) in [(false, cells[0]), (true, cells[cells.len() - 1])] {
            let rows = cells.iter().map(|cell| cell.1.as_str()).filter(|other| other != text).take(1);
            let others: BTreeSet<&str> = rows.chain(choices.iter().filter(|list| list.contains(&text.as_str())).flatten().copied().filter(|other| other != text)).collect();
            let decodes = |other: &&str| En1999Snapshot::from_value(with_text(value, &path.split('.').collect::<Vec<_>>(), other)).is_ok();
            others.into_iter().filter(decodes).enumerate().for_each(|(round, other)| rounds.entry((is_last, round)).or_default().push((path.clone(), other.to_owned())));
        }
    }
    rounds.into_values().collect()
}

/// 🏛️ The column of `path`, with every row index as `*`.
fn column(path: &str) -> String {
    path.split('.').map(|part| if part.parse::<usize>().is_ok() { "*" } else { part }).collect::<Vec<_>>().join(".")
}

/// 🕵️ The columns whose edit changes the rows of `unit` although it does not declare them: all undeclared edits of a round at once, and one by one when the rows change.
fn undeclared(unit: &semio_s_plugin_norm_compliance::incremental_evaluation::CheckUnit<En1999Snapshot>, base: &En1999Snapshot, value: &DslValue, rounds: &[Vec<(String, String)>]) -> BTreeSet<String> {
    let before = unit.execute(base);
    let moves = |edits: &[&(String, String)]| {
        let changed = edits.iter().fold(value.clone(), |value, (path, text)| with_text(&value, &path.split('.').collect::<Vec<_>>(), text));
        unit.execute(&En1999Snapshot::from_value(changed).expect("the edits decode")) != before
    };
    let mut found = BTreeSet::new();
    for round in rounds {
        let outside: Vec<_> = round.iter().filter(|(path, _)| !unit.reads.covers(path)).collect();
        if !outside.is_empty() && moves(&outside) {
            let single: BTreeSet<_> = outside.iter().filter(|edit| moves(&[**edit])).map(|edit| column(&edit.0)).collect();
            found.extend(if single.is_empty() { BTreeSet::from(["several columns together".to_owned()]) } else { single });
        }
    }
    found
}

#[test]
fn every_unit_declares_the_ids_references_and_choices_it_reads() {
    let base = document();
    let value = base.to_value();
    let rounds = rounds(&value);
    assert!(rounds.iter().map(Vec::len).sum::<usize>() > 60, "{} rounds", rounds.len());
    let units = En1999Units::units(&base);
    let gaps: Vec<_> = units.iter().map(|unit| (&unit.id, undeclared(unit, &base, &value, &rounds))).filter(|(_, columns)| !columns.is_empty()).collect();
    assert!(gaps.is_empty(), "{gaps:#?}");
    let mut forgetful = En1999Units::units(&base).remove(0);
    forgetful.reads = ReadSet::new(forgetful.reads.paths().iter().filter(|path| *path != "fireInsulations.*.id").cloned());
    assert_eq!(undeclared(&forgetful, &base, &value, &rounds), BTreeSet::from(["fireInsulations.*.id".to_owned()]), "the search finds a column left out");
}

/// 👯️ Renaming a row to the id of another one shows the duplicate at once, and renaming it back removes the row again, for every collection.
#[test]
fn a_duplicate_id_appears_and_disappears_with_the_edit() {
    let base = document();
    let value = base.to_value();
    let DslValue::Object(fields) = &value else { panic!("a document is an object") };
    let mut session = EvaluationSession::<En1999Units>::open(base.clone());
    let first = session.plan(&ChangedSet::all(), &[], session.token());
    session.run(&first, &mut |_| {});
    let (mut seen, whole) = (0, evaluate_units::<En1999Units>(&base));
    for (collection, rows) in fields {
        let DslValue::Array(rows) = rows else { continue };
        let Some(DslValue::Object(first)) = rows.first() else { continue };
        let Some((_, DslValue::String(id))) = first.iter().find(|(key, _)| key == "id") else { continue };
        let duplicate = En1999Snapshot::from_value(with_text(&value, &[collection, "1", "id"], id)).expect("the edit decodes");
        for (document, shown, full) in [(&duplicate, true, &evaluate_units::<En1999Units>(&duplicate)), (&base, false, &whole)] {
            let plan = session.update(document.clone(), &ChangedSet::all(), &[]);
            session.run(&plan, &mut |_| {});
            let row = format!("en1999.ref.duplicate.{collection}.{id}");
            assert_eq!(session.report().checks.iter().any(|check| check.id == row), shown, "{row}");
            assert_eq!(session.report().checks, full.checks, "{collection}: incremental equals full");
        }
        seen += 1;
    }
    assert_eq!(seen, 17, "collections with ids");
}
