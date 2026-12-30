//! 🧮️ EN 1990 combination matrix: the generated combinations (6.10, 6.10a/b, 6.11b, 6.12b, 6.14b to 6.16b) against the actions with the total factor γ·ψ of every cell, the leading action starred and a project deviation daggered; below it the ψ₀, ψ₁, ψ₂ and γ of every action as annex value or project override, the override committed with `insertItem` where the annex allows one and edited with `setField` on `factorOverrides`. The drawing is the matrix diagram of the standard with its text alternative and table twin.

use super::{insert_row, number_row, remove_row, row_value, table_row, Cx, VARIANT, BODY_MATRIX};
use semio_plugin::{retire_unplaced, tree_window_indexed_section, Buildable, BuiltNode, HasBase, HasChildren, TreeWindows, UiAssemblyResult, UiValue};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_s_artifact_norm_en1990_checks::{gamma_g, gamma_q, psi_lookup, FactorSet, resolve_psi_category};
use semio_s_artifact_norm_en1990_inferences::factor_overrides::allowed;
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, FactorKind, FactorOverride};
use semio_s_artifact_norm_en1990_scene_combinations::{generated, Column, Family};
use semio_s_plugin_norm_app_surface::handcrafted_panels::info_row;
use semio_s_plugin_norm_app_surface::{norm_ui_label, ui_error, ui_value_text, UnitDisplay};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::Diagram2d;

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

/// 🔢️ The annex value of γ in the persistent situation (set B, without K_FI): γ_Q of a resolved variable category, γ_G,sup of a permanent action.
pub fn annex_gamma(document: &En1990Snapshot, category: Option<&str>) -> f64 {
    let domain = document.structure_kind.domain();
    category.map_or_else(|| gamma_g(document.annex, domain, FactorSet::StrB).0, |category| gamma_q(document.annex, domain, FactorSet::StrB, category))
}

/// 🔎️ The project value of one factor of one action and its index in `factorOverrides`.
fn project_value<'a>(document: &'a En1990Snapshot, action: &str, kind: FactorKind) -> Option<(usize, &'a FactorOverride)> {
    document.factor_overrides.iter().enumerate().find(|(_, row)| row.factor == kind && row.target == action)
}

/// 🏷️ What a project value is called: one the annex refuses stays visible and removable, and says that it is not used.
pub fn project_value_word(cx: &Cx, document: &En1990Snapshot, kind: FactorKind) -> String {
    if allowed(document.annex, kind) { cx.say("project override", "Projektvorgabe") } else { cx.say("project value, not used", "Projektwert, nicht verwendet") }
}

fn factor_rows(cx: &Cx, document: &En1990Snapshot, action: &str, kinds: &[(FactorKind, f64)]) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let mut rows = Vec::new();
    for (kind, annex) in kinds {
        let id = format!("matrix.factor.{action}.{}", factor_key(*kind));
        let label = format!("{} {action}", symbol(*kind));
        match project_value(document, action, *kind) {
            Some((index, row)) => {
                rows.push(number_row(cx, &id, &format!("{label} † {}", project_value_word(cx, document, *kind)), &format!("factorOverrides[id={}].value", row.id), row.value, &plain, 3, Some((0.0, 10.0)))?);
                rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{label} {}", cx.say("back to the annex value", "zurück auf den Anhangswert")), "factorOverrides", index)?);
            }
            None => {
                rows.push(info_row(&id, &label, Some(format!("{} · {}", cx.number(*annex, 3), cx.say("National Annex", "Nationaler Anhang"))))?);
                if !allowed(document.annex, *kind) {
                    continue;
                }
                let draft = OverrideDraft::new(*kind, action, *annex, cx.say("Set in the combination matrix", "In der Kombinationsmatrix gesetzt"));
                rows.extend(insert_row(cx, &format!("{id}.override"), &format!("{} {label}", cx.say("Override", "Überschreiben")), "factorOverrides", document.factor_overrides.len(), Some(draft.value()?))?);
            }
        }
    }
    Ok(rows)
}

/// 🪟️ The combination and factor rows share one window ledger, so every row remains reachable without overrunning the retained surface.
fn windowed_tree(cx: &Cx, document: &En1990Snapshot, all: &[Column], windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let actions: Vec<String> = document.permanents.iter().map(|a| a.id.clone()).chain(document.variables.iter().map(|a| a.id.clone())).chain(document.accidentals.iter().map(|a| a.id.clone())).chain(document.seismics.iter().map(|a| a.id.clone())).collect();
    let families: Vec<_> = Family::ALL.into_iter().filter_map(|family| {
        let members: Vec<_> = all.iter().filter(|column| column.family == family).collect();
        (!members.is_empty()).then_some((family, members))
    }).collect();
    let mut factors = Vec::new();
    for (id, category) in document.permanents.iter().filter(|a| a.kind == semio_s_artifact_norm_en1990_model::PermanentKind::GSup).map(|a| (&a.id, None)).chain(document.variables.iter().map(|a| (&a.id, Some(&a.category)))) {
        let category = category.map(|category| resolve_psi_category(document.annex, category, document.altitude_m));
        let mut kinds = vec![(FactorKind::Gamma, annex_gamma(document, category.as_deref()))];
        if let Some(category) = category {
            if let Some(row) = psi_lookup(document.annex, &category) { kinds.extend([(FactorKind::Psi0, row.psi_0), (FactorKind::Psi1, row.psi_1), (FactorKind::Psi2, row.psi_2)]); }
        }
        for (kind, annex) in kinds {
            factors.push((id.as_str(), kind, annex, 0usize));
            if cx.controller.is_some() && (allowed(document.annex, kind) || project_value(document, id, kind).is_some()) { factors.push((id.as_str(), kind, annex, 1usize)); }
        }
    }
    if !windows.try_debit_unreserved(4) { return Err(ui_error("ui.fixed-capacity")); }
    let factor_group = if factors.is_empty() { None } else {
        let title = cx.say("Action factors γ, ψ (A1.2, A1.3)", "Einwirkungsbeiwerte γ, ψ (A1.2, A1.3)");
        let section = tree_window_indexed_section(windows, "matrix.factors.rows", norm_ui_label(title)?, true, factors.len(), |index| {
            let (id, kind, annex, slot) = factors[index];
            let mut rows = factor_rows(cx, document, id, &[(kind, annex)])?;
            if slot >= rows.len() { for row in rows { retire_unplaced(row); } return Err(ui_error("ui.node.child")); }
            let selected = rows.remove(slot);
            for row in rows { retire_unplaced(row); }
            Ok(selected)
        })?;
        Some(section)
    };
    let mut groups = Vec::new();
    for (family, members) in families {
        let (en, de) = family.title();
        let title = format!("{} — γ·ψ", cx.say(en, de));
        let section = tree_window_indexed_section(windows, &format!("matrix.{}.rows", family.key()), norm_ui_label(title)?, true, members.len(), |index| {
            let column = members[index];
            let cells: Vec<String> = actions.iter().filter_map(|action| column.factor(action).map(|factor| format!("{action}{}{} {}", if column.is_leading(action) { "★" } else { "" }, if column.deviates(action) { "†" } else { "" }, cx.number(factor, 3)))).collect();
            let label = format!("{} · {} {}", column.equation().label(), cx.say("leading", "Leiteinwirkung"), column.leading());
            table_row(format!("matrix.{}.{index}", family.key()), &label, &cells)
        })?;
        groups.push(section);
    }
    if groups.is_empty() {
        let title = cx.say("Combinations", "Kombinationen");
        let section = tree_window_indexed_section(windows, "matrix.empty.rows", norm_ui_label(title)?, true, 1, |_| info_row("matrix.empty.row", &cx.say("No combination can be generated: declare an action and a member effect.", "Keine Kombination erzeugbar: eine Einwirkung und eine Wirkung am Bauteil anlegen."), None))?;
        groups.push(section);
    }
    if let Some(group) = factor_group { groups.push(group); }
    ui::tree().try_id(format!("{BODY_MATRIX}.signature")).map_err(|_| ui_error("ui.node.id"))?.try_children(groups).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}

/// 🪟️ The combination matrix window body.
pub fn render(cx: &Cx, document: &En1990Snapshot, _report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let generated = generated(document);
    let all = &generated.columns;
    let cut = generated.note().map_or_else(Default::default, |(en, de)| (format!(" {en}."), format!(" {de}.")));
    let alternative = cx.say(
        &format!("Matrix of {} combinations against {} actions with the factor γ·ψ per cell; ★ marks the leading action, † a project deviation from the National Annex. The matrix drawing is available in Diagrams.{}", generated.total, document.permanents.len() + document.variables.len() + document.accidentals.len() + document.seismics.len(), cut.0),
        &format!("Matrix aus {} Kombinationen und {} Einwirkungen mit dem Faktor γ·ψ je Zelle; ★ kennzeichnet die Leiteinwirkung, † eine Projektabweichung vom Nationalen Anhang. Die Matrixzeichnung befindet sich unter Diagramme.{}", generated.total, document.permanents.len() + document.variables.len() + document.accidentals.len() + document.seismics.len(), cut.1),
    );
    let heading = ui::text(norm_ui_label(cx.say("Combination matrix: actions × combinations, γ·ψ", "Kombinationsmatrix: Einwirkungen × Kombinationen, γ·ψ"))?).try_id(format!("{BODY_MATRIX}.heading")).map_err(|_| ui_error("ui.node.id"))?.try_build().map_err(|_| ui_error("ui.node.build"))?;
    let alternative = ui::text(norm_ui_label(alternative)?).try_id(format!("{BODY_MATRIX}.alternative")).map_err(|_| ui_error("ui.node.id"))?.try_build().map_err(|_| ui_error("ui.node.build"))?;
    ui::column().try_children(vec![heading, alternative, windowed_tree(cx, document, all, windows)?]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
