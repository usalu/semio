//! 🎯️ EN 1997 design approach panel: the approach of the design (DA1 combinations, DA2, DA2*, DA3, GEO-3) chosen as rows, the partial factor sets of EN 1997-1 2.4.7.3.4 it combines, the design situation and the status of every verification of the report counted in words and glyphs.

use super::*;
use semio_s_artifact_norm_en1997_model::{ApproachChoice, SituationChoice};
use semio_s_plugin_norm_app_surface::blocks::token;
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_choice_rows, signature_field_rows, signature_table_row, ChoiceOption, ChoiceValue, SignatureGroup};
use semio_s_plugin_norm_compliance::CheckStatus;

type Combination = (&'static str, &'static str, &'static str, &'static str);

const COMBINATION_1: Combination = ("Combination 1 (STR and GEO)", "Kombination 1 (STR und GEO)", "A1 + M1 + R1", "Factors on actions; ground strength and resistance unfactored.");
const COMBINATION_2: Combination = ("Combination 2 (GEO)", "Kombination 2 (GEO)", "A2 + M2 + R1", "Factors on ground strength; actions of the geotechnical set.");

/// 🧭️ The combinations of partial factor sets one approach verifies (both of design approach 1, the named one first), as the standard names them (clause 2.4.7.3.4); no factor value is stated here, the values are the national annex parameters the checks read.
pub fn combinations(approach: ApproachChoice) -> Vec<Combination> {
    match approach {
        ApproachChoice::Da1Str => vec![COMBINATION_1, COMBINATION_2],
        ApproachChoice::Da1Geo => vec![COMBINATION_2, COMBINATION_1],
        ApproachChoice::Da2 => vec![("Single combination", "Einzige Kombination", "A1 + M1 + R2", "Factors on actions or their effects and on resistances.")],
        ApproachChoice::Da2Star => vec![("Single combination, effects factored", "Einzige Kombination, Beanspruchungen faktorisiert", "A1 + M1 + R2", "Partial factors on the effects of actions; resistance factored once.")],
        ApproachChoice::Da3 => vec![("Single combination", "Einzige Kombination", "A1* or A2 + M2 + R3", "Structural actions with set A1, geotechnical actions with set A2, ground strength with set M2.")],
        ApproachChoice::Geo3 => vec![("Single combination (GEO-3)", "Einzige Kombination (GEO-3)", "A2 + M2 + R3", "Slope and global stability verified with factored ground strength.")],
    }
}

/// 🏷️ English and German name of an approach.
pub fn approach_name(approach: ApproachChoice) -> (&'static str, &'static str) {
    match approach {
        ApproachChoice::Da1Str => ("DA1 · combination 1", "NV1 · Kombination 1"),
        ApproachChoice::Da1Geo => ("DA1 · combination 2", "NV1 · Kombination 2"),
        ApproachChoice::Da2 => ("DA2", "NV2"),
        ApproachChoice::Da2Star => ("DA2*", "NV2*"),
        ApproachChoice::Da3 => ("DA3", "NV3"),
        ApproachChoice::Geo3 => ("GEO-3", "GEO-3"),
    }
}

const APPROACHES: [ApproachChoice; 6] = [ApproachChoice::Da1Str, ApproachChoice::Da1Geo, ApproachChoice::Da2, ApproachChoice::Da2Star, ApproachChoice::Da3, ApproachChoice::Geo3];

/// 🔢️ The verifications of the report by status: pass, warning, unverified basis and fail counts.
pub fn status_counts(report: &CheckReport) -> (usize, usize, usize, usize) {
    let count = |wanted: CheckStatus| report.checks.iter().filter(|check| check.status == wanted).count();
    (count(CheckStatus::Pass), count(CheckStatus::Warning), count(CheckStatus::UnverifiedBasis), count(CheckStatus::Fail))
}

/// 🪟️ The design approach window: approach rows (the current one marked with ● and the word "selected"), its factor set combinations, the design situation rows and the status summary.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let current = cx.document.design_approach;
    let options: Vec<ChoiceOption> = APPROACHES.iter().map(|approach| {
        let (en, de) = approach_name(*approach);
        ChoiceOption { value: ChoiceValue::Text(token(approach)), en: en.into(), de: de.into(), detail: Some(combinations(*approach).iter().map(|(_, _, sets, _)| *sets).collect::<Vec<_>>().join(" / ")) }
    }).collect();
    let situations: Vec<ChoiceOption> = [(SituationChoice::Persistent, "Persistent", "Ständig"), (SituationChoice::Transient, "Transient", "Vorübergehend"), (SituationChoice::Accidental, "Accidental", "Außergewöhnlich")].iter().map(|(situation, en, de)| ChoiceOption { value: ChoiceValue::Text(token(situation)), en: (*en).into(), de: (*de).into(), detail: None }).collect();
    let combos: Vec<BuiltNode> = combinations(current).iter().enumerate().map(|(index, (en, de, sets, note))| signature_table_row(format!("{body_key}.combination.{index}"), &cx.say(en, de), &[(*sets).to_owned(), cx.say(note, &german_note(note))])).collect::<UiAssemblyResult<_>>()?;
    let (pass, warning, unverified, fail) = status_counts(cx.report);
    let glyphs = |status: CheckStatus, count: usize| format!("{} · {count}", semio_s_plugin_norm_app_surface::status_glyph_text(status, cx.locale));
    let summary = signature_table_row(format!("{body_key}.status"), &cx.say("Verifications", "Nachweise"), &[glyphs(CheckStatus::Pass, pass), glyphs(CheckStatus::Warning, warning), glyphs(CheckStatus::UnverifiedBasis, unverified), glyphs(CheckStatus::Fail, fail)])?;
    let (name_en, name_de) = approach_name(current);
    let groups = vec![
        SignatureGroup { key: format!("{body_key}.approach"), title: cx.say("Design approach (EN 1997-1, 2.4.7.3.4)", "Nachweisverfahren (EN 1997-1, 2.4.7.3.4)"), rows: signature_choice_rows(body_key, &sig, "designApproach", &options, &ChoiceValue::Text(token(&current)))? },
        SignatureGroup { key: format!("{body_key}.combinations"), title: cx.say("Partial factor sets of the approach", "Teilsicherheitssätze des Verfahrens"), rows: combos },
        SignatureGroup { key: format!("{body_key}.situation"), title: cx.say("Design situation (EN 1990, 6.4.3)", "Bemessungssituation (EN 1990, 6.4.3)"), rows: signature_choice_rows(body_key, &sig, "designSituation", &situations, &ChoiceValue::Text(token(&cx.document.design_situation)))? },
        SignatureGroup { key: format!("{body_key}.annex"), title: cx.say("Annex and category", "Anhang und Kategorie"), rows: signature_field_rows(body_key, &sig, &["annex".to_owned(), "geotechnicalCategory".to_owned()])? },
        SignatureGroup { key: format!("{body_key}.summary"), title: cx.say("Status", "Stand"), rows: vec![summary] },
    ];
    let alternative = cx.say(&format!("Approach {}: {} fails, {} on an unverified basis, {} warnings, {} passes in the current report.", cx.say(name_en, name_de), fail, unverified, warning, pass), &format!("Verfahren {}: {} nicht bestanden, {} auf ungeprüfter Grundlage, {} Warnungen, {} bestanden im aktuellen Bericht.", name_de, fail, unverified, warning, pass));
    render_signature_window(body_key, &cx.say("Design approach", "Nachweisverfahren"), &alternative, groups, &[], cx.controller, windows, cx.locale)
}

fn german_note(note: &str) -> String {
    match note {
        "Factors on actions; ground strength and resistance unfactored." => "Faktoren auf Einwirkungen; Bodenfestigkeit und Widerstand unfaktorisiert.",
        "Factors on ground strength; actions of the geotechnical set." => "Faktoren auf die Bodenfestigkeit; Einwirkungen des geotechnischen Satzes.",
        "Factors on actions or their effects and on resistances." => "Faktoren auf Einwirkungen oder deren Auswirkungen und auf Widerstände.",
        "Partial factors on the effects of actions; resistance factored once." => "Teilsicherheiten auf die Beanspruchungen; Widerstand einmal faktorisiert.",
        "Structural actions with set A1, geotechnical actions with set A2, ground strength with set M2." => "Tragwerkseinwirkungen mit Satz A1, geotechnische Einwirkungen mit Satz A2, Bodenfestigkeit mit Satz M2.",
        "Slope and global stability verified with factored ground strength." => "Böschungs- und Gesamtstandsicherheit mit abgeminderter Bodenfestigkeit nachgewiesen.",
        other => other,
    }
    .to_owned()
}
