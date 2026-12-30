//! 🔩️ Joint checks: the bolted and welded joint checks of EN 1993-1-8. See [`super`].

use super::*;

/// 🔩 β_Lf of a long joint (EN 1993-1-8 3.8) with `rows` bolt rows at the pitch of the joint.
fn long_joint(joint: &SteelJoint, rows: u32) -> f64 {
    crate::clauses::joints::beta_lf(f64::from(rows.saturating_sub(1)) * joint.pitch * 1e3, joint.bolt_diameter * 1e3)
}

/// 🔩 The fewest bolt rows from the entered number on for which `holds`, up to four times the need `estimate`; each number is recalculated because a longer joint is weaker per bolt.
fn enough_rows(joint: &SteelJoint, estimate: f64, holds: impl Fn(u32) -> bool) -> Option<u32> {
    let most = (4.0 * estimate.max(1.0)).min(f64::from(crate::model_range::BOLT_ROWS)) as u32;
    (joint.bolt_rows.max(1)..=most).find(|rows| holds(*rows))
}

/// 🔩 F_b,Rd (N) of the joint with the end distance, pitch and plate thickness given; the only bolt row of a single lap joint carries at most 1.5 f_u d t/γ_M2 per bolt (3.6.1(10)).
fn joint_bearing(joint: &SteelJoint, params: AnnexParams, alpha_b: f64, k1: f64, t: f64) -> f64 {
    let bolts = joint.bolt_rows.saturating_mul(joint.bolts_per_row);
    let full = part_1_8::bolt_bearing_resistance_n(k1, alpha_b, joint.plate_fu, joint.bolt_diameter, t, bolts, params.gamma_m2);
    if single_lap(joint) { full.min(part_1_8::bolt_bearing_resistance_n(1.5, 1.0, joint.plate_fu, joint.bolt_diameter, t, bolts, params.gamma_m2)) } else { full }
}

fn single_lap(joint: &SteelJoint) -> bool {
    joint.shear_planes <= 1 && joint.bolt_rows == 1
}

/// 🩹️ The changes that carry `shear_ed` in bearing (EN 1993-1-8 Table 3.4), each recalculated: the end distance or the pitch alone, both together when both limit α_b, and otherwise the plate thickness, because α_b ends at 1.0 and f_ub/f_u.
fn bearing_remedies(joint: &SteelJoint, params: AnnexParams, shear_ed: f64, d0: f64, f_ub: f64) -> Vec<Remedy> {
    let gauge = if joint.gauge > 0.0 { joint.gauge } else { joint.pitch };
    let n_bolts = joint.bolt_rows.saturating_mul(joint.bolts_per_row);
    let carries = |e1: f64, p1: f64, t: f64| {
        let p2 = if joint.gauge > 0.0 { gauge } else { p1 };
        let (alpha_b, k1) = (part_1_8::bearing_alpha_b(e1, p1, d0, f_ub, joint.plate_fu), part_1_8::bearing_k1(joint.edge_distance, p2, d0));
        joint_bearing(joint, params, alpha_b, k1, t) >= shear_ed
    };
    let k1 = part_1_8::bearing_k1(joint.edge_distance, gauge, d0);
    let alpha = shear_ed * params.gamma_m2 / (k1 * joint.plate_fu * joint.bolt_diameter * joint.plate_thickness * f64::from(n_bolts)) * (1.0 + 1e-9);
    let (e1, p1, t) = (joint.end_distance, joint.pitch, joint.plate_thickness);
    let (e1_req, p1_req) = ((alpha * 3.0 * d0).max(e1), ((alpha + crate::clauses::joints::inner_bolt_constant()) * 3.0 * d0).max(p1));
    let path = |leaf: &str| format!("joints[id={}].{leaf}", joint.id);
    let longer_end = |options: Vec<String>| Remedy {
        options,
        ..Remedy::at_least(
            subject_joint(joint, &path("endDistance")),
            length_m(e1),
            length_m(e1_req),
            loc(&format!("Increase end distance e1 from {:.0} mm to at least {:.0} mm.", e1 * 1000.0, (e1_req * 1000.0).ceil()), &format!("Randabstand e1 von {:.0} mm auf mindestens {:.0} mm erhöhen.", e1 * 1000.0, (e1_req * 1000.0).ceil())),
        )
    };
    let wider_pitch = |options: Vec<String>| Remedy {
        options,
        ..Remedy::at_least(
            subject_joint(joint, &path("pitch")),
            length_m(p1),
            length_m(p1_req),
            loc(&format!("Increase pitch p1 to at least {:.0} mm.", (p1_req * 1000.0).ceil()), &format!("Lochabstand p1 auf mindestens {:.0} mm erhöhen.", (p1_req * 1000.0).ceil())),
        )
    };
    let mut changes = Vec::new();
    if e1_req.is_finite() && e1_req > e1 && carries(e1_req, p1, t) {
        changes.push(longer_end(Vec::new()));
    }
    if p1_req.is_finite() && p1_req > p1 && carries(e1, p1_req, t) {
        changes.push(wider_pitch(Vec::new()));
    }
    if changes.is_empty() && e1_req.is_finite() && p1_req.is_finite() && e1_req > e1 && p1_req > p1 && carries(e1_req, p1_req, t) {
        let both = vec![path("endDistance"), path("pitch")];
        changes.extend([longer_end(both.clone()), wider_pitch(both)]);
    }
    let present = joint_bearing(joint, params, part_1_8::bearing_alpha_b(e1, p1, d0, f_ub, joint.plate_fu), k1, t);
    let thicker = t * shear_ed / present * (1.0 + 1e-9);
    if thicker.is_finite() && carries(e1, p1, thicker) {
        changes.push(Remedy::at_least(
            subject_joint(joint, &path("plateThickness")),
            length_m(t),
            length_m(thicker),
            loc(&format!("Increase the plate thickness to at least {:.1} mm.", thicker * 1000.0), &format!("Blechdicke auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", thicker * 1000.0)))),
        ));
    }
    if changes.is_empty() {
        changes.push(Remedy::advisory(subject_joint(joint, &path("edgeDistance")), loc("The distances give this joint no bearing resistance: enlarge edge distance, end distance and pitch together.", "Mit diesen Abständen hat der Anschluss keine Lochleibungstragfähigkeit: Randabstände und Lochabstand gemeinsam vergrößern.")));
    }
    changes
}

/// 🧵 The longitudinal and transverse force (N) of a weld from one ultimate combination, or as entered.
#[derive(Clone)]
struct WeldForces {
    par: f64,
    perp: f64,
    combination_id: String,
    ndps: Vec<&'static str>,
}

/// 📏️ The least weld throat from `start` on that satisfies `holds`: `start` is the exact solution, so only its last digits are raised; `None` when the start is no positive length or no throat satisfies the criterion (weld length or strength not positive).
fn least_throat(start: f64, holds: impl Fn(f64) -> bool) -> Option<f64> {
    (start.is_finite() && start > 0.0).then(|| std::iter::successors(Some(start), |a| Some(a.next_up())).take(64).find(|a| holds(*a))).flatten()
}

/// 🔩 Checks every joint: bolted shear, bearing and tension and welded joint resistances.
pub(super) fn check_joints(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    for joint in document.joints.iter().filter(|e| scope.admits("joints", &e.id)) {
        let shear_forces: Vec<(String, f64)> = joint.actions.iter().map(|a| (a.load_case_id.clone(), a.shear)).collect();
        let tension_forces: Vec<(String, f64)> = joint.actions.iter().map(|a| (a.load_case_id.clone(), a.tension)).collect();
        let shear_combos = combine_scalar_forces(document, &shear_forces);
        let tension_combos = combine_scalar_forces(document, &tension_forces);
        let Peak { value: shear_ed, combination_id: shear_gov, ndps: shear_ndps } = peak_scalar(&shear_combos, f64::abs);
        let Peak { value: tension_ed, combination_id: tension_gov, ndps: tension_ndps } = peak_scalar(&tension_combos, |v| v);
        let pairs = joint_force_pairs(document, joint);

        if joint.kind == semio_s_artifact_norm_en1993_model::JointKind::Bolted {
            let n_bolts = joint.bolt_rows.saturating_mul(joint.bolts_per_row);
            let a_s = part_1_8::bolt_as(joint.bolt_diameter);
            let (f_ub, class_reads) = record_ndp_reads(|| part_1_8::bolt_fub(&joint.bolt_class));
            let d0 = crate::clauses::joints::hole_diameter(joint.bolt_diameter * 1000.0) / 1000.0;
            let (alpha_v, shear_reads) = record_ndp_reads(|| crate::clauses::joints::alpha_v(&joint.bolt_class, true));
            let p1 = joint.pitch;
            let p2 = if joint.gauge > 0.0 { joint.gauge } else { joint.pitch };
            let fv_of = |rows: u32| part_1_8::bolt_shear_resistance_n(rows.saturating_mul(joint.bolts_per_row), a_s, f_ub, joint.shear_planes.max(1), alpha_v, params.gamma_m2) * long_joint(joint, rows);
            let (fv, beta_lf) = (fv_of(joint.bolt_rows), long_joint(joint, joint.bolt_rows));
            let (long_en, long_de) = if beta_lf < 1.0 { (format!(", long joint β_Lf={beta_lf:.3}"), format!(", langer Anschluss β_Lf={}", semio_s_plugin_norm_compliance::german_number(format_args!("{beta_lf:.3}")))) } else { (String::new(), String::new()) };
            let ((alpha_b, k1), bearing_reads) = record_ndp_reads(|| (part_1_8::bearing_alpha_b(joint.end_distance, p1, d0, f_ub, joint.plate_fu), part_1_8::bearing_k1(joint.edge_distance, p2, d0)));
            let fb = joint_bearing(joint, params, alpha_b, k1, joint.plate_thickness);
            let (lap_en, lap_de) = if single_lap(joint) { (", single lap joint with one bolt row: at most 1.5 f_u d t/γ_M2 per bolt", ", einschnittiger Anschluss mit einer Schraubenreihe: höchstens 1,5 f_u d t/γ_M2 je Schraube") } else { ("", "") };
            let (ft, tension_reads) = record_ndp_reads(|| part_1_8::bolt_tension_resistance_n(n_bolts, a_s, f_ub, params.gamma_m2));

            let mut b = CheckResult::assess(
                format!("en1993.1-8.3.6.shear.{}", joint.id),
                "DIN EN 1993-1-8",
                ClauseId::new("EN 1993-1-8", "3", "3.6.1"),
                subject_joint(joint, &format!("joints[id={}].actions", joint.id)),
                loc("Bolt shear", "Schraubenschub"),
            )
            .annex(annex)
            .ndps(&shear_ndps)
            .ndp(AnnexParams::GAMMA_M2)
            .ndps(&class_reads)
            .ndps(&shear_reads)
            .utilization(force_n(shear_ed), force_n(fv))
            .explanation(loc(
                &format!("F_v,Ed={:.1} kN (gov. {}), F_v,Rd={:.1} kN ({}×M{:.0} {}{long_en}).", shear_ed / 1000.0, shear_gov, fv / 1000.0, n_bolts, joint.bolt_diameter * 1000.0, joint.bolt_class),
                &format!("Schraubenschub F_v,Ed={} kN (maßgebend {}), F_v,Rd={} kN ({}×M{:.0} {}{long_de}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", shear_ed / 1000.0)), shear_gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fv / 1000.0)), n_bolts, joint.bolt_diameter * 1000.0, joint.bolt_class),
            ));
            if shear_ed > fv {
                let one = part_1_8::bolt_shear_resistance_n(1, a_s, f_ub, joint.shear_planes.max(1), alpha_v, params.gamma_m2);
                let rows = shear_ed / one / f64::from(joint.bolts_per_row.max(1));
                let n_req = enough_rows(joint, rows, |rows| fv_of(rows) >= shear_ed).unwrap_or((rows.ceil() as u32).max(1)).saturating_mul(joint.bolts_per_row.max(1));
                b = b.remedy(Remedy::at_least(
                    subject_joint(joint, &format!("joints[id={}].boltRows", joint.id)),
                    dimensionless(joint.bolt_rows as f64),
                    dimensionless(f64::from(n_req.div_ceil(joint.bolts_per_row.max(1)))),
                    loc(
                        &format!("Increase to at least {} bolts (e.g. {} rows × {}).", n_req, n_req.div_ceil(joint.bolts_per_row.max(1)), joint.bolts_per_row),
                        &format!("Mindestens {} Schrauben vorsehen (z. B. {} Reihen × {}).", n_req, n_req.div_ceil(joint.bolts_per_row.max(1)), joint.bolts_per_row),
                    ),
                ));
                let d_opts = ["0.022", "0.024", "0.027", "0.030"].iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
                b = b.remedy(Remedy::one_of(
                    subject_joint(joint, &format!("joints[id={}].boltDiameter", joint.id)),
                    d_opts.clone(),
                    loc(
                        &format!("Or increase bolt diameter (m): {}.", d_opts.join(", ")),
                        &format!("Oder Schraubendurchmesser erhöhen (m): {}.", semio_s_plugin_norm_compliance::german_number(d_opts.join("; "))),
                    ),
                ));
            }
            report.push(forgotten_entries::open(b, shear_ed <= fv, &[forgotten_entries::joint_actions(joint)]).build());

            let mut b = CheckResult::assess(
                format!("en1993.1-8.3.6.bearing.{}", joint.id),
                "DIN EN 1993-1-8",
                ClauseId::new("EN 1993-1-8", "3", "3.6.1"),
                subject_joint(joint, &format!("joints[id={}].pitch", joint.id)),
                loc("Bolt bearing", "Lochleibung"),
            )
            .annex(annex)
            .ndps(&shear_ndps)
            .ndp(AnnexParams::GAMMA_M2)
            .ndps(&class_reads)
            .ndps(&bearing_reads)
            .utilization(force_n(shear_ed), force_n(fb))
            .explanation(loc(
                &format!("F_b,Ed={:.1} kN (gov. {}), F_b,Rd={:.1} kN (α_b={:.2} from e1/p1, k1={:.2} from e2/p2{lap_en}).", shear_ed / 1000.0, shear_gov, fb / 1000.0, alpha_b, k1),
                &format!("Lochleibung F_b,Ed={} kN (maßgebend {}), F_b,Rd={} kN (α_b={} aus e1/p1, k1={} aus e2/p2{lap_de}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", shear_ed / 1000.0)), shear_gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fb / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", alpha_b)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", k1))),
            ));
            if shear_ed > fb {
                b = bearing_remedies(joint, params, shear_ed, d0, f_ub).into_iter().fold(b, |b, change| b.remedy(change));
            }
            report.push(forgotten_entries::open(b, shear_ed <= fb, &[forgotten_entries::joint_actions(joint)]).build());

            if tension_ed > 0.0 {
                let mut b = CheckResult::assess(
                    format!("en1993.1-8.3.6.tension.{}", joint.id),
                    "DIN EN 1993-1-8",
                    ClauseId::new("EN 1993-1-8", "3", "3.6.1"),
                    subject_joint(joint, &format!("joints[id={}].actions", joint.id)),
                    loc("Bolt tension", "Schrauben Zug"),
                )
                .annex(annex)
                .ndps(&tension_ndps)
                .ndp(AnnexParams::GAMMA_M2)
                .ndps(&class_reads)
                .ndps(&tension_reads)
                .utilization(force_n(tension_ed), force_n(ft))
                .explanation(loc(
                    &format!("F_t,Ed={:.1} kN (gov. {}), F_t,Rd={:.1} kN.", tension_ed / 1000.0, tension_gov, ft / 1000.0),
                    &format!("Schrauben Zug F_t,Ed={} kN (maßgebend {}), F_t,Rd={} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", tension_ed / 1000.0)), tension_gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", ft / 1000.0))),
                ));
                if tension_ed > ft {
                    let n_req = ((tension_ed / part_1_8::bolt_tension_resistance_n(1, a_s, f_ub, params.gamma_m2)).ceil() as u32).max(1);
                    b = b.remedy(Remedy::at_least(
                        subject_joint(joint, &format!("joints[id={}].boltRows", joint.id)),
                        dimensionless(joint.bolt_rows as f64),
                        dimensionless(f64::from(n_req.div_ceil(joint.bolts_per_row.max(1)))),
                        loc(
                            &format!("Increase bolt count to at least {} for tension.", n_req),
                            &format!("Schraubenanzahl für Zug auf mindestens {} erhöhen.", n_req),
                        ),
                    ));
                }
                report.push(b.build());
            }

            if tension_ed > 0.0 && shear_ed > 0.0 && !pairs.is_empty() {
                let utilisation = |p: &JointForces| crate::clauses::joints::shear_tension_utilisation(p.shear, fv, p.tension, ft);
                let pair = pairs.iter().fold(&pairs[0], |best, p| if utilisation(p) > utilisation(best) { p } else { best });
                let ((eta, divisor), interaction_reads) = record_ndp_reads(|| (utilisation(pair), crate::clauses::joints::interaction_divisor()));
                let mut interaction =
                    CheckResult::assess(
                        format!("en1993.1-8.3.6.interaction.{}", joint.id),
                        "DIN EN 1993-1-8",
                        ClauseId::new("EN 1993-1-8", "3", "3.6.1/Table 3.4"),
                        subject_joint(joint, &format!("joints[id={}].actions", joint.id)),
                        loc("Bolt shear and tension interaction", "Schrauben Abscheren und Zug"),
                    )
                    .annex(annex)
                    .ndps(&pair.ndps)
                    .ndp(AnnexParams::GAMMA_M2)
                    .ndps(&class_reads)
                    .ndps(&shear_reads)
                    .ndps(&tension_reads)
                    .ndps(&interaction_reads)
                    .utilization(dimensionless(eta), dimensionless(1.0))
                    .explanation(loc(
                        &format!("F_v,Ed={:.1} kN and F_t,Ed={:.1} kN of {}: F_v,Ed/F_v,Rd + F_t,Ed/({divisor} F_t,Rd) = {:.3}.", pair.shear / 1000.0, pair.tension / 1000.0, pair.combination_id, eta),
                        &format!("F_v,Ed={} kN und F_t,Ed={} kN aus {}: F_v,Ed/F_v,Rd + F_t,Ed/({} F_t,Rd) = {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", pair.shear / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", pair.tension / 1000.0)), pair.combination_id, german(divisor), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", eta))),
                    ));
                if !(eta <= 1.0) {
                    let k = if eta.is_finite() { eta } else { 2.0 };
                    let n_req = f64::from(enough_rows(joint, joint.bolt_rows as f64 * k, |rows| pairs.iter().all(|p| crate::clauses::joints::shear_tension_utilisation(p.shear, fv_of(rows), p.tension, part_1_8::bolt_tension_resistance_n(rows.saturating_mul(joint.bolts_per_row), a_s, f_ub, params.gamma_m2)) <= 1.0)).unwrap_or(((joint.bolt_rows as f64) * k).ceil() as u32));
                    interaction = interaction.remedy(Remedy::at_least(
                        subject_joint(joint, &format!("joints[id={}].boltRows", joint.id)),
                        dimensionless(joint.bolt_rows as f64),
                        dimensionless(n_req),
                        loc(&format!("Increase the bolt rows to at least {n_req:.0} for the combined shear and tension."), &format!("Schraubenreihen auf mindestens {n_req:.0} für Abscheren und Zug erhöhen.")),
                    ));
                }
                report.push(interaction.build());
            }

            for sp in crate::clauses::joints::spacing_checks(joint.end_distance * 1000.0, joint.edge_distance * 1000.0, p1 * 1000.0, p2 * 1000.0, d0 * 1000.0, joint.plate_thickness * 1000.0) {
                let (value, limit) = (sp.value, sp.limit);
                if value <= 0.0 {
                    continue;
                }
                let builder = CheckResult::assess(
                    format!("en1993.1-8.3.5.{}.{}", sp.name, joint.id),
                    "DIN EN 1993-1-8",
                    ClauseId::new("EN 1993-1-8", "3", "3.5/Table 3.3"),
                    subject_joint(joint, &format!("joints[id={}].pitch", joint.id)),
                    loc(&format!("Bolt spacing {}", sp.name), &format!("Lochabstand {}", sp.name)),
                )
                .annex(annex)
                .ndps(&sp.rows)
                .explanation(loc(
                    &format!("{}: {:.1} mm against {:.1} mm.", sp.name, value, limit),
                    &format!("{}: {} mm gegenüber {} mm.", sp.name, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", value)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit))),
                ));
                let mut spacing = if sp.is_minimum { builder.minimum(length_m(value / 1000.0), length_m(limit / 1000.0)) } else { builder.utilization(length_m(value / 1000.0), length_m(limit / 1000.0)) };
                if !sp.ok {
                    let (leaf, label_en, label_de) = match sp.name.split(',').next().unwrap_or("") {
                        "e1" => ("endDistance", "end distance e1", "Endabstand e1"),
                        "e2" => ("edgeDistance", "edge distance e2", "Randabstand e2"),
                        "p1" => ("pitch", "pitch p1", "Lochabstand p1"),
                        _ if joint.gauge > 0.0 => ("gauge", "gauge p2", "Wurzelmaß p2"),
                        _ => ("pitch", "pitch p2", "Lochabstand p2"),
                    };
                    let target = subject_joint(joint, &format!("joints[id={}].{leaf}", joint.id));
                    let (current, required) = (length_m(value / 1000.0), length_m(limit / 1000.0));
                    spacing = spacing.remedy(if sp.is_minimum {
                        Remedy::at_least(target, current, required, loc(&format!("Increase the {label_en} from {value:.1} mm to at least {limit:.1} mm."), &format!("{label_de} von {} mm auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.1}")))))
                    } else {
                        Remedy::at_most(target, current, required, loc(&format!("Reduce the {label_en} from {value:.1} mm to at most {limit:.1} mm."), &format!("{label_de} von {} mm auf höchstens {} mm verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.1}")))))
                    });
                }
                report.push(spacing.build());
            }

            let cat = joint.category.as_str().to_ascii_uppercase();
            if cat == "B" || cat == "C" {
                use crate::clauses::joints::{clamping_force, mu_class_a, slip_resistance, tension_relief};
                let (f_p_c, preload_reads) = record_ndp_reads(|| part_1_8::preload_force_n(a_s, f_ub, joint.preload_force));
                let (ks, surfaces, mu) = (if joint.slip_factor_ks > 0.0 { joint.slip_factor_ks } else { 0.1 }, f64::from(joint.friction_surfaces.max(1)), if joint.friction_mu > 0.0 { joint.friction_mu } else { 0.1 });
                let slip = |tension: f64| slip_resistance(ks, surfaces, mu, clamping_force(f_p_c * f64::from(n_bolts.max(1)), tension), params.gamma_m3);
                let share = |p: &JointForces| if p.shear > 0.0 { p.shear / slip(p.tension) } else { 0.0 };
                let pair = pairs.iter().reduce(|worst, p| if share(p) > share(worst) { p } else { worst });
                let (v_ed, t_ed, gov, pair_ndps) = pair.map_or((shear_ed, 0.0, shear_gov.as_str(), &shear_ndps[..]), |p| (p.shear, p.tension, p.combination_id.as_str(), &p.ndps[..]));
                let (fs, relief_reads) = record_ndp_reads(|| slip(t_ed));
                let mut b = CheckResult::assess(
                    format!("en1993.1-8.3.9.slip.{}", joint.id),
                    "DIN EN 1993-1-8",
                    ClauseId::new("EN 1993-1-8", "3", "3.9"),
                    subject_joint(joint, &format!("joints[id={}].frictionMu", joint.id)),
                    loc("Slip resistance", "Gleitfestigkeit"),
                )
                .annex(annex)
                .ndps(pair_ndps)
                .ndp(AnnexParams::GAMMA_M3)
                .ndps(&class_reads)
                .ndps(&preload_reads)
                .ndps(&relief_reads)
                .utilization(force_n(v_ed), force_n(fs))
                .explanation(loc(
                    &format!("F_s,Ed={:.1} kN and F_t,Ed={:.1} kN (gov. {gov}), F_s,Rd={:.1} kN (cat. {cat}, k_s={ks:.2}, n={surfaces:.0}, μ={mu:.2}, F_p,C={:.1} kN, γ_M3={}).", v_ed / 1000.0, t_ed / 1000.0, fs / 1000.0, f_p_c / 1000.0, params.gamma_m3),
                    &format!("Gleitfestigkeit F_s,Ed={} kN und F_t,Ed={} kN (maßgebend {gov}), F_s,Rd={} kN (Kat. {cat}, k_s={}, n={surfaces:.0}, μ={}, F_p,C={} kN, γ_M3={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t_ed / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fs / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{ks:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{mu:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_p_c / 1000.0)), german(params.gamma_m3)),
                ));
                if v_ed > fs {
                    let bolts = f64::from(n_bolts.max(1));
                    let ((mu_max, relief), cap_reads) = record_ndp_reads(|| (mu_class_a(), tension_relief()));
                    b = b.ndps(&cap_reads);
                    let mu_req = v_ed * params.gamma_m3 / (ks * surfaces * clamping_force(f_p_c * bolts, t_ed));
                    if mu_req <= mu_max {
                        b = b.remedy(Remedy::at_least(
                            subject_joint(joint, &format!("joints[id={}].frictionMu", joint.id)),
                            dimensionless(joint.friction_mu),
                            dimensionless(mu_req),
                            loc(&format!("Increase friction coefficient μ to at least {mu_req:.3}."), &format!("Reibungszahl μ auf mindestens {} erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{mu_req:.3}")))),
                        ));
                    }
                    let needed = v_ed * params.gamma_m3 / (ks * surfaces * mu) + relief * t_ed;
                    if joint.preload_force > 0.0 && needed / bolts <= part_1_8::preload_force_n(a_s, f_ub, 0.0) {
                        b = b.remedy(Remedy::at_least(
                            subject_joint(joint, &format!("joints[id={}].preloadForce", joint.id)),
                            force_n(joint.preload_force),
                            force_n(needed / bolts),
                            loc(&format!("Increase preload F_p,C to at least {:.1} kN.", needed / bolts / 1000.0), &format!("Vorspannkraft F_p,C auf mindestens {} kN erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", needed / bolts / 1000.0)))),
                        ));
                    }
                    let rows = (needed / f_p_c / f64::from(joint.bolts_per_row.max(1))).ceil();
                    if rows.is_finite() {
                        b = b.remedy(Remedy::at_least(
                            subject_joint(joint, &format!("joints[id={}].boltRows", joint.id)),
                            dimensionless(f64::from(joint.bolt_rows)),
                            dimensionless(rows),
                            loc(&format!("Or increase the bolt rows to at least {rows:.0}."), &format!("Oder die Schraubenreihen auf mindestens {rows:.0} erhöhen.")),
                        ));
                    }
                }
                report.push(forgotten_entries::open(b, v_ed <= fs, &[forgotten_entries::joint_actions(joint)]).build());
            }
        } else if joint.kind == semio_s_artifact_norm_en1993_model::JointKind::Welded {
            let (beta, beta_reads) = record_ndp_reads(|| part_1_8::beta_w(&joint.weld_grade));
            let entered = |own: f64, combined: f64| if own != 0.0 { own.abs() } else { combined };
            let own = WeldForces { par: entered(joint.weld_force_longitudinal, 0.0), perp: entered(joint.weld_force_transverse, 0.0), combination_id: "—".into(), ndps: Vec::new() };
            let forces: Vec<WeldForces> = pairs.iter().flat_map(|p| [(entered(joint.weld_force_longitudinal, p.shear), entered(joint.weld_force_transverse, p.axial)), (p.shear, p.axial)].map(|(par, perp)| WeldForces { par, perp, combination_id: p.combination_id.clone(), ndps: p.ndps.clone() })).collect();
            let governing = |rate: &dyn Fn(&WeldForces) -> f64| forces.iter().fold(&own, |best, f| if rate(f) > rate(best) { f } else { best });
            let directional = |f: &WeldForces| part_1_8::fillet_weld_directional_n(joint.weld_throat, joint.weld_length, joint.weld_fu, beta, params.gamma_m2, f.par, f.perp);
            let WeldForces { par: weld_par, perp: weld_perp, combination_id: weld_gov, ndps: weld_ndps } = governing(&|f| f.par.hypot(f.perp)).clone();
            let fw_s = part_1_8::fillet_weld_simplified_n(joint.weld_throat, joint.weld_length, joint.weld_fu, beta, params.gamma_m2);
            let weld_ed = weld_par.hypot(weld_perp);
            let mut b = CheckResult::assess(
                format!("en1993.1-8.4.5.simplified.{}", joint.id),
                "DIN EN 1993-1-8",
                ClauseId::new("EN 1993-1-8", "4", "4.5.3.3"),
                subject_joint(joint, &format!("joints[id={}].weldThroat", joint.id)),
                loc("Fillet weld simplified method", "Kehlnaht vereinfachtes Verfahren"),
            )
            .annex(annex)
            .ndps(&weld_ndps)
            .ndp(AnnexParams::GAMMA_M2)
            .ndps(&beta_reads)
            .utilization(force_n(weld_ed), force_n(fw_s))
            .explanation(loc(
                &format!("F_w,Ed={:.1} kN (resultant of shear {:.1} kN and transverse {:.1} kN, gov. {}), F_w,Rd={:.1} kN (a={:.1} mm, ℓ={:.0} mm).", weld_ed / 1000.0, weld_par / 1000.0, weld_perp / 1000.0, weld_gov, fw_s / 1000.0, joint.weld_throat * 1000.0, joint.weld_length * 1000.0),
                &format!("Kehlnaht (vereinfacht) F_w,Ed={} kN (Resultierende aus Längskraft {} kN und Querkraft {} kN, maßgebend {}), F_w,Rd={} kN (a={} mm, ℓ={:.0} mm).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", weld_ed / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", weld_par / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", weld_perp / 1000.0)), weld_gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fw_s / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", joint.weld_throat * 1000.0)), joint.weld_length * 1000.0),
            ));
            if weld_ed > fw_s {
                let start = weld_ed * beta * 3.0_f64.sqrt() * params.gamma_m2 / (joint.weld_fu * joint.weld_length.max(1e-6));
                let remedy = least_throat(start, |a| part_1_8::fillet_weld_simplified_n(a, joint.weld_length, joint.weld_fu, beta, params.gamma_m2) >= weld_ed).map(|a_req| Remedy::at_least(
                    subject_joint(joint, &format!("joints[id={}].weldThroat", joint.id)),
                    length_m(joint.weld_throat),
                    length_m(a_req),
                    loc(
                        &format!("Increase weld throat a from {:.1} mm to at least {:.1} mm.", joint.weld_throat * 1000.0, a_req * 1000.0),
                        &format!("Nahtdicke a von {} mm auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", joint.weld_throat * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", a_req * 1000.0))),
                    ),
                ));
                if let Some(remedy) = remedy {
                    b = b.remedy(remedy);
                }
            }
            report.push(forgotten_entries::open(b, weld_ed <= fw_s, &[forgotten_entries::joint_actions(joint)]).build());

            let own_forces = governing(&|f| {
                let (ed, rd) = directional(f);
                ed / rd.max(1e-9)
            })
            .clone();
            let (f_ed_dir, fw_d) = directional(&own_forces);
            let WeldForces { par: weld_par, perp: weld_perp, combination_id: weld_gov, ndps: weld_ndps } = own_forces;
            let (sigma_perp, tau_perp, tau_par) = crate::clauses::joints::weld_throat_stresses(weld_par, weld_perp, std::f64::consts::FRAC_PI_4, joint.weld_throat, joint.weld_length);
            let (((crit_equiv, crit_normal), normal_factor), criteria_reads) = record_ndp_reads(|| (crate::clauses::joints::weld_directional_criteria(sigma_perp, tau_perp, tau_par, joint.weld_fu, beta, params.gamma_m2), crate::clauses::joints::normal_stress_factor()));
            let mut b = CheckResult::assess(
                format!("en1993.1-8.4.5.directional.{}", joint.id),
                "DIN EN 1993-1-8",
                ClauseId::new("EN 1993-1-8", "4", "4.5.3.2"),
                subject_joint(joint, &format!("joints[id={}].weldThroat", joint.id)),
                loc("Fillet weld directional method", "Kehlnaht gerichtetes Verfahren"),
            )
            .annex(annex)
            .ndps(&weld_ndps)
            .ndp(AnnexParams::GAMMA_M2)
            .ndps(&beta_reads)
            .ndps(&criteria_reads)
            .utilization(force_n(f_ed_dir), force_n(fw_d))
            .explanation(loc(
                &format!("Directional method: σ⊥={:.1}, τ⊥={:.1}, τ∥={:.1} N/mm² from the longitudinal {:.1} kN and transverse {:.1} kN (gov. {}); [σ⊥²+3(τ⊥²+τ∥²)]^0.5 ≤ f_u/(β_w γ_M2) at {:.3}, σ⊥ ≤ {normal_factor} f_u/γ_M2 at {:.3}; σ_eq·A={:.1} kN, f_w,d·A={:.1} kN.", sigma_perp / 1e6, tau_perp / 1e6, tau_par / 1e6, weld_par / 1000.0, weld_perp / 1000.0, weld_gov, crit_equiv, crit_normal, f_ed_dir / 1000.0, fw_d / 1000.0),
                &format!("Gerichtetes Verfahren: σ⊥={}, τ⊥={}, τ∥={} N/mm² aus Längskraft {} kN und Querkraft {} kN (maßgebend {}); [σ⊥²+3(τ⊥²+τ∥²)]^0,5 ≤ f_u/(β_w γ_M2) mit {}, σ⊥ ≤ {} f_u/γ_M2 mit {}; σ_eq·A={} kN, f_w,d·A={} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_perp / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", tau_perp / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", tau_par / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", weld_par / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", weld_perp / 1000.0)), weld_gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", crit_equiv)), german(normal_factor), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", crit_normal)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_ed_dir / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fw_d / 1000.0))),
            ));
            if f_ed_dir > fw_d {
                let at = |a: f64| part_1_8::fillet_weld_directional_n(a, joint.weld_length, joint.weld_fu, beta, params.gamma_m2, weld_par, weld_perp);
                let start = if joint.weld_throat > 0.0 {
                    joint.weld_throat * (f_ed_dir / fw_d.max(1e-9))
                } else {
                    let (ed, rd) = at(1.0);
                    ed / rd
                };
                let remedy = least_throat(start, |a| {
                    let (ed, rd) = at(a);
                    ed <= rd
                })
                .map(|a_req| Remedy::at_least(
                    subject_joint(joint, &format!("joints[id={}].weldThroat", joint.id)),
                    length_m(joint.weld_throat),
                    length_m(a_req),
                    loc(
                        &format!("Increase weld throat a to at least {:.1} mm.", a_req * 1000.0),
                        &format!("Nahtdicke a auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", a_req * 1000.0))),
                    ),
                ));
                if let Some(remedy) = remedy {
                    b = b.remedy(remedy);
                }
            }
            report.push(forgotten_entries::open(b, f_ed_dir <= fw_d, &[forgotten_entries::joint_actions(joint)]).build());
        }
        let (rows, row_reads) = record_ndp_reads(|| super::joint_row_checks::rows_of(document, joint, params));
        super::special_parts_checks::check_joint(document, annex, params, joint, super::plate_checks::column_flange_width(document, joint), &rows, &row_reads, report);
    }
}
