//! 🧮️ EN 1990 combination matrix: the generated combinations (6.10, 6.10a/b, 6.11b, 6.12b, 6.14b to 6.16b) against the actions with the total factor γ·ψ of every cell, the leading action starred and a project deviation daggered; below it the ψ₀, ψ₁, ψ₂ and γ of every action as annex value or project override, the override committed with `insertItem` and edited with `setField` on `factorOverrides`. The drawing is the matrix diagram of the standard with its text alternative and table twin.

use super::{insert_row, number_row, remove_row, row_value, table_row, Cx, VARIANT, BODY_MATRIX};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1990_checks::{psi_lookup, resolve_psi_category};
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, FactorKind};
use semio_s_artifact_norm_en1990_scene_combinations::{columns, Column, Family};
use semio_s_plugin_norm_app_surface::handcrafted_panels::info_row;
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, UnitDisplay};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::Diagram2d;

const ROW_CAP: usize = 28;
const ACTION_CAP: usize = 12;

/// 📈️ Every diagram of the document, memoised per document revision like the diagrams window; the signature windows pick their drawings out of it.
pub fn diagram_set(document: &En1990Snapshot, report: &CheckReport) -> Vec<Diagram2d> {
    semio_s_plugin_norm_structural_scene::projection::memo_diagrams(VARIANT, document, report, "\u{0}|\u{0}", || semio_s_artifact_norm_en1990_scene_diagrams::diagrams(document, report, None, None)).to_vec()
}

/// 🏷️ The key the document stores a factor kind under.
pub fn factor_key(kind: FactorKind) -> &'static str {
    match kind {
        FactorKind::Gamma => "gamma",
        FactorKind::Psi0 => "psi0",
        FactorKind::Psi1 => "psi1",
        FactorKind::Psi2 => "psi2",
        FactorKind::Xi => "xi",
        FactorKind::KFi => "k_fi",
    }
}

/// 🎚️ The row a project override of one factor of one action inserts; its id is stable per factor and target.
#[derive(Clone, Debug, PartialEq)]
pub struct OverrideDraft {
    pub id: String,
    pub factor: FactorKind,
    pub target: String,
    pub value: f64,
    pub justification: String,
}

impl OverrideDraft {
    pub fn new(factor: FactorKind, target: &str, value: f64, justification: String) -> Self {
        let id = if target.is_empty() { format!("ov-{}", factor_key(factor)) } else { format!("ov-{}-{target}", factor_key(factor)) };
        Self { id, factor, target: target.to_owned(), value, justification }
    }

    /// 🔤️ The row as the JSON object `insertItem` reads.
    pub fn json(&self) -> String {
        format!("{{\"id\":{:?},\"factor\":{:?},\"target\":{:?},\"value\":{},\"justification\":{:?}}}", self.id, factor_key(self.factor), self.target, self.value, self.justification)
    }

    /// 🎹️ The row as the value argument of the `insertItem` action.
    pub fn value(&self) -> UiAssemblyResult<UiValue> {
        row_value(vec![("id", ui_value_text(&self.id)?), ("factor", ui_value_text(factor_key(self.factor))?), ("target", ui_value_text(&self.target)?), ("value", UiValue::Number(self.value)), ("justification", ui_value_text(&self.justification)?)])
    }
}

fn symbol(kind: FactorKind) -> &'static str {
    match kind {
        FactorKind::Gamma => "γ",
        FactorKind::Psi0 => "ψ₀",
        FactorKind::Psi1 => "ψ₁",
        FactorKind::Psi2 => "ψ₂",
        FactorKind::Xi => "ξ",
        FactorKind::KFi => "K_FI",
    }
}

/// 🔢️ The factor an action starts its override from: the factor it carries as the leading action of the first STR/GEO column, divided by K_FI; `fallback` when no column holds it.
fn gamma_start(document: &En1990Snapshot, all: &[Column], action: &str, leading: bool, fallback: f64) -> f64 {
    let k_fi = document.reliability_class.k_fi(document.annex);
    let found = all.iter().filter(|column| column.family == Family::Str && (!leading || column.is_leading(action))).find_map(|column| column.factor(action));
    found.filter(|_| k_fi > 0.0).map_or(fallback, |factor| (factor / k_fi * 1000.0).round() / 1000.0)
}

fn factor_rows(cx: &Cx, document: &En1990Snapshot, action: &str, kinds: &[(FactorKind, f64)]) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let mut rows = Vec::new();
    for (kind, annex) in kinds {
        let id = format!("matrix.factor.{action}.{}", factor_key(*kind));
        let label = format!("{} {action}", symbol(*kind));
        let found = document.factor_overrides.iter().enumerate().find(|(_, row)| row.factor == *kind && row.target == action);
        match found {
            Some((index, row)) => {
                rows.push(number_row(cx, &id, &format!("{label} † {}", cx.say("project override", "Projektvorgabe")), &format!("factorOverrides[id={}].value", row.id), row.value, &plain, 3, Some((0.0, 10.0)))?);
                rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{label} {}", cx.say("back to the annex value", "zurück auf den Anhangswert")), "factorOverrides", index)?);
            }
            None => {
                rows.push(info_row(&id, &label, Some(format!("{} · {}", cx.number(*annex, 3), cx.say("National Annex", "Nationaler Anhang"))))?);
                let draft = OverrideDraft::new(*kind, action, *annex, cx.say("Set in the combination matrix", "In der Kombinationsmatrix gesetzt"));
                rows.extend(insert_row(cx, &format!("{id}.override"), &format!("{} {label}", cx.say("Override", "Überschreiben")), "factorOverrides", document.factor_overrides.len(), Some(draft.value()?))?);
            }
        }
    }
    Ok(rows)
}

/// 🧱️ The matrix rows of one limit-state family: one per combination, the cells `action factor` with the leading action starred and a project deviation daggered.
pub fn family_rows(cx: &Cx, family: Family, all: &[Column], actions: &[String]) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    let members: Vec<&Column> = all.iter().filter(|column| column.family == family).collect();
    for (index, column) in members.iter().enumerate().take(ROW_CAP) {
        let cells: Vec<String> = actions.iter().filter_map(|action| column.factor(action).map(|factor| format!("{action}{}{} {}", if column.is_leading(action) { "★" } else { "" }, if column.deviates(action) { "†" } else { "" }, cx.number(factor, 3)))).collect();
        let label = format!("{} · {} {}", column.equation().label(), cx.say("leading", "Leiteinwirkung"), column.leading());
        rows.push(table_row(format!("matrix.{}.{index}", family.key()), &label, &cells)?);
    }
    if members.len() > ROW_CAP {
        rows.push(info_row(&format!("matrix.{}.more", family.key()), &cx.say(&format!("{} more combinations", members.len() - ROW_CAP), &format!("{} weitere Kombinationen", members.len() - ROW_CAP)), None)?);
    }
    Ok(rows)
}

/// 🧱️ The groups of the window: the matrix per limit state, then the factors of each action.
pub fn groups(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let all = columns(document);
    let actions: Vec<String> = document.permanents.iter().map(|a| a.id.clone()).chain(document.variables.iter().map(|a| a.id.clone())).chain(document.accidentals.iter().map(|a| a.id.clone())).chain(document.seismics.iter().map(|a| a.id.clone())).collect();
    let mut groups = Vec::new();
    for family in Family::ALL {
        let rows = family_rows(cx, family, &all, &actions)?;
        if !rows.is_empty() {
            let (en, de) = family.title();
            groups.push(SignatureGroup { key: format!("matrix.{}", family.key()), title: format!("{} — γ·ψ", cx.say(en, de)), rows });
        }
    }
    if groups.is_empty() {
        groups.push(SignatureGroup { key: "matrix.empty".into(), title: cx.say("Combinations", "Kombinationen"), rows: vec![info_row("matrix.empty.row", &cx.say("No combination can be generated: declare an action and a member effect.", "Keine Kombination erzeugbar: eine Einwirkung und eine Wirkung am Bauteil anlegen."), None)?] });
    }
    for action in document.permanents.iter().filter(|a| a.kind == semio_s_artifact_norm_en1990_model::PermanentKind::GSup).map(|a| (&a.id, None)).chain(document.variables.iter().map(|a| (&a.id, Some(&a.category)))).take(ACTION_CAP) {
        let (id, category) = action;
        let mut kinds = vec![(FactorKind::Gamma, gamma_start(document, &all, id, category.is_some(), if category.is_some() { 1.5 } else { 1.35 }))];
        if let Some(category) = category {
            let resolved = resolve_psi_category(document.annex, category, document.altitude_m);
            if let Some(row) = psi_lookup(document.annex, &resolved) {
                kinds.extend([(FactorKind::Psi0, row.psi_0), (FactorKind::Psi1, row.psi_1), (FactorKind::Psi2, row.psi_2)]);
            }
        }
        groups.push(SignatureGroup { key: format!("matrix.factors.{id}"), title: format!("{id} — {}", cx.say("factors γ, ψ (A1.2, A1.3)", "Beiwerte γ, ψ (A1.2, A1.3)")), rows: factor_rows(cx, document, id, &kinds)? });
    }
    Ok(groups)
}

/// 🪟️ The combination matrix window body.
pub fn render(cx: &Cx, document: &En1990Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let all = columns(document);
    let alternative = cx.say(
        &format!("Matrix of {} combinations against {} actions with the factor γ·ψ per cell; ★ marks the leading action, † a project deviation from the National Annex.", all.len(), document.permanents.len() + document.variables.len() + document.accidentals.len() + document.seismics.len()),
        &format!("Matrix aus {} Kombinationen und {} Einwirkungen mit dem Faktor γ·ψ je Zelle; ★ kennzeichnet die Leiteinwirkung, † eine Projektabweichung vom Nationalen Anhang.", all.len(), document.permanents.len() + document.variables.len() + document.accidentals.len() + document.seismics.len()),
    );
    let drawings = pick_diagrams(&diagram_set(document, report), &["matrix:", "gamma-psi:", "psi:"]);
    render_signature_window(BODY_MATRIX, &cx.say("Combination matrix: actions × combinations, γ·ψ", "Kombinationsmatrix: Einwirkungen × Kombinationen, γ·ψ"), &alternative, groups(cx, document)?, &drawings, cx.controller, windows, cx.locale)
}
