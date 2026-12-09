//! ⚓️ EN 1990 actions window: the permanent (G_k), variable (Q_k), accidental (A_d) and seismic (A_Ek) actions of the structure as the standard classifies them (§4.1), each value editable in kN with the ψ category named, rows added and removed through the event-sourced list commands.

use super::{insert_row, number_row, remove_row, row_value, table_row, Cx, BODY_ACTIONS};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1990_checks::psi_entry_of;
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, PermanentKind};
use semio_s_plugin_norm_app_surface::{render_signature_window, ui_value_text, SignatureGroup, UnitDisplay, UnitId};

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

/// 🧱️ The groups of the window in the order of the standard: permanent, variable, accidental, seismic.
pub fn groups(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let unit = kilonewton();
    let mut permanent = Vec::new();
    for (index, action) in document.permanents.iter().enumerate().take(14) {
        let id = format!("actions.permanent.{}", action.id);
        permanent.push(number_row(cx, &format!("{id}.value"), &format!("{} — {}: G_k", action.id, permanent_kind_label(action.kind, cx)), &format!("permanents[id={}].gk", action.id), action.gk, &unit, 2, None)?);
        permanent.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), action.id), "permanents", index)?);
    }
    let permanent_id = fresh_id("G", |id| document.permanents.iter().any(|action| action.id == id));
    let row = row_value(vec![("id", ui_value_text(&permanent_id)?), ("kind", ui_value_text(kind_key(PermanentKind::GSup))?), ("gk", UiValue::Number(0.0))])?;
    permanent.extend(insert_row(cx, "actions.permanent.add", &cx.say("Add permanent action", "Ständige Einwirkung hinzufügen"), "permanents", document.permanents.len(), Some(row))?);

    let mut variable = Vec::new();
    for (index, action) in document.variables.iter().enumerate().take(9) {
        let id = format!("actions.variable.{}", action.id);
        let category = psi_entry_of(&action.category).map_or_else(|| action.category.clone(), |entry| cx.say(entry.label_en, entry.label_de));
        variable.push(number_row(cx, &format!("{id}.value"), &format!("{} — {category}: Q_k", action.id), &format!("variables[id={}].qk", action.id), action.qk, &unit, 2, None)?);
        if !action.group.is_empty() {
            variable.push(table_row(format!("{id}.group"), &format!("{} {}", action.id, cx.say("exclusive group", "Ausschlussgruppe")), &[action.group.clone()])?);
        }
        variable.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), action.id), "variables", index)?);
    }
    let variable_id = fresh_id("Q", |id| document.variables.iter().any(|action| action.id == id));
    let row = row_value(vec![("id", ui_value_text(&variable_id)?), ("category", ui_value_text("office")?), ("qk", UiValue::Number(0.0)), ("group", ui_value_text("")?)])?;
    variable.extend(insert_row(cx, "actions.variable.add", &cx.say("Add variable action", "Veränderliche Einwirkung hinzufügen"), "variables", document.variables.len(), Some(row))?);

    let mut accidental = Vec::new();
    for (index, action) in document.accidentals.iter().enumerate().take(14) {
        let id = format!("actions.accidental.{}", action.id);
        accidental.push(number_row(cx, &format!("{id}.value"), &format!("{}: A_d", action.id), &format!("accidentals[id={}].ad", action.id), action.ad, &unit, 2, None)?);
        accidental.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), action.id), "accidentals", index)?);
    }
    accidental.extend(insert_row(cx, "actions.accidental.add", &cx.say("Add accidental action", "Außergewöhnliche Einwirkung hinzufügen"), "accidentals", document.accidentals.len(), None)?);

    let mut seismic = Vec::new();
    for (index, action) in document.seismics.iter().enumerate().take(8) {
        let id = format!("actions.seismic.{}", action.id);
        seismic.push(number_row(cx, &format!("{id}.value"), &format!("{}: A_Ek", action.id), &format!("seismics[id={}].aEk", action.id), action.a_ek, &unit, 2, None)?);
        seismic.push(table_row(format!("{id}.design"), &format!("{}: A_Ed = γ_I·A_Ek", action.id), &[format!("{} kN", cx.number(action.a_ed() / 1e3, 2))])?);
        seismic.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), action.id), "seismics", index)?);
    }
    seismic.extend(insert_row(cx, "actions.seismic.add", &cx.say("Add seismic action", "Erdbebeneinwirkung hinzufügen"), "seismics", document.seismics.len(), None)?);

    Ok(vec![
        SignatureGroup { key: "actions.permanent".into(), title: cx.say("Permanent actions G (4.1.1)", "Ständige Einwirkungen G (4.1.1)"), rows: permanent },
        SignatureGroup { key: "actions.variable".into(), title: cx.say("Variable actions Q (4.1.1)", "Veränderliche Einwirkungen Q (4.1.1)"), rows: variable },
        SignatureGroup { key: "actions.accidental".into(), title: cx.say("Accidental actions A_d (4.1.1)", "Außergewöhnliche Einwirkungen A_d (4.1.1)"), rows: accidental },
        SignatureGroup { key: "actions.seismic".into(), title: cx.say("Seismic actions A_E (4.1.1)", "Erdbebeneinwirkungen A_E (4.1.1)"), rows: seismic },
    ])
}

/// 🪟️ The actions window body: the classified actions with their characteristic values and the text alternative.
pub fn render(cx: &Cx, document: &En1990Snapshot, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let alternative = cx.say(
        &format!("{} permanent, {} variable, {} accidental and {} seismic actions; characteristic values in kN.", document.permanents.len(), document.variables.len(), document.accidentals.len(), document.seismics.len()),
        &format!("{} ständige, {} veränderliche, {} außergewöhnliche und {} Erdbebeneinwirkungen; charakteristische Werte in kN.", document.permanents.len(), document.variables.len(), document.accidentals.len(), document.seismics.len()),
    );
    render_signature_window(BODY_ACTIONS, &cx.say("Actions on the structure", "Einwirkungen auf das Tragwerk"), &alternative, groups(cx, document)?, &[], cx.controller, windows, cx.locale)
}
