//! 🧷️ Restraint checks: M_cr of the actual supports, springs and load height by finite elements and the resulting M_b,Rd (6.3.2), the general method (6.3.4) and the stable length next to a plastic hinge (6.3.5.3). See [EN 1993-1-1](https://eurocodes.jrc.ec.europa.eu/).

use super::*;
use crate::clauses::mcr_fe::{mcr_fe, BeamProps, Load, McrResult, Restraints, Support, SOLVED};
use crate::clauses::stability as st;
use semio_s_artifact_norm_en1993_model::Restraint;
use std::sync::Arc;

const ELEMENTS: usize = 40;

/// 🪜️ Torsional springs tried for the remedy, from the entered one or [`SOFTEST_SPRING`] upwards, each 1.6 times the one before (up to about 0.75 MN·m/m without an entered one); without a sufficient one among them no spring is proposed.
const SPRING_STEPS: i32 = 20;

/// 🪶️ The first spring tried when none is entered, in N·m per metre and radian.
const SOFTEST_SPRING: f64 = 100.0;

struct Context<'a> {
    restraint: &'a Restraint,
    member: &'a SteelMember,
    section: &'a SteelSection,
    material: &'a SteelMaterial,
}

fn subject(r: &Restraint, field: &str, en: &str, de: &str) -> SubjectRef {
    SubjectRef::new(&r.id, format!("restraints[id={}].{field}", r.id), loc(en, de))
}

fn supports(r: &Restraint, l: f64) -> Vec<Support> {
    let end = |kind: &str, x: f64| if kind == "fixed" { Support::fixed(x) } else { Support::fork(x) };
    let mut out = vec![end(r.start_support.as_str(), 0.0), end(r.end_support.as_str(), l)];
    let x = r.intermediate_position * 1e3;
    if x > 0.0 && x < l {
        out.push(Support::fork(x));
    }
    out
}

fn mcr_run(c: &Context<'_>, torsional_spring: f64) -> Option<(f64, Arc<Option<McrResult>>)> {
    use semio_s_artifact_norm_en1993_model::RestraintDistribution as Distribution;
    let (r, m, s, mat) = (c.restraint, c.member, c.section, c.material);
    let l = m.length * 1e3;
    let props = BeamProps { l, e: mat.e_modulus / 1e6, g: mat.g_modulus / 1e6, iz: s.iz * 1e12, it: s.it * 1e12, iw: s.iw * 1e18 };
    let sprung = r.lateral_spring_stiffness > 0.0 && r.lateral_spring_position > 0.0 && r.lateral_spring_position < m.length;
    let (spring_x, spring_k) = if sprung { (r.lateral_spring_position * 1e3, r.lateral_spring_stiffness / 1e3) } else { (0.0, 0.0) };
    let (shape, start, end, line_load) = match r.load_distribution {
        Distribution::Udl => (0.0, 0.0, 0.0, 1.0),
        Distribution::Linear => (1.0, 1.0, m.end_moment_ratio_psi, 0.0),
        _ => (1.0, 1.0, 1.0, 0.0),
    };
    let zg = r.load_height * 1e3;
    let fixed = |kind: &str| f64::from(u8::from(kind == "fixed"));
    let key = [l, props.e, props.g, props.iz, props.it, props.iw, zg, torsional_spring, spring_x, spring_k, r.intermediate_position, end, shape, fixed(r.start_support.as_str()), fixed(r.end_support.as_str())].map(f64::to_bits);
    let solved = SOLVED.shared(key, || {
        let restraints = Restraints { supports: supports(r, l), torsional_spring_per_length: torsional_spring, lateral_springs: if sprung { vec![(spring_x, spring_k)] } else { Vec::new() } };
        let moment = |x: f64| if line_load > 0.0 { x * (l - x) / 2.0 } else { start + (end - start) * x / l };
        mcr_fe(&props, &Load { moment: &moment, line_load: &|_: f64| line_load, zg }, &restraints, ELEMENTS)
    });
    let peak = if line_load > 0.0 { l * l / 8.0 } else { 1.0 };
    solved.is_some().then_some((peak, solved))
}

fn mcr_nm(c: &Context<'_>, torsional_spring: f64) -> Option<f64> {
    mcr_run(c, torsional_spring).and_then(|(peak, run)| (*run).as_ref().map(|run| run.lambda * peak / 1e3))
}

fn alpha_lt(s: &SteelSection) -> f64 {
    st::ltb_alpha_table_6_4(s.kind != semio_s_artifact_norm_en1993_model::SectionKind::WeldedI, s.kind == semio_s_artifact_norm_en1993_model::SectionKind::WeldedI, s.h / s.b.max(1e-9))
}

fn resisting_modulus(c: &Context<'_>) -> f64 {
    let class = part_1_1::section_class_rolled_i(c.section, c.material.fy);
    part_1_1::bending_modulus_y(c.section, class, c.material.fy)
}

fn m_b_rd(c: &Context<'_>, mcr: f64, m_ed: f64, gm1: f64) -> (f64, f64, f64) {
    let (s, mat) = (c.section, c.material);
    let w = resisting_modulus(c);
    let lambda = st::lambda_lt_from_mcr(w * 1e9, mat.fy / 1e6, mcr * 1e3);
    let chi = st::chi_lt_general(lambda, alpha_lt(s), m_ed * 1e3, mcr * 1e3);
    (chi * w * mat.fy / gm1, chi, lambda)
}

fn check_mcr(annex: AnnexChoice, params: AnnexParams, c: &Context<'_>, report: &mut CheckReport) -> Option<f64> {
    let r = c.restraint;
    if r.design_moment <= 0.0 || c.member.length <= 0.0 {
        return None;
    }
    let mcr = mcr_nm(c, r.torsional_spring)?;
    let ((rd, chi, lambda), reads) = record_ndp_reads(|| m_b_rd(c, mcr, r.design_moment, params.gamma_m1));
    let closed = st::mcr_closed_form(c.material.e_modulus / 1e6, c.material.g_modulus / 1e6, c.section.iz * 1e12, c.section.it * 1e12, c.section.iw * 1e18, c.member.length * 1e3, 1.0, 1.0, st::c1_end_moments(c.member.end_moment_ratio_psi), 0.0, 0.0) / 1e3;
    let explanation = loc(
        &format!("M_cr by Hermite finite elements ({ELEMENTS} elements)={:.1} kNm for the supports {} and {}, intermediate x={:.2} m, spring c_θ={:.0} N, load height {:.0} mm; closed form with C_1 of the end moments {:.1} kNm; λ̄_LT={lambda:.3}, χ_LT={chi:.3}, M_b,Rd={:.1} kNm (W_el), M_Ed={:.1} kNm.", mcr / 1e3, choice_en(r.start_support), choice_en(r.end_support), r.intermediate_position, r.torsional_spring, r.load_height * 1e3, closed / 1e3, rd / 1e3, r.design_moment / 1e3),
        &format!("M_cr mit Hermite-Finiten-Elementen ({ELEMENTS} Elemente)={} kNm für die Lagerungen {} und {}, Zwischenlager x={} m, Drehbettung c_θ={:.0} N, Lastangriff {:.0} mm; Näherung mit C_1 der Randmomente {} kNm; λ̄_LT={}, χ_LT={}, M_b,Rd={} kNm (W_el), M_Ed={} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", mcr / 1e3)), choice_de(r.start_support), choice_de(r.end_support), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", r.intermediate_position)), r.torsional_spring, r.load_height * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", closed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{lambda:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{chi:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", r.design_moment / 1e3))),
    );
    let mut b = CheckResult::assess(format!("en1993.1-1.6.3.2.mcrfe.{}", r.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "6", "6.3.2.2"), subject(r, "startSupport", "Support", "Lagerung"), loc("Lateral-torsional buckling with the actual supports and restraints", "Biegedrillknicken mit den tatsächlichen Lagerungen und Halterungen"))
        .annex(annex)
        .ndp(AnnexParams::GAMMA_M1)
        .ndp("ndp.en1993.v-113b.1")
        .ndps(&reads)
        .utilization(moment_nm(r.design_moment), moment_nm(rd))
        .explanation(explanation);
    if r.design_moment > rd {
        let first = r.torsional_spring.max(SOFTEST_SPRING);
        let enough = (0..SPRING_STEPS).map(|step| (first * 1.6_f64.powi(step)).ceil()).find(|&spring| mcr_nm(c, spring).is_some_and(|m| r.design_moment <= m_b_rd(c, m, r.design_moment, params.gamma_m1).0));
        if let Some(spring) = enough {
            b = b.remedy(Remedy::at_least(subject(r, "torsionalSpring", "Torsional spring", "Drehbettung"), force_n(r.torsional_spring), force_n(spring), loc(&format!("Provide a continuous torsional restraint of at least {spring:.0} N (N·m/m)."), &format!("Kontinuierliche Drehbettung von mindestens {spring:.0} N (N·m/m) vorsehen."))));
        }
        b = b
            .remedy(Remedy::at_most(subject(r, "designMoment", "Design moment", "Bemessungsmoment"), moment_nm(r.design_moment), moment_nm(rd), loc(&format!("Or limit M_y,Ed to at most {:.1} kNm.", rd / 1e3), &format!("Oder M_y,Ed auf höchstens {} kNm begrenzen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e3))))));
    }
    report.push(b.build());
    Some(mcr)
}

fn check_general(annex: AnnexChoice, params: AnnexParams, c: &Context<'_>, mcr: f64, report: &mut CheckReport) {
    let (r, s, mat) = (c.restraint, c.section, c.material);
    if r.general_method != 1 || r.design_moment <= 0.0 {
        return;
    }
    let fy = mat.fy / 1e6;
    let ((a_res, w), section_reads) = record_ndp_reads(|| {
        let class = part_1_1::section_class_rolled_i(s, mat.fy);
        (if class == 4 { part_1_1::effective_area_class4(s, mat.fy) } else { s.area }, resisting_modulus(c))
    });
    let (n_rk, m_rk) = (a_res * 1e6 * fy, w * 1e9 * fy);
    let alpha_ult = st::alpha_ult_k_linear(r.design_axial, n_rk, r.design_moment * 1e3, m_rk, 0.0, 1.0);
    let ncr_z = st::n_cr(mat.e_modulus / 1e6 * s.iz * 1e12, c.member.buckling_length_z * 1e3);
    let alpha_cr_op = 1.0 / (r.design_axial.abs() / ncr_z + r.design_moment / mcr);
    let (g, method_reads) = record_ndp_reads(|| {
        let alpha = if r.design_axial.abs() > 0.0 { alpha_lt(s).max(st::curve_table_6_2(st::BucklingSectionKind::RolledI, false, s.h * 1e3, s.b * 1e3, s.tf * 1e3, fy).alpha()) } else { alpha_lt(s) };
        st::general_method_6_3_4(alpha_ult, alpha_cr_op, alpha, params.gamma_m1)
    });
    let explanation = loc(
        &format!("α_ult,k={alpha_ult:.3} (N_Rk={:.0} kN, M_Rk={:.1} kNm), α_cr,op={alpha_cr_op:.3} (1/α_cr,op = N/N_cr,z + M/M_cr), λ̄_op={:.3}, χ_op={:.3}; utilisation γ_M1/(χ_op α_ult,k)={:.3}.", n_rk / 1e3, m_rk / 1e6, g.lambda_op, g.chi_op, g.utilisation),
        &format!("α_ult,k={} (N_Rk={:.0} kN, M_Rk={} kNm), α_cr,op={} (1/α_cr,op = N/N_cr,z + M/M_cr), λ̄_op={}, χ_op={}; Ausnutzung γ_M1/(χ_op α_ult,k)={}.", semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_ult:.3}")), n_rk / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rk / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_cr_op:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", g.lambda_op)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", g.chi_op)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", g.utilisation))),
    );
    let mut b = CheckResult::assess(format!("en1993.1-1.6.3.4.general.{}", r.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "6", "6.3.4"), subject(r, "generalMethod", "General method", "Allgemeines Verfahren"), loc("General method for lateral and lateral-torsional buckling", "Allgemeines Verfahren für Knicken und Biegedrillknicken"))
        .annex(annex)
        .ndp(AnnexParams::GAMMA_M1)
        .ndp("ndp.en1993.v-123.1")
        .ndps(&section_reads)
        .ndps(&method_reads)
        .utilization(dimensionless(g.utilisation), dimensionless(1.0))
        .explanation(explanation);
    if g.utilisation > 1.0 {
        let allowed = r.design_moment / g.utilisation;
        b = b.remedy(Remedy::at_most(subject(r, "designMoment", "Design moment", "Bemessungsmoment"), moment_nm(r.design_moment), moment_nm(allowed), loc(&format!("Limit M_y,Ed to at most {:.1} kNm.", allowed / 1e3), &format!("M_y,Ed auf höchstens {} kNm begrenzen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", allowed / 1e3))))));
    }
    report.push(forgotten_entries::open(b, g.utilisation <= 1.0, &[forgotten_entries::restraint_axial(r)]).build());
}

fn stable_length(c: &Context<'_>) -> (f64, f64) {
    let (r, s, mat) = (c.restraint, c.section, c.material);
    let c1 = st::c1_end_moments(c.member.end_moment_ratio_psi);
    (st::plastic_hinge_stable_length((s.iz / s.area).sqrt() * 1e3, r.design_axial.abs(), s.area * 1e6, c1, s.w_pl_y * 1e9, s.it * 1e12, mat.fy / 1e6) / 1e3, c1)
}

/// 🧷️ Conditions of the plastic global analysis (EN 1993-1-1 5.6, V-029): class 1 at the hinges (5.6(2)), a restraint at the hinge location and the stable length L_m between hinge and next restraint (5.6(3), 6.3.5.3, Eq. 6.67); the verdict is the largest of the section class and the hinge-to-restraint distance over L_m, so 1 is the limit; without a restraint row that gives the hinge distance the row has an unverified basis and names the missing input.
fn check_plastic_analysis(document: &En1993Snapshot, annex: AnnexChoice, scope: Scope<'_>, report: &mut CheckReport) {
    for member in document.members.iter().filter(|m| m.analysis == semio_s_artifact_norm_en1993_model::AnalysisKind::Plastic && scope.admits("plasticAnalysis", &m.id)) {
        let (Some(section), Some(material)) = (document.sections.iter().find(|s| s.id == member.section_id), document.materials.iter().find(|m| m.id == member.material_id)) else { continue };
        let (class, class_reads) = record_ndp_reads(|| part_1_1::section_class_rolled_i(section, material.fy));
        let subject = || subject_member(member, &format!("members[id={}].analysis", member.id));
        let builder = CheckResult::assess(format!("en1993.5.6.plastic.{}", member.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "5", "5.6"), subject(), loc("Plastic global analysis conditions", "Voraussetzungen der plastischen Schnittgrößenermittlung")).annex(annex);
        let (hinge, length_reads): (Vec<(&Restraint, f64)>, _) = record_ndp_reads(|| document.restraints.iter().filter(|r| r.member_id == member.id && r.hinge_to_restraint > 0.0).map(|r| (r, stable_length(&Context { restraint: r, member, section, material }).0)).collect());
        let Some((worst, l_m)) = hinge.iter().copied().max_by(|a, b| (a.0.hinge_to_restraint / a.1).total_cmp(&(b.0.hinge_to_restraint / b.1))) else {
            report.push(builder.explanation(loc("No restraint row gives the distance from the plastic hinge to the next restraint; the restraint at the hinge and the stable length L_m are not verified.", "Keine Halterungszeile gibt den Abstand vom Fließgelenk zur nächsten Halterung an; Halterung am Gelenk und stabile Länge L_m sind nicht nachgewiesen.")).status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).build());
            continue;
        };
        let ratio = worst.hinge_to_restraint / l_m;
        let mut b = builder.ndps(&class_reads).ndps(&length_reads).utilization(dimensionless((class as f64).max(ratio)), dimensionless(1.0)).explanation(loc(
            &format!("Class {class} at the hinge (class 1 required), hinge to restraint {:.2} m against L_m={l_m:.2} m (restraint {}).", worst.hinge_to_restraint, worst.id),
            &format!("Klasse {class} am Gelenk (Klasse 1 gefordert), Fließgelenk bis Halterung {} m gegen L_m={} m (Halterung {}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", worst.hinge_to_restraint)), semio_s_plugin_norm_compliance::german_number(format_args!("{l_m:.2}")), worst.id),
        ));
        if ratio > 1.0 {
            b = b.remedy(Remedy::at_most(SubjectRef::new(&worst.id, format!("restraints[id={}].hingeToRestraint", worst.id), loc("Hinge to restraint", "Fließgelenk bis Halterung")), length_m(worst.hinge_to_restraint), length_m(l_m), loc(&format!("Place the next restraint within {l_m:.2} m of the hinge."), &format!("Nächste Halterung innerhalb von {} m vom Fließgelenk anordnen.", semio_s_plugin_norm_compliance::german_number(format_args!("{l_m:.2}"))))));
        }
        report.push(forgotten_entries::open(b, class == 1 && ratio <= 1.0, &[forgotten_entries::restraint_axial(worst)]).build());
    }
}

fn check_stable_length(annex: AnnexChoice, c: &Context<'_>, report: &mut CheckReport) {
    let r = c.restraint;
    if r.hinge_to_restraint <= 0.0 {
        return;
    }
    let ((l_m, c1), reads) = record_ndp_reads(|| stable_length(c));
    let [i_z, axial, bending] = st::stable_length_rows();
    let explanation = loc(
        &format!("L_m={i_z} i_z/√(N_Ed/({axial} A)+W_pl,y²/({bending} C_1² A I_T)(f_y/235)²)={l_m:.2} m (C_1={c1:.3}); distance from the plastic hinge to the next restraint {:.2} m.", r.hinge_to_restraint),
        &format!("L_m={} i_z/√(N_Ed/({} A)+W_pl,y²/({} C_1² A I_T)(f_y/235)²)={} m (C_1={}); Abstand vom Fließgelenk zur nächsten Halterung {} m.", german(i_z), german(axial), german(bending), semio_s_plugin_norm_compliance::german_number(format_args!("{l_m:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{c1:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", r.hinge_to_restraint))),
    );
    let mut b = CheckResult::assess(format!("en1993.1-1.6.3.5.lm.{}", r.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "6", "6.3.5.3"), subject(r, "hingeToRestraint", "Hinge to restraint", "Fließgelenk bis Halterung"), loc("Stable length next to a plastic hinge", "Stabile Länge neben einem Fließgelenk"))
        .annex(annex)
        .ndps(&reads)
        .utilization(length_m(r.hinge_to_restraint), length_m(l_m))
        .explanation(explanation);
    if r.hinge_to_restraint > l_m {
        b = b.remedy(Remedy::at_most(subject(r, "hingeToRestraint", "Hinge to restraint", "Fließgelenk bis Halterung"), length_m(r.hinge_to_restraint), length_m(l_m), loc(&format!("Place the next restraint within {l_m:.2} m of the hinge."), &format!("Nächste Halterung innerhalb von {} m vom Fließgelenk anordnen.", semio_s_plugin_norm_compliance::german_number(format_args!("{l_m:.2}"))))));
    }
    report.push(forgotten_entries::open(b, r.hinge_to_restraint <= l_m, &[forgotten_entries::restraint_axial(r)]).build());
}

/// 🧷️ The checks of one restraint row that rest on M_cr.
fn check_lateral(annex: AnnexChoice, params: AnnexParams, context: &Context<'_>, report: &mut CheckReport) {
    if let Some(mcr) = check_mcr(annex, params, context, report) {
        check_general(annex, params, context, mcr, report);
    }
}

/// 🧷️ Appends the restraint checks of every admitted restraint row.
pub fn check_restraints(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    for restraint in document.restraints.iter().filter(|r| scope.admits("restraints", &r.id)) {
        let Some(member) = document.members.iter().find(|m| m.id == restraint.member_id) else { continue };
        let (Some(section), Some(material)) = (document.sections.iter().find(|s| s.id == member.section_id), document.materials.iter().find(|m| m.id == member.material_id)) else { continue };
        let context = Context { restraint, member, section, material };
        let from = report.checks.len();
        check_lateral(annex, params, &context, report);
        if restraint.load_height == 0.0 && restraint.load_distribution == semio_s_artifact_norm_en1993_model::RestraintDistribution::Udl && report.checks.iter().skip(from).any(stand_ins::holds) {
            let raised = Restraint { load_height: section.h / 2.0, ..restraint.clone() };
            let mut twin = CheckReport::default();
            record_ndp_reads(|| check_lateral(annex, params, &Context { restraint: &raised, member, section, material }, &mut twin));
            stand_ins::compare(report, from, &twin.checks, &stand_ins::load_height(&restraint.id));
        }
        check_stable_length(annex, &context, report);
    }
    check_plastic_analysis(document, annex, scope, report);
}

/// 🧷️ M_cr by finite elements, χ_LT and the mode shape of one restraint row for the scene diagrams (N·m, m, rad).
#[derive(Clone, Debug)]
pub struct RestraintSummary {
    pub restraint_id: String,
    pub mcr: f64,
    pub lambda_lt: f64,
    pub chi_lt: f64,
    pub alpha_lt: f64,
    pub m_ed: f64,
    pub m_b_rd: f64,
    pub stations: Vec<f64>,
    pub mode_v: Vec<f64>,
    pub mode_phi: Vec<f64>,
}

/// 🧷️ The M_cr, χ_LT and mode shape summary of a restraint, `None` without member data or design moment.
pub fn restraint_summary(document: &En1993Snapshot, restraint_id: &str) -> Option<RestraintSummary> {
    let restraint = document.restraints.iter().find(|r| r.id == restraint_id)?;
    let member = document.members.iter().find(|m| m.id == restraint.member_id)?;
    let section = document.sections.iter().find(|s| s.id == member.section_id)?;
    let material = document.materials.iter().find(|m| m.id == member.material_id)?;
    if restraint.design_moment <= 0.0 || member.length <= 0.0 {
        return None;
    }
    let params = AnnexParams::for_choice(document.annex);
    let context = Context { restraint, member, section, material };
    let (peak, solved) = mcr_run(&context, restraint.torsional_spring)?;
    let run = (*solved).as_ref()?;
    let mcr = run.lambda * peak / 1e3;
    let (m_b_rd, chi_lt, lambda_lt) = m_b_rd(&context, mcr, restraint.design_moment, params.gamma_m1);
    Some(RestraintSummary {
        restraint_id: restraint.id.clone(),
        mcr,
        lambda_lt,
        chi_lt,
        alpha_lt: alpha_lt(section),
        m_ed: restraint.design_moment,
        m_b_rd,
        stations: run.stations.iter().map(|x| x / 1e3).collect(),
        mode_v: run.mode_v.clone(),
        mode_phi: run.mode_phi.clone(),
    })
}
