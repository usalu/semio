//! 🌉️ Bridge checks of EN 1998-2 on the pier and bearing rows: the spectrum analysis of the deck on the piers and bearings by the mechanics kernel, the modal mass participation, the flexure and the capacity-design shear of every pier, the displacement and the seat length of every bearing. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_schema::bridge::{self, Direction};
use semio_s_plugin_norm_compliance::ndp_number;

type Bridge = semio_s_artifact_norm_en1998_model::En1998Bridge;

const PARTICIPATION: &str = "ndp.en1998.en1.modal.min-mass-participation";
const GAMMA_0: &str = "ndp.en1998.en2.pier.gamma-0";
const GROUND_COEFFICIENT: &str = "ndp.en1998.en2.seat.ground-displacement-coefficient";
const GROUND_FACTOR: &str = "ndp.en1998.en2.seat.ground-displacement-factor";

/// 🌍️ The spectrum constants of the site: the elastic spectrum with the importance factor and the design spectrum for a behaviour factor, with the registry ids `ndps` behind the demand they give on the structure (constants, mass and stiffness).
pub struct Ground {
    pub a_g: f64,
    pub s: f64,
    pub tb: f64,
    pub tc: f64,
    pub td: f64,
    pub gamma_i: f64,
    pub ndps: Vec<&'static str>,
}

impl Ground {
    pub fn elastic(&self, t: f64) -> f64 {
        self.gamma_i * part_1::elastic_response_spectrum(self.a_g, self.s, self.tb, self.tc, self.td, t)
    }

    pub fn design(&self, q: f64, t: f64) -> f64 {
        part_1::design_spectrum_at(self.a_g, self.gamma_i, self.s, self.tb, self.tc, self.td, q, t)
    }
}

/// 🌊️ The two spectrum analyses of one bridge with pier or bearing rows.
pub struct Analysis {
    pub supports: Vec<bridge::Support>,
    pub longitudinal: Option<bridge::Response>,
    pub transverse: Option<bridge::Response>,
}

/// 🌊️ The longitudinal analysis (rigid deck) and the transverse analysis (deck stiffness `deckEiNm2`, rigid when 0) of the deck mass on the support lines of the rows; `None` without any support line.
pub fn analyse(document: &En1998Snapshot, b: &Bridge, ground: &Ground, q: f64, mass_kg: f64, annex: AnnexChoice) -> Option<Analysis> {
    let supports = bridge::supports(&b.id, &document.piers, &document.bearings, b.pier_cracked_inertia_ratio, &part_3::AnnexA::from_registry(annex));
    if supports.is_empty() {
        return None;
    }
    let xs: Vec<f64> = supports.iter().map(|s| s.x_m).collect();
    let run = |direction: Direction, ei: f64| {
        let stiffness: Vec<f64> = supports.iter().map(|s| s.stiffness_n_per_m(direction)).collect();
        bridge::analyse(direction, mass_kg, b.deck_length_m, ei, &xs, &stiffness, &|t| ground.design(q, t), &|t| ground.elastic(t))
    };
    Some(Analysis { longitudinal: run(Direction::Longitudinal, 0.0), transverse: run(Direction::Transverse, b.deck_ei_nm2), supports })
}

fn worst(analysis: &Analysis, pick: impl Fn(&bridge::Response, usize) -> f64, index: usize) -> (f64, Direction) {
    let l = analysis.longitudinal.as_ref().map_or(0.0, |r| pick(r, index));
    let t = analysis.transverse.as_ref().map_or(0.0, |r| pick(r, index));
    if t > l { (t, Direction::Transverse) } else { (l, Direction::Longitudinal) }
}

/// 📏 The larger bearing displacement of the two directions with its direction: the share of the deck displacement that the bearing takes differs per direction.
fn governing_travel(analysis: &Analysis, support: &bridge::Support, index: usize) -> (f64, Direction) {
    worst(analysis, |r, i| bridge::bearing_displacement_m(support, r.direction, r.support_displacement_m[i]), index)
}

fn direction_name(direction: Direction) -> (&'static str, &'static str) {
    if direction == Direction::Longitudinal { ("longitudinal", "längs") } else { ("transverse", "quer") }
}

/// 🧾 The remedy of a pier in bending: a larger M_Rd, or more reinforcement where the entered section gives less than the entered M_Rd.
pub(crate) fn flexure_remedy(pier: &semio_s_artifact_norm_en1998_model::En1998Pier, ppath: &str, m_ed: f64, by_section: bool) -> Remedy {
    if by_section {
        return Remedy::advisory(SubjectRef::new(&pier.id, format!("{ppath}.reinforcementRatio"), lc("Longitudinal reinforcement of the pier", "Längsbewehrung des Pfeilers")), lc("Increase the reinforcement or the section of the pier: the entered section carries less than the entered M_Rd.", "Bewehrung oder Querschnitt des Pfeilers vergrößern: der eingegebene Querschnitt trägt weniger als das eingegebene M_Rd."));
    }
    Remedy::at_least(SubjectRef::new(&pier.id, format!("{ppath}.momentRdNm"), lc("Plastic hinge moment M_Rd", "Plastisches Gelenkmoment M_Rd")), q_mom(pier.moment_rd_nm), q_mom(m_ed), lc(&format!("Increase the flexural reinforcement of the pier to M_Rd of at least {m_ed:.0} N·m."), &format!("Biegebewehrung des Pfeilers auf M_Rd von mindestens {m_ed:.0} N·m erhöhen.")))
}

/// 🌉️ Every row takes the direction that governs it: the bearing the larger bearing displacement, not the direction of the larger deck displacement. Mass participation, pier flexure and shear, bearing displacement and seat length of one bridge.
pub fn check_rows(report: &mut CheckReport, annex: AnnexChoice, document: &En1998Snapshot, b: &Bridge, analysis: &Analysis, ground: &Ground) {
    let bpath = id_sel("bridges", &b.id);
    let (min_participation, gamma_0, coefficient, factor) = (ndp_number(PARTICIPATION, annex), ndp_number(GAMMA_0, annex), ndp_number(GROUND_COEFFICIENT, annex), ndp_number(GROUND_FACTOR, annex));
    if let Some(t) = &analysis.transverse {
        let share = t.participation().min(1.0);
        let periods = t.periods_s.iter().map(|p| format!("{p:.3}")).collect::<Vec<_>>().join(", ");
        let periods_de = semio_s_plugin_norm_compliance::german_number(periods.replace(", ", "; "));
        let c = CheckResult::assess(format!("en1998.2.{}.analysis.massParticipation", b.id), "DIN EN 1998-2", ClauseId::new("EN 1998-1", "1", "4.3.3.1"), SubjectRef::new(&b.id, format!("{bpath}.deckEiNm2"), lc(&b.id, &b.id)), lc("Effective modal mass of the transverse analysis", "Effektive Modalmasse der Querrichtungsanalyse"))
            .minimum(q_dim(share), q_dim(min_participation))
            .annex(annex)
            .ndp(PARTICIPATION)
            .explanation(lc(&format!("{} modes with T = {periods} s carry {:.1} % of the deck mass, at least {:.0} % are required", t.periods_s.len(), share * 100.0, min_participation * 100.0), &format!("{} Eigenformen mit T = {periods_de} s tragen {} % der Überbaumasse, mindestens {:.0} % sind erforderlich", t.periods_s.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", share * 100.0)), min_participation * 100.0)));
        report.push(c.remedy(Remedy { applicable: false, ..Remedy::one_of(SubjectRef::new(&b.id, format!("{bpath}.deckEiNm2"), lc(&b.id, &b.id)), Vec::new(), lc("Change the deck flexural stiffness or the support stiffnesses so that the included modes carry the required share of the deck mass, or refine the model with more modes.", "Biegesteifigkeit des Überbaus oder Lagersteifigkeiten so ändern, dass die berücksichtigten Eigenformen den geforderten Anteil der Überbaumasse tragen, oder das Modell mit mehr Eigenformen verfeinern.")) }).build());
    }
    let d_g = bridge::ground_displacement_m(coefficient, ground.a_g * ground.gamma_i, ground.s, ground.tc, ground.td);
    for (index, support) in analysis.supports.iter().enumerate() {
        if let Some(pier) = document.piers.iter().find(|p| p.id == support.pier_id).filter(|p| p.height_m <= 0.0) {
            let ppath = id_sel("piers", &pier.id);
            let height = [Need::new(&pier.id, &ppath, "heightM", "pier height", "Pfeilerhöhe", pier.height_m)];
            for (suffix, clause, field, title) in [
                ("flexure", "5.5", "momentRdNm", lc("Pier base moment M_Ed = F·H of the spectrum analysis", "Pfeilerfußmoment M_Ed = F·H der Antwortspektrenanalyse")),
                ("shear", "5.6.3.3", "shearRdN", lc("Pier capacity-design shear V_CD = γ₀·M_Rd/L_s", "Pfeiler-Kapazitätsquerkraft V_CD = γ₀·M_Rd/L_s")),
            ] {
                let check = CheckResult::assess(format!("en1998.2.{}.pier.{}.{suffix}", b.id, pier.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", clause), SubjectRef::new(&pier.id, format!("{ppath}.{field}"), lc(&pier.id, &pier.id)), title);
                report.push(require(check, &height).annex(annex).build());
            }
        }
        if let Some(pier) = document.piers.iter().find(|p| p.id == support.pier_id).filter(|p| p.height_m > 0.0) {
            let ppath = id_sel("piers", &pier.id);
            let (moments, moment_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| bridge::pier_moments(pier, annex));
            let (_, force_direction) = worst(analysis, |r, i| r.support_force_n[i].abs() / moments.resistance_nm(r.direction).max(1e-9), index);
            let force = [&analysis.longitudinal, &analysis.transverse].into_iter().flatten().find(|r| r.direction == force_direction).map_or(0.0, |r| r.support_force_n[index].abs());
            let (m_rd, by_section) = (moments.resistance_nm(force_direction), moments.section_governs(force_direction));
            let (source_en, source_de) = if by_section { (format!(" of the entered section (entered M_Rd = {:.0} N·m is larger and does not count)", pier.moment_rd_nm), format!(" des eingegebenen Querschnitts (das eingegebene M_Rd = {:.0} N·m ist größer und zählt nicht)", pier.moment_rd_nm)) } else { (String::new(), String::new()) };
            let (force_en, force_de) = direction_name(force_direction);
            let m_ed = bridge::pier_base_moment_nm(force, pier.height_m);
            let mut flexure = CheckResult::assess(format!("en1998.2.{}.pier.{}.flexure", b.id, pier.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "5.5"), SubjectRef::new(&pier.id, format!("{ppath}.momentRdNm"), lc(&pier.id, &pier.id)), lc("Pier base moment M_Ed = F·H of the spectrum analysis", "Pfeilerfußmoment M_Ed = F·H der Antwortspektrenanalyse"))
                .utilization(q_mom(m_ed), floor_limit(q_mom(m_rd)))
                .annex(annex)
                .explanation(lc(&format!("F = {force:.0} N ({force_en}) at H = {:.2} m gives M_Ed = {m_ed:.0} N·m against M_Rd = {m_rd:.0} N·m{source_en}; the inertia of the pier itself is not included", pier.height_m), &format!("F = {force:.0} N ({force_de}) bei H = {} m ergibt M_Ed = {m_ed:.0} N·m gegen M_Rd = {m_rd:.0} N·m{source_de}; die Trägheitskraft des Pfeilers selbst ist nicht enthalten", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", pier.height_m)))));
            if m_ed > m_rd {
                flexure = flexure.remedy(flexure_remedy(pier, &ppath, m_ed, by_section));
            }
            report.push(flexure.ndps(&ground.ndps).ndps(&moment_ndps).build());
            let hinge = moments.hinge_nm();
            let v_cd = part_2::pier_capacity_design_shear_n(gamma_0, hinge, pier.height_m);
            let entered_fails = part_2::pier_capacity_design_shear_n(gamma_0, pier.moment_rd_nm, pier.height_m) > pier.shear_rd_n;
            let (hinge_en, hinge_de) = if hinge > pier.moment_rd_nm { (format!("; the hinge moment is the one of the entered section, larger than the entered M_Rd = {:.0} N·m", pier.moment_rd_nm), format!("; das Gelenkmoment ist das des eingegebenen Querschnitts, größer als das eingegebene M_Rd = {:.0} N·m", pier.moment_rd_nm)) } else { (String::new(), String::new()) };
            let mut shear = CheckResult::assess(format!("en1998.2.{}.pier.{}.shear", b.id, pier.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "5.6.3.3"), SubjectRef::new(&pier.id, format!("{ppath}.shearRdN"), lc(&pier.id, &pier.id)), lc("Pier capacity-design shear V_CD = γ₀·M_Rd/L_s", "Pfeiler-Kapazitätsquerkraft V_CD = γ₀·M_Rd/L_s"))
                .utilization(q_force(v_cd), floor_limit(q_force(pier.shear_rd_n)))
                .annex(annex)
                .ndp(GAMMA_0)
                .ndps(&moment_ndps)
                .explanation(lc(&format!("V_CD = {gamma_0}·{hinge:.0} N·m / {:.2} m = {v_cd:.0} N against V_Rd = {:.0} N{hinge_en}", pier.height_m, pier.shear_rd_n), &format!("V_CD = {gamma_0}·{hinge:.0} N·m / {} m = {v_cd:.0} N gegen V_Rd = {:.0} N{hinge_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", pier.height_m)), pier.shear_rd_n, gamma_0 = semio_s_plugin_norm_compliance::german_number(gamma_0))));
            if v_cd > pier.shear_rd_n && !entered_fails {
                shear = outside_model(shear, lc(&format!("the entered M_Rd = {:.0} N·m satisfies the check, but the entered section can develop up to {hinge:.0} N·m, which would need V_Rd = {v_cd:.0} N. Enter the M_Rd of the real section.", pier.moment_rd_nm), &format!("das eingegebene M_Rd = {:.0} N·m erfüllt den Nachweis, der eingegebene Querschnitt kann aber bis zu {hinge:.0} N·m entwickeln, wofür V_Rd = {v_cd:.0} N nötig wäre. Das M_Rd des wirklichen Querschnitts eingeben.", pier.moment_rd_nm)));
            } else if v_cd > pier.shear_rd_n {
                shear = shear.remedy(Remedy::at_least(SubjectRef::new(&pier.id, format!("{ppath}.shearRdN"), lc("Pier shear resistance V_Rd", "Pfeilerquerkrafttragfähigkeit V_Rd")), q_force(pier.shear_rd_n), q_force(v_cd), lc("Increase the shear reinforcement of the pier.", "Querkraftbewehrung des Pfeilers erhöhen.")));
            } else {
                shear = open(shear, &[Need::new(&pier.id, &ppath, "momentRdNm", "plastic hinge moment M_Rd of the pier", "plastisches Gelenkmoment M_Rd des Pfeilers", pier.moment_rd_nm)]);
            }
            report.push(shear.build());
        }
        for bearing in support.bearing_ids.iter().filter_map(|id| document.bearings.iter().find(|k| &k.id == id)) {
            let kpath = id_sel("bearings", &bearing.id);
            let offset = bearing.offset_displacement_m.abs();
            let (travel_m, direction) = governing_travel(analysis, support, index);
            let displacement = [&analysis.longitudinal, &analysis.transverse].into_iter().flatten().find(|r| r.direction == direction).map_or(0.0, |r| r.support_displacement_m[index].abs());
            let (name_en, name_de) = direction_name(direction);
            let d_b = travel_m + offset;
            let mut travel = CheckResult::assess(format!("en1998.2.{}.bearing.{}.displacement", b.id, bearing.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "7.5"), SubjectRef::new(&bearing.id, format!("{kpath}.dRdM"), lc(&bearing.id, &bearing.id)), lc("Bearing displacement against its capacity", "Lagerverschiebung gegen die Kapazität"))
                .utilization(q_len(d_b), floor_limit(q_len(bearing.d_rd_m)))
                .annex(annex)
                .explanation(lc(&format!("deck displacement {displacement:.4} m ({name_en}), bearing share {:.2}, offset {offset:.4} m, d_Ed = {d_b:.4} m against d_Rd = {:.4} m (elastic spectrum with γ_I)", support.bearing_share(direction), bearing.d_rd_m), &format!("Überbauverschiebung {} m ({name_de}), Lageranteil {}, Vorverschiebung {} m, d_Ed = {} m gegen d_Rd = {} m (elastisches Spektrum mit γ_I)", semio_s_plugin_norm_compliance::german_number(format_args!("{displacement:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", support.bearing_share(direction))), semio_s_plugin_norm_compliance::german_number(format_args!("{offset:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{d_b:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", bearing.d_rd_m)))));
            if d_b > bearing.d_rd_m {
                travel = travel.remedy(Remedy::at_least(SubjectRef::new(&bearing.id, format!("{kpath}.dRdM"), lc("Displacement capacity d_Rd", "Verschiebungskapazität d_Rd")), q_len(bearing.d_rd_m), q_len(d_b), lc(&format!("Choose a bearing with a displacement capacity of at least {d_b:.4} m."), &format!("Ein Lager mit einer Verschiebungskapazität von mindestens {} m wählen.", semio_s_plugin_norm_compliance::german_number(format_args!("{d_b:.4}"))))));
            }
            if d_b <= bearing.d_rd_m && !support.is_pier() && support.bearing_rigid {
                travel = outside_model(travel, lc("a rigid bearing at an abutment holds the deck, but the analysis gives the abutment no restraint, so neither the force nor the displacement of this bearing is known.", "ein starres Lager am Widerlager hält den Überbau fest, die Berechnung gibt dem Widerlager aber keine Steifigkeit, daher sind weder Kraft noch Verschiebung dieses Lagers bekannt."));
            }
            report.push(travel.ndps(&ground.ndps).build());
            let d_es = if support.is_pier() { d_b } else { worst(analysis, |r, i| r.support_displacement_m[i].abs(), index).0 + offset };
            let l_ov = bridge::seat_length_m(bearing.min_support_length_m, factor, d_g, d_es);
            let mut seat = CheckResult::assess(format!("en1998.2.{}.bearing.{}.seat", b.id, bearing.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "6.6.2"), SubjectRef::new(&bearing.id, format!("{kpath}.seatLengthM"), lc(&bearing.id, &bearing.id)), lc("Seat length l_ov = l_m + d_eg + d_Es", "Auflagerlänge l_ov = l_m + d_eg + d_Es"))
                .utilization(q_len(l_ov), floor_limit(q_len(bearing.seat_length_m)))
                .annex(annex)
                .ndps(&[GROUND_COEFFICIENT, GROUND_FACTOR])
                .explanation(lc(&format!("l_m = {:.3} m, d_g = {d_g:.4} m, d_eg = {factor}·d_g = {:.4} m, d_Es = {d_es:.4} m give l_ov = {l_ov:.4} m against {:.3} m", bearing.min_support_length_m, factor * d_g, bearing.seat_length_m), &format!("l_m = {} m, d_g = {} m, d_eg = {factor}·d_g = {} m, d_Es = {} m ergeben l_ov = {} m gegen {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bearing.min_support_length_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{d_g:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", factor * d_g)), semio_s_plugin_norm_compliance::german_number(format_args!("{d_es:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{l_ov:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bearing.seat_length_m)), factor = semio_s_plugin_norm_compliance::german_number(factor))));
            if l_ov > bearing.seat_length_m {
                seat = seat.remedy(Remedy::at_least(SubjectRef::new(&bearing.id, format!("{kpath}.seatLengthM"), lc("Seat length", "Auflagerlänge")), q_len(bearing.seat_length_m), q_len(l_ov), lc(&format!("Widen the seat to at least {l_ov:.3} m."), &format!("Das Auflager auf mindestens {} m verbreitern.", semio_s_plugin_norm_compliance::german_number(format_args!("{l_ov:.3}"))))));
            }
            report.push(seat.ndps(&ground.ndps).build());
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
