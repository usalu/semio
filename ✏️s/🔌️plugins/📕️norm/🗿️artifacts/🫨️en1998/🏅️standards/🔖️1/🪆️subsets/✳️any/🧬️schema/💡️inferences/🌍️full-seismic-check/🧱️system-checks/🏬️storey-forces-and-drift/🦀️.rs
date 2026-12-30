//! 🏬️ Storey force and drift checks: the accidental torsion, the storey shear demand, the drift and the second order effects of one structural system. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_schema::lateral_effects::LateralEffects;

/// 📐 The design drift of `storey` in the direction of `system`.
fn drift_need(system: &semio_s_artifact_norm_en1998_model::En1998System, storey: &semio_s_artifact_norm_en1998_model::En1998Storey, bid: &str, bpath: &str) -> Need {
    let (field, drift) = if system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y { ("driftYM", storey.drift_y_m) } else { ("driftXM", storey.drift_x_m) };
    Need::new(bid, &format!("{bpath}.storeys[id={}]", storey.id), field, &format!("design drift d_r of storey {} in the direction of the system", storey.id), &format!("Bemessungsverschiebung d_r des Geschosses {} in Richtung des Systems", storey.id), drift.abs())
}

/// 🌀 The accidental eccentricity of `building`.
fn eccentricity_need(building: &semio_s_artifact_norm_en1998_model::En1998Building, bid: &str, bpath: &str) -> Need {
    Need::new(bid, bpath, "accidentalEccentricityRatio", "accidental eccentricity e_ai / L_i", "zufällige Exzentrizität e_ai / L_i", building.accidental_eccentricity_ratio)
}

/// 🌀 Leaves a `check` that does not fail open when the entered accidental eccentricity exceeds the 0.05 L that δ covers.
fn within_covered_eccentricity(check: semio_s_plugin_norm_compliance::CheckBuilder, building: &semio_s_artifact_norm_en1998_model::En1998Building, bid: &str, bpath: &str) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let entered = building.accidental_eccentricity_ratio;
    if entered <= part_1::ACCIDENTAL_ECCENTRICITY_RATIO + 1e-9 {
        return check;
    }
    check
        .evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(lc(
            &format!("The torsion factor δ covers an accidental eccentricity of 0.05·L; {entered} is entered."),
            &format!("Der Torsionsfaktor δ deckt eine zufällige Exzentrizität von 0,05·L ab; eingetragen ist {entered}.", entered = semio_s_plugin_norm_compliance::german_number(entered)),
        ))
        .remedy(Remedy::advisory(
            SubjectRef::new(bid, format!("{bpath}.accidentalEccentricityRatio"), lc("Accidental eccentricity ratio", "Zufällige Exzentrizität")),
            lc("Enter 0.05, or determine the effects of the larger eccentricity with a spatial model.", "0,05 eintragen oder die Wirkungen der grösseren Exzentrizität mit einem räumlichen Modell bestimmen."),
        ))
}

/// 🌀 Why a symmetric plan leaves the basis of δ unverified.
const SYMMETRIC_BASIS: (&str, &str) = (
    "Unverified basis: EN 1998-1 4.3.3.2.4(2), factor 0.6 or 1.2. The plan is symmetric and each direction is analysed with its own planar model; it is not confirmed in the printed standard which factor holds.",
    "Ungeprüfte Grundlage: EN 1998-1 4.3.3.2.4(2), Faktor 0,6 oder 1,2. Der Grundriss ist symmetrisch, und jede Richtung wird an einem eigenen ebenen Modell berechnet; welcher Faktor gilt, ist nicht am gedruckten Normtext bestätigt.",
);

/// 🏬 Checks the accidental torsion amplified storey forces and storey shears against the resistances.
pub fn check_storey_forces(
    annex: AnnexChoice,
    report: &mut CheckReport,
    building: &semio_s_artifact_norm_en1998_model::En1998Building,
    bid: &str,
    bpath: &str,
    blabel: &LocalizedCopy,
    system: &semio_s_artifact_norm_en1998_model::En1998System,
    effects: &LateralEffects,
    shear_ndps: &[&'static str],
) {
    let along_y = system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y;
    let (torsion, centre_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| wall_plan::plan_torsion(building, along_y));
    let symmetric = torsion.is_some_and(|t| t.symmetric);
    if let Some(torsion) = torsion {
        let (e0, l_e, x, worst_storey) = (torsion.offset_m, torsion.l_e_m, torsion.x_m(), torsion.worst_storey);
        let (single, planar) = (torsion.delta_with(part_1::TORSION_FACTOR), torsion.delta_with(part_1::TORSION_FACTOR_PLANAR));
        let place = if worst_storey.is_empty() { String::new() } else { format!(" ({worst_storey})") };
        let (basis_en, basis_de) = if torsion.symmetric {
            (format!("δ={single:.3} with the factor 0.6 (used), δ={planar:.3} with 1.2. {}", SYMMETRIC_BASIS.0), format!("δ={} mit dem Faktor 0,6 (verwendet), δ={} mit 1,2. {}", semio_s_plugin_norm_compliance::german_number(format_args!("{single:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{planar:.3}")), SYMMETRIC_BASIS.1))
        } else {
            (
                format!("δ={planar:.3} with the factor 1.2 of 4.3.3.2.4(2) (used), because the centres of mass and stiffness are apart; δ={single:.3} with 0.6."),
                format!("δ={} mit dem Faktor 1,2 nach 4.3.3.2.4(2) (verwendet), weil Massen- und Steifigkeitsmittelpunkt auseinanderliegen; δ={} mit 0,6.", semio_s_plugin_norm_compliance::german_number(format_args!("{planar:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{single:.3}"))),
            )
        };
        report.push(
            CheckResult::assess(
                format!("en1998.1.{bid}.{}.torsion", system.id),
                "DIN EN 1998-1",
                ClauseId::new("EN 1998-1", "1", "4.3.3.2.4"),
                SubjectRef::new(bid, format!("{bpath}.accidentalEccentricityRatio"), blabel.clone()),
                lc("Accidental torsion factor δ (information)", "Faktor δ der zufälligen Torsion (Angabe)"),
            )
            .informative(q_dim(torsion.delta()))
            .annex(annex)
            .explanation(lc(
                &format!("L_e={l_e:.1} m, e0(max over storeys)={e0:.3} m{place}, x=L_e/2+e0={x:.3} m; {basis_en} δ multiplies the storey shears V_i, which are checked storey by storey, and the drawn storey forces."),
                &format!("L_e={} m, e0 (Maximum über Geschosse)={} m{place}, x=L_e/2+e0={} m; {basis_de} δ vergrössert die Geschossquerkräfte V_i, die je Geschoss nachgewiesen werden, und die gezeichneten Geschosskräfte.", semio_s_plugin_norm_compliance::german_number(format_args!("{l_e:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{e0:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{x:.3}"))),
            ))
            .ndps(&centre_ndps)
            .build(),
        );
    }
    let (delta_torsion, delta_planar) = torsion.map_or((1.0, 1.0), |t| (t.delta(), t.delta_with(part_1::TORSION_FACTOR_PLANAR)));
    let modal = modal_needs(building, Some(system));
    for (sti, storey) in building.storeys.iter().enumerate() {
        let (fi, v_i) = (effects.forces_n[sti], effects.shears_n[sti]);
        let v_rd = storey.shear_resistance_n;
        let p_above: f64 = building.storeys.iter().skip(sti).map(|st| part_1::storey_gravity_n(st).1).sum();
        let drift_i = if system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y { storey.drift_y_m } else { storey.drift_x_m };
        let theta_i = part_1::drift_sensitivity(p_above, drift_i, v_i, storey.height_m);
        let v_i = v_i * delta_torsion * part_1::p_delta_amplification(theta_i).unwrap_or(1.0 / 0.7);
        let stpath = format!("{}.storeys[id={}]", bpath, storey.id);
        let mut sc = CheckResult::assess(
            format!("en1998.1.{bid}.{}.storeyForces.{}", system.id, storey.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.3.3.2.3"),
            SubjectRef::new(bid, format!("{stpath}.shearResistanceN"), lc(&storey.id, &storey.id)),
            lc("Storey shear V_i ≤ V_Rd,i", "Geschossquerkraft V_i ≤ V_Rd,i"),
        )
        .utilization(q_force(v_i), q_force(v_rd.max(1e-9)))
        .annex(annex)
        .explanation(lc(
            &format!("Fi={fi:.0} N, Vi={v_i:.0} N with δ={delta_torsion:.3}, VRd,i={v_rd:.0} N"),
            &format!("Fi={fi:.0} N, Vi={v_i:.0} N mit δ={}, V_Rd,i={v_rd:.0} N", semio_s_plugin_norm_compliance::german_number(format_args!("{delta_torsion:.3}"))),
        ));
        if symmetric {
            let v_planar = v_i * delta_planar / delta_torsion;
            let (ratio_used, ratio) = (v_i / v_rd.max(1e-9), v_planar / v_rd.max(1e-9));
            if semio_s_plugin_norm_compliance::within_limit(ratio_used) {
                sc = sc.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
            }
            sc = sc.explanation(lc(
                &format!("Fi={fi:.0} N, VRd,i={v_rd:.0} N; Vi={v_i:.0} N with δ={delta_torsion:.3} (factor 0.6, used), Vi={v_planar:.0} N with δ={delta_planar:.3} (factor 1.2), utilisation then {ratio:.3}. {}", SYMMETRIC_BASIS.0),
                &format!("Fi={fi:.0} N, V_Rd,i={v_rd:.0} N; Vi={v_i:.0} N mit δ={} (Faktor 0,6, verwendet), Vi={v_planar:.0} N mit δ={} (Faktor 1,2), Ausnutzung dann {}. {}", semio_s_plugin_norm_compliance::german_number(format_args!("{delta_torsion:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{delta_planar:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")), SYMMETRIC_BASIS.1),
            ));
        } else if !building.plan_regular && semio_s_plugin_norm_compliance::within_limit(v_i / v_rd.max(1e-9)) {
            sc = sc.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
        }
        if !building.plan_regular {
            sc = sc.explanation(lc(
                &format!("Fi={fi:.0} N, Vi={v_i:.0} N with δ={delta_torsion:.3}, VRd,i={v_rd:.0} N. The plan is irregular, so EN 1998-1 4.2.3.1 asks for a spatial model; these forces come from planar models and hold no torsional effects of a spatial one."),
                &format!("Fi={fi:.0} N, Vi={v_i:.0} N mit δ={}, V_Rd,i={v_rd:.0} N. Der Grundriss ist unregelmässig, EN 1998-1 4.2.3.1 verlangt daher ein räumliches Modell; diese Kräfte stammen aus ebenen Modellen und enthalten keine Torsionswirkungen eines räumlichen.", semio_s_plugin_norm_compliance::german_number(format_args!("{delta_torsion:.3}"))),
            ));
        }
        sc = sc.field("storey-shear", vec![semio_s_plugin_norm_compliance::Station::ratio_of(&[storey_station(building, sti)], q_force(v_i), q_force(v_rd.max(1e-9)))]);
        if v_i > v_rd {
            sc = sc.remedy(Remedy::at_least(
                SubjectRef::new(bid, format!("{stpath}.shearResistanceN"), lc("Storey shear resistance", "Geschoss-Querkrafttragfähigkeit")),
                q_force(v_rd),
                q_force(v_i),
                lc(&format!("Increase storey shear resistance to at least {v_i:.0} N.",), &format!("Geschoss-Querkrafttragfähigkeit auf mindestens {v_i:.0} N erhöhen.")),
            ));
        } else {
            sc = open(within_covered_eccentricity(sc, building, bid, bpath), &[drift_need(system, storey, bid, bpath), eccentricity_need(building, bid, bpath)]);
        }
        report.push(open(sc, &modal).ndps(shear_ndps).build());
    }
}

/// 🎚️ Smallest reduction factor ν recommended for the damage limitation (EN 1998-1 4.4.3.2(2)).
const LEAST_USUAL_NU: f64 = 0.4;

/// 📐 Checks the interstorey drift and the second order sensitivity of every storey.
pub fn check_drift_and_second_order(
    annex: AnnexChoice,
    report: &mut CheckReport,
    building: &semio_s_artifact_norm_en1998_model::En1998Building,
    bid: &str,
    bpath: &str,
    system: &semio_s_artifact_norm_en1998_model::En1998System,
    effects: &LateralEffects,
    shear_ndps: &[&'static str],
) {
    let (theta_lim, theta_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1::drift_theta(building.drift_limit_class));
    let mut remaining_weight: f64 = building.storeys.iter().map(|st| part_1::storey_gravity_n(st).1).sum();
    let modal = modal_needs(building, Some(system));
    let low_nu = if building.nu < LEAST_USUAL_NU - 1e-9 { lc("; ν is below 0.4, the smallest recommended value, and makes this check easier: name the national rule behind it", "; ν liegt unter 0,4, dem kleinsten empfohlenen Wert, und erleichtert diesen Nachweis: die nationale Regel dafür angeben") } else { LocalizedCopy::new("", "") };
    for (storey, shear_above) in building.storeys.iter().zip(effects.shears_n.iter().copied()) {
        let drift = if system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y { storey.drift_y_m } else { storey.drift_x_m }.abs();
        let limit = theta_lim * storey.height_m;
        let drift_util = part_1::drift_utilization(drift, building.nu, theta_lim, storey.height_m);
        let dfield = if system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y { "driftYM" } else { "driftXM" };
        let dpath = format!("{}.storeys[id={}].{}", bpath, storey.id, dfield);
        let drift_needs = [drift_need(system, storey, bid, bpath)];
        let mut drift_check = CheckResult::assess(
            format!("en1998.1.{bid}.{}.drift.{}", system.id, storey.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.4.3.2"),
            SubjectRef::new(bid, dpath.clone(), lc(&storey.id, &storey.id)),
            lc("Interstorey drift", "Stockwerksverschiebung"),
        )
        .utilization(q_dim(drift_util.min(1e9)), q_dim(1.0))
        .annex(annex)
        .explanation(lc(&format!("d_r·ν={:.5} m ≤ θ·h={limit:.5} m (d_r={drift:.4} m, ν={:.2}){}", drift * building.nu, building.nu, low_nu.en), &format!("d_r·ν={} m ≤ θ·h={} m (d_r={} m, ν={}){}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", drift * building.nu)), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.5}")), semio_s_plugin_norm_compliance::german_number(format_args!("{drift:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", building.nu)), low_nu.de)));
        drift_check = drift_check.field("storey-drift", vec![semio_s_plugin_norm_compliance::Station::ratio_of(&[storey_station(building, storey_index(building, &storey.id))], q_len(drift * building.nu), q_len(limit.max(1e-9)))]);
        if drift_util <= 1.0 && building.nu < LEAST_USUAL_NU - 1e-9 {
            drift_check = drift_check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
        }
        if drift_util > 1.0 {
            drift_check = drift_check.remedy(Remedy::at_most(
                SubjectRef::new(bid, dpath, lc("Drift", "Verschiebung")),
                q_len(drift),
                q_len(limit / building.nu.max(1e-9)),
                lc("Reduce interstorey drift (stiffen or lower q).", "Stockwerksverschiebung reduzieren (aussteifen oder q senken)."),
            ));
        }
        let reduction = [Need::new(bid, bpath, "nu", "reduction factor ν of the damage limitation", "Abminderungsbeiwert ν der Schadensbegrenzung", building.nu)];
        report.push(require(open(drift_check, &reduction), &drift_needs).ndps(&theta_ndps).build());

        let sti = building.storeys.iter().position(|s| s.id == storey.id).unwrap_or(0);
        let weight = part_1::storey_gravity_n(storey).1;
        let theta = part_1::drift_sensitivity(remaining_weight, drift, shear_above, storey.height_m);
        let dpath_pd = format!("{}.storeys[id={}].{}", bpath, storey.id, dfield);
        let theta_max = semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.p-delta.theta-max");
        let mut pdelta = CheckResult::assess(
            format!("en1998.1.{bid}.{}.pdelta.{}", system.id, storey.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.4.2.2"),
            SubjectRef::new(bid, dpath_pd.clone(), lc(&storey.id, &storey.id)),
            lc("P-Δ sensitivity θ", "P-Δ-Empfindlichkeit θ"),
        )
        .utilization(q_dim(theta.min(1e9)), q_dim(theta_max))
        .annex(annex)
        .ndp("ndp.en1998.en1.p-delta.theta-max")
        .explanation(lc(
            &format!("P-Δ sensitivity θ={theta:.3} (d={drift:.4} m, V={shear_above:.0} N, P={remaining_weight:.0} N); effects multiplied by {:.3} (θ ≤ 0.1: 1.0, 0.1 < θ ≤ 0.2: 1/(1-θ), 0.2 < θ ≤ 0.3: second-order analysis)", part_1::p_delta_amplification(theta).unwrap_or(f64::INFINITY)),
            &format!("P-Δ-Empfindlichkeit θ={} (d={} m, V={shear_above:.0} N, P={remaining_weight:.0} N); Beanspruchungen mit {} multipliziert (θ ≤ 0,1: 1,0; 0,1 < θ ≤ 0,2: 1/(1-θ); 0,2 < θ ≤ 0,3: Theorie 2. Ordnung)", semio_s_plugin_norm_compliance::german_number(format_args!("{theta:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{drift:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", part_1::p_delta_amplification(theta).unwrap_or(f64::INFINITY)))),
        ));
        pdelta = pdelta.field("storey-pdelta", vec![semio_s_plugin_norm_compliance::Station::ratio_of(&[storey_station(building, sti)], q_dim(theta.min(1e9)), q_dim(theta_max))]);
        if theta > theta_max {
            let req_drift = if remaining_weight > 1e-9 {
                theta_max * shear_above * storey.height_m / remaining_weight
            } else {
                0.0
            };
            pdelta = pdelta.remedy(Remedy::at_most(
                SubjectRef::new(bid, dpath_pd, lc("Interstorey drift", "Stockwerksverschiebung")),
                q_len(drift),
                q_len(req_drift),
                lc(
                    &format!("Reduce interstorey drift to at most {req_drift:.4} m so θ≤{theta_max}, the limit of the simplified amplification (EN 1998-1 §4.4.2.2)."),
                    &format!("Stockwerksverschiebung auf höchstens {} m reduzieren, damit θ≤{theta_max}, der Grenze der vereinfachten Vergrößerung (EN 1998-1 §4.4.2.2).", semio_s_plugin_norm_compliance::german_number(format_args!("{req_drift:.4}")), theta_max = semio_s_plugin_norm_compliance::german_number(theta_max)),
                ),
            ));
        }
        report.push(require(open(pdelta, &modal), &drift_needs).ndps(shear_ndps).build());
        remaining_weight = (remaining_weight - weight).max(0.0);
    }
}

/// 📏️ Station coordinate of the storey at `index`: `s = index / (storeys − 1)` in `[0, 1]` (check-station contract for storey fields).
fn storey_station(building: &semio_s_artifact_norm_en1998_model::En1998Building, index: usize) -> f64 {
    let n = building.storeys.len();
    if n > 1 { index as f64 / (n - 1) as f64 } else { 0.0 }
}

/// 🔢 Position of the storey with `id` in the building.
fn storey_index(building: &semio_s_artifact_norm_en1998_model::En1998Building, id: &str) -> usize {
    building.storeys.iter().position(|s| s.id == id).unwrap_or(0)
}
