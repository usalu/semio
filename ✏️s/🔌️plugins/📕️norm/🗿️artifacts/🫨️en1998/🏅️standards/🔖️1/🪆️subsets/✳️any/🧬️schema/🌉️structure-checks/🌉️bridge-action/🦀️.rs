//! 🌉️ Bridge seismic action checks of EN 1998-2: the importance class and the design ground acceleration (2.1), the cracked stiffness of the piers (2.3.6.1), the behaviour factor of the RC piers from the shear span (4.1.6) and the combination of the seismic components on the pier base moment (4.1.8). See [`super`].

use super::*;
use compliance::{ndp_number, CheckStatus};
use schema::bridge::{self, Direction};

use model::PierStiffnessBasis;

type Bridge = model::En1998Bridge;

const GAMMA_I: [&str; 3] = ["ndp.en1998.en2.gamma-i.i", "ndp.en1998.en2.gamma-i.ii", "ndp.en1998.en2.gamma-i.iii"];
const Q_RC: &str = "ndp.en1998.en2.q.rc-pier";
const SPAN_FULL: &str = "ndp.en1998.en2.q.shear-span-full";
const SPAN_MIN: &str = "ndp.en1998.en2.q.shear-span-min";
const MINOR: &str = "ndp.en1998.en2.combination.minor-factor";

/// 🌉️ Importance class check (class 1 to 3) with the design ground acceleration `a_g = γ_I a_gR`.
pub fn check_action(report: &mut CheckReport, annex: AnnexChoice, b: &Bridge, a_gr: f64) {
    let path = id_sel("bridges", &b.id);
    let class = part_2::bridge_class(b.importance_class);
    let gamma_i = part_2::bridge_gamma_i(b.importance_class);
    let a_g = gamma_i * a_gr;
    let mut importance = CheckResult::assess(format!("en1998.2.{}.action.importance", b.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "2.1"), SubjectRef::new(&b.id, format!("{path}.importanceClass"), lc(&b.id, &b.id)), lc("Importance class and design ground acceleration a_g = γ_I a_gR", "Bedeutungsklasse und Bemessungs-Bodenbeschleunigung a_g = γ_I a_gR"))
        .minimum(q_dim(b.importance_class), q_dim(1.0))
        .annex(annex)
        .ndp(GAMMA_I[class.unwrap_or(GAMMA_I.len()) - 1])
        .explanation(match class {
            Some(class) => lc(&format!("class {class}: γ_I = {gamma_i}, a_g = {gamma_i}·{a_gr:.3} = {a_g:.3} m/s²"), &format!("Klasse {class}: γ_I = {gamma_i}, a_g = {gamma_i}·{} = {} m/s²", semio_s_plugin_norm_compliance::german_number(format_args!("{a_gr:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{a_g:.3}")), gamma_i = semio_s_plugin_norm_compliance::german_number(gamma_i))),
            None => lc(&format!("No importance class 1, 2 or 3 is entered; the other checks use the largest γ_I = {gamma_i}, a_g = {a_g:.3} m/s²."), &format!("Es ist keine Bedeutungsklasse 1, 2 oder 3 eingegeben; die übrigen Nachweise rechnen mit dem größten γ_I = {gamma_i}, a_g = {} m/s².", semio_s_plugin_norm_compliance::german_number(format_args!("{a_g:.3}")), gamma_i = semio_s_plugin_norm_compliance::german_number(gamma_i))),
        });
    if class.is_none() {
        importance = importance.remedy(Remedy::at_least(SubjectRef::new(&b.id, format!("{path}.importanceClass"), lc("Importance class", "Bedeutungsklasse")), q_dim(b.importance_class), q_dim(1.0), lc("Choose importance class 1, 2 or 3.", "Bedeutungsklasse 1, 2 oder 3 wählen.")));
    }
    report.push(importance.build());
}

/// 🌉️ Behaviour factor and component combination of every pier row: `q = 3.5 λ(α_s)` with `α_s = L_s/h` against the applied `q`, and `M_Ed = max(M_x + f M_y, f M_x + M_y)` of the longitudinal and transverse base moments against `M_Rd`.
pub fn check_piers(report: &mut CheckReport, annex: AnnexChoice, document: &En1998Snapshot, b: &Bridge, analysis: &super::Analysis, ground: &super::Ground) {
    let (q0, full, min, minor) = (ndp_number(Q_RC, annex), ndp_number(SPAN_FULL, annex), ndp_number(SPAN_MIN, annex), ndp_number(MINOR, annex));
    let q_applied = part_2::design_behaviour_factor(b.period_ratio);
    if document.piers.iter().any(|p| p.bridge_id == b.id && p.stiffness_basis == PierStiffnessBasis::Declared) {
        let r = b.pier_cracked_inertia_ratio;
        let bridge_subject = SubjectRef::new(&b.id, format!("{}.pierCrackedInertiaRatio", id_sel("bridges", &b.id)), lc("Cracked share I_eff / I_g of the piers", "Gerissener Anteil I_eff / I_g der Pfeiler"));
        let gross = if r == 1.0 { (" The gross section is declared, which overestimates the stiffness and underestimates the displacements unless justified.", " Es ist der Bruttoquerschnitt angegeben, der die Steifigkeit überschätzt und die Verschiebungen unterschätzt, sofern nicht begründet.") } else { ("", "") };
        let mut stiffness = CheckResult::assess(format!("en1998.2.{}.action.stiffness", b.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "2.3.6.1"), bridge_subject.clone(), lc("Declared cracked stiffness share I_eff / I_g of the piers", "Angegebener Anteil I_eff / I_g der gerissenen Pfeilersteifigkeit"))
            .minimum(q_dim(r), q_dim(f64::EPSILON))
            .annex(annex)
            .explanation(lc(&format!("I_eff / I_g = {r} is entered by the designer and scales the pier stiffness 3 E I_eff / H³ of the analysis (0 < share <= 1).{}", gross.0), &format!("I_eff / I_g = {r} wird vom Entwerfer angegeben und skaliert die Pfeilersteifigkeit 3 E I_eff / H³ der Berechnung (0 < Anteil <= 1).{}", gross.1, r = semio_s_plugin_norm_compliance::german_number(r))));
        if r > 1.0 {
            stiffness = stiffness.status(CheckStatus::Fail).remedy(Remedy::at_most(bridge_subject, q_dim(r), q_dim(1.0), lc("Declare a cracked share of at most 1.", "Gerissenen Anteil von höchstens 1 angeben.")));
        } else if r <= 0.0 {
            stiffness = stiffness.remedy(Remedy::at_least(bridge_subject, q_dim(r), q_dim(f64::EPSILON), lc("Declare the cracked share I_eff / I_g from the cracked section analysis (0 < share <= 1).", "Gerissenen Anteil I_eff / I_g aus der Berechnung des gerissenen Querschnitts angeben (0 < Anteil <= 1).")));
        }
        report.push(stiffness.build());
    }
    let (section, section_ndps) = compliance::record_ndp_reads(|| part_3::AnnexA::from_registry(annex));
    for pier in document.piers.iter().filter(|p| p.bridge_id == b.id && p.stiffness_basis == PierStiffnessBasis::Computed) {
        let ppath = id_sel("piers", &pier.id);
        let subject = SubjectRef::new(&pier.id, format!("{ppath}.reinforcementRatio"), lc("Reinforcement of the pier section", "Bewehrung des Pfeilerquerschnitts"));
        let (longitudinal, transverse) = (bridge::pier_ei_ratio(pier, Direction::Longitudinal, 0.0, &section), bridge::pier_ei_ratio(pier, Direction::Transverse, 0.0, &section));
        let ratio = longitudinal.min(transverse);
        let ei = bridge::pier_section(pier, Direction::Longitudinal).effective_stiffness_nm2(&section).unwrap_or(0.0);
        let mut computed = CheckResult::assess(format!("en1998.2.{}.pier.{}.stiffness", b.id, pier.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "2.3.6.1"), subject.clone(), lc("Computed effective stiffness EI_eff = M_y/φ_y of the pier section", "Berechnete effektive Steifigkeit EI_eff = M_y/φ_y des Pfeilerquerschnitts"))
            .minimum(q_dim(ratio), q_dim(f64::EPSILON))
            .annex(annex)
            .explanation(lc(&format!("EI_eff = M_y/φ_y of the fibre section (Annex C) at N = {:.0} N: longitudinal EI_eff = {ei:.3e} N·m², EI_eff/EI_g = {longitudinal:.3} longitudinal, {transverse:.3} transverse.", pier.axial_load_n), &format!("EI_eff = M_y/φ_y des Fasermodells (Anhang C) bei N = {:.0} N: längs EI_eff = {} N·m², EI_eff/EI_g = {} längs, {} quer.", pier.axial_load_n, semio_s_plugin_norm_compliance::german_number(format_args!("{ei:.3e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{longitudinal:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{transverse:.3}")))));
        if ratio <= 0.0 {
            computed = computed.remedy(Remedy::at_least(subject, q_dim(ratio), q_dim(f64::EPSILON), lc("Enter reinforcement ratio, cover, f_ck and f_yk of the pier (concrete up to the registry strength range) and an axial force the section can carry.", "Bewehrungsgrad, Betondeckung, f_ck und f_yk des Pfeilers (Beton bis zum Festigkeitsbereich der Registry) und eine vom Querschnitt aufnehmbare Normalkraft angeben.")));
        }
        report.push(computed.ndps(&section_ndps).build());
    }
    for (index, support) in analysis.supports.iter().enumerate() {
        let Some(pier) = document.piers.iter().find(|p| p.id == support.pier_id).filter(|p| p.height_m > 0.0) else { continue };
        let ppath = id_sel("piers", &pier.id);
        let depth = pier.section_b_m.max(pier.section_h_m);
        let alpha_s = part_2::shear_span_ratio(pier.height_m, depth);
        let q_max = part_2::rc_pier_behaviour_factor(q0, alpha_s, full, min);
        let subject = SubjectRef::new(&pier.id, format!("{ppath}.heightM"), lc(&pier.id, &pier.id));
        let title = lc("Pier behaviour factor q = 3.5·λ(α_s) from the shear span", "Pfeiler-Verhaltensbeiwert q = 3,5·λ(α_s) aus der Schubschlankheit");
        let id = format!("en1998.2.{}.pier.{}.behaviour", b.id, pier.id);
        let clause = ClauseId::new("EN 1998-2", "2", "4.1.6");
        let behaviour = match q_max {
            Some(q_max) => CheckResult::assess(id, "DIN EN 1998-2", clause, subject, title)
                .utilization(q_dim(q_applied), q_dim(q_max))
                .annex(annex)
                .ndps(&[Q_RC, SPAN_FULL, SPAN_MIN])
                .explanation(lc(&format!("α_s = L_s/h = {:.2}/{depth:.2} = {alpha_s:.2} gives q_max = {q_max:.3}; the analysis uses q = {q_applied}", pier.height_m), &format!("α_s = L_s/h = {}/{} = {} ergibt q_max = {}; die Berechnung verwendet q = {q_applied}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", pier.height_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{depth:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_s:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_max:.3}")), q_applied = semio_s_plugin_norm_compliance::german_number(q_applied)))),
            None => CheckResult::assess(id, "DIN EN 1998-2", clause, subject.clone(), title)
                .minimum(q_dim(alpha_s), q_dim(min))
                .status(CheckStatus::Fail)
                .annex(annex)
                .ndps(&[SPAN_MIN])
                .explanation(lc(&format!("α_s = {alpha_s:.2} is below {min}: the pier is squat, outside the rule for ductile RC piers"), &format!("α_s = {} liegt unter {min}: der Pfeiler ist gedrungen, außerhalb der Regel für duktile Stahlbetonpfeiler", semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_s:.2}")), min = semio_s_plugin_norm_compliance::german_number(min))))
                .remedy(Remedy::at_least(subject, q_len(pier.height_m), q_len(min * depth), lc(&format!("Increase the pier height to at least {:.3} m or reduce its section.", min * depth), &format!("Pfeilerhöhe auf mindestens {} m vergrößern oder den Querschnitt verkleinern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", min * depth)))))),
        };
        report.push(behaviour.build());
        let moment = |direction: Direction| {
            let r = if direction == Direction::Longitudinal { &analysis.longitudinal } else { &analysis.transverse };
            r.as_ref().map_or(0.0, |r| bridge::pier_base_moment_nm(r.support_force_n[index], pier.height_m))
        };
        let (m_x, m_y) = (moment(Direction::Longitudinal), moment(Direction::Transverse));
        let m_ed = part_2::component_combination(m_x, m_y, 0.0, minor);
        let (moments, moment_ndps) = compliance::record_ndp_reads(|| bridge::pier_moments(pier, annex));
        let (r_x, r_y) = (moments.resistance_nm(Direction::Longitudinal), moments.resistance_nm(Direction::Transverse));
        let by_section = moments.section_governs(Direction::Longitudinal) || moments.section_governs(Direction::Transverse);
        let share = part_2::component_combination(m_x / r_x.max(1e-9), m_y / r_y.max(1e-9), 0.0, minor);
        let m_rd = if r_x == r_y || share <= 0.0 { r_x.min(r_y) } else { m_ed / share };
        let (source_en, source_de) = if by_section { (format!(" in the direction of the combined moment, from the smaller of the entered M_Rd and the entered section ({r_x:.0} N·m longitudinal, {r_y:.0} N·m transverse)"), format!(" in Richtung des kombinierten Moments, aus dem kleineren Wert von eingegebenem M_Rd und eingegebenem Querschnitt ({r_x:.0} N·m längs, {r_y:.0} N·m quer)")) } else { (String::new(), String::new()) };
        let mut combined = CheckResult::assess(format!("en1998.2.{}.pier.{}.combination", b.id, pier.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "4.1.8"), SubjectRef::new(&pier.id, format!("{ppath}.momentRdNm"), lc(&pier.id, &pier.id)), lc("Pier base moment of the combined components E_x + 0.3 E_y", "Pfeilerfußmoment der kombinierten Komponenten E_x + 0,3 E_y"))
            .utilization(q_mom(m_ed), floor_limit(q_mom(m_rd)))
            .annex(annex)
            .ndp(MINOR)
            .explanation(lc(&format!("M_x = {m_x:.0} N·m, M_y = {m_y:.0} N·m give M_Ed = max(M_x + {minor} M_y, {minor} M_x + M_y) = {m_ed:.0} N·m against M_Rd = {m_rd:.0} N·m{source_en}"), &format!("M_x = {m_x:.0} N·m, M_y = {m_y:.0} N·m ergeben M_Ed = max(M_x + {minor} M_y, {minor} M_x + M_y) = {m_ed:.0} N·m gegen M_Rd = {m_rd:.0} N·m{source_de}", minor = semio_s_plugin_norm_compliance::german_number(minor))));
        if m_ed > m_rd {
            combined = combined.remedy(super::bridge_spectrum::flexure_remedy(pier, &ppath, m_ed, by_section));
        }
        report.push(combined.ndps(&ground.ndps).ndps(&moment_ndps).build());
    }
}
