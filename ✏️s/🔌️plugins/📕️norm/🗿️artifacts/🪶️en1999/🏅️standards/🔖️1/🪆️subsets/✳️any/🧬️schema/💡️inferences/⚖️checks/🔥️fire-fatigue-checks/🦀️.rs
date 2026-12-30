//! 🔥️ EN 1999 fire and fatigue checks: `check_fire` (EN 1999-1-2) and `check_fatigue` (EN 1999-1-3).

use super::*;
use super::part_1_1::EffCtx;
use semio_s_artifact_norm_en1999_model::ActionKind;

//#region 🔖️ComplianceHelpers
fn fire_label(id: &str) -> LocalizedCopy { loc(&format!("Fire {id}"), &format!("Brand {id}")) }
/// 🔖️ Registry rows of the class, effective section and buckling curves behind the fire resistances: `section` for the cross-section, `buckling` and `lateral` for the two stability checks.
struct FireRows {
    section: Vec<&'static str>,
    buckling: Vec<&'static str>,
    lateral: Vec<&'static str>,
}

struct FireResistance {
    rows: FireRows,
    n_t: f64,
    n_c: f64,
    m_y: f64,
    m_z: f64,
    n_b: f64,
    m_b: f64,
    v_z: f64,
    v_y: f64,
}

/// 🐌️ Registry row of the factor of EN 1999-1-2 4.2.2.4 on the buckling resistance in fire for the creep of the hot metal.
const CREEP: &str = "ndp.en1999.fire.creep-factor";

/// 🔥️ Utilisation of the hot cross-section: the larger of Σ(N, M_y, M_z) and the two shear ratios.
fn cross_section(gov: &part_en1990::GoverningEffects, r: &FireResistance) -> f64 {
    let direct = fire_ratio(gov.n_ed.max(0.0), r.n_t) + fire_ratio((-gov.n_ed).max(0.0), r.n_c) + fire_ratio(gov.m_y_ed, r.m_y) + fire_ratio(gov.m_z_ed, r.m_z);
    direct.max(fire_ratio(gov.v_z_ed, r.v_z)).max(fire_ratio(gov.v_y_ed, r.v_y)).min(FIRE_UTILISATION_CEILING)
}

fn fire_resistance(section: &AluminiumSection, member: &AluminiumMember, alloy: &part_1_1::AlloyProps, params: &na_de::AnnexParams, theta: f64, field: Option<&part_1_2::FireField>) -> FireResistance {
    let fo = alloy.f_o_pa;
    let k = part_1_2::k_theta(theta);
    let k_e = part_1_2::k_e_theta(theta).max(1e-6);
    let g = params.gamma_m_fi;
    let base = EffCtx { f_o_pa: fo, class_a: alloy.buckling_class_a, eta_web: 1.0, local: true, haz_rho: None, haz_extents: &[] };
    let (loc_p, local_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::props(section, &base));
    let ((eff, class), section_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (part_1_1::props(section, &EffCtx { haz_rho: Some(alloy.rho_o_haz), ..base }), part_1_1::section_class(section, fo, alloy.buckling_class_a, 1.0)));
    let (((alpha, l0), _, _, creep), curve_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (part_1_1::buckling_curve(alloy.buckling_class_a), part_1_1::torsional_curve(alloy.buckling_class_a), part_1_1::torsional_curve_general(), semio_s_plugin_norm_compliance::ndp_common(CREEP)));
    let class_rows = alloy.rows.classified();
    let haz_rows: Vec<&'static str> = section.elements.iter().any(|e| e.welded).then(|| alloy.rows.haz_yielding()).unwrap_or_default();
    let section_rows = [class_rows.as_slice(), haz_rows.as_slice(), section_rows.as_slice()].concat();
    let scale = (k / k_e).sqrt().max(1.0);
    let haz = part_1_1::props(section, &EffCtx { local: false, haz_rho: Some(alloy.rho_o_haz), ..base });
    let start = kappa_start(section, eff.a, loc_p.a);
    let share = if member.transverse_weld { alloy.rho_o_haz } else { 1.0 };
    let (r_n, r_my, r_mz) = field.map_or((1.0, 1.0, 1.0), |f| (f.n_ratio, f.m_y_ratio, f.m_z_ratio));
    let welded = |lambda: f64, chi: f64| (part_1_1::kappa(start, lambda, alloy.buckling_class_a) * chi).min(if member.transverse_weld { alloy.rho_o_haz } else { 1.0 });
    let chi_axis = |i: f64, l: f64| { let lambda = part_1_1::lambda_bar(l, i, loc_p.a, fo) * scale; welded(lambda, part_1_1::chi_from_lambda(lambda, alpha, l0)) };
    let n_cr_t = n_cr_twist(member, section, part_1_1::section_geometry(section).0, buckling_length(member, BucklingMode::T));
    let lam_t = if n_cr_t.is_finite() && n_cr_t > 0.0 { (loc_p.a * fo / n_cr_t).sqrt() * scale } else { 0.0 };
    let chi = flexure(member, section).into_iter().map(|(i, l)| chi_axis(i, l)).fold(welded(lam_t, part_1_1::chi_torsional(lam_t, alloy.buckling_class_a)), f64::min);
    let m_y = eff.wy.min(loc_p.wy * share) * k * fo / g * r_my;
    let l_lt = buckling_length(member, BucklingMode::Lateral);
    let m_cr = if member.restrained_ltb { f64::INFINITY } else { part_1_1::m_cr_of(section, member.c1, l_lt) };
    let ((alpha_lt, l0_lt), lateral_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::ltb_curve(class));
    let lam_lt = if m_cr.is_finite() && m_cr > 0.0 { (eff.wy * fo / m_cr).sqrt() * scale } else { 0.0 };
    let chi_lt = part_1_1::chi_from_lambda(lam_lt, alpha_lt, l0_lt);
    FireResistance {
        rows: FireRows { buckling: [class_rows, local_rows, curve_rows, haz_rows.clone(), lateral_rows.clone()].concat(), lateral: [section_rows.as_slice(), lateral_rows.as_slice()].concat(), section: section_rows },
        n_t: k * eff.a.min(loc_p.a * share) * fo / g * r_n,
        n_c: k * eff.a.min(loc_p.a * share) * fo / g * r_n,
        m_y,
        m_z: eff.wz.min(loc_p.wz * share) * k * fo / g * r_mz,
        n_b: chi * k * loc_p.a * fo / (creep * g) * r_n,
        m_b: chi_lt * m_y,
        v_z: haz.a_v * share * k * fo / (3.0f64.sqrt() * g) * r_n.min(1.0),
        v_y: haz.a_f * share * k * fo / (3.0f64.sqrt() * g) * r_n.min(1.0),
    }
}

/// 🔥️ Utilisation Σ(N_t, N_c, M_y, M_z) of the cross-section of EN 1999-1-2 4.2 at the uniform member temperature `theta` [°C] for the fire-situation effects of the member (`None` for an unknown alloy); the member resistance over time follows by inserting the member temperature history. k_θ values unverified.
pub fn fire_utilisation_at(member: &AluminiumMember, section: &AluminiumSection, material: &AluminiumMaterial, annex: AnnexChoice, theta: f64) -> Option<f64> {
    let alloy = part_1_1::resolve_alloy_for_section(&material.designation, material.product_form, section)?;
    let r = fire_resistance(section, member, &alloy, &na_de::AnnexParams::for_choice(annex), theta, None);
    Some(part_en1990::fire_combinations(member).iter().map(|gov| cross_section(gov, &r)).fold(0.0, f64::max))
}

/// 🔥️ Ceiling of every fire utilisation: a vanishing resistance (k_θ = 0 above 550 °C) is an infinite ratio, reported as this one finite value for a single term and for the sum of terms alike.
const FIRE_UTILISATION_CEILING: f64 = 1.0e6;

/// 🌡️ Ambient member temperature [°C] a fire scenario starts from when its entered start temperature already exceeds the target.
const AMBIENT_C: f64 = 20.0;

fn fire_ratio(x: f64, r: f64) -> f64 {
    if x.abs() < 1e-12 { 0.0 } else if r <= 1e-12 { FIRE_UTILISATION_CEILING } else { (x.abs() / r).min(FIRE_UTILISATION_CEILING) }
}

/// 🔥️ The fire checks of a scenario over every accidental combination of its member, the governing result per check.
pub fn check_fire(
    fire: &FireScenario,
    member: &AluminiumMember,
    section: &AluminiumSection,
    material: &AluminiumMaterial,
    insulation: Option<&semio_s_artifact_norm_en1999_model::FireInsulation>,
    annex: AnnexChoice,
) -> Vec<CheckResult> {
    worst_by_id(part_en1990::fire_combinations(member).iter().map(|gov| fire_checks(fire, member, section, material, insulation, annex, gov)).collect())
}

fn fire_checks(
    fire: &FireScenario,
    member: &AluminiumMember,
    section: &AluminiumSection,
    material: &AluminiumMaterial,
    insulation: Option<&semio_s_artifact_norm_en1999_model::FireInsulation>,
    annex: AnnexChoice,
    gov: &part_en1990::GoverningEffects,
) -> Vec<CheckResult> {
    let Some(alloy) = part_1_1::resolve_alloy_for_section(&material.designation, material.product_form, section) else {
        return vec![alloy_unknown(format!("en1999.1-2.fire.{}", fire.id), &fire.id, material, annex)];
    };
    let params = na_de::AnnexParams::for_choice(annex);
    let a_m_v = part_1_2::section_factor(section);
    let cover = insulation.map(part_1_2::Insulation::from).filter(|i| i.thickness > 0.0);
    let temperature_at = |t: f64| part_1_2::member_temperature_c(fire.theta_a, a_m_v, t, cover.as_ref());
    let theta_calc = temperature_at(fire.duration_s.max(0.0));
    let theta = theta_calc;
    let k = part_1_2::k_theta(theta);
    let field = cover.is_none().then(|| part_1_2::temperature_field(section, alloy.f_o_pa, alloy.buckling_class_a, fire.theta_a, fire.duration_s.max(0.0), theta_calc)).flatten();
    let (r, _) = semio_s_plugin_norm_compliance::record_ndp_reads(|| fire_resistance(section, member, &alloy, &params, theta, field.as_ref()));
    let (r20, _) = semio_s_plugin_norm_compliance::record_ndp_reads(|| fire_resistance(section, member, &alloy, &params, 20.0, None));
    let (n, my, mz) = (gov.n_ed, gov.m_y_ed, gov.m_z_ed);
    let nc = (-n).max(0.0);
    let u_cs = cross_section(gov, &r);
    let u_buck = if nc > 0.0 { (fire_ratio(nc, r.n_b) + fire_ratio(my, r.m_b) + fire_ratio(mz, r.m_z)).min(FIRE_UTILISATION_CEILING) } else { 0.0 };
    let u_ltb = fire_ratio(my, r.m_b);
    let mu0 = cross_section(gov, &r20);
    let theta_cr = part_1_2::critical_temperature_c(mu0);
    let mu0_new = mu0.min(0.8);
    let target = (part_1_2::critical_temperature_c(mu0_new) - 5.0).max(20.0);
    let mut t_hi = fire.duration_s.max(0.0);
    let mut t_lo = 0.0;
    for _ in 0..40 {
        let mid = 0.5 * (t_lo + t_hi);
        if temperature_at(mid) <= target { t_lo = mid; } else { t_hi = mid; }
    }
    let t_target = t_lo;
    let u_loads = if mu0 > 0.8 { (mu0 * 1.2375).max(1.0001) } else { 0.0 };
    let carried: Vec<_> = weighted_actions(&member.actions, |a| if a.kind == ActionKind::Fire { 1.0 } else { part_en1990::psi_row(a.category).psi_2 })
        .into_iter()
        .map(|a| if a.kind == ActionKind::Fire { semio_s_artifact_norm_en1999_model::MemberAction { kind: ActionKind::Permanent, ..a } } else { a })
        .collect();
    let u_theta = |theta_a: f64| fire_utilisation_at(member, section, material, annex, part_1_2::member_temperature_c(theta_a, a_m_v, fire.duration_s.max(0.0), cover.as_ref()));
    let failing = u_cs > 1.0 || u_buck > 1.0 || u_ltb > 1.0;
    let theta_lowers = semio_s_plugin_norm_compliance::record_ndp_reads(|| failing && fire.theta_a > target && u_theta(target).zip(u_theta(fire.theta_a)).is_some_and(|(lowered, current)| lowered < current)).0;
    let temperature_remedies = |u: f64, reads: &[(&str, f64)]| -> Vec<Remedy> {
        let mut rem = Vec::new();
        if u <= 1.0 { return rem; }
        let subject = |path: &str| SubjectRef::new(&fire.id, format!("fireScenarios[id={}].{path}", fire.id), loc("Fire scenario", "Brandszenario"));
        if theta_lowers {
            rem.push(Remedy::at_most(subject("thetaA"), q_temp(fire.theta_a), q_temp(target), loc("Lower the member design temperature below the critical temperature.", "Bemessungstemperatur des Bauteils unter die kritische Temperatur senken.")));
        }
        if theta_calc > target {
            rem.push(Remedy::at_most(subject("durationS"), q_time(fire.duration_s), q_time(t_target), loc("Shorten the required fire resistance duration.", "Geforderte Feuerwiderstandsdauer verkürzen.")));
        }
        if let Some(i) = insulation.filter(|i| i.thickness > 0.0 && theta_calc > target) {
            let covered = |d: f64| part_1_2::protected_temperature_c(fire.theta_a, a_m_v, fire.duration_s.max(0.0), &part_1_2::Insulation { thickness: d, ..part_1_2::Insulation::from(i) });
            let light = |d: f64| part_1_2::Insulation { thickness: d, ..part_1_2::Insulation::from(i) }.heat_ratio(a_m_v) <= part_1_2::MAX_HEAT_RATIO;
            if let Some(d) = (1..=40).map(|n| i.thickness * 1.25f64.powi(n)).take_while(|d| light(*d)).find(|d| covered(*d) <= target) {
                rem.push(Remedy::at_least(SubjectRef::new(&i.id, format!("fireInsulations[id={}].thickness", i.id), loc("Fire insulation", "Brandschutzbekleidung")), q_length(i.thickness), q_length(d), loc("Thicken the fire insulation.", "Brandschutzbekleidung verstärken.")));
            }
        }
        if u < FIRE_UTILISATION_CEILING && mu0 < FIRE_UTILISATION_CEILING {
            rem.extend(leaf_remedies("members", &member.id, &carried, u_loads, &member_label(&member.id), "Reduce the fire-situation load", "Last der Brandsituation senken", reads));
            if rem.is_empty() {
                rem.extend(leaf_remedies("members", &member.id, &carried, u.max(1.0001), &member_label(&member.id), "Reduce the fire-situation load", "Last der Brandsituation senken", reads));
            }
        }
        rem
    };
    let utilisations = |theta_0: f64, duration: f64| {
        semio_s_plugin_norm_compliance::record_ndp_reads(|| {
            let theta = part_1_2::member_temperature_c(theta_0, a_m_v, duration, cover.as_ref());
            let field = cover.is_none().then(|| part_1_2::temperature_field(section, alloy.f_o_pa, alloy.buckling_class_a, theta_0, duration, theta)).flatten();
            let r = fire_resistance(section, member, &alloy, &params, theta, field.as_ref());
            let buckling = if nc > 0.0 { (fire_ratio(nc, r.n_b) + fire_ratio(my, r.m_b) + fire_ratio(mz, r.m_z)).min(FIRE_UTILISATION_CEILING) } else { 0.0 };
            [cross_section(gov, &r), buckling, fire_ratio(my, r.m_b)]
        }).0
    };
    let joint_remedies = |row: usize, reads: &[(&str, f64)]| -> Vec<Remedy> {
        if theta_calc > target && utilisations(fire.theta_a, t_target)[row] <= 1.0 { return Vec::new(); }
        let theta_0 = if fire.theta_a > target { AMBIENT_C } else { fire.theta_a };
        let (mut lo, mut hi) = (0.0, fire.duration_s.max(0.0));
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if part_1_2::member_temperature_c(theta_0, a_m_v, mid, cover.as_ref()) <= target { lo = mid; } else { hi = mid; }
        }
        let u = utilisations(theta_0, lo)[row];
        if lo <= 0.0 || u >= FIRE_UTILISATION_CEILING { return Vec::new(); }
        let subject = |path: &str| SubjectRef::new(&fire.id, format!("fireScenarios[id={}].{path}", fire.id), loc("Fire scenario", "Brandszenario"));
        let mut rem = Vec::new();
        if theta_0 < fire.theta_a {
            rem.push(Remedy::at_most(subject("thetaA"), q_temp(fire.theta_a), q_temp(theta_0), loc("Start from the ambient member temperature.", "Von der Umgebungstemperatur des Bauteils ausgehen.")));
        }
        if lo < fire.duration_s {
            rem.push(Remedy::at_most(subject("durationS"), q_time(fire.duration_s), q_time(lo), loc("Shorten the fire duration and reduce the fire-situation loads together.", "Branddauer verkürzen und die Lasten der Brandsituation gemeinsam senken.")));
        }
        rem.extend(leaf_remedies("members", &member.id, &carried, u, &member_label(&member.id), "Reduce the fire-situation load together with the temperature", "Last der Brandsituation zusammen mit der Temperatur senken", reads));
        jointly(rem)
    };
    let (mut note_en, mut note_de) = member_gaps(member, section);
    let weight = cover.as_ref().map_or(0.0, |i| i.heat_ratio(a_m_v));
    let heavy = weight > part_1_2::MAX_HEAT_RATIO;
    if heavy {
        note_en.push_str(&format!("; the insulation stores φ = {weight:.1} times the heat of the metal, and above φ = {:.0} the stepwise formula gives too low a temperature, so this row stays open: use a thinner or lighter insulation (insulation thickness) or an advanced calculation", part_1_2::MAX_HEAT_RATIO));
        note_de.push_str(&format!("; die Bekleidung speichert das φ = {}-Fache der Wärme des Metalls, und oberhalb von φ = {:.0} liefert die schrittweise Formel eine zu niedrige Temperatur, daher bleibt diese Zeile offen: dünnere oder leichtere Bekleidung wählen (Dicke der Bekleidung) oder genauer rechnen", semio_s_plugin_norm_compliance::german_number(format_args!("{weight:.1}")), part_1_2::MAX_HEAT_RATIO));
    }
    let tag_en = format!("θ_a = {theta:.0} °C (start {:.0} °C, A_m/V = {a_m_v:.0} 1/m), k_θ = {k:.3}, γ_M,fi = {:.2} (fire {}, lead {}){note_en}", fire.theta_a, params.gamma_m_fi, gov.label(), gov.action_id);
    let tag_de = format!("θ_a = {theta:.0} °C (Start {:.0} °C, A_m/V = {a_m_v:.0} 1/m), k_θ = {}, γ_M,fi = {} (Brand {}, führend {}){note_de}", fire.theta_a, semio_s_plugin_norm_compliance::german_number(format_args!("{k:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.gamma_m_fi)), gov.label(), gov.action_id);
    let subject = SubjectRef::new(&fire.id, format!("fireScenarios[id={}].durationS", fire.id), fire_label(&fire.id));
    let cl = |s: &str| ClauseId::new("EN 1999-1-2", format!("§{s}"), s);
    let factors = [gov.ndps.clone(), semio_s_plugin_norm_compliance::record_ndp_reads(part_1_2::log_table_reads).1].concat();
    let mk = |id: String, sec: &str, title: (&str, &str), computed: Quantity, limit: Quantity, expl_en: String, expl_de: String, u: f64, reads: &[(&str, f64)]| {
        let rows = if id.contains(".fire.buckling.") { &r.rows.buckling } else if id.contains(".fire.ltb.") { &r.rows.lateral } else { &r.rows.section };
        let rests_on = [factors.as_slice(), rows.as_slice()].concat();
        let row = if id.contains(".fire.buckling.") { 1 } else if id.contains(".fire.ltb.") { 2 } else { 0 };
        let assumed = AssumedLengths::of(id.strip_suffix(&format!(".{}", fire.id)).unwrap_or(&id), LengthUse::of(section), member, gov);
        partly_covered(utilization_builder(id, "DIN EN 1999-1-2", cl(sec), subject.clone(), loc(title.0, title.1), computed, limit, annex, &rests_on, loc(&format!("{expl_en}{}", assumed.note.0), &format!("{expl_de}{}", assumed.note.1)), [temperature_remedies(u, reads), if u > 1.0 { joint_remedies(row, reads) } else { Vec::new() }, assumed.remedies(member, u)].concat()), u, note_en.is_empty() && assumed.open.is_empty()).build()
    };
    let (cross_en, cross_de) = in_both(format!("N_fi,Rd = {:.1} kN (tension) / {:.1} kN (compression), M_fi,y,Rd = {:.2} kNm, M_fi,z,Rd = {:.2} kNm, V_fi,z,Rd = {:.1} kN, V_fi,y,Rd = {:.1} kN, N_Ed = {:.1} kN, M_y,Ed = {:.2} kNm", r.n_t / 1e3, r.n_c / 1e3, r.m_y / 1e3, r.m_z / 1e3, r.v_z / 1e3, r.v_y / 1e3, n / 1e3, my / 1e3), &[("tension", "Zug"), ("compression", "Druck")]);
    let theta_reads = [("nK", n), ("mYK", my), ("mZK", mz), ("vYK", gov.v_y_ed), ("vZK", gov.v_z_ed)];
    let mut out = vec![
        mk(format!("en1999.1-2.fire.{}", fire.id), "4.2", ("Fire resistance of the cross-section", "Feuerwiderstand des Querschnitts"), q_dim(u_cs), q_dim(1.0),
            format!("{cross_en}; {tag_en}"), format!("{cross_de}; {tag_de}"), u_cs, &theta_reads),
        mk(format!("en1999.1-2.fire.buckling.{}", fire.id), "4.2.3", ("Buckling with bending in fire", "Knicken mit Biegung im Brandfall"), q_dim(u_buck), q_dim(1.0),
            format!("N_b,fi,Rd = {:.1} kN, the lowest of both flexural axes and of torsional buckling, with λ̄_θ = λ̄·√(k_0.2/k_E) not below λ̄ and the factor 1.2 for creep; N/N_b + M_y/M_b + M_z/M_z,Rd; {tag_en}", r.n_b / 1e3),
            format!("N_b,fi,Rd = {} kN, der kleinste Wert aus Biegeknicken um beide Achsen und Drillknicken, mit λ̄_θ = λ̄·√(k_0,2/k_E) nicht unter λ̄ und dem Faktor 1,2 für Kriechen; N/N_b + M_y/M_b + M_z/M_z,Rd; {tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", r.n_b / 1e3))), u_buck, &[("nK", n.min(0.0)), ("mYK", my), ("mZK", mz)]),
        mk(format!("en1999.1-2.fire.ltb.{}", fire.id), "4.2.3", ("Lateral-torsional buckling in fire", "Biegedrillknicken im Brandfall"), q_moment(my.abs()), q_moment(floor_limit(my, r.m_b)),
            format!("M_b,fi,Rd = {:.2} kNm; {tag_en}", r.m_b / 1e3),
            format!("M_b,fi,Rd = {} kNm; {tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", r.m_b / 1e3))), u_ltb, &[("mYK", my)]),
        descriptive(CheckResult::assess(format!("en1999.1-2.fire.theta-cr.{}", fire.id), "DIN EN 1999-1-2", cl("4.2.5"), subject.clone(), loc("Member temperature beside the critical temperature of this calculation", "Bauteiltemperatur neben der kritischen Temperatur dieser Berechnung"))
            .temperature_c_utilization(theta, theta_cr.max(1.0)))
            .annex(annex)
            .ndps(&[na_de::AnnexParams::GAMMA_M_FI])
            .ndps(&[factors.as_slice(), r20.rows.section.as_slice()].concat())
            .ndp_reads()
            .explanation(loc(&format!("μ_0 = {mu0:.3} gives θ_cr = {theta_cr:.0} °C, derived from k_0.2(θ) and no limit of the standard; {tag_en}"),
                &format!("μ_0 = {} ergibt θ_cr = {theta_cr:.0} °C, aus k_0,2(θ) abgeleitet und kein Grenzwert der Norm; {tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{mu0:.3}")))))
            .build(),
    ];
    let expansion = CheckResult::assess(format!("en1999.1-2.fire.thermal-elongation.{}", fire.id), "DIN EN 1999-1-2",
        cl("3.3.1.1"), subject.clone(), loc("Free thermal elongation of the member", "Freie Wärmedehnung des Bauteils")).annex(annex);
    out.push(match part_1_2::thermal_elongation(theta).filter(|_| !heavy) {
        None if heavy => expansion.not_applicable(loc("The insulation is too heavy for the stepwise temperature formula, so the elongation is not calculated.",
            "Die Bekleidung ist zu schwer für die schrittweise Temperaturformel, daher wird die Dehnung nicht berechnet.")).build(),
        Some(strain) => {
            let length_change = member.length * strain;
            expansion.informative(q_length(length_change))
                .explanation(loc(&format!("At {theta:.1} °C, Δl/l = {strain:.6} and Δl = {:.2} mm for a reference length of {:.2} m at 20 °C.", length_change * 1e3, member.length),
                    &format!("Bei {} °C gilt Δl/l = {} und Δl = {} mm für eine Bezugslänge von {} m bei 20 °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{theta:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{strain:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", length_change * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.length))))).build()
        }
        None => expansion.not_applicable(loc("The fire elongation equation applies above 0 °C and below 500 °C.",
            "Die Gleichung zur Wärmedehnung im Brandfall gilt oberhalb von 0 °C und unterhalb von 500 °C.")).build(),
    });
    let needs_creep = part_1_2::transient_creep_requires_model(fire.duration_s, |seconds| {
        let uniform = temperature_at(seconds);
        if field.as_ref().is_some_and(|f| f.theta_max > 170.0) {
            part_1_2::temperature_field(section, alloy.f_o_pa, alloy.buckling_class_a, fire.theta_a, seconds, uniform)
                .map_or(uniform, |f| uniform.max(f.theta_max))
        } else {
            uniform
        }
    });
    let creep = CheckResult::assess(format!("en1999.1-2.fire.transient-creep.{}", fire.id), "DIN EN 1999-1-2",
        cl("4.3.3"), subject.clone(), loc("Transient thermal creep in advanced analysis", "Instationäres Temperaturkriechen bei erweiterten Verfahren")).annex(annex);
    out.push(if heavy {
        creep.not_applicable(loc("The insulation is too heavy for the stepwise temperature formula, so the time above 170 °C is not known.",
            "Die Bekleidung ist zu schwer für die schrittweise Temperaturformel, daher ist die Zeit oberhalb von 170 °C nicht bekannt.")).build()
    } else if needs_creep {
        creep.not_applicable(loc("The estimated metal temperature exceeds 170 °C for more than 30 min. Advanced resistance analysis requires explicit transient creep modeling.",
            "Die geschätzte Metalltemperatur überschreitet 170 °C länger als 30 min. Ein erweitertes Rechenverfahren erfordert die ausdrückliche Berücksichtigung des instationären Kriechens.")).build()
    } else {
        creep.status(semio_s_plugin_norm_compliance::CheckStatus::Info)
            .explanation(loc("The estimated metal temperature stays outside the combined limit of more than 30 min above 170 °C.",
                "Die geschätzte Metalltemperatur erreicht die kombinierte Grenze von mehr als 30 min oberhalb von 170 °C nicht.")).build()
    });
    if let Some(f) = &field {
        let en = format!("Strip temperatures from {:.0} °C to {:.0} °C after {:.0} min (uniform member temperature {theta:.0} °C): the strength retained is {:.0} % in tension and compression, {:.0} % about y and {:.0} % about z of the uniform estimate; the fire resistances above already contain these factors (EN 1999-1-2 Table 3.1 unverified)", f.theta_min, f.theta_max, fire.duration_s / 60.0, f.n_ratio * 100.0, f.m_y_ratio * 100.0, f.m_z_ratio * 100.0);
        let de = format!("Streifentemperaturen von {:.0} °C bis {:.0} °C nach {:.0} min (einheitliche Bauteiltemperatur {theta:.0} °C): die verbleibende Festigkeit beträgt {:.0} % bei Zug und Druck, {:.0} % um y und {:.0} % um z der einheitlichen Schätzung; die obigen Feuerwiderstände enthalten diese Faktoren bereits (EN 1999-1-2 Tabelle 3.1 ungeprüft)", f.theta_min, f.theta_max, fire.duration_s / 60.0, f.n_ratio * 100.0, f.m_y_ratio * 100.0, f.m_z_ratio * 100.0);
        out.push(CheckResult::assess(format!("en1999.1-2.fire.field.{}", fire.id), "DIN EN 1999-1-2", cl("3.2"), subject.clone(), loc("Temperature field over the section", "Temperaturfeld über den Querschnitt")) .status(semio_s_plugin_norm_compliance::CheckStatus::Info) .annex(annex) .explanation(loc(&en, &de)) .build());
    }
    out
}

fn fatigue_fail(fat: &FatigueDetail, id: &str, title: (&str, &str), en: String, de: String, subject: SubjectRef, one_of: Vec<String>, annex: AnnexChoice) -> CheckResult {
    CheckResult::assess(id, "DIN EN 1999-1-3", ClauseId::new("EN 1999-1-3", "§7.1", "7.1"), subject.clone(), loc(title.0, title.1))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .explanation(loc(&format!("{en} (fatigue detail {}).", fat.id), &format!("{de} (Ermüdungsdetail {}).", fat.id)))
        .annex(annex)
        .remedy(Remedy::one_of(subject, one_of, loc("Pick a valid value.", "Gültigen Wert wählen.")))
        .build()
}

pub fn check_fatigue(fat: &FatigueDetail, member: Option<&AluminiumMember>, annex: AnnexChoice) -> Vec<CheckResult> {
    let params = na_de::AnnexParams::for_choice(annex);
    let subject = |path: &str| SubjectRef::new(&fat.id, format!("fatigueDetails[id={}].{path}", fat.id), loc(&format!("Fatigue {}", fat.id), &format!("Ermüdung {}", fat.id)));
    if member.is_none() && !fat.member_id.is_empty() {
        return vec![fatigue_fail(fat, &format!("en1999.1-3.fat.{}", fat.id), ("Fatigue member reference", "Ermüdungs-Bauteilverweis"),
            format!("Fatigue detail '{}' references missing member '{}'", fat.id, fat.member_id),
            format!("Ermüdungsdetail '{}' verweist auf fehlendes Bauteil '{}'", fat.id, fat.member_id),
            subject("memberId"), vec![fat.member_id.clone()], annex)];
    }
    let (Some(dc), category_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_3::detail_category_delta_sigma_c(&fat.detail_category)) else {
        return vec![fatigue_fail(fat, &format!("en1999.1-3.fat.{}", fat.id), ("Fatigue detail category", "Ermüdungskerbfall"),
            format!("Unknown detail category '{}'", fat.detail_category),
            format!("Unbekannter Kerbfall '{}'", fat.detail_category),
            subject("detailCategory"), vec!["71".into(), "80".into(), "90".into()], annex)];
    };
    if fat.m1 <= 0.0 {
        return vec![fatigue_fail(fat, &format!("en1999.1-3.fat.{}", fat.id), ("Fatigue slope m1", "Ermüdungsneigung m1"),
            format!("The first S–N slope m1 = {} must be positive", fat.m1),
            format!("Die erste Neigung m1 = {} der Wöhlerlinie muss positiv sein", semio_s_plugin_norm_compliance::german_number(fat.m1)),
            subject("m1"), vec!["3.4".into(), "4.3".into()], annex)];
    }
    let m1 = fat.m1;
    let m2 = part_1_3::second_slope(fat.m2, m1);
    let ((d, rd, knee, split, n_d), curve_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        (
            part_1_3::damage(fat.delta_sigma_ed, fat.n_cycles, dc, m1, m2, params.gamma_ff, params.gamma_mf),
            part_1_3::fatigue_strength_pa(dc, m1, m2, fat.n_cycles) / params.gamma_mf,
            part_1_3::delta_sigma_d(dc, m1) / params.gamma_mf,
            part_1_3::knee_split(&[(fat.delta_sigma_ed, fat.n_cycles)], dc, m1, params.gamma_ff, params.gamma_mf),
            part_1_3::cycles().n_d,
        )
    });
    let rows = [category_rows, curve_rows].concat();
    let ed = fat.delta_sigma_ed.abs() * params.gamma_ff;
    let make_remedies = |u: f64| -> Vec<Remedy> {
        let mut rem = Vec::new();
        if u <= 1.0 { return rem; }
        let (mut lo, mut hi) = (0.0, fat.delta_sigma_ed);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if part_1_3::damage(mid, fat.n_cycles, dc, m1, m2, params.gamma_ff, params.gamma_mf) <= 0.98 && mid * params.gamma_ff <= rd { lo = mid; } else { hi = mid; }
        }
        rem.push(Remedy::at_most(subject("deltaSigmaEd"), q_stress(fat.delta_sigma_ed), q_stress(lo), loc(&format!("Reduce Δσ_Ed to at most {:.1} MPa.", lo / 1e6), &format!("Δσ_Ed auf höchstens {} MPa reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lo / 1e6))))));
        let better = part_1_3::categories_where(|v| {
            part_1_3::damage(fat.delta_sigma_ed, fat.n_cycles, v, m1, m2, params.gamma_ff, params.gamma_mf) <= 0.98 && ed <= part_1_3::fatigue_strength_pa(v, m1, m2, fat.n_cycles) / params.gamma_mf
        });
        if !better.is_empty() {
            rem.push(Remedy::one_of(subject("detailCategory"), better, loc("Select a higher Annex J detail category.", "Höheren Annex-J-Kerbfall wählen.")));
        }
        rem
    };
    let (sn_en, sn_de) = in_both(format!("Detail {}, Δσ_C = {:.0} MPa, m1 = {m1:.1}, m2 = {m2:.1}, Δσ_D = {:.1} MPa, Δσ_L = {:.1} MPa, γ_Ff = {:.2}, γ_Mf = {:.2}, n = {:.3e}", fat.detail_category, dc / 1e6, part_1_3::delta_sigma_d(dc, m1) / 1e6, part_1_3::delta_sigma_l(dc, m1, m2) / 1e6, params.gamma_ff, params.gamma_mf, fat.n_cycles), &[("Detail", "Kerbfall")]);
    let (range_en, range_de) = second_slope_note(fat.m2, fat.n_cycles > n_d);
    let (damage_en, damage_de) = second_slope_note(fat.m2, split.below);
    let cl = ClauseId::new("EN 1999-1-3", "§7.1", "7.1");
    vec![
        open_without_second_slope(utilization_builder(format!("en1999.1-3.fat.{}", fat.id), "DIN EN 1999-1-3", cl.clone(), subject("deltaSigmaEd"),
            loc("Fatigue damage D = Σ n/N (Palmgren–Miner)", "Ermüdungsschädigung D = Σ n/N (Palmgren–Miner)"), q_dim(d), q_dim(1.0), annex, &rows,
            loc(&format!("D = {d:.3} ≤ 1; {sn_en}; member {}{damage_en}", fat.member_id), &format!("D = {} ≤ 1; {sn_de}; Bauteil {}{damage_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{d:.3}")), fat.member_id)), make_remedies(d)), fat.m2 <= 0.0 && split.below, split.above > 1.0, subject("m2")).build(),
        open_without_second_slope(utilization_builder(format!("en1999.1-3.fat.range.{}", fat.id), "DIN EN 1999-1-3", cl, subject("deltaSigmaEd"),
            loc("Stress range γ_Ff·Δσ_Ed ≤ Δσ_R(N)/γ_Mf", "Spannungsschwingbreite γ_Ff·Δσ_Ed ≤ Δσ_R(N)/γ_Mf"), q_stress(ed), q_stress(rd.max(1e-9)), annex, &rows,
            loc(&format!("Δσ_R(N)/γ_Mf = {:.1} MPa; {sn_en}; member {}{range_en}", rd / 1e6, fat.member_id), &format!("Δσ_R(N)/γ_Mf = {} MPa; {sn_de}; Bauteil {}{range_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e6)), fat.member_id)), make_remedies(ed / rd.max(1e-9))), fat.m2 <= 0.0 && fat.n_cycles > n_d, ed > knee, subject("m2")).build(),
    ]
}

/// 🕳️ What a missing second slope means for a row: nothing when `entered` is positive, a note that it does not count when the row is `used` without it, else the reason why the row is open.
pub fn second_slope_note(entered: f64, used: bool) -> (&'static str, &'static str) {
    match (entered > 0.0, used) {
        (true, _) => ("", ""),
        (false, false) => ("; m2 is not entered and does not count here", "; m2 ist nicht eingegeben und zählt hier nicht"),
        (false, true) => (
            "; m2 is not entered: the calculation assumes m1 + 2, which was not confirmed in the print of the standard, so it proves nothing; enter m2",
            "; m2 ist nicht eingegeben: gerechnet wird mit der Annahme m1 + 2, die am Druck der Norm nicht bestätigt ist und daher nichts nachweist; m2 eingeben",
        ),
    }
}

/// 🕳️ A fatigue row that rests on an assumed second slope (`assumed`) is open and names the input `m2`; a failure that needs no second slope (`proven`) stays a failure.
pub fn open_without_second_slope(check: semio_s_plugin_norm_compliance::CheckBuilder, assumed: bool, proven: bool, m2: SubjectRef) -> semio_s_plugin_norm_compliance::CheckBuilder {
    if !assumed { return check; }
    let check = check.remedy(Remedy::advisory(m2, loc("Enter the second slope m2 of the S–N curve of the detail category.", "Zweite Neigung m2 der Wöhlerlinie des Kerbfalls eingeben.")));
    if proven { check } else { check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis) }
}

/// 📊 The Palmgren–Miner check of one stress-range spectrum (EN 1999-1-3 §7: D = Σ n_i/N_i ≤ 1): `group` holds the fatigue details of one member and one detail category, each row one block (Δσ_Ed, n); a group of one row is covered by [`check_fatigue`]. The remedies scale every block range down (all at once) or raise the category of every row.
pub fn check_fatigue_spectrum(group: &[&FatigueDetail], annex: AnnexChoice) -> Vec<CheckResult> {
    let Some(first) = group.first().filter(|_| group.len() > 1) else { return Vec::new() };
    let (Some((dc, m1, m2)), category_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_3::spectrum_curve(first)) else { return Vec::new() };
    let params = na_de::AnnexParams::for_choice(annex);
    let blocks: Vec<(f64, f64)> = group.iter().map(|d| (d.delta_sigma_ed, d.n_cycles)).collect();
    let total = |dc: f64, scale: f64| part_1_3::spectrum_damage(&blocks.iter().map(|(ds, n)| (ds * scale, *n)).collect::<Vec<_>>(), dc, m1, m2, params.gamma_ff, params.gamma_mf);
    let ((d_total, split), curve_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (total(dc, 1.0), part_1_3::knee_split(&blocks, dc, m1, params.gamma_ff, params.gamma_mf)));
    let rows = [category_rows, curve_rows].concat();
    let (note_en, note_de) = second_slope_note(first.m2, split.below);
    let shares: Vec<f64> = blocks.iter().map(|(ds, n)| part_1_3::damage(*ds, *n, dc, m1, m2, params.gamma_ff, params.gamma_mf)).collect();
    let governing = shares.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i);
    let subject = |row: &FatigueDetail, path: &str| SubjectRef::new(&row.id, format!("fatigueDetails[id={}].{path}", row.id), loc(&format!("Fatigue {}", row.id), &format!("Ermüdung {}", row.id)));
    let mut remedies = Vec::new();
    if d_total > 1.0 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if total(dc, mid) <= 0.98 { lo = mid; } else { hi = mid; }
        }
        for row in group {
            remedies.push(Remedy::at_most(subject(row, "deltaSigmaEd"), q_stress(row.delta_sigma_ed), q_stress(row.delta_sigma_ed * lo), loc(&format!("Scale every block range of the spectrum by {lo:.2}."), &format!("Alle Blockspannungsschwingbreiten des Kollektivs mit {} skalieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{lo:.2}"))))));
        }
        let better = part_1_3::categories_where(|dc| total(dc, 1.0) <= 0.98);
        if !better.is_empty() {
            for row in group {
                remedies.push(Remedy::one_of(subject(row, "detailCategory"), better.clone(), loc("Select a higher Annex J detail category for every block of the spectrum.", "Höheren Annex-J-Kerbfall für alle Blöcke des Kollektivs wählen.")));
            }
        }
    }
    let list = |number: fn(std::fmt::Arguments<'_>) -> String| group.iter().zip(&shares).map(|(d, s)| format!("{}: Δσ = {} MPa, n = {}, D = {}", d.id, number(format_args!("{:.1}", d.delta_sigma_ed / 1e6)), number(format_args!("{:.2e}", d.n_cycles)), number(format_args!("{s:.3}")))).collect::<Vec<_>>().join("; ");
    let (list, list_de) = (list(std::fmt::format), list(|n| semio_s_plugin_norm_compliance::german_number(n)));
    let eq = part_1_3::equivalent_range(&blocks, m1);
    let text = format!("D = Σ n/N = {d_total:.3} over {} blocks of detail category {} (Δσ_C = {:.0} MPa, m1 = {m1:.1}, m2 = {m2:.1}, γ_Ff = {:.2}, γ_Mf = {:.2}); governing block {} with {:.0} % of the damage; Δσ_eq(m1) = {:.1} MPa; {list}", group.len(), first.detail_category, dc / 1e6, params.gamma_ff, params.gamma_mf, group[governing].id, 100.0 * shares[governing] / d_total.max(1e-300), eq / 1e6);
    let text_de = format!("D = Σ n/N = {} über {} Blöcke des Kerbfalls {} (Δσ_C = {:.0} MPa, m1 = {}, m2 = {}, γ_Ff = {}, γ_Mf = {}); maßgebender Block {} mit {:.0} % der Schädigung; Δσ_eq(m1) = {} MPa; {list_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{d_total:.3}")), group.len(), first.detail_category, dc / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{m1:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{m2:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.gamma_ff)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.gamma_mf)), group[governing].id, 100.0 * shares[governing] / d_total.max(1e-300), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", eq / 1e6)));
    vec![open_without_second_slope(utilization_builder(format!("en1999.1-3.fat.miner.{}", first.id), "DIN EN 1999-1-3", ClauseId::new("EN 1999-1-3", "§7.1", "7.1"), subject(first, "deltaSigmaEd"), loc("Fatigue damage of the spectrum D = Σ n/N (Palmgren–Miner)", "Ermüdungsschädigung des Kollektivs D = Σ n/N (Palmgren–Miner)"), q_dim(d_total), q_dim(1.0), annex, &rows, loc(&format!("{text}{note_en}"), &format!("{text_de}{note_de}")), remedies), first.m2 <= 0.0 && split.below, split.above > 1.0, subject(first, "m2")).build()]
}
//#endregion 🔖️ComplianceHelpers
