//! 🎚️ Project overrides of annex factors (γ, ψ₀/ψ₁/ψ₂, ξ, K_FI): which rows the annex allows, how they reach the combination generator and the checks that report every deviation from the National Annex. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
/// 🧭️ Why a factor-override row is (not) applied; only [`Verdict::Applied`] rows reach the generator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Applied,
    NotAllowed,
    UnknownTarget,
    InvalidValue,
    MissingJustification,
    Superseded,
}

fn allowance_id(kind: FactorKind) -> &'static str {
    match kind {
        FactorKind::Gamma => "ndp.en1990.a1.override.gamma.allowed",
        FactorKind::Psi0 | FactorKind::Psi1 | FactorKind::Psi2 => "ndp.en1990.a1.override.psi.allowed",
        FactorKind::Xi => "ndp.en1990.a1.override.xi.allowed",
        FactorKind::KFi => "ndp.en1990.a1.override.k_fi.allowed",
    }
}

/// 🚦️ Whether a project may replace `factor` under `annex`; a row for a refused factor fails and is ignored.
pub fn allowed(annex: AnnexChoice, factor: FactorKind) -> bool {
    ndp(annex, allowance_id(factor)) >= 0.5
}

/// 🎯️ The action ids a gamma or psi row reaches: an empty target means every action, otherwise an action id, exclusive group or psi category.
pub fn targets(document: &En1990Snapshot, row: &FactorOverride) -> Vec<String> {
    let target = row.target.trim();
    let mut ids: Vec<String> = Vec::new();
    for permanent in document.permanents.iter().filter(|p| row.factor == FactorKind::Gamma && p.kind != semio_s_artifact_norm_en1990_model::PermanentKind::GInf && p.kind != semio_s_artifact_norm_en1990_model::PermanentKind::Prestress) {
        if target.is_empty() || permanent.id == target {
            ids.push(permanent.id.clone());
        }
    }
    for variable in &document.variables {
        let category = resolve_psi_category(document.annex, &variable.category, document.altitude_m);
        if target.is_empty() || variable.id == target || variable.group == target || variable.category == target || category == target {
            ids.push(variable.id.clone());
        }
    }
    ids
}

fn value_ok(row: &FactorOverride) -> bool {
    row.value.is_finite()
        && match row.factor {
            FactorKind::Gamma | FactorKind::KFi => row.value > 0.0,
            FactorKind::Xi => row.value > 0.0 && row.value <= 1.0,
            _ => (0.0..=1.0).contains(&row.value),
        }
}

/// 🧮️ The verdict of every row in document order: the first failing rule wins, a later row for the same factor and target supersedes an earlier one.
pub fn verdicts(document: &En1990Snapshot) -> Vec<Verdict> {
    let mut out: Vec<Verdict> = Vec::with_capacity(document.factor_overrides.len());
    for (index, row) in document.factor_overrides.iter().enumerate() {
        let verdict = if !allowed(document.annex, row.factor) {
            Verdict::NotAllowed
        } else if !value_ok(row) {
            Verdict::InvalidValue
        } else if row.justification.trim().is_empty() {
            Verdict::MissingJustification
        } else if row.factor.per_action() && !row.target.trim().is_empty() && targets(document, row).is_empty() {
            Verdict::UnknownTarget
        } else if document.factor_overrides[index + 1..].iter().any(|later| later.factor == row.factor && later.target.trim() == row.target.trim()) {
            Verdict::Superseded
        } else {
            Verdict::Applied
        };
        out.push(verdict);
    }
    out
}

/// 🎚️ The γ and ψ overrides of one action id from the applied rows (a later, more specific row wins over an earlier general one).
pub fn action_override(document: &En1990Snapshot, action_id: &str) -> ActionOverride {
    let verdicts = verdicts(document);
    let mut out = ActionOverride::default();
    for (row, verdict) in document.factor_overrides.iter().zip(&verdicts) {
        if *verdict != Verdict::Applied || !row.factor.per_action() || !targets(document, row).iter().any(|id| id == action_id) {
            continue;
        }
        match row.factor {
            FactorKind::Gamma => out.gamma = Some(row.value),
            FactorKind::Psi0 => out.psi[0] = Some(row.value),
            FactorKind::Psi1 => out.psi[1] = Some(row.value),
            _ => out.psi[2] = Some(row.value),
        }
    }
    out.gamma = out.gamma.filter(|v| !same_as_annex(*v, annex_for_action(document, FactorKind::Gamma, action_id)));
    for (slot, factor) in [FactorKind::Psi0, FactorKind::Psi1, FactorKind::Psi2].into_iter().enumerate() {
        out.psi[slot] = out.psi[slot].filter(|v| !same_as_annex(*v, annex_for_action(document, factor, action_id)));
    }
    out
}

/// 🎚️ The applied global override of `xi` or `k_fi` (`None` when absent or not applied).
pub fn global_override(document: &En1990Snapshot, factor: FactorKind) -> Option<f64> {
    let verdicts = verdicts(document);
    let annex = annex_global(document, factor);
    document.factor_overrides.iter().zip(verdicts).filter(|(row, verdict)| row.factor == factor && *verdict == Verdict::Applied).map(|(row, _)| row.value).last().filter(|v| !same_as_annex(*v, annex))
}

/// 0️⃣ The applied row that sets a ψ of the action to 0 although the annex has another value: the 0 can be meant or forgotten.
pub(super) fn zero_psi_row<'a>(document: &'a En1990Snapshot, action_id: &str) -> Option<&'a FactorOverride> {
    if document.factor_overrides.iter().all(|row| row.value != 0.0) {
        return None;
    }
    rows_for(document, action_id)
        .into_iter()
        .filter(|(_, verdict)| *verdict == Verdict::Applied)
        .map(|(index, _)| &document.factor_overrides[index])
        .find(|row| row.value == 0.0 && !same_as_annex(0.0, annex_for_action(document, row.factor, action_id)))
}

const SAME: f64 = 1.0e-9;

fn same_as_annex(value: f64, annex: Option<f64>) -> bool {
    annex.is_some_and(|a| (a - value).abs() < SAME)
}

fn annex_global(document: &En1990Snapshot, factor: FactorKind) -> Option<f64> {
    match factor {
        FactorKind::Xi => Some(xi(document.annex, document.structure_kind.domain())),
        FactorKind::KFi => k_fi_for_rc(document.annex, document.reliability_class.number()),
        _ => None,
    }
}

/// 📖️ The annex value of `factor` (gamma, psi0, psi1, psi2) for one action id: gamma_G,sup of a permanent action, gamma_Q or the psi table row of the resolved category of a variable one (STR set B).
pub fn annex_for_action(document: &En1990Snapshot, factor: FactorKind, action_id: &str) -> Option<f64> {
    let domain = document.structure_kind.domain();
    let permanent = document.permanents.iter().any(|p| p.id == action_id);
    let variable = document.variables.iter().find(|v| v.id == action_id);
    let category = variable.map(|v| resolve_psi_category(document.annex, &v.category, document.altitude_m));
    match factor {
        FactorKind::Gamma if permanent => Some(gamma_g(document.annex, domain, FactorSet::StrB).0),
        FactorKind::Gamma => category.map(|c| gamma_q(document.annex, domain, FactorSet::StrB, &c)),
        FactorKind::Psi0 => category.and_then(|c| psi_lookup(document.annex, &c)).map(|r| r.psi_0),
        FactorKind::Psi1 => category.and_then(|c| psi_lookup(document.annex, &c)).map(|r| r.psi_1),
        FactorKind::Psi2 => category.and_then(|c| psi_lookup(document.annex, &c)).map(|r| r.psi_2),
        _ => None,
    }
}

/// 🎚️ Whether each row, once applied, really differs from the National Annex value of at least one target; a row set back to the annex value (the reset to NA) is applied but does not deviate.
pub fn deviations(document: &En1990Snapshot) -> Vec<bool> {
    verdicts(document)
        .into_iter()
        .zip(&document.factor_overrides)
        .map(|(verdict, row)| {
            verdict == Verdict::Applied
                && match row.factor {
                    FactorKind::Xi | FactorKind::KFi => !same_as_annex(row.value, annex_global(document, row.factor)),
                    factor => targets(document, row).iter().any(|id| !same_as_annex(row.value, annex_for_action(document, factor, id))),
                }
        })
        .collect()
}

/// 🔗️ The rows (index and verdict) of a gamma or psi factor that reach one action, in document order.
pub fn rows_for(document: &En1990Snapshot, action_id: &str) -> Vec<(usize, Verdict)> {
    verdicts(document)
        .into_iter()
        .enumerate()
        .filter(|(index, _)| {
            let row = &document.factor_overrides[*index];
            row.factor.per_action() && targets(document, row).iter().any(|id| id == action_id)
        })
        .collect()
}

/// 📖️ The annex value the row replaces, for the deviation text (the first target of a broad row); `None` for a target the annex has no single value for.
pub fn annex_value(document: &En1990Snapshot, row: &FactorOverride) -> Option<f64> {
    match row.factor {
        FactorKind::Xi | FactorKind::KFi => annex_global(document, row.factor),
        factor => targets(document, row).first().and_then(|id| annex_for_action(document, factor, id)),
    }
}

fn row_subject(_document: &En1990Snapshot, row: &FactorOverride, field: &str) -> SubjectRef {
    let label = copy(format!("Factor override {}", row.id), format!("Faktorüberschreibung {}", row.id));
    SubjectRef::new(&row.id, format!("factorOverrides[id={}].{field}", row.id), label)
}

fn q(value: f64) -> Quantity {
    q_dim(value)
}

/// ✅️ One check per override row: an applied row is a warning that names the deviation from the National Annex (value, annex value, justification); every refused row fails with a remedy that makes it applicable.
pub(super) fn push_factor_overrides(report: &mut CheckReport, document: &En1990Snapshot, index: usize) {
    let row = &document.factor_overrides[index];
    let verdict = verdicts(document)[index];
    let id = format!("en1990.override.{}", row.id);
    let clause = ClauseId::new("EN 1990", "§A1.1", "A1.1");
    let title = copy("Project factor override", "Projektbezogene Faktorüberschreibung");
    let annex_text = annex_value(document, row).map_or_else(|| "-".to_string(), |v| format!("{v:.4}"));
    let annex_de = semio_s_plugin_norm_compliance::german_number(&annex_text);
    let mut builder = CheckResult::assess(id, "EN 1990 Annex A1", clause, row_subject(document, row, "value"), title).annex(document.annex);
    let value_subject = row_subject(document, row, "value");
    match verdict {
        Verdict::Applied if !deviations(document)[index] => {
            builder = builder.informative(q(row.value)).explanation(copy(
                format!("{} on {} equals the National Annex value {annex_text}; the row has no effect.", row.factor, if row.target.trim().is_empty() { "all actions" } else { row.target.trim() }),
                format!("{} auf {} entspricht dem Wert des Nationalen Anhangs {annex_de}; die Zeile ist wirkungslos.", row.factor, if row.target.trim().is_empty() { "alle Einwirkungen" } else { row.target.trim() }),
            ));
        }
        Verdict::Applied => {
            let text = copy(
                format!("Deviates from the National Annex: {} on {} is {:.4} instead of {annex_text}. Justification: {}", row.factor, if row.target.trim().is_empty() { "all actions" } else { row.target.trim() }, row.value, row.justification.trim()),
                format!("Weicht vom Nationalen Anhang ab: {} auf {} ist {} statt {annex_de}. Begründung: {}", row.factor, if row.target.trim().is_empty() { "alle Einwirkungen" } else { row.target.trim() }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", row.value)), row.justification.trim()),
            );
            let forgotten = row.value == 0.0;
            builder = builder.informative(q(row.value)).status(if forgotten { CheckStatus::UnverifiedBasis } else { CheckStatus::Warning }).explanation(if forgotten { name_open_entries(&["value"], text) } else { text });
            if let Some(annex) = annex_value(document, row) {
                builder = builder.remedy(Remedy::exactly(value_subject, q(row.value), q(annex), copy(format!("Reset to the National Annex value {annex:.4} (or keep the override and its justification)."), format!("Auf den Wert des Nationalen Anhangs {} zurücksetzen (oder die Überschreibung samt Begründung beibehalten).", semio_s_plugin_norm_compliance::german_number(format_args!("{annex:.4}"))))));
            }
        }
        Verdict::Superseded => {
            builder = builder.informative(q(row.value)).status(CheckStatus::Warning).explanation(copy("A later row overrides the same factor on the same target; this row has no effect.", "Eine spätere Zeile überschreibt denselben Faktor am selben Ziel; diese Zeile ist wirkungslos.")).remedy(Remedy::one_of(row_subject(document, row, "factor"), FactorKind::ALL.iter().map(|k| k.to_string()).collect(), copy("Remove this row or give it a different factor or target.", "Diese Zeile entfernen oder anderen Faktor bzw. anderes Ziel wählen.")));
        }
        Verdict::NotAllowed => {
            let value = annex_value(document, row).unwrap_or(row.value);
            builder = builder.informative(q(row.value)).status(CheckStatus::Fail).explanation(copy(
                format!("The annex does not allow a project override of {}; the row is ignored.", row.factor),
                format!("Der Anhang erlaubt keine projektbezogene Überschreibung von {}; die Zeile wird ignoriert.", row.factor),
            )).remedy(Remedy::exactly(value_subject, q(row.value), q(value), copy(format!("Remove the row (annex value {value:.4})."), format!("Die Zeile entfernen (Anhangswert {}).", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.4}"))))));
        }
        Verdict::InvalidValue => {
            let (lo, hi) = match row.factor {
                FactorKind::Xi => (f64::MIN_POSITIVE, 1.0),
                FactorKind::Psi0 | FactorKind::Psi1 | FactorKind::Psi2 => (0.0, 1.0),
                _ => (f64::MIN_POSITIVE, f64::MAX),
            };
            let required = if row.value.is_finite() { row.value.clamp(lo, hi) } else { lo.max(0.0) };
            builder = builder.informative(q(row.value)).status(CheckStatus::Fail).explanation(copy(format!("{:.4} is not a valid {}.", row.value, row.factor), format!("{} ist kein gültiger Wert für {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", row.value)), row.factor))).remedy(Remedy::exactly(value_subject, q(row.value), q(required), copy(format!("Set the value to {required:.4} or choose another.", ), format!("Den Wert auf {} setzen oder einen anderen wählen.", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.4}"))))));
        }
        Verdict::MissingJustification => {
            builder = builder.informative(q(row.value)).status(CheckStatus::Fail).explanation(copy("A deviation from the National Annex needs a justification; the row is ignored.", "Eine Abweichung vom Nationalen Anhang braucht eine Begründung; die Zeile wird ignoriert.")).remedy(Remedy::one_of(row_subject(document, row, "justification"), vec!["justification".into()], copy("Enter the justification of the deviation.", "Die Begründung der Abweichung eintragen.")));
        }
        Verdict::UnknownTarget => {
            let options: Vec<String> = document.variables.iter().map(|v| v.id.clone()).chain(document.permanents.iter().map(|p| p.id.clone())).chain(document.variables.iter().map(|v| v.group.clone()).filter(|g| !g.is_empty())).collect();
            builder = builder.informative(q(row.value)).status(CheckStatus::Fail).explanation(copy(format!("Target {:?} matches no action, group or category.", row.target), format!("Ziel {:?} passt auf keine Einwirkung, Gruppe oder Kategorie.", row.target))).remedy(Remedy::one_of(row_subject(document, row, "target"), options, copy("Pick an action id, an exclusive group or a ψ category.", "Eine Einwirkungs-Id, Ausschlussgruppe oder ψ-Kategorie wählen.")));
        }
    }
    builder = builder.ndp(allowance_id(row.factor));
    report.push(builder.ndp_reads().build());
}
//#endregion 🔖️ComplianceReport
