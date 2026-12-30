//! 🛡️ EN 1990 reliability panel (Annex B and C): the consequence class CC, the reliability class RC with its K_FI and target β, the reference period T and the computed β against the target, each choice and number committed with `setField`, a K_FI project value with `insertItem` where the annex allows one. The drawing is the β against K_FI diagram with its text alternative and table twin; the verdict names its state in a glyph and a word.

use super::combination_matrix::{diagram_set, project_value_word, OverrideDraft};
use super::{choice_row, insert_row, number_row, remove_row, table_row, Cx, BODY_RELIABILITY};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1990_checks::{check_reliability_index_for, k_fi_for_rc, phi_cdf, target_reliability_index_for, FactorSet};
use semio_s_artifact_norm_en1990_inferences::factor_overrides::allowed;
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, FactorKind};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, status_word};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, UnitDisplay};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus, ReliabilityClass};

/// 🔢️ The target reliability index of a class over the reference period (Table B2 against T), `None` outside RC1 to RC3.
pub fn target_beta(rc: u8, reference_period_years: f64) -> Option<f64> {
    target_reliability_index_for(rc, reference_period_years)
}

/// 🚦️ The status of the report check `en1990.annex-c.beta`, so the panel never calls a β compliant that the report rests on an unverified target.
pub fn verdict(document: &En1990Snapshot) -> CheckStatus {
    check_reliability_index_for(document.beta_computed, document.consequence_class, document.reliability_class.number(), document.reference_period_years, document.annex).status
}

fn consequence_rows(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let classes = [
        (1u8, "CC1", cx.say("low consequence for loss of human life; economic, social or environmental consequences small", "geringe Folgen für Menschenleben; wirtschaftliche, soziale oder umweltbezogene Folgen gering")),
        (2, "CC2", cx.say("medium consequence for loss of human life; consequences considerable", "mittlere Folgen für Menschenleben; Folgen beträchtlich")),
        (3, "CC3", cx.say("high consequence for loss of human life; consequences very great", "hohe Folgen für Menschenleben; Folgen sehr groß")),
    ];
    classes.into_iter().map(|(number, label, detail)| choice_row(cx, &format!("reliability.cc.{number}"), label, &detail, "consequenceClass", UiValue::Number(f64::from(number)), document.consequence_class == number)).collect()
}

/// 🔢️ The K_FI the combinations use for a class under the annex of the document.
fn class_k_fi(document: &En1990Snapshot, class: ReliabilityClass) -> f64 {
    k_fi_for_rc(document.annex, class.number()).unwrap_or(1.0)
}

fn reliability_rows(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    ReliabilityClass::ALL
        .into_iter()
        .map(|class| {
            let number = class.number();
            let k_fi = class_k_fi(document, class);
            let target = target_beta(number, document.reference_period_years).map_or_else(|| "–".to_owned(), |target| cx.number(target, 2));
            let detail = format!("K_FI = {} · β {} {} (T = {} a)", cx.number(k_fi, 2), cx.say("target", "Zielwert"), target, cx.number(document.reference_period_years, 1));
            choice_row(cx, &format!("reliability.rc.{number}"), &format!("RC{number}"), &detail, "reliabilityClass", ui_value_text(&format!("RC{number}"))?, document.reliability_class == class)
        })
        .collect()
}

fn k_fi_rows(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    for class in ReliabilityClass::ALL {
        let marker = if document.reliability_class == class { "●" } else { "○" };
        rows.push(table_row(format!("reliability.kfi.{}", class.number()), &format!("{marker} RC{}", class.number()), &[format!("K_FI = {}", cx.number(class_k_fi(document, class), 2))])?);
    }
    let found = document.factor_overrides.iter().enumerate().find(|(_, row)| row.factor == FactorKind::KFi && row.target.is_empty());
    match found {
        Some((index, row)) => {
            rows.push(number_row(cx, "reliability.kfi.override", &format!("K_FI † {}", project_value_word(cx, document, FactorKind::KFi)), &format!("factorOverrides[id={}].value", row.id), row.value, &UnitDisplay::plain(), 2, Some((0.5, 2.0)))?);
            rows.extend(remove_row(cx, "reliability.kfi.override.remove", &cx.say("K_FI back to the class value", "K_FI zurück auf den Klassenwert"), "factorOverrides", index)?);
        }
        None if !allowed(document.annex, FactorKind::KFi) => rows.push(info_row("reliability.kfi.override.refused", &cx.say("Project value of K_FI", "Projektwert für K_FI"), Some(cx.say("not allowed; K_FI follows the class", "nicht erlaubt; K_FI folgt der Klasse")))?),
        None => {
            let draft = OverrideDraft::new(FactorKind::KFi, "", class_k_fi(document, document.reliability_class), cx.say("Set in the reliability panel", "Im Zuverlässigkeitspanel gesetzt"));
            rows.extend(insert_row(cx, "reliability.kfi.override.add", &cx.say("Override K_FI", "K_FI überschreiben"), "factorOverrides", document.factor_overrides.len(), Some(draft.value()?))?);
        }
    }
    Ok(rows)
}

fn index_rows(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let target = target_beta(document.reliability_class.number(), document.reference_period_years);
    let mut rows = vec![number_row(cx, "reliability.beta", "β (Annex C)", "betaComputed", document.beta_computed, &plain, 2, Some((0.0, 10.0)))?];
    rows.push(info_row("reliability.target", &cx.say("Target β of the declared class", "Zielwert β der gewählten Klasse"), Some(target.map_or_else(|| "–".to_owned(), |target| cx.number(target, 2))))?);
    let failure = format!("{:.2e}", phi_cdf(-document.beta_computed));
    rows.push(info_row("reliability.pf", "P_f = Φ(−β)", Some(cx.say(&failure, &semio_s_plugin_norm_compliance::german_number(&failure))))?);
    let state = verdict(document);
    rows.push(info_row("reliability.verdict", &cx.say("Verdict", "Bewertung"), Some(status_word(state, cx.locale)))?);
    Ok(rows)
}

/// 🧱️ The groups of the window in the order of Annex B: consequence class, reliability class, reference period, reliability index, K_FI.
pub fn groups(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let years = UnitDisplay::plain();
    let period = vec![
        number_row(cx, "reliability.period", &cx.say("Reference period T [a]", "Bezugszeitraum T [a]"), "referencePeriodYears", document.reference_period_years, &years, 1, Some((0.1, 1000.0)))?,
        number_row(cx, "reliability.life", &cx.say("Design working life [a]", "Nutzungsdauer [a]"), "designWorkingLifeYears", document.design_working_life_years, &years, 1, Some((0.1, 1000.0)))?,
    ];
    Ok(vec![
        SignatureGroup { key: "reliability.cc".into(), title: cx.say("Consequence class CC (B3.1, Table B1)", "Schadensfolgeklasse CC (B3.1, Tabelle B1)"), rows: consequence_rows(cx, document)? },
        SignatureGroup { key: "reliability.rc".into(), title: cx.say("Reliability class RC (B3.2, Table B2)", "Zuverlässigkeitsklasse RC (B3.2, Tabelle B2)"), rows: reliability_rows(cx, document)? },
        SignatureGroup { key: "reliability.period".into(), title: cx.say("Reference period (B3.2)", "Bezugszeitraum (B3.2)"), rows: period },
        SignatureGroup { key: "reliability.index".into(), title: cx.say("Reliability index β (Annex C)", "Zuverlässigkeitsindex β (Anhang C)"), rows: index_rows(cx, document)? },
        SignatureGroup { key: "reliability.kfi".into(), title: cx.say("Factor K_FI (B3.3, Table B3)", "Faktor K_FI (B3.3, Tabelle B3)"), rows: k_fi_rows(cx, document)? },
    ])
}

/// 🪟️ The reliability panel body.
pub fn render(cx: &Cx, document: &En1990Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let class = document.reliability_class.number();
    let target = target_beta(class, document.reference_period_years);
    let target_text = target.map_or_else(|| "–".to_owned(), |target| cx.number(target, 2));
    let k_fi = semio_s_artifact_norm_en1990_inferences::context_for(document, FactorSet::StrB).map_or(1.0, |ctx| ctx.k_fi);
    let alternative = cx.say(
        &format!("CC{} and RC{class} with K_FI {}; computed β {} against the target β {target_text} over T = {} a.", document.consequence_class, cx.number(k_fi, 2), cx.number(document.beta_computed, 2), cx.number(document.reference_period_years, 1)),
        &format!("CC{} und RC{class} mit K_FI {}; berechnetes β {} gegenüber dem Zielwert β {target_text} über T = {} a.", document.consequence_class, cx.number(k_fi, 2), cx.number(document.beta_computed, 2), cx.number(document.reference_period_years, 1)),
    );
    let drawings = pick_diagrams(&diagram_set(document, report), &["beta-k-fi:", "reliability:"]);
    render_signature_window(BODY_RELIABILITY, &cx.say("Reliability: CC, RC, β target and K_FI", "Zuverlässigkeit: CC, RC, Zielwert β und K_FI"), &alternative, groups(cx, document)?, &drawings, cx.controller, windows, cx.locale)
}
