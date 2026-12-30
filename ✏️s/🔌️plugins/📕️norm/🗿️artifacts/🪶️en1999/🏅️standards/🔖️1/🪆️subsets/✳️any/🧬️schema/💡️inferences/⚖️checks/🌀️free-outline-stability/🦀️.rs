//! 🌀️ EN 1999 free outline stability: torsional and torsional-flexural buckling (§6.3.1.4) and the member interaction (§6.3.3) from the principal-axis frames of `section_solver::stability`, which also holds the Wagner-effect lateral-torsional buckling moment.

use super::*;
use super::part_en1990::GoverningEffects;
use semio_s_artifact_norm_en1999_section_solver::stability;

//#region 🔖️ComplianceHelpers
fn ratio(x: f64, r: f64) -> f64 {
    if x.abs() < 1e-12 { 0.0 } else if r <= 0.0 { 1.0e6 } else { (x.abs() / r).min(1.0e6) }
}

/// 🌀️ Resistances the stability checks of a free outline share with the cross-section checks.
pub struct FreeResistances { pub class: part_1_1::SectionClass, pub a_eff: f64, pub n_b_y: f64, pub n_b_z: f64, pub m_rd_y: f64, pub m_rd_z: f64, pub m_b_rd: f64, pub omega_lt: f64 }

/// 🌀️ Torsional and torsional-flexural buckling (§6.3.1.4: χ_T for λ̄_T = √(A_eff·f_o/N_cr), N_cr the smaller of N_cr,T and N_cr,TF; unverified curve of `torsional_curve`) and the member interaction (§6.3.3, Eq. 6.59 and 6.60 with the smaller of the flexural and torsional resistances) of one member on a free outline.
pub fn free_stability(member: &AluminiumMember, k: &FreeConstants, r: &FreeResistances, alloy: &part_1_1::AlloyProps, annex: AnnexChoice, params: &na_de::AnnexParams, gov: &GoverningEffects, gaps: &(String, String), rows: &SharedRows) -> Vec<CheckResult> {
    let gaps = k.gaps(gaps);
    let assumed = |id: &str| AssumedLengths::of(id, LengthUse::OUTLINE, member, gov);
    let (fo, g1) = (alloy.f_o_pa, params.gamma_m1);
    let label = member_label(&member.id);
    let tag = format!(" (ULS {}, lead {}, free outline)", gov.label(), gov.action_id);
    let tag_de = format!(" (GZT {}, führend {}, freier Umriss)", gov.label(), gov.action_id);
    let (l_y, l_z, l_t) = (buckling_length(member, BucklingMode::Y), buckling_length(member, BucklingMode::Z), buckling_length(member, BucklingMode::T));
    let (n_cr_t, n_cr_tf) = stability::n_cr_tf(na_de::E_PA, na_de::G_PA, r.a_eff, &k.frames.near, k.it, k.iw, l_z, l_y, l_t);
    let lam_t = (r.a_eff * fo / n_cr_tf.max(1e-18)).sqrt();
    let ((chi_t, omega), torsional) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let chi_t = part_1_1::chi_torsional(lam_t, alloy.buckling_class_a);
        (chi_t, if member.transverse_weld { part_1_1::omega_x(chi_t, alloy.rho_o_haz, member.transverse_weld_offset, l_t) } else { 1.0 })
    });
    let rows = SharedRows { torsional, ..rows.clone() };
    let factors = |id: &str| [gov.ndps.as_slice(), &rows.of(id, gov.n_ed >= 0.0)].concat();
    let n_b_t = omega * chi_t * r.a_eff * fo / g1;
    let nc = (-gov.n_ed).max(0.0);
    let n_path = format!("members[id={}].actions[id={}].nK", member.id, gov.action_id);
    let mut out = Vec::new();
    let rem = leaf_remedies("members", &member.id, &member.actions, nc / n_b_t.max(1e-18), &label, "Reduce the compression force (torsional-flexural buckling)", "Druckkraft senken (Biegedrillknicken, Drillknicken)", &[("nK", gov.n_ed.min(0.0))]);
    let torsional = assumed("en1999.6.3.1.tb");
    let (text, text_de) = in_both(format!("N_cr,T = {:.1} kN, N_cr,TF = {:.1} kN (shear centre offset y0 = {:.2} mm, z0 = {:.2} mm), λ̄_T = {lam_t:.4}, χ_T = {chi_t:.4}, N_b,T,Rd = {:.1} kN", n_cr_t.min(1.0e12) / 1e3, n_cr_tf.min(1.0e12) / 1e3, k.frames.near.y0 * 1e3, k.frames.near.z0 * 1e3, n_b_t / 1e3), &[("shear centre offset", "Schubmittelpunktabstand")]);
    out.push(partly_covered(utilization_builder(format!("en1999.6.3.1.tb.{}", member.id), "DIN EN 1999-1-1", clause("6.3.1.4"), SubjectRef::new(&member.id, format!("members[id={}].bucklingLengthT", member.id), label.clone()), loc("Torsional and torsional-flexural buckling N_b,T,Rd", "Drill- und Biegedrillknicken N_b,T,Rd"), q_force(nc), q_force(n_b_t), annex, &factors("en1999.6.3.1.tb"), loc(&format!("{text}{tag}{}{}", gaps.0, torsional.note.0), &format!("{text_de}{tag_de}{}{}", gaps.1, torsional.note.1)), [rem, torsional.remedies(member, ratio(nc, n_b_t))].concat()), ratio(nc, n_b_t), gaps.0.is_empty() && torsional.open.is_empty()).build());
    let (n_y, n_z) = (r.n_b_y.min(n_b_t), r.n_b_z.min(n_b_t));
    let (eta_c, gamma_c, xi_c) = part_1_1::member_interaction_exponents(r.class);
    let eq59 = ratio(nc, n_y).powf(eta_c) + ratio(gov.m_y_ed, r.omega_lt * r.m_rd_y).powf(gamma_c) + ratio(gov.m_z_ed, r.m_rd_z).powf(xi_c);
    let eq60 = ratio(nc, n_z).powf(eta_c) + ratio(gov.m_y_ed, r.m_b_rd).powf(gamma_c) + ratio(gov.m_z_ed, r.m_rd_z).powf(xi_c);
    let u = eq59.max(eq60);
    let at = |f: f64, n_rd: f64, m_y_rd: f64| ratio(nc * f, n_rd).powf(eta_c) + ratio(gov.m_y_ed * f, m_y_rd).powf(gamma_c) + ratio(gov.m_z_ed * f, r.m_rd_z).powf(xi_c);
    let factor = load_factor(|f| at(f, n_y, r.omega_lt * r.m_rd_y).max(at(f, n_z, r.m_b_rd)) <= 1.0);
    let rem = if u > 1.0 { jointly(leaf_remedies("members", &member.id, &member.actions, 1.0 / factor.max(1e-6), &label, "Reduce the combined compression and bending demand", "Druck und Biegung gemeinsam senken", &[("nK", gov.n_ed.min(0.0)), ("mYK", gov.m_y_ed), ("mZK", gov.m_z_ed)])) } else { Vec::new() };
    let combined = assumed("en1999.6.3.3.int");
    let text_en = format!("Eq. 6.59 = {eq59:.3}, Eq. 6.60 = {eq60:.3} with η_c = {eta_c:.2}, γ_c = {gamma_c:.2}, ξ_c = {xi_c:.2} (η_0, γ_0, ξ_0 unverified), N_b,Rd = min(flexural, N_b,T,Rd = {:.1} kN)", n_b_t / 1e3);
    let text_de = format!("Gl. 6.59 = {}, Gl. 6.60 = {} mit η_c = {}, γ_c = {}, ξ_c = {} (η_0, γ_0, ξ_0 ungeprüft), N_b,Rd = min(Biegeknicken, N_b,T,Rd = {} kN)", semio_s_plugin_norm_compliance::german_number(format_args!("{eq59:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eq60:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eta_c:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_c:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{xi_c:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_b_t / 1e3)));
    out.push(partly_covered(utilization_builder(format!("en1999.6.3.3.int.{}", member.id), "DIN EN 1999-1-1", clause("6.3.3"), SubjectRef::new(&member.id, n_path, label), loc("Member interaction (6.59/6.60)", "Bauteilinteraktion (6.59/6.60)"), q_dim(u), q_dim(1.0), annex, &factors("en1999.6.3.3.int"), loc(&format!("{text_en}{tag}{}{}", gaps.0, combined.note.0), &format!("{text_de}{tag_de}{}{}", gaps.1, combined.note.1)), [rem, combined.remedies(member, u)].concat()), u, gaps.0.is_empty() && combined.open.is_empty()).build());
    out
}
//#endregion 🔖️ComplianceHelpers
