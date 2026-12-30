//! 🌊️ EN 1998 design spectrum editor: the elastic and design response spectra of the site (EN 1998-1, 3.2.2) drawn by the scene with their table twin, the ground type, spectrum type and importance class (EN annex) or the subsoil combination (DE annex) as choice rows, the reference ground acceleration and the behaviour factor q of each system as editable rows, and the resulting corner periods, S_d(T1) and base shear in words.

use super::*;
use semio_s_artifact_norm_en1998_model::{DeGroundCombo, En1998Building, EnGroundType, EnSpectrumType, ImportanceClass};
use semio_s_artifact_norm_en1998_scene::response::{respond, site};
use semio_s_plugin_norm_app_surface::blocks::{group_row, token};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, signature_choice_rows, signature_field_rows, signature_table_row, ChoiceOption, ChoiceValue, SignatureGroup, SignatureSection};
use semio_s_plugin_norm_compliance::AnnexChoice;

fn option(value: String, en: &str, de: &str) -> ChoiceOption {
    ChoiceOption { value: ChoiceValue::Text(value), en: en.into(), de: de.into(), detail: None }
}

/// 🔘️ The ground types A to E of EN 1998-1 table 3.1.
pub fn ground_options() -> Vec<ChoiceOption> {
    [(EnGroundType::A, "A", "Rock"), (EnGroundType::B, "B", "Dense sand or stiff clay"), (EnGroundType::C, "C", "Medium dense sand or firm clay"), (EnGroundType::D, "D", "Loose sand or soft clay"), (EnGroundType::E, "E", "Alluvium over stiffer ground")]
        .iter()
        .map(|(ground, letter, text)| option(token(ground), &format!("Ground type {letter} · {text}"), &format!("Baugrundtyp {letter} · {}", german_ground(letter))))
        .collect()
}

fn german_ground(letter: &str) -> &'static str {
    match letter {
        "A" => "Fels",
        "B" => "Dichter Sand oder steifer Ton",
        "C" => "Mitteldichter Sand oder fester Ton",
        "D" => "Lockerer Sand oder weicher Ton",
        _ => "Alluvium über steiferem Boden",
    }
}

/// 🔘️ The spectrum types of EN 1998-1 3.2.2.2 and 3.2.2.3.
pub fn spectrum_options() -> Vec<ChoiceOption> {
    vec![option(token(&EnSpectrumType::Type1), "Type 1 spectrum", "Spektrum Typ 1"), option(token(&EnSpectrumType::Type2), "Type 2 spectrum", "Spektrum Typ 2")]
}

/// 🔘️ The importance classes I to IV (EN 1998-1, 4.2.5).
pub fn importance_options() -> Vec<ChoiceOption> {
    [(ImportanceClass::I, "I"), (ImportanceClass::Ii, "II"), (ImportanceClass::Iii, "III"), (ImportanceClass::Iv, "IV")].iter().map(|(class, name)| option(token(class), &format!("Importance class {name}"), &format!("Bedeutungskategorie {name}"))).collect()
}

/// 🔘️ The subsoil combinations of the German annex.
pub fn combination_options() -> Vec<ChoiceOption> {
    [DeGroundCombo::AR, DeGroundCombo::BR, DeGroundCombo::CR, DeGroundCombo::BT, DeGroundCombo::CT, DeGroundCombo::CS].iter().map(|combo| option(token(combo), &format!("Ground and subsoil class {}", combo.as_str()), &format!("Baugrund- und Untergrundklasse {}", combo.as_str()))).collect()
}

/// 🧮️ The design spectrum of the site as words: one row per parameter.
pub fn parameter_cells(cx: &Cx<'_>) -> Vec<(String, String)> {
    let params = site(cx.document);
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    vec![
        ("a_g".to_owned(), format!("{} m/s²", number(params.a_gr * params.gamma_i, 2))),
        ("S".to_owned(), number(params.s, 2)),
        ("T_B".to_owned(), format!("{} s", number(params.tb, 2))),
        ("T_C".to_owned(), format!("{} s", number(params.tc, 2))),
        ("T_D".to_owned(), format!("{} s", number(params.td, 2))),
        ("γ_I".to_owned(), number(params.gamma_i, 2)),
    ]
}

/// 🏢️ One building: its period and, per system, q, the design spectrum value and the base shear, with the editable behaviour factors.
fn building_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, open: bool) -> UiAssemblyResult<BuiltNode> {
    let number = &|value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let response = &respond(&site(cx.document), building);
    let mut rows: Vec<LazyRow<'_>> = vec![Box::new(move || signature_table_row(format!("{base}.period.{}", building.id), &format!("{} {}", cx.say("Building", "Gebäude"), building.id), &[format!("T₁ {} s", number(response.t1, 2)), format!("λ {}", number(response.lambda, 2))]))];
    rows.extend(building.systems.iter().filter_map(|system| response.systems.iter().find(|found| found.id == system.id).map(|found| Box::new(move || signature_table_row(format!("{base}.system.{}.{}", building.id, system.id), &format!("{} {}", cx.say("System", "System"), system.id), &[format!("q {}", number(found.q, 2)), format!("S_d(T₁) {} m/s²", number(found.s_d, 2)), format!("F_b {} kN", number(found.f_b / 1000.0, 0))])) as LazyRow<'_>)));
    rows.extend(lazy_fields(base, sig, building.systems.iter().map(|system| format!("buildings[id={}].systems[id={}].q0", building.id, system.id)).collect()));
    lazy_entry(sig, &format!("{base}.building.{}", building.id), format!("{} {}", cx.say("Building", "Gebäude"), building.id), open, &rows)
}

fn alternative(cx: &Cx<'_>) -> String {
    let params = site(cx.document);
    let number = |value: f64| semio_s_plugin_norm_app_surface::format_number(value, 2, cx.locale);
    cx.say(&format!("Design spectrum: a_g {} m/s², S {}, T_B {} s, T_C {} s, T_D {} s.", number(params.a_gr * params.gamma_i), number(params.s), number(params.tb), number(params.tc), number(params.td)), &format!("Bemessungsspektrum: a_g {} m/s², S {}, T_B {} s, T_C {} s, T_D {} s.", number(params.a_gr * params.gamma_i), number(params.s), number(params.tb), number(params.tc), number(params.td)))
}

/// 🪟️ The design spectrum window: the spectrum drawings of the scene with their table twin, the site choice rows of the annex in force, the corner parameters and one block per building with T₁, q and the base shear.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let is_en = cx.document.annex == AnnexChoice::En;
    let mut site_rows = Vec::new();
    if is_en {
        site_rows.push(group_row(format!("{body_key}.ground"), cx.say("Ground type (EN 1998-1, table 3.1)", "Baugrundtyp (EN 1998-1, Tabelle 3.1)"), true, signature_choice_rows(body_key, &sig, "site.enGroundType", &ground_options(), &ChoiceValue::Text(token(&cx.document.site.en_ground_type)))?)?);
        site_rows.push(group_row(format!("{body_key}.spectrum"), cx.say("Spectrum type", "Spektrumtyp"), true, signature_choice_rows(body_key, &sig, "site.enSpectrumType", &spectrum_options(), &ChoiceValue::Text(token(&cx.document.site.en_spectrum_type)))?)?);
        site_rows.extend(signature_field_rows(body_key, &sig, &["site.aGr".to_owned()])?);
    } else {
        site_rows.push(group_row(format!("{body_key}.combination"), cx.say("Subsoil combination (DIN EN 1998-1/NA)", "Untergrundkombination (DIN EN 1998-1/NA)"), true, signature_choice_rows(body_key, &sig, "site.deGroundCombo", &combination_options(), &ChoiceValue::Text(token(&cx.document.site.de_ground_combo)))?)?);
        site_rows.extend(signature_field_rows(body_key, &sig, &["site.sApR".to_owned()])?);
    }
    site_rows.push(group_row(format!("{body_key}.importance"), cx.say("Importance class", "Bedeutungskategorie"), true, signature_choice_rows(body_key, &sig, "site.importanceClass", &importance_options(), &ChoiceValue::Text(token(&cx.document.site.importance_class)))?)?);
    let corners: Vec<BuiltNode> = parameter_cells(cx).into_iter().map(|(name, value)| signature_table_row(format!("{body_key}.parameter.{name}"), &name, &[value])).collect::<UiAssemblyResult<_>>()?;
    let buildings = &cx.document.buildings;
    let sections = vec![
        SignatureGroup { key: format!("{body_key}.site"), title: cx.say("Site (EN 1998-1, 3.1 and 3.2)", "Standort (EN 1998-1, 3.1 und 3.2)"), rows: site_rows }.into(),
        SignatureGroup { key: format!("{body_key}.corners"), title: cx.say("Spectrum parameters", "Spektrumparameter"), rows: corners }.into(),
        SignatureSection::listed(format!("{body_key}.buildings"), cx.say("Behaviour factor q and base shear", "Verhaltensbeiwert q und Basisschub"), buildings.len(), |index| building_entry(cx, &sig, body_key, &buildings[index], index == 0)),
    ];
    let drawings = pick_diagrams(&semio_s_artifact_norm_en1998_scene::diagrams(cx.document, cx.report, None), &["spectra:", "plateau-de:"]);
    render_signature_window(body_key, &cx.say("Design spectrum", "Bemessungsspektrum"), &alternative(cx), sections, &drawings, cx.controller, windows, cx.locale)
}
