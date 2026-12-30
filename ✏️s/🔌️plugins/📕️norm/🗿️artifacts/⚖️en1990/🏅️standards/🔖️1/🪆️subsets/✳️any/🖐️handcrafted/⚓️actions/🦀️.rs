//! ⚓️ EN 1990 actions window: the permanent (G_k), variable (Q_k), accidental (A_d) and seismic (A_Ek) actions of the structure as the standard classifies them (§4.1), each value editable in kN with the ψ category named, rows added and removed through the event-sourced list commands.

use super::{insert_row, number_row, remove_row, row_value, table_row, Cx, BODY_ACTIONS};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1990_checks::psi_entry_of;
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, PermanentKind};
use semio_s_plugin_norm_app_surface::{render_signature_window, ui_error, ui_value_text, SignatureSection, UnitDisplay, UnitId};

fn kilonewton() -> UnitDisplay {
    UnitDisplay::between(UnitId::Newton, UnitId::Kilonewton)
}

fn fresh_id(prefix: &str, taken: impl Fn(&str) -> bool) -> String {
    (1..).map(|n| format!("{prefix}-{n}")).find(|id| !taken(id)).unwrap_or_else(|| prefix.to_owned())
}

/// 🏷️ The kind of a permanent action in the words of §4.1.2.
pub fn permanent_kind_label(kind: PermanentKind, cx: &Cx) -> String {
    match kind {
        PermanentKind::GSup => cx.say("G_k,sup unfavourable", "G_k,sup ungünstig"),
        PermanentKind::GInf => cx.say("G_k,inf favourable", "G_k,inf günstig"),
        PermanentKind::Prestress => cx.say("Prestress P", "Vorspannung P"),
    }
}

fn kind_key(kind: PermanentKind) -> &'static str {
    match kind {
        PermanentKind::GSup => "gSup",
        PermanentKind::GInf => "gInf",
        PermanentKind::Prestress => "prestress",
    }
}

/// 🧱️ One row of an action list: the value of an action, its second line (exclusive group or design value), its removal, or the row that adds an action.
#[derive(Clone, Copy)]
enum Row {
    Value(usize),
    Detail(usize),
    Remove(usize),
    Add,
}

fn rows_of(cx: &Cx, count: usize, detail: impl Fn(usize) -> bool) -> Vec<Row> {
    let editing = cx.controller.is_some();
    let mut rows = Vec::new();
    for index in 0..count {
        rows.push(Row::Value(index));
        if detail(index) {
            rows.push(Row::Detail(index));
        }
        if editing {
            rows.push(Row::Remove(index));
        }
    }
    if editing {
        rows.push(Row::Add);
    }
    rows
}

fn remove(cx: &Cx, id: &str, action: &str, path: &str, index: usize) -> UiAssemblyResult<BuiltNode> {
    remove_row(cx, &format!("{id}.remove"), &format!("{} {action}", cx.say("Remove", "Entfernen")), path, index)?.ok_or_else(|| ui_error("ui.node.child"))
}

fn add(cx: &Cx, id: &str, (en, de): (&str, &str), path: &str, index: usize, row: Option<UiValue>) -> UiAssemblyResult<BuiltNode> {
    insert_row(cx, id, &cx.say(en, de), path, index, row)?.ok_or_else(|| ui_error("ui.node.child"))
}

fn permanent_row(cx: &Cx, document: &En1990Snapshot, row: Row) -> UiAssemblyResult<BuiltNode> {
    let list = &document.permanents;
    match row {
        Row::Add => {
            let id = fresh_id("G", |id| list.iter().any(|action| action.id == id));
            let new = row_value(vec![("id", ui_value_text(&id)?), ("kind", ui_value_text(kind_key(PermanentKind::GSup))?), ("gk", UiValue::Number(0.0))])?;
            add(cx, "actions.permanent.add", ("Add permanent action", "Ständige Einwirkung hinzufügen"), "permanents", list.len(), Some(new))
        }
        Row::Value(index) | Row::Detail(index) => {
            let action = &list[index];
            number_row(cx, &format!("actions.permanent.{}.value", action.id), &format!("{} — {}: G_k", action.id, permanent_kind_label(action.kind, cx)), &format!("permanents[id={}].gk", action.id), action.gk, &kilonewton(), 2, None)
        }
        Row::Remove(index) => remove(cx, &format!("actions.permanent.{}", list[index].id), &list[index].id, "permanents", index),
    }
}

fn variable_row(cx: &Cx, document: &En1990Snapshot, row: Row) -> UiAssemblyResult<BuiltNode> {
    let list = &document.variables;
    match row {
        Row::Add => {
            let id = fresh_id("Q", |id| list.iter().any(|action| action.id == id));
            let new = row_value(vec![("id", ui_value_text(&id)?), ("category", ui_value_text("office")?), ("qk", UiValue::Number(0.0)), ("group", ui_value_text("")?)])?;
            add(cx, "actions.variable.add", ("Add variable action", "Veränderliche Einwirkung hinzufügen"), "variables", list.len(), Some(new))
        }
        Row::Value(index) => {
            let action = &list[index];
            let category = psi_entry_of(&action.category).map_or_else(|| action.category.clone(), |entry| cx.say(entry.label_en, entry.label_de));
            number_row(cx, &format!("actions.variable.{}.value", action.id), &format!("{} — {category}: Q_k", action.id), &format!("variables[id={}].qk", action.id), action.qk, &kilonewton(), 2, None)
        }
        Row::Detail(index) => {
            let action = &list[index];
            table_row(format!("actions.variable.{}.group", action.id), &format!("{} {}", action.id, cx.say("exclusive group", "Ausschlussgruppe")), &[action.group.clone()])
        }
        Row::Remove(index) => remove(cx, &format!("actions.variable.{}", list[index].id), &list[index].id, "variables", index),
    }
}

fn accidental_row(cx: &Cx, document: &En1990Snapshot, row: Row) -> UiAssemblyResult<BuiltNode> {
    let list = &document.accidentals;
    match row {
        Row::Add => add(cx, "actions.accidental.add", ("Add accidental action", "Außergewöhnliche Einwirkung hinzufügen"), "accidentals", list.len(), None),
        Row::Value(index) | Row::Detail(index) => {
            let action = &list[index];
            number_row(cx, &format!("actions.accidental.{}.value", action.id), &format!("{}: A_d", action.id), &format!("accidentals[id={}].ad", action.id), action.ad, &kilonewton(), 2, None)
        }
        Row::Remove(index) => remove(cx, &format!("actions.accidental.{}", list[index].id), &list[index].id, "accidentals", index),
    }
}

fn seismic_row(cx: &Cx, document: &En1990Snapshot, row: Row) -> UiAssemblyResult<BuiltNode> {
    let list = &document.seismics;
    match row {
        Row::Add => add(cx, "actions.seismic.add", ("Add seismic action", "Erdbebeneinwirkung hinzufügen"), "seismics", list.len(), None),
        Row::Value(index) => {
            let action = &list[index];
            number_row(cx, &format!("actions.seismic.{}.value", action.id), &format!("{}: A_Ek", action.id), &format!("seismics[id={}].aEk", action.id), action.a_ek, &kilonewton(), 2, None)
        }
        Row::Detail(index) => {
            let action = &list[index];
            table_row(format!("actions.seismic.{}.design", action.id), &format!("{}: A_Ed = γ_I·A_Ek", action.id), &[format!("{} kN", cx.number(action.a_ed() / 1e3, 2))])
        }
        Row::Remove(index) => remove(cx, &format!("actions.seismic.{}", list[index].id), &list[index].id, "seismics", index),
    }
}

/// 🧱️ The scrolling lists of the window in the order of the standard: permanent, variable, accidental, seismic.
pub fn groups<'a>(cx: &'a Cx, document: &'a En1990Snapshot) -> Vec<SignatureSection<'a>> {
    let group = move |key: &'static str, en: &str, de: &str, rows: Vec<Row>, build: fn(&Cx, &En1990Snapshot, Row) -> UiAssemblyResult<BuiltNode>| SignatureSection::listed(key.into(), cx.say(en, de), rows.len(), move |index| build(cx, document, rows[index]));
    vec![
        group("actions.permanent", "Permanent actions G (4.1.1)", "Ständige Einwirkungen G (4.1.1)", rows_of(cx, document.permanents.len(), |_| false), permanent_row),
        group("actions.variable", "Variable actions Q (4.1.1)", "Veränderliche Einwirkungen Q (4.1.1)", rows_of(cx, document.variables.len(), |index| !document.variables[index].group.is_empty()), variable_row),
        group("actions.accidental", "Accidental actions A_d (4.1.1)", "Außergewöhnliche Einwirkungen A_d (4.1.1)", rows_of(cx, document.accidentals.len(), |_| false), accidental_row),
        group("actions.seismic", "Seismic actions A_E (4.1.1)", "Erdbebeneinwirkungen A_E (4.1.1)", rows_of(cx, document.seismics.len(), |_| true), seismic_row),
    ]
}

/// 🪟️ The actions window body: the classified actions with their characteristic values and the text alternative.
pub fn render(cx: &Cx, document: &En1990Snapshot, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let alternative = cx.say(
        &format!("{} permanent, {} variable, {} accidental and {} seismic actions; characteristic values in kN.", document.permanents.len(), document.variables.len(), document.accidentals.len(), document.seismics.len()),
        &format!("{} ständige, {} veränderliche, {} außergewöhnliche und {} Erdbebeneinwirkungen; charakteristische Werte in kN.", document.permanents.len(), document.variables.len(), document.accidentals.len(), document.seismics.len()),
    );
    render_signature_window(BODY_ACTIONS, &cx.say("Actions on the structure", "Einwirkungen auf das Tragwerk"), &alternative, groups(cx, document), &[], cx.controller, windows, cx.locale)
}
