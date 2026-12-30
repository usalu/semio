//! 🧪️ Material, fatigue, fire and cold-formed catalogue-gap checks: grade, ductility and constants (EN 1993-1-1 3.2), constant-amplitude fatigue (EN 1993-1-9), LTB and bending with axial force in fire (EN 1993-1-2 4.2.3) and flange curling (EN 1993-1-3 5.4). See [`super`].

use super::*;
use semio_s_artifact_norm_en1993_model::{ColdFormedMember, FatigueDetail, FireExposure};

/// 📖️ One steel of Table 3.1: strength class and delivery condition, then f_y and f_u (N/mm²) up to 40 mm and above 40 up to 80 mm.
type Nominal = (&'static str, &'static str, [f64; 2], [f64; 2]);

/// 📖️ Table 3.1 of DIN EN 1993-1-1:2010-12, page 28 (reprint Nds. MBl. 37h/2012 page 32). Hollow sections NH and MH take the smaller value of EN 10210-1 and EN 10219-1; EN 10219-1 ends at 40 mm.
const NOMINAL: &[Nominal] = &[
    ("S235", "", [235.0, 360.0], [215.0, 360.0]),
    ("S275", "", [275.0, 430.0], [255.0, 410.0]),
    ("S355", "", [355.0, 490.0], [335.0, 470.0]),
    ("S450", "", [440.0, 550.0], [410.0, 550.0]),
    ("S275", "N", [275.0, 390.0], [255.0, 370.0]),
    ("S355", "N", [355.0, 490.0], [335.0, 470.0]),
    ("S420", "N", [420.0, 520.0], [390.0, 520.0]),
    ("S460", "N", [460.0, 540.0], [430.0, 540.0]),
    ("S275", "M", [275.0, 370.0], [255.0, 360.0]),
    ("S355", "M", [355.0, 470.0], [335.0, 450.0]),
    ("S420", "M", [420.0, 520.0], [390.0, 500.0]),
    ("S460", "M", [460.0, 540.0], [430.0, 530.0]),
    ("S235", "W", [235.0, 360.0], [215.0, 340.0]),
    ("S355", "W", [355.0, 490.0], [335.0, 490.0]),
    ("S460", "Q", [460.0, 570.0], [440.0, 550.0]),
    ("S235", "H", [235.0, 360.0], [215.0, 340.0]),
    ("S275", "H", [275.0, 430.0], [255.0, 410.0]),
    ("S355", "H", [355.0, 510.0], [335.0, 490.0]),
    ("S275", "NH", [275.0, 370.0], [255.0, 370.0]),
    ("S355", "NH", [355.0, 470.0], [335.0, 470.0]),
    ("S420", "NH", [420.0, 540.0], [390.0, 520.0]),
    ("S460", "NH", [460.0, 550.0], [430.0, 550.0]),
    ("S275", "MH", [275.0, 360.0], [255.0, 360.0]),
    ("S355", "MH", [355.0, 470.0], [335.0, 450.0]),
    ("S420", "MH", [420.0, 500.0], [390.0, 500.0]),
    ("S460", "MH", [460.0, 530.0], [430.0, 530.0]),
];

/// 🏷️ The row of [`NOMINAL`] a grade such as `S355J2`, `S355 M`, `S460QL` or `S355J2H` belongs to.
fn nominal(grade: &str) -> Option<Nominal> {
    let grade: String = grade.to_ascii_uppercase().split_whitespace().collect();
    let (class, condition) = (grade.get(..4)?, grade.get(4..)?);
    let hollow = condition.ends_with('H');
    let delivery = match (condition.chars().next(), hollow) {
        (Some('N'), true) => "NH",
        (Some('M'), true) => "MH",
        (_, true) => "H",
        (Some('N'), _) => "N",
        (Some('M'), _) => "M",
        (Some('Q'), _) => "Q",
        _ if condition.ends_with('W') => "W",
        _ => "",
    };
    NOMINAL.iter().find(|row| row.0 == class && row.1 == delivery).copied()
}

/// 📖️ f_u (N/mm²) of S355 to EN 10025-2 and EN 10025-5 before the corrigendum of 2009.
const S355_BEFORE_CORRIGENDUM: f64 = 510.0;

/// 📏️ The largest wall (m) of the sections whose members use the material.
fn thickest_wall(document: &En1993Snapshot, m: &SteelMaterial) -> f64 {
    document.members.iter().filter(|member| member.material_id == m.id || member.web_material_id == m.id).filter_map(|member| find_section(document, &member.section_id)).map(|s| s.tf.max(s.tw)).fold(0.0, f64::max)
}

fn material_subject(m: &SteelMaterial, leaf: &str, en: &str, de: &str) -> SubjectRef {
    SubjectRef::new(&m.id, format!("materials[id={}].{leaf}", m.id), loc(en, de))
}

fn check_grade(document: &En1993Snapshot, annex: AnnexChoice, m: &SteelMaterial, report: &mut CheckReport) {
    let Some((class, delivery, thin, thick)) = nominal(&m.grade) else { return };
    let name = format!("{class}{delivery}");
    let wall = thickest_wall(document, m);
    let [fy_n, mut fu_n] = if wall > governing_dimensions::STRENGTH_STEP { thick } else { thin }.map(|strength| strength * 1e6);
    let superseded = class == "S355" && matches!(delivery, "" | "W") && wall <= governing_dimensions::STRENGTH_STEP && m.fu > fu_n && m.fu <= S355_BEFORE_CORRIGENDUM * 1e6;
    if superseded {
        fu_n = S355_BEFORE_CORRIGENDUM * 1e6;
    }
    let range = if wall > governing_dimensions::STRENGTH_STEP { ("40 mm < t ≤ 80 mm", wall * 1e3) } else { ("t ≤ 40 mm", wall * 1e3) };
    let ratio = ((m.fy / fy_n).max(m.fu / fu_n) * 1e9).round() / 1e9;
    let mut b = CheckResult::assess(
        format!("en1993.3.2.1.grade.{}", m.id),
        "DIN EN 1993-1-1",
        ClauseId::new("EN 1993-1-1", "3", "3.2.1/Table 3.1"),
        material_subject(m, "fy", "Yield strength", "Streckgrenze"),
        loc("Strength against Table 3.1", "Festigkeit gegenüber Tabelle 3.1"),
    )
    .annex(annex)
    .ndp("ndp.en1993.v-010.1")
    .utilization(dimensionless(ratio), dimensionless(1.0))
    .explanation(loc(
        &format!("{name} ({}, thickest wall {:.0} mm): f_y={:.0} MPa against {:.0} MPa, f_u={:.0} MPa against {:.0} MPa; the declared strengths must not exceed Table 3.1.", range.0, range.1, m.fy / 1e6, fy_n / 1e6, m.fu / 1e6, fu_n / 1e6),
        &format!("{name} ({}, dickste Wand {:.0} mm): f_y={:.0} MPa gegenüber {:.0} MPa, f_u={:.0} MPa gegenüber {:.0} MPa; die angesetzten Festigkeiten dürfen Tabelle 3.1 nicht überschreiten.", range.0, range.1, m.fy / 1e6, fy_n / 1e6, m.fu / 1e6, fu_n / 1e6),
    ));
    if m.fy > fy_n {
        b = b.remedy(Remedy::at_most(material_subject(m, "fy", "Yield strength", "Streckgrenze"), stress_pa(m.fy), stress_pa(fy_n), loc(&format!("Reduce f_y to at most {:.0} MPa.", fy_n / 1e6), &format!("f_y auf höchstens {:.0} MPa verringern.", fy_n / 1e6))));
    }
    if m.fu > fu_n {
        b = b.remedy(Remedy::at_most(material_subject(m, "fu", "Ultimate strength", "Zugfestigkeit"), stress_pa(m.fu), stress_pa(fu_n), loc(&format!("Reduce f_u to at most {:.0} MPa.", fu_n / 1e6), &format!("f_u auf höchstens {:.0} MPa verringern.", fu_n / 1e6))));
    }
    let row = b.build();
    report.push(if superseded {
        forgotten_entries::held_open(row, "f_u=510 MPa was the value of S355 to EN 10025-2 before the corrigendum of 2009; Table 3.1 now gives 490 MPa, so net sections, bearing and welds count up to 4 % too much", "f_u=510 MPa galt für S355 nach EN 10025-2 vor der Berichtigung von 2009; Tabelle 3.1 gibt jetzt 490 MPa an, Nettoquerschnitte, Lochleibung und Schweißnähte zählen daher bis zu 4 % zu viel")
    } else if wall > 2.0 * governing_dimensions::STRENGTH_STEP {
        forgotten_entries::held_open(row, "Table 3.1 ends at 80 mm; take the strength of this thickness from the product standard", "Tabelle 3.1 endet bei 80 mm; die Festigkeit dieser Dicke der Produktnorm entnehmen")
    } else {
        row
    });
}

fn check_ductility(document: &En1993Snapshot, annex: AnnexChoice, m: &SteelMaterial, report: &mut CheckReport) {
    let ratio = m.fu / m.fy.max(1e-9);
    let limit = semio_s_plugin_norm_compliance::ndp_common("ndp.en1993.1-1.ductility.fu-fy");
    let certificate = document.material_ductility.iter().any(|d| d.material_id == m.id);
    let mut b = CheckResult::assess(
        format!("en1993.3.2.2.ductility.{}", m.id),
        "DIN EN 1993-1-1",
        ClauseId::new("EN 1993-1-1", "3", "3.2.2"),
        material_subject(m, "fu", "Ultimate strength", "Zugfestigkeit"),
        loc("Ductility f_u/f_y", "Duktilität f_u/f_y"),
    )
    .annex(annex)
    .ndp("ndp.en1993.v-011.1")
    .minimum(dimensionless(ratio), dimensionless(limit))
    .explanation(if certificate {
        loc(&format!("f_u/f_y={ratio:.3} against {limit:.2}; the elongation at failure and ε_u ≥ 15 ε_y follow from the ductility row of the material."), &format!("f_u/f_y={} gegenüber {}; Bruchdehnung und ε_u ≥ 15 ε_y folgen aus der Duktilitätszeile des Werkstoffs.", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.2}"))))
    } else {
        loc(&format!("f_u/f_y={ratio:.3} against {limit:.2}; the elongation at failure (15 %) and ε_u ≥ 15 ε_y cannot be checked, no ductility row (materialDuctility) names this material."), &format!("f_u/f_y={} gegenüber {}; die Bruchdehnung (15 %) und ε_u ≥ 15 ε_y sind nicht prüfbar, keine Duktilitätszeile (materialDuctility) nennt diesen Werkstoff.", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.2}"))))
    });
    if ratio < limit {
        b = b.remedy(Remedy::at_least(material_subject(m, "fu", "Ultimate strength", "Zugfestigkeit"), stress_pa(m.fu), stress_pa(limit * m.fy), loc(&format!("Choose a grade with f_u ≥ {:.0} MPa.", limit * m.fy / 1e6), &format!("Güte mit f_u ≥ {:.0} MPa wählen.", limit * m.fy / 1e6))));
    }
    report.push(b.build());
}

fn check_certificate(document: &En1993Snapshot, annex: AnnexChoice, m: &SteelMaterial, report: &mut CheckReport) {
    let Some(row) = document.material_ductility.iter().find(|d| d.material_id == m.id) else { return };
    let rule = semio_s_plugin_norm_compliance::ndp_common;
    let at = |leaf: &str, en: &str, de: &str| SubjectRef::new(&row.id, format!("materialDuctility[id={}].{leaf}", row.id), loc(en, de));
    if row.elongation > 0.0 {
        let limit = rule("ndp.en1993.1-1.ductility.elongation");
        let mut b = CheckResult::assess(format!("en1993.3.2.2.elongation.{}", row.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "3", "3.2.2"), at("elongation", "Elongation at failure", "Bruchdehnung"), loc("Elongation at failure", "Bruchdehnung"))
            .annex(annex)
            .ndp("ndp.en1993.v-011.1")
            .minimum(dimensionless(row.elongation), dimensionless(limit))
            .explanation(loc(&format!("Elongation at failure {:.1} % against {:.0} %.", row.elongation * 100.0, limit * 100.0), &format!("Bruchdehnung {} % gegenüber {:.0} %.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.elongation * 100.0)), limit * 100.0)));
        if row.elongation < limit {
            b = b.remedy(Remedy::at_least(at("elongation", "Elongation at failure", "Bruchdehnung"), dimensionless(row.elongation), dimensionless(limit), loc(&format!("Choose a material with an elongation of at least {:.0} %.", limit * 100.0), &format!("Einen Werkstoff mit mindestens {:.0} % Bruchdehnung wählen.", limit * 100.0))));
        }
        report.push(b.build());
    }
    if row.ultimate_strain > 0.0 && m.e_modulus > 0.0 {
        let required = rule("ndp.en1993.1-1.ductility.eps-u-factor") * m.fy / m.e_modulus;
        let mut b = CheckResult::assess(format!("en1993.3.2.2.strain.{}", row.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "3", "3.2.2"), at("ultimateStrain", "Ultimate strain", "Gleichmaßdehnung"), loc("Ultimate strain ε_u", "Gleichmaßdehnung ε_u"))
            .annex(annex)
            .ndp("ndp.en1993.v-011.1")
            .minimum(dimensionless(row.ultimate_strain), dimensionless(required))
            .explanation(loc(&format!("ε_u={:.4} against 15 ε_y={:.4} (ε_y=f_y/E={:.5}).", row.ultimate_strain, required, m.fy / m.e_modulus), &format!("ε_u={} gegenüber 15 ε_y={} (ε_y=f_y/E={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", row.ultimate_strain)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", required)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", m.fy / m.e_modulus)))));
        if row.ultimate_strain < required {
            b = b.remedy(Remedy::at_least(at("ultimateStrain", "Ultimate strain", "Gleichmaßdehnung"), dimensionless(row.ultimate_strain), dimensionless(required), loc(&format!("Choose a material with ε_u ≥ {required:.4}."), &format!("Einen Werkstoff mit ε_u ≥ {} wählen.", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.4}"))))));
        }
        report.push(b.build());
    }
}

fn check_constants(annex: AnnexChoice, m: &SteelMaterial, report: &mut CheckReport) {
    let g_nominal = m.e_modulus / (2.0 * (1.0 + 0.3));
    let deviation = ((m.e_modulus - 210.0e9).abs() / 210.0e9).max((m.g_modulus - g_nominal).abs() / g_nominal);
    let mut b = CheckResult::assess(
        format!("en1993.3.2.6.constants.{}", m.id),
        "DIN EN 1993-1-1",
        ClauseId::new("EN 1993-1-1", "3", "3.2.6"),
        material_subject(m, "eModulus", "Modulus of elasticity", "Elastizitätsmodul"),
        loc("Design values of the material constants", "Rechenwerte der Werkstoffkonstanten"),
    )
    .annex(annex)
    .ndp("ndp.en1993.v-013.1")
    .utilization(dimensionless(deviation), dimensionless(0.01))
    .explanation(loc(
        &format!("E={:.0} MPa (nominal 210000 MPa), G={:.0} MPa (E/(2(1+ν)) = {:.0} MPa with ν=0.3); largest deviation {:.2} % against the 1 % tolerance.", m.e_modulus / 1e6, m.g_modulus / 1e6, g_nominal / 1e6, deviation * 100.0),
        &format!("E={:.0} MPa (nominal 210000 MPa), G={:.0} MPa (E/(2(1+ν)) = {:.0} MPa mit ν=0,3); größte Abweichung {} % gegenüber der Toleranz 1 %.", m.e_modulus / 1e6, m.g_modulus / 1e6, g_nominal / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", deviation * 100.0))),
    ));
    if deviation > 0.01 {
        b = b.remedy(Remedy::one_of(material_subject(m, "eModulus", "Modulus of elasticity", "Elastizitätsmodul"), vec!["210000000000".into()], loc("Set E to 210000 MPa.", "E auf 210000 MPa setzen.")));
        b = b.remedy(Remedy::one_of(material_subject(m, "gModulus", "Shear modulus", "Schubmodul"), vec![format!("{:.0}", m.e_modulus / 2.6)], loc("Set G to E/2.6.", "G auf E/2,6 setzen.")));
    }
    report.push(b.build());
}

/// 🧪️ Appends the material grade, ductility and constants checks of every admitted carbon steel material.
pub(super) fn check_materials(document: &En1993Snapshot, annex: AnnexChoice, scope: Scope<'_>, report: &mut CheckReport) {
    for m in document.materials.iter().filter(|m| m.kind != semio_s_artifact_norm_en1993_model::MaterialKind::Stainless && scope.admits("vidMaterials", &m.id)) {
        check_grade(document, annex, m, report);
        check_ductility(document, annex, m, report);
        check_certificate(document, annex, m, report);
        check_constants(annex, m, report);
    }
}

/// 🔄️ Appends the constant-amplitude fatigue limit check (variable amplitude: informative ratio) of every admitted detail.
pub(super) fn check_fatigue(document: &En1993Snapshot, annex: AnnexChoice, scope: Scope<'_>, report: &mut CheckReport) {
    for fat in document.fatigue_details.iter().filter(|f| scope.admits("vidFatigue", &f.id)) {
        fatigue_limit(annex, fat, report);
    }
}

fn fatigue_limit(annex: AnnexChoice, fat: &FatigueDetail, report: &mut CheckReport) {
    let gmf = part_1_9::gamma_mf(fat.method, fat.consequence, annex);
    let delta_c = part_1_9::detail_category_pa(fat.category);
    let (delta_d, delta_l) = (clauses::fatigue_fire::delta_sigma_d(delta_c), clauses::fatigue_fire::delta_sigma_l(delta_c));
    let peak = fat.spectrum.iter().map(|b| b.delta_sigma).fold(0.0, f64::max);
    let below = fat.spectrum.iter().filter(|b| b.delta_sigma * gmf <= delta_l).count();
    let subject = |leaf: &str| SubjectRef::new(&fat.id, format!("fatigueDetails[id={}].{leaf}", fat.id), loc(&format!("Fatigue {}", fat.id), &format!("Ermüdung {}", fat.id)));
    let builder = CheckResult::assess(
        format!("en1993.1-9.6.cafl.{}", fat.id),
        "DIN EN 1993-1-9",
        ClauseId::new("EN 1993-1-9", "6", "6.3"),
        subject("category"),
        loc("Fatigue limit Δσ_D and cut-off Δσ_L of the S-N curve", "Dauerfestigkeit Δσ_D und Schwellenwert Δσ_L der Wöhlerlinie"),
    )
    .annex(annex)
    .ndps(&[part_1_9::gamma_mf_id(fat.method, fat.consequence)]);
    let (count, cycles_en) = (fat.spectrum.len(), "cycles");
    if count == 1 {
        let mut b = builder.utilization(stress_pa(peak * gmf), stress_pa(delta_d)).explanation(loc(
            &format!("Constant amplitude, γ_Ff·Δσ ≤ Δσ_D/γ_Mf: category Δσ_C={:.0} MPa, Δσ_D={:.1} MPa (5·10⁶ {cycles_en}), Δσ_L={:.1} MPa (10⁸ {cycles_en}), γ_Mf={gmf}, γ_Ff=1.0, range {:.1} MPa.", delta_c / 1e6, delta_d / 1e6, delta_l / 1e6, peak / 1e6),
            &format!("Konstante Amplitude, γ_Ff·Δσ ≤ Δσ_D/γ_Mf: Kerbfall Δσ_C={:.0} MPa, Δσ_D={} MPa (5·10⁶ Lastspiele), Δσ_L={} MPa (10⁸ Lastspiele), γ_Mf={}, γ_Ff=1,0, Schwingbreite {} MPa.", delta_c / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta_d / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta_l / 1e6)), german(gmf), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", peak / 1e6))),
        ));
        if peak * gmf > delta_d {
            let categories: Vec<String> = [80u8, 90, 100, 112, 125, 140, 160].iter().filter(|c| clauses::fatigue_fire::delta_sigma_d(part_1_9::detail_category_pa(**c)) >= peak * gmf).map(|c| c.to_string()).collect();
            if !categories.is_empty() {
                b = b.remedy(Remedy::one_of(subject("category"), categories.clone(), loc(&format!("Improve the detail category to one of: {}.", categories.join(", ")), &format!("Kerbfall verbessern auf eine von: {}.", categories.join(", ")))));
            }
            b = b.remedy(Remedy::at_most(subject(&format!("spectrum[id={}].deltaSigma", fat.spectrum[0].id)), stress_pa(peak), stress_pa(delta_d / gmf), loc(&format!("Or reduce the stress range to at most {:.1} MPa.", delta_d / gmf / 1e6), &format!("Oder die Schwingbreite auf höchstens {} MPa verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta_d / gmf / 1e6))))));
        }
        report.push(b.build());
    } else {
        report.push(
            builder
                .informative(dimensionless(peak * gmf / delta_d))
                .explanation(loc(
                    &format!("Variable amplitude: the limit Δσ_D does not decide, the damage sum of en1993.1-9.fat does. Ratio γ_Mf·Δσ_max/Δσ_D={:.3}; category Δσ_C={:.0} MPa, Δσ_D={:.1} MPa, Δσ_L={:.1} MPa, γ_Mf={gmf}; {below} of {count} bands at or below the cut-off.", peak * gmf / delta_d, delta_c / 1e6, delta_d / 1e6, delta_l / 1e6),
                    &format!("Veränderliche Amplitude: nicht Δσ_D, sondern die Schädigungssumme von en1993.1-9.fat entscheidet. Verhältnis γ_Mf·Δσ_max/Δσ_D={}; Kerbfall Δσ_C={:.0} MPa, Δσ_D={} MPa, Δσ_L={} MPa, γ_Mf={}; {below} von {count} Stufen auf oder unter dem Schwellenwert.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", peak * gmf / delta_d)), delta_c / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta_d / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta_l / 1e6)), german(gmf)),
                ))
                .build(),
        );
    }
}

/// 🔥 LTB resistance in fire (EN 1993-1-2 4.2.3.3) and bending with axial force (4.2.3.5) of one fire exposure, with the M_b,fi,θ,Rd(θ) curve.
#[derive(Clone, Debug)]
pub struct FireLtbSummary {
    pub theta_a: f64,
    pub k_y: f64,
    pub k_e: f64,
    pub lambda_lt: f64,
    pub chi_lt_fi: f64,
    pub m_fi_ed: f64,
    pub m_b_fi_rd: f64,
    pub n_fi_ed: f64,
    pub interaction_m_fi_ed: f64,
    pub eta_fi: f64,
    pub interaction: Option<(f64, f64)>,
    pub curve: Vec<(f64, f64)>,
    pub ndps: Vec<&'static str>,
}

/// 🔥 The fire LTB summary of `fire_id` for class 1 to 3 members with a bending moment; `None` otherwise.
pub fn fire_ltb_summary(document: &En1993Snapshot, fire_id: &str) -> Option<FireLtbSummary> {
    fire_summary_of(document, document.fire_exposures.iter().find(|f| f.id == fire_id)?)
}

fn fire_summary_of(document: &En1993Snapshot, fire: &FireExposure) -> Option<FireLtbSummary> {
    let member = document.members.iter().find(|m| m.id == fire.member_id)?;
    let section = find_section(document, &member.section_id)?;
    let material = find_material(document, &member.material_id)?;
    fire_summary_at(document, record_ndp_reads(|| fire_steel_temperature(document, fire)), member, section, material)
}

fn fire_summary_at(document: &En1993Snapshot, (theta_a, heating_reads): (f64, Vec<&'static str>), member: &SteelMember, section: &SteelSection, material: &SteelMaterial) -> Option<FireLtbSummary> {
    let (class, class_reads) = record_ndp_reads(|| part_1_1::section_class_fire(section, material.fy));
    let combos = combine_member_actions(document, &member.id);
    let rows = uls_rows(&combos);
    let my_ed = rows.iter().map(|r| r.action.my.abs()).fold(0.0, f64::max);
    if class > 3 || my_ed <= 0.0 {
        return None;
    }
    let w_y = part_1_1::bending_modulus_y(section, class, material.fy);
    let m_cr = member_m_cr(member, section, material, member.ltb_length.max(member.ltb_restraint_spacing));
    let lambda_lt = part_1_1::lambda_lt(w_y, material.fy, m_cr);
    let m_b = |theta: f64| clauses::fatigue_fire::m_b_fi_t_rd(part_1_2::chi_fi(lambda_lt, theta, material.fy), w_y, part_1_2::k_y_theta(theta), material.fy, 1.0);
    let ((k_y, k_e, chi_lt_fi, m_b_fi_rd), resistance_reads) = record_ndp_reads(|| (part_1_2::k_y_theta(theta_a), part_1_2::k_e_theta(theta_a), part_1_2::chi_fi(lambda_lt, theta_a, material.fy), m_b(theta_a)));
    let (eta_fi, eta_reads) = record_ndp_reads(|| fire_load_reduction(document, &member.id));
    let m_fi_ed = eta_fi * my_ed;
    let beta_m = match member.moment_diagram {
        semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform => 1.1,
        semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic => 1.3,
        _ => clauses::fatigue_fire::beta_m_end_moments(member.end_moment_ratio_psi),
    };
    let interaction_at = |n_fi_ed: f64, m_fi_ed: f64, mz_fi_ed: f64| {
        let (iy, iz) = (part_1_1::radius_of_gyration(section.iy, section.area), part_1_1::radius_of_gyration(section.iz, section.area));
        let (lambda_y, lambda_z) = (part_1_1::lambda_bar(member.buckling_length_y, iy, material.e_modulus, material.fy), part_1_1::lambda_bar(member.buckling_length_z, iz, material.e_modulus, material.fy));
        let (chi_y, chi_z) = (part_1_2::chi_fi(lambda_y, theta_a, material.fy), part_1_2::chi_fi(lambda_z, theta_a, material.fy));
        let shift = (k_y / k_e.max(1e-9)).sqrt();
        let (area, fy) = (section.area, material.fy);
        let k_y_int = clauses::fatigue_fire::k_fire(clauses::fatigue_fire::mu_y_fire(beta_m, lambda_y, shift), n_fi_ed, chi_y, area, k_y, fy, 1.0, 3.0);
        let k_lt_int = clauses::fatigue_fire::k_fire(clauses::fatigue_fire::mu_lt_fire(lambda_z * shift, beta_m), n_fi_ed, chi_z, area, k_y, fy, 1.0, 1.0);
        let m_rd_lt = m_b(theta_a);
        let w_z = if class <= 2 { section.w_pl_z } else { section.w_el_z };
        let k_z_int = clauses::fatigue_fire::k_fire(clauses::fatigue_fire::mu_z_fire(beta_m, lambda_z * shift), n_fi_ed, chi_z, area, k_y, fy, 1.0, 3.0);
        let weak = if mz_fi_ed > 0.0 { k_z_int * mz_fi_ed / (w_z * k_y * fy) } else { 0.0 };
        clauses::fatigue_fire::bending_axial_fire(n_fi_ed, chi_y.min(chi_z) * area * k_y * fy, chi_z * area * k_y * fy, m_fi_ed, m_rd_lt, k_y_int, k_lt_int, weak)
    };
    let governing = governing_row(&combos, "uls", |r| if r.action.n > 0.0 { let (a, b) = interaction_at(eta_fi * r.action.n, eta_fi * r.action.my.abs(), eta_fi * r.action.mz.abs()); a.max(b) } else { 0.0 }).filter(|r| r.action.n > 0.0);
    let (n_fi_ed, interaction_m_fi_ed, interaction_mz_fi_ed) = governing.map_or((0.0, 0.0, 0.0), |r| (eta_fi * r.action.n, eta_fi * r.action.my.abs(), eta_fi * r.action.mz.abs()));
    let interaction = governing.map(|_| interaction_at(n_fi_ed, interaction_m_fi_ed, interaction_mz_fi_ed));
    Some(FireLtbSummary { theta_a, k_y, k_e, lambda_lt, chi_lt_fi, m_fi_ed, m_b_fi_rd, n_fi_ed, interaction_m_fi_ed, eta_fi, interaction, curve: (1..=50).map(|i| (20.0 * i as f64, m_b(20.0 * i as f64))).collect(), ndps: [class_reads, heating_reads, resistance_reads, uls_ndps(&combos), eta_reads].concat() })
}

/// 🔥 The cheapest lever that makes `passes` hold: the design temperature down to the heating of the protection, or else a thicker protection (bisection up to 80 mm); `None` when neither suffices.
fn fire_remedy(document: &En1993Snapshot, fire: &FireExposure, passes: impl Fn(&FireLtbSummary) -> bool) -> Option<Remedy> {
    let with = |design_temperature: f64, protection_thickness: f64| fire_summary_of(document, &FireExposure { design_temperature, protection_thickness, ..fire.clone() });
    let holds = |design_temperature: f64, protection_thickness: f64| with(design_temperature, protection_thickness).is_some_and(|s| passes(&s));
    with(fire.design_temperature, fire.protection_thickness)?;
    let heating = with(20.0, fire.protection_thickness)?.theta_a;
    if fire.design_temperature > heating {
        if !holds(heating, fire.protection_thickness) {
            return None;
        }
        let (mut ok, mut bad) = (heating, fire.design_temperature);
        for _ in 0..60 {
            let mid = 0.5 * (ok + bad);
            if holds(mid, fire.protection_thickness) { ok = mid } else { bad = mid }
        }
        let allowed = (ok * 10.0).floor() / 10.0;
        return Some(Remedy::at_most(
            SubjectRef::new(&fire.id, format!("fireExposures[id={}].designTemperature", fire.id), loc(&format!("Fire {}", fire.id), &format!("Brand {}", fire.id))),
            temperature_c(fire.design_temperature),
            temperature_c(allowed),
            loc(&format!("Limit the design steel temperature to {allowed:.1} °C."), &format!("Bemessungstemperatur des Stahls auf {} °C begrenzen.", semio_s_plugin_norm_compliance::german_number(format_args!("{allowed:.1}")))),
        ));
    }
    const MAX_THICKNESS: f64 = 0.080;
    if !holds(fire.design_temperature, MAX_THICKNESS) {
        return None;
    }
    let (mut bad, mut ok) = (fire.protection_thickness, MAX_THICKNESS);
    for _ in 0..60 {
        let mid = 0.5 * (ok + bad);
        if holds(fire.design_temperature, mid) { ok = mid } else { bad = mid }
    }
    let required = (ok * 1e5).ceil() / 1e5;
    Some(Remedy::at_least(
        SubjectRef::new(&fire.id, format!("fireExposures[id={}].protectionThickness", fire.id), loc("Fire protection thickness", "Brandschutzdicke")),
        length_m(fire.protection_thickness),
        length_m(required),
        loc(&format!("Increase the fire protection to at least {:.1} mm.", required * 1e3), &format!("Brandschutz auf mindestens {} mm verstärken.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", required * 1e3)))),
    ))
}

/// 🧩️ The plan of several changes that makes `passes` hold together where none does alone: the fewest equal restraint distances, not below 0.5 m, with which a steel temperature within reach of 80 mm of protection suffices, the protection for that temperature and the design temperature it allows; empty when no such plan exists.
fn fire_plan(document: &En1993Snapshot, fire: &FireExposure, member: &SteelMember, section: &SteelSection, material: &SteelMaterial, passes: impl Fn(&FireLtbSummary) -> bool) -> Vec<Remedy> {
    const SHORTEST: f64 = 0.5;
    const MAX_THICKNESS: f64 = 0.080;
    let steel = |design_temperature: f64, protection_thickness: f64| fire_steel_temperature(document, &FireExposure { design_temperature, protection_thickness, ..fire.clone() });
    let (coolest, present) = (steel(20.0, MAX_THICKNESS.max(fire.protection_thickness)), steel(fire.design_temperature, fire.protection_thickness));
    let governing = member.ltb_length.max(member.ltb_restraint_spacing);
    let distances = (1..=64).map(|fields| (governing / f64::from(fields) * 100.0).floor() / 100.0).take_while(|distance| *distance >= SHORTEST);
    for distance in distances {
        let held = SteelMember { ltb_length: member.ltb_length.min(distance), ltb_restraint_spacing: member.ltb_restraint_spacing.min(distance), ..member.clone() };
        let holds = |theta: f64| fire_summary_at(document, (theta, Vec::new()), &held, section, material).is_some_and(|s| passes(&s));
        if !holds(coolest) {
            continue;
        }
        let (mut enough, mut too_hot) = (coolest, present);
        for _ in 0..40 {
            let middle = 0.5 * (enough + too_hot);
            if holds(middle) { enough = middle } else { too_hot = middle }
        }
        let allowed = (enough * 10.0).floor() / 10.0;
        let (mut too_thin, mut thick) = (fire.protection_thickness, MAX_THICKNESS.max(fire.protection_thickness));
        if steel(20.0, too_thin) <= allowed {
            thick = too_thin;
        } else {
            for _ in 0..40 {
                let middle = 0.5 * (too_thin + thick);
                if steel(20.0, middle) <= allowed { thick = middle } else { too_thin = middle }
            }
            thick = (thick * 1e4).ceil() / 1e4;
        }
        let design = fire.design_temperature.min(allowed);
        if !holds(steel(design, thick)) {
            continue;
        }
        let at_fire = |field: &str| SubjectRef::new(&fire.id, format!("fireExposures[id={}].{field}", fire.id), loc(&format!("Fire {}", fire.id), &format!("Brand {}", fire.id)));
        let restraint = |field: &str, current: f64| {
            Remedy::at_most(
                subject_member(member, &format!("members[id={}].{field}", member.id)),
                length_m(current),
                length_m(distance),
                loc(
                    &format!("Combined plan: lateral restraints that also act in fire at most every {distance:.2} m (currently {current:.2} m)."),
                    &format!("Gemeinsame Änderung: auch im Brandfall wirksame seitliche Halterungen höchstens alle {} m (aktuell {} m).", semio_s_plugin_norm_compliance::german_number(format_args!("{distance:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{current:.2}"))),
                ),
            )
        };
        let mut plan: Vec<Remedy> = [("ltbLength", member.ltb_length), ("ltbRestraintSpacing", member.ltb_restraint_spacing)].into_iter().filter(|(_, current)| *current > distance).map(|(field, current)| restraint(field, current)).collect();
        if thick > fire.protection_thickness {
            plan.push(Remedy::at_least(
                at_fire("protectionThickness"),
                length_m(fire.protection_thickness),
                length_m(thick),
                loc(&format!("Combined plan: fire protection of at least {:.1} mm.", thick * 1e3), &format!("Gemeinsame Änderung: Brandschutz von mindestens {} mm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", thick * 1e3)))),
            ));
        }
        if fire.design_temperature > design {
            plan.push(Remedy::at_most(
                at_fire("designTemperature"),
                temperature_c(fire.design_temperature),
                temperature_c(design),
                loc(&format!("Combined plan: design steel temperature of at most {design:.1} °C."), &format!("Gemeinsame Änderung: Bemessungstemperatur des Stahls höchstens {} °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{design:.1}")))),
            ));
        }
        if plan.len() > 1 {
            let paths: Vec<String> = plan.iter().map(|remedy| remedy.target.path.clone()).collect();
            plan.iter_mut().for_each(|remedy| remedy.options = paths.clone());
        }
        return plan;
    }
    Vec::new()
}

/// 🩹️ The changes that make `passes` hold: the temperature or the protection of [`fire_remedy`], or else, at the present temperature, the longest sufficient restraint distance and the catalogue sections, or else the plan of [`fire_plan`]; an advice when that fails too.
fn fire_remedies(document: &En1993Snapshot, fire: &FireExposure, passes: impl Fn(&FireLtbSummary) -> bool) -> Vec<Remedy> {
    const SHORTEST: f64 = 0.1;
    if let Some(remedy) = fire_remedy(document, fire, &passes) {
        return vec![remedy];
    }
    let Some(member) = document.members.iter().find(|m| m.id == fire.member_id) else { return Vec::new() };
    let (Some(section), Some(material)) = (find_section(document, &member.section_id), find_material(document, &member.material_id)) else { return Vec::new() };
    let heated = record_ndp_reads(|| fire_steel_temperature(document, fire));
    let holds = |member: &SteelMember, section: &SteelSection| fire_summary_at(document, heated.clone(), member, section, material).is_some_and(|s| passes(&s));
    let restrained = |distance: f64| SteelMember { ltb_length: member.ltb_length.min(distance), ltb_restraint_spacing: member.ltb_restraint_spacing.min(distance), ..member.clone() };
    let path = |field: &str| format!("members[id={}].{field}", member.id);
    let governing = member.ltb_length.max(member.ltb_restraint_spacing);
    let mut remedies = Vec::new();
    if governing > SHORTEST && holds(&restrained(SHORTEST), section) {
        let (mut enough, mut too_long) = (SHORTEST, governing);
        for _ in 0..40 {
            let middle = 0.5 * (enough + too_long);
            if holds(&restrained(middle), section) { enough = middle } else { too_long = middle }
        }
        let distance = (enough * 100.0).floor() / 100.0;
        let fields: Vec<(&str, f64)> = [("ltbLength", member.ltb_length), ("ltbRestraintSpacing", member.ltb_restraint_spacing)].into_iter().filter(|(_, current)| *current > distance).collect();
        let paths: Vec<String> = if fields.len() > 1 { fields.iter().map(|(field, _)| path(field)).collect() } else { Vec::new() };
        remedies.extend(fields.iter().map(|(field, current)| Remedy {
            options: paths.clone(),
            ..Remedy::at_most(
                subject_member(member, &path(field)),
                length_m(*current),
                length_m(distance),
                loc(
                    &format!("Provide lateral restraints that also act in fire at most every {distance:.2} m (currently {current:.2} m)."),
                    &format!("Auch im Brandfall wirksame seitliche Halterungen höchstens alle {} m anordnen (aktuell {} m).", semio_s_plugin_norm_compliance::german_number(format_args!("{distance:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{current:.2}"))),
                ),
            )
        }));
    }
    let sections: Vec<String> = rolled_heb_catalogue().into_iter().filter(|candidate| candidate.id != section.id && holds(member, candidate)).map(|candidate| candidate.id).collect();
    let target = subject_member(member, &path("sectionId"));
    if !sections.is_empty() {
        let names = sections.join(", ");
        remedies.push(Remedy::one_of(target, sections, loc(&format!("Select a section that carries the fire actions at the present steel temperature: {names}."), &format!("Querschnitt wählen, der die Brandeinwirkungen bei der vorhandenen Stahltemperatur trägt: {names}."))));
    } else if remedies.is_empty() {
        remedies = fire_plan(document, fire, member, section, material, &passes);
    }
    if remedies.is_empty() {
        let target = subject_member(member, &path("sectionId"));
        remedies.push(Remedy::advisory(target, loc("No single change is sufficient, and neither are closer restraints together with thicker fire protection: combine a stronger section, closer restraints and thicker fire protection, or reduce the actions.", "Keine einzelne Änderung reicht aus, auch nicht engere Halterungen zusammen mit dickerem Brandschutz: stärkeren Querschnitt, engere Halterungen und dickeren Brandschutz kombinieren oder die Einwirkungen verringern.")));
    }
    remedies
}

/// 🔥 Appends the LTB and the bending with axial force checks in fire of every admitted fire exposure.
pub(super) fn check_fire(document: &En1993Snapshot, annex: AnnexChoice, scope: Scope<'_>, report: &mut CheckReport) {
    for fire in document.fire_exposures.iter().filter(|f| scope.admits("vidFire", &f.id)) {
        let Some(s) = fire_ltb_summary(document, &fire.id) else { continue };
        let subject = || SubjectRef::new(&fire.id, format!("fireExposures[id={}].designTemperature", fire.id), loc(&format!("Fire {}", fire.id), &format!("Brand {}", fire.id)));
        let mut b = CheckResult::assess(
            format!("en1993.1-2.4.2.3.ltb.{}", fire.id),
            "DIN EN 1993-1-2",
            ClauseId::new("EN 1993-1-2", "4", "4.2.3.3"),
            subject(),
            loc("Lateral-torsional buckling in fire", "Biegedrillknicken im Brandfall"),
        )
        .annex(annex)
        .ndp("ndp.en1993.v-607.1")
        .ndps(&s.ndps)
        .utilization(moment_nm(s.m_fi_ed), moment_nm(s.m_b_fi_rd))
        .explanation(loc(
            &format!("M_fi,Ed={:.2}·M_Ed={:.1} kNm, M_b,fi,t,Rd=χ_LT,fi·W_y·k_y,θ·f_y={:.1} kNm (θ_a={:.0} °C, k_y,θ={:.3}, k_E,θ={:.3}, λ̄_LT={:.3}, χ_LT,fi={:.3}).", s.eta_fi, s.m_fi_ed / 1e3, s.m_b_fi_rd / 1e3, s.theta_a, s.k_y, s.k_e, s.lambda_lt, s.chi_lt_fi),
            &format!("M_fi,Ed={}·M_Ed={} kNm, M_b,fi,t,Rd=χ_LT,fi·W_y·k_y,θ·f_y={} kNm (θ_a={:.0} °C, k_y,θ={}, k_E,θ={}, λ̄_LT={}, χ_LT,fi={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", s.eta_fi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.m_fi_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.m_b_fi_rd / 1e3)), s.theta_a, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", s.k_y)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", s.k_e)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", s.lambda_lt)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", s.chi_lt_fi))),
        ));
        if s.m_fi_ed > s.m_b_fi_rd {
            b = fire_remedies(document, fire, |s| s.m_fi_ed <= s.m_b_fi_rd).into_iter().fold(b, |b, remedy| b.remedy(remedy));
        }
        report.push(b.build());
        let Some((eq_a, eq_b)) = s.interaction else { continue };
        let utilisation = eq_a.max(eq_b);
        let mut b = CheckResult::assess(
            format!("en1993.1-2.4.2.3.int.{}", fire.id),
            "DIN EN 1993-1-2",
            ClauseId::new("EN 1993-1-2", "4", "4.2.3.5"),
            subject(),
            loc("Bending and axial compression in fire", "Biegung und Druckkraft im Brandfall"),
        )
        .annex(annex)
        .ndp("ndp.en1993.v-608.1")
        .ndps(&s.ndps)
        .utilization(dimensionless(utilisation), dimensionless(1.0))
        .explanation(loc(
            &format!("Eq. 4.21a={eq_a:.3}, Eq. 4.21b={eq_b:.3} for N_fi,Ed={:.1} kN and M_fi,Ed={:.1} kNm at θ_a={:.0} °C (β_M of Figure 4.2 from the moment diagram, bending about both axes).", s.n_fi_ed / 1e3, s.interaction_m_fi_ed / 1e3, s.theta_a),
            &format!("Gl. 4.21a={}, Gl. 4.21b={} für N_fi,Ed={} kN und M_fi,Ed={} kNm bei θ_a={:.0} °C (β_M nach Bild 4.2 aus dem Momentenverlauf, Biegung um beide Achsen).", semio_s_plugin_norm_compliance::german_number(format_args!("{eq_a:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eq_b:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.n_fi_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.interaction_m_fi_ed / 1e3)), s.theta_a),
        ));
        if utilisation > 1.0 {
            b = fire_remedies(document, fire, |s| s.interaction.is_some_and(|(a, b)| a.max(b) <= 1.0)).into_iter().fold(b, |b, remedy| b.remedy(remedy));
        }
        report.push(forgotten_entries::held_open(
            b.build(),
            "not checked here: buckling with twist under this axial force together with bending, and bending about the weak axis",
            "hier nicht nachgewiesen: Knicken mit Verdrehung unter dieser Normalkraft zusammen mit Biegung sowie Biegung um die schwache Achse",
        ));
    }
}

fn curling(annex: AnnexChoice, cf: &ColdFormedMember, report: &mut CheckReport) {
    let e = clauses::stability::e_steel() * 1e6;
    let z = cf.web_height / 2.0;
    let u = clauses::cold_formed::flange_curling(cf.flange_stress, cf.flange_width, e, cf.thickness, z);
    let limit = 0.05 * cf.web_height;
    let subject = || SubjectRef::new(&cf.id, format!("coldFormedMembers[id={}].flangeWidth", cf.id), loc("Flange width", "Flanschbreite"));
    let mut b = CheckResult::assess(
        format!("en1993.1-3.5.4.curl.{}", cf.id),
        "DIN EN 1993-1-3",
        ClauseId::new("EN 1993-1-3", "5", "5.4"),
        subject(),
        loc("Flange curling", "Gurtkrümmung"),
    )
    .annex(annex)
    .ndp("ndp.en1993.v-252.1")
    .utilization(length_m(u), length_m(limit))
    .explanation(loc(
        &format!("u=2σ_a²·b_s⁴/(E²·t²·z)={:.3} mm (σ_a={:.0} MPa, b_s={:.0} mm, t={:.2} mm, z={:.0} mm) against 5 % of the depth = {:.2} mm.", u * 1e3, cf.flange_stress / 1e6, cf.flange_width * 1e3, cf.thickness * 1e3, z * 1e3, limit * 1e3),
        &format!("u=2σ_a²·b_s⁴/(E²·t²·z)={} mm (σ_a={:.0} MPa, b_s={:.0} mm, t={} mm, z={:.0} mm) gegenüber 5 % der Querschnittshöhe = {} mm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", u * 1e3)), cf.flange_stress / 1e6, cf.flange_width * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cf.thickness * 1e3)), z * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", limit * 1e3))),
    ));
    if u > limit {
        let b_s = cf.flange_width * (limit / u).powf(0.25);
        b = b.remedy(Remedy::at_most(subject(), length_m(cf.flange_width), length_m(b_s), loc(&format!("Reduce the flange width to at most {:.0} mm or add an edge stiffener.", b_s * 1e3), &format!("Flanschbreite auf höchstens {:.0} mm verringern oder einen Randsteifen anordnen.", b_s * 1e3))));
    }
    report.push(b.build());
}

/// 🥫️ Appends the flange curling check of every admitted cold-formed member that carries a flange stress.
pub(super) fn check_cold_formed(document: &En1993Snapshot, annex: AnnexChoice, scope: Scope<'_>, report: &mut CheckReport) {
    for cf in document.cold_formed_members.iter().filter(|c| scope.admits("vidColdFormed", &c.id)) {
        if cf.flange_stress > 0.0 && cf.flange_width > 0.0 && cf.web_height > 0.0 && cf.thickness > 0.0 {
            curling(annex, cf, report);
        }
    }
}

#[cfg(test)]
mod grade_tests {
    use super::*;

    /// 📖️ Printed rows of Table 3.1 by the way a grade is written.
    #[test]
    fn a_grade_finds_its_row_of_table_3_1() {
        for (grade, thin, thick) in [("S355J2", [355.0, 490.0], [335.0, 470.0]), ("s355 ml", [355.0, 470.0], [335.0, 450.0]), ("S275N", [275.0, 390.0], [255.0, 370.0]), ("S460QL1", [460.0, 570.0], [440.0, 550.0]), ("S355J2H", [355.0, 510.0], [335.0, 490.0]), ("S355J2W", [355.0, 490.0], [335.0, 490.0]), ("S235JR", [235.0, 360.0], [215.0, 360.0])] {
            let row = nominal(grade).expect(grade);
            assert_eq!((row.2, row.3), (thin, thick), "{grade}");
        }
        for grade in ["1.4301", "S460", "S3", ""] {
            assert!(nominal(grade).is_none(), "{grade}");
        }
    }
}
