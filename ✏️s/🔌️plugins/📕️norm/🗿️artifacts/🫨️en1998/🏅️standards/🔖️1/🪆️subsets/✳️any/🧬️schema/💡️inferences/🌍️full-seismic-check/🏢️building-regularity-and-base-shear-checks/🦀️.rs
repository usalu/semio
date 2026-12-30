//! 🏢️ Building regularity and base shear checks: the building mass, period, regularity and lateral force method checks of the full seismic check. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_model::{AnalysisMethodChoice, StructuralModel, T1Method};
use semio_s_artifact_norm_en1998_schema::building_effects;
use semio_s_artifact_norm_en1998_schema::inputs::names::yes_no;
use semio_s_plugin_norm_compliance::record_ndp_reads;

/// 🎵 The method of the fundamental period in words.
const fn t1_method_name(method: T1Method) -> (&'static str, &'static str) {
    match method {
        T1Method::Ct => ("from the coefficient C_t", "aus dem Beiwert C_t"),
        T1Method::Rayleigh => ("Rayleigh", "Rayleigh"),
        T1Method::Given => ("given period", "vorgegebene Periode"),
    }
}

/// 🧱 The two stiffnesses the regularity checks need of one storey.
fn stiffness_needs(bid: &str, bpath: &str, storey: &semio_s_artifact_norm_en1998_model::En1998Storey) -> [Need; 2] {
    let path = format!("{bpath}.storeys[id={}]", storey.id);
    [("stiffnessX", "x", storey.stiffness_x), ("stiffnessY", "y", storey.stiffness_y)].map(|(field, axis, value)| Need::new(bid, &path, field, &format!("stiffness in {axis} of storey {}", storey.id), &format!("Steifigkeit in {axis} des Geschosses {}", storey.id), value))
}

/// 🏢 Checks the building masses, the fundamental period, the regularity and the lateral force method of one building.
pub(super) fn check_building_base_shear(
    annex: AnnexChoice,
    report: &mut CheckReport,
    s: f64,
    tc: f64,
    building: &semio_s_artifact_norm_en1998_model::En1998Building,
    bid: &str,
    bpath: &str,
    blabel: &LocalizedCopy,
    action: &[&'static str],
) -> (Vec<f64>, Vec<f64>, f64, part_1::Periods) {
    let total_height: f64 = building.storeys.iter().map(|s| s.height_m).sum();
    let n_storeys = building.storeys.len();
    let masses: Vec<f64> = building.storeys.iter().enumerate().map(|(i, s)| {
        part_1::storey_seismic_mass_kg(s, i + 1 == n_storeys)
    }).collect();
    let heights: Vec<f64> = building.storeys.iter().map(|s| s.height_m).collect();
    let total_mass: f64 = masses.iter().sum();

    let t1 = building_effects::periods(building, &masses);
    let (t1_en, t1_de) = t1.words();
    let used = building.systems.iter().map(|system| system.direction);
    let t1_input_ok = if building.systems.is_empty() { t1.x_entered || t1.y_entered } else { used.clone().all(|direction| t1.is_entered(direction)) };
    {
        let rayleigh = building.t1_method == semio_s_artifact_norm_en1998_model::T1Method::Rayleigh;
        let base = CheckResult::assess(
            format!("en1998.1.{bid}.t1Rayleigh"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.3.3.2.2"),
            SubjectRef::new(bid, format!("{bpath}.t1Method"), blabel.clone()),
            lc("Rayleigh period needs storey stiffnesses", "Rayleigh-Periode braucht Geschosssteifigkeiten"),
        )
        .annex(annex);
        report.push(if !rayleigh {
            base.not_applicable(lc("The fundamental period does not use the Rayleigh method.", "Die Grundperiode verwendet nicht das Rayleigh-Verfahren.")).build()
        } else if t1_input_ok {
            base.utilization(q_dim(0.0), q_dim(1.0)).status(semio_s_plugin_norm_compliance::CheckStatus::Pass).explanation(lc("Method rayleigh has the positive storey stiffnesses it needs in the direction of every system.", "Das Verfahren rayleigh hat in der Richtung jedes Systems die positiven Geschosssteifigkeiten, die es braucht.")).build()
        } else {
            base.status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(lc(
                    "Method rayleigh needs positive storey stiffnesses in the direction of every system; the C_t estimate is used where they are missing.",
                    "Das Verfahren rayleigh braucht positive Geschosssteifigkeiten in der Richtung jedes Systems; wo sie fehlen, gilt die C_t-Schätzung.",
                ))
                .remedy(Remedy::one_of(
                    SubjectRef::new(bid, format!("{bpath}.t1Method"), lc("T1 method", "T1-Verfahren")),
                    vec!["ct".into(), "given".into()],
                    lc("Take the period from C_t or give it, or provide storey stiffnesses.", "Periode aus C_t bestimmen oder vorgeben oder Geschosssteifigkeiten angeben."),
                ))
                .build()
        });
    }

    {
        let using_given = building.t1_method == semio_s_artifact_norm_en1998_model::T1Method::Given;
        let t1_ct = part_1::t1_from_ct(building.ct, total_height);
        let mut tg = CheckResult::assess(
            format!("en1998.1.{bid}.t1Given"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.3.3.2.2"),
            SubjectRef::new(bid, format!("{bpath}.t1GivenS"), blabel.clone()),
            lc("Fundamental period T₁ in use beside the C_t estimate", "Angesetzte Eigenperiode T₁ neben der C_t-Schätzung"),
        )
        .informative(q_len(t1.shortest()))
        .annex(annex)
        .explanation(lc(
            &format!("Method of T1: {}; given T1={:.3} s, T1(Ct)={t1_ct:.3} s, T1 used={t1_en} with storey stiffness {}", t1_method_name(building.t1_method).0, building.t1_given_s, cracked_stiffness::building_basis_text(building).0),
            &format!("Verfahren für T1: {}; vorgegebenes T1={} s, T1(Ct)={} s, T1 verwendet={t1_de} mit Geschosssteifigkeit {}", t1_method_name(building.t1_method).1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", building.t1_given_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{t1_ct:.3}")), cracked_stiffness::building_basis_text(building).1),
        ));
        if building.storey_stiffness_basis == semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared && !cracked_stiffness::is_valid_ratio(building.storey_stiffness_ratio) {
            tg = tg.status(semio_s_plugin_norm_compliance::CheckStatus::Fail).remedy(Remedy::one_of(
                SubjectRef::new(bid, format!("{bpath}.storeyStiffnessBasis"), lc("Stiffness basis", "Steifigkeitsbasis")),
                vec!["simplified".into(), "declared".into()],
                lc("A declared effective stiffness share must lie in (0, 1]: correct the share or switch the basis to simplified.", "Ein angegebener wirksamer Steifigkeitsanteil muss in (0, 1] liegen: den Anteil korrigieren oder die Basis auf vereinfacht stellen."),
            ));
        } else if using_given && building.t1_given_s <= 0.0 {
            tg = tg.status(semio_s_plugin_norm_compliance::CheckStatus::Fail).remedy(Remedy::at_least(
                SubjectRef::new(bid, format!("{bpath}.t1GivenS"), lc("Given T1", "Vorgegebenes T1")),
                q_len(building.t1_given_s),
                q_len(t1_ct),
                lc("Provide a positive given period or take the period from C_t.", "Positive Eigenperiode vorgeben oder die Periode aus C_t bestimmen."),
            ));
        } else if building.t1_method == semio_s_artifact_norm_en1998_model::T1Method::Ct && building.ct <= 0.0 {
            tg = tg.status(semio_s_plugin_norm_compliance::CheckStatus::Fail).explanation(lc("Missing input: coefficient C_t. Without it T₁ = 0 and the design spectrum gives far too small an action.", "Fehlende Eingabe: Beiwert C_t. Ohne ihn ist T₁ = 0, und das Bemessungsspektrum liefert eine viel zu kleine Einwirkung.")).remedy(Remedy::advisory(SubjectRef::new(bid, format!("{bpath}.ct"), lc("Coefficient C_t", "Beiwert C_t")), lc("Enter C_t: 0.085 for steel frames, 0.075 for concrete frames, 0.050 for all other structures (EN 1998-1 4.3.3.2.2(3)).", "C_t eingeben: 0,085 für Stahlrahmen, 0,075 für Stahlbetonrahmen, 0,050 für alle anderen Tragwerke (EN 1998-1 4.3.3.2.2(3)).")));
        } else if !using_given && building.t1_given_s > 0.05 {
            tg = tg.status(semio_s_plugin_norm_compliance::CheckStatus::Fail).remedy(Remedy::at_most(
                SubjectRef::new(bid, format!("{bpath}.t1GivenS"), lc("Given T1", "Vorgegebenes T1")),
                q_len(building.t1_given_s),
                q_len(0.0),
                lc("Clear the given T1, or choose the given period as the method of T1.", "Vorgegebenes T1 leeren oder als Verfahren für T1 die vorgegebene Periode wählen."),
            ));
        }
        report.push(tg.build());
    }

    report.push({
        let base = CheckResult::assess(
            format!("en1998.1.{bid}.regularity.claim"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.2.3"),
            SubjectRef::new(bid, format!("{bpath}.{}", if building.plan_regular { "elevationRegular" } else { "planRegular" }), blabel.clone()),
            lc("Consequences of the declared regularity for the analysis and q (Table 4.1)", "Folgen der angegebenen Regelmässigkeit für Berechnung und q (Tabelle 4.1)"),
        )
        .annex(annex);
        let (q_factor, q_ndps) = record_ndp_reads(|| part_1::elevation_irregularity_q_factor(building.elevation_regular));
        let (method, model) = (building.analysis_method, building.structural_model);
        let method_fault = !building.elevation_regular && method == AnalysisMethodChoice::Lf;
        let model_fault = !building.plan_regular && model == StructuralModel::Planar;
        let (method_en, method_de) = match method {
            AnalysisMethodChoice::Lf => ("The lateral force method is declared, which is not allowed here.", "Angegeben ist das Ersatzkraftverfahren, das hier nicht zulässig ist."),
            AnalysisMethodChoice::Mrs => ("Modal response spectrum analysis is declared, and the program computes the forces with it.", "Angegeben ist die Modalanalyse, und das Programm berechnet die Kräfte mit ihr."),
            AnalysisMethodChoice::Pushover | AnalysisMethodChoice::Nlth => ("A nonlinear analysis is declared; the forces here still come from the lateral force method.", "Angegeben ist eine nichtlineare Berechnung; die Kräfte hier stammen weiterhin aus dem Ersatzkraftverfahren."),
            AnalysisMethodChoice::Derived => ("No method is declared; the forces here come from the lateral force method.", "Es ist kein Verfahren angegeben; die Kräfte hier stammen aus dem Ersatzkraftverfahren."),
        };
        let (model_en, model_de) = match model {
            StructuralModel::Planar => ("Two planar models are declared, which are not allowed here.", "Angegeben sind zwei ebene Modelle, die hier nicht zulässig sind."),
            StructuralModel::Spatial => ("A spatial model is declared; the program itself computes with a planar one and cannot check it.", "Angegeben ist ein räumliches Modell; das Programm selbst rechnet mit einem ebenen und kann es nicht prüfen."),
            StructuralModel::Unstated => ("No model is declared.", "Es ist kein Modell angegeben."),
        };
        let (en, de) = match (building.plan_regular, building.elevation_regular) {
            (true, true) => ("Declared regular in plan and elevation: a planar model, the lateral force method and the reference q are allowed; a check of its own compares the declaration with the geometry.".to_string(), "Im Grund- und Aufriss als regelmässig angegeben: ebenes Modell, Ersatzkraftverfahren und Referenzwert von q sind zulässig; ein eigener Nachweis vergleicht die Angabe mit der Geometrie.".to_string()),
            (false, true) => (format!("Declared irregular in plan: allowed, but a spatial model is required. {model_en}"), format!("Im Grundriss als unregelmässig angegeben: zulässig, verlangt aber ein räumliches Modell. {model_de}")),
            (plan, false) => (
                format!("Declared irregular in elevation{}: allowed, but modal response spectrum analysis{} and a reduced q are required. q is reduced to {q_factor:.1} q here; the registry holds this factor as unverified. {method_en}{}", if plan { "" } else { " and in plan" }, if plan { "" } else { " on a spatial model" }, if plan { String::new() } else { format!(" {model_en}") }),
                format!("Als unregelmässig im Aufriss{} angegeben: zulässig, verlangt aber eine Modalanalyse{} und ein abgemindertes q. q ist hier auf {} q abgemindert; dieser Faktor steht im Register als ungeprüft. {method_de}{}", if plan { "" } else { " und im Grundriss" }, if plan { "" } else { " am räumlichen Modell" }, semio_s_plugin_norm_compliance::german_number(format_args!("{q_factor:.1}")), if plan { String::new() } else { format!(" {model_de}") }),
            ),
        };
        let regular = building.plan_regular && building.elevation_regular;
        let mut judged = if regular {
            base.status(semio_s_plugin_norm_compliance::CheckStatus::Pass)
        } else if method_fault || model_fault {
            base.status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        } else {
            base.evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        };
        if !building.elevation_regular && matches!(method, AnalysisMethodChoice::Lf | AnalysisMethodChoice::Derived) {
            judged = judged.remedy(button_while(method_fault, analysis_method_remedy(bid, bpath)));
        }
        if !building.plan_regular && model != StructuralModel::Spatial {
            judged = judged.remedy(button_while(model_fault, structural_model_remedy(bid, bpath)));
        }
        judged.explanation(lc(&en, &de)).ndps(&q_ndps).build()
    });

    if building.plan_width_m > 0.0 && building.plan_length_m > 0.0 {
        let (walls, wall_ndps) = record_ndp_reads(|| wall_plan::placed_walls_of(&building.members));
        for storey in &building.storeys {
            let wall_plan_of_storey = wall_plan::wall_plan_of_storey(&walls, storey);
            let (((e0x, e0y, rx, ry, ls), (k_x, k_y)), stiffness_ndps) = record_ndp_reads(|| {
                let metrics = match &wall_plan_of_storey {
                    Some(plan) => wall_plan::plan_metrics(plan, storey.centre_of_mass_x_m, storey.centre_of_mass_y_m, building.plan_width_m, building.plan_length_m),
                    None => part_1::plan_regularity_metrics(
                        storey.centre_of_mass_x_m,
                        storey.centre_of_mass_y_m,
                        storey.centre_of_stiffness_x_m,
                        storey.centre_of_stiffness_y_m,
                        cracked_stiffness::storey_x(building, storey),
                        cracked_stiffness::storey_y(building, storey),
                        building.plan_width_m,
                        building.plan_length_m,
                    ),
                };
                (metrics, wall_plan_of_storey.as_ref().map_or_else(|| (cracked_stiffness::storey_x(building, storey), cracked_stiffness::storey_y(building, storey)), |plan| (plan.stiffness_x, plan.stiffness_y)))
            });
            let (cs_x, cs_y) = wall_plan_of_storey.as_ref().map_or((storey.centre_of_stiffness_x_m, storey.centre_of_stiffness_y_m), |plan| (plan.centre_of_stiffness_x_m, plan.centre_of_stiffness_y_m));
            let source = |de: bool| match (&wall_plan_of_storey, de) {
                (Some(plan), false) => format!("stiffness centre ({cs_x:.3}, {cs_y:.3}) m and radii from {} positioned wall rows (cantilever bending and shear, ν = {}, stiffness {}), kx/E={k_x:.4} m, ky/E={k_y:.4} m", plan.wall_count, plan.poisson_ratio_text(), plan.stiffness_factor_text()),
                (Some(plan), true) => format!("Steifigkeitsmittelpunkt ({}; {}) m und Radien aus {} angeordneten Wandzeilen (Kragarm mit Biegung und Schub, ν = {}, Steifigkeit {}), kx/E={} m, ky/E={} m", semio_s_plugin_norm_compliance::german_number(format_args!("{cs_x:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cs_y:.3}")), plan.wall_count, semio_s_plugin_norm_compliance::german_number(plan.poisson_ratio_text()), semio_s_plugin_norm_compliance::german_number(plan.stiffness_factor_text()), semio_s_plugin_norm_compliance::german_number(format_args!("{k_x:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{k_y:.4}"))),
                (None, false) => format!("stiffness centre and storey stiffnesses as entered, kx={k_x:.0}, ky={k_y:.0}"),
                (None, true) => format!("Steifigkeitsmittelpunkt und Geschosssteifigkeiten wie eingegeben, kx={k_x:.0}, ky={k_y:.0}"),
            };
            let r_min = rx.min(ry);
            let u_e = part_1::plan_eccentricity_utilization(e0x, e0y, rx, ry);
            let missing = wall_plan_of_storey.is_none() && storey.stiffness_x.min(storey.stiffness_y) <= 0.0;
            let floor = part_1::plan_eccentricity_floor(e0x, e0y, building.plan_width_m, building.plan_length_m);
            let y_governs = if missing { e0y > e0x } else { e0y / ry.max(1e-9) > e0x / rx.max(1e-9) };
            let stpath = format!("{}.storeys[id={}]", bpath, storey.id);
            let mut ch = CheckResult::assess(
                format!("en1998.1.{bid}.storey.{}.planRegularity", storey.id),
                "DIN EN 1998-1",
                ClauseId::new("EN 1998-1", "1", "4.2.3.2"),
                SubjectRef::new(bid, format!("{stpath}.centreOfMassXM"), lc(&storey.id, &storey.id)),
                lc("Plan regularity e₀ ≤ 0.30 r and r ≥ ℓₛ", "Grundrissregelmässigkeit e₀ ≤ 0,30 r und r ≥ ℓₛ"),
            )
            .utilization(q_dim(if missing { floor } else if r_min <= 0.0 { 1e9 } else { u_e.max(ls / r_min).min(1e9) }), q_dim(1.0))
            .annex(annex)
            .explanation(lc(
                &format!("e0x={e0x:.3} m, e0y={e0y:.3} m, rx={rx:.3} m, ry={ry:.3} m, ls={ls:.3} m, {}", source(false)),
                &format!("e0x={} m, e0y={} m, rx={} m, ry={} m, ℓₛ={} m, {}", semio_s_plugin_norm_compliance::german_number(format_args!("{e0x:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{e0y:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{rx:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ry:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ls:.3}")), source(true)),
            ));
            if missing && floor > 1.0 {
                ch = ch.explanation(lc(
                    &format!("e0x={e0x:.3} m, e0y={e0y:.3} m: a storey stiffness is not entered, but e₀ / (0.30 r) is at least {floor:.3} for every ratio of the two stiffnesses"),
                    &format!("e0x={} m, e0y={} m: Eine Geschosssteifigkeit ist nicht eingegeben, e₀ / (0,30 r) beträgt aber bei jedem Verhältnis der beiden Steifigkeiten mindestens {}", semio_s_plugin_norm_compliance::german_number(format_args!("{e0x:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{e0y:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{floor:.3}"))),
                ));
            } else if missing {
                ch = open(ch, &stiffness_needs(bid, bpath, storey));
            } else if wall_plan_of_storey.is_none() && u_e.max(ls / r_min.max(1e-9)) <= 1.0 {
                ch = ch.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).explanation(lc(
                    &format!("e0x={e0x:.3} m, e0y={e0y:.3} m, rx={rx:.3} m, ry={ry:.3} m, ls={ls:.3} m, {}. The positions of the resisting elements are not entered: the radii hold only if all stiffness stands at the edges of the plan. With a central core they are much smaller and the building can be torsionally flexible. Enter the walls with their positions.", source(false)),
                    &format!("e0x={} m, e0y={} m, rx={} m, ry={} m, ℓₛ={} m, {}. Die Lage der aussteifenden Bauteile ist nicht eingegeben: die Radien gelten nur, wenn alle Steifigkeit am Grundrissrand steht. Bei einem zentralen Kern sind sie viel kleiner, und das Gebäude kann torsionsweich sein. Wände mit ihrer Lage eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{e0x:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{e0y:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{rx:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ry:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ls:.3}")), source(true)),
                ));
            }
            if if missing { floor > 1.0 } else { (u_e > 1.0 || ls > r_min) && r_min > 0.0 } {
                let (axis, field, com, cos) = if y_governs { ("y", "centreOfMassYM", storey.centre_of_mass_y_m, cs_y) } else { ("x", "centreOfMassXM", storey.centre_of_mass_x_m, cs_x) };
                ch = ch.remedy(Remedy::at_most(
                    SubjectRef::new(bid, format!("{stpath}.{field}"), lc(&format!("Centre of mass {axis}"), &format!("Massenschwerpunkt {axis}"))),
                    q_len(com),
                    q_len(cos),
                    lc("Reduce structural eccentricity e₀ (align CM and CS) or increase torsional stiffness.", "Strukturelle Exzentrizität e₀ verringern (SM und SS ausrichten) oder Torsionssteifigkeit erhöhen."),
                ));
            }
            report.push(ch.ndps(&wall_ndps).ndps(&stiffness_ndps).build());
        }
    }

    {
        let n = building.storeys.len();
        if n >= 2 {
            for i in 0..n - 1 {
                let lo = &building.storeys[i];
                let hi = &building.storeys[i + 1];
                let ((m_lo, m_hi), mass_ndps) = record_ndp_reads(|| (part_1::storey_seismic_mass_kg(lo, false), part_1::storey_seismic_mass_kg(hi, i + 2 == n)));
                let ((share, mass_limit, u_x, u_y), limit_ndps) = record_ndp_reads(|| {
                    (
                        semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.elevation.soft-storey-share"),
                        semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.elevation.mass-ratio-max"),
                        part_1::soft_storey_utilization(lo.stiffness_x, hi.stiffness_x),
                        part_1::soft_storey_utilization(lo.stiffness_y, hi.stiffness_y),
                    )
                });
                let m_ratio = if m_lo > 0.0 { m_hi / m_lo } else { 0.0 };
                let util = u_x.max(u_y).max(m_ratio / mass_limit).min(1e9);
                let mut ch = CheckResult::assess(
                    format!("en1998.1.{bid}.elevationRegularity.{}-{}", lo.id, hi.id),
                    "DIN EN 1998-1",
                    ClauseId::new("EN 1998-1", "1", "4.2.3.3"),
                    SubjectRef::new(bid, format!("{}.storeys[id={}].stiffnessX", bpath, lo.id), lc(&lo.id, &lo.id)),
                    lc("Elevation regularity (soft storey, mass variation)", "Aufrissregelmässigkeit (weiches Geschoss, Masseänderung)"),
                )
                .utilization(q_dim(util), q_dim(1.0))
                .annex(annex)
                .explanation(lc(
                    &format!("{share}·k_hi/k_lo: x={u_x:.3}, y={u_y:.3} (≤1: lower storey not softer than {share} of the upper), m_hi/m_lo={m_ratio:.3} (≤{mass_limit})"),
                    &format!("{share}·k_oben/k_unten: x={}, y={} (≤1: unteres Geschoss nicht weicher als {share} des oberen), m_oben/m_unten={} (≤{mass_limit})", semio_s_plugin_norm_compliance::german_number(format_args!("{u_x:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{u_y:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{m_ratio:.3}")), share = semio_s_plugin_norm_compliance::german_number(share), mass_limit = semio_s_plugin_norm_compliance::german_number(mass_limit)),
                ));
                if util > 1.0 {
                    let (field, field_de, path_field, current, required) = if u_x >= u_y {
                        ("Storey stiffness X", "Geschosssteifigkeit X", "stiffnessX", lo.stiffness_x, share * hi.stiffness_x)
                    } else {
                        ("Storey stiffness Y", "Geschosssteifigkeit Y", "stiffnessY", lo.stiffness_y, share * hi.stiffness_y)
                    };
                    ch = ch.remedy(Remedy::at_least(
                        SubjectRef::new(bid, format!("{}.storeys[id={}].{path_field}", bpath, lo.id), lc(field, field_de)),
                        q_dim(current),
                        q_dim(required),
                        lc("Increase the lower-storey stiffness (avoid soft storey) or smooth the mass variation.", "Steifigkeit des unteren Geschosses erhöhen (weiches Geschoss vermeiden) oder Masseübergang glätten."),
                    ));
                } else {
                    ch = open(ch, &[lo, hi].map(|storey| stiffness_needs(bid, bpath, storey)).concat());
                }
                report.push(ch.ndps(&limit_ndps).ndps(&mass_ndps).build());
            }
        }
    }

    {
        let has_frame = building.systems.iter().any(|s| matches!(s.system_type, semio_s_artifact_norm_en1998_model::SystemType::Frame | semio_s_artifact_norm_en1998_model::SystemType::Dual));
        let has_wall = building.systems.iter().any(|s| matches!(s.system_type, semio_s_artifact_norm_en1998_model::SystemType::Wall | semio_s_artifact_norm_en1998_model::SystemType::Dual));
        let dual_ok = has_frame && has_wall;
        let tor_ok = building.plan_regular || building.structural_model == StructuralModel::Spatial;
        let claimed = building.multiple_resisting_systems;
        let model = match building.structural_model {
            StructuralModel::Planar => ("two planar models", "zwei ebene Modelle"),
            StructuralModel::Spatial => ("spatial", "räumlich"),
            StructuralModel::Unstated => ("not stated", "nicht angegeben"),
        };
        let ok = if claimed { dual_ok && tor_ok } else { true };
        let mut c = CheckResult::assess(
            format!("en1998.1.{bid}.multipleSystems"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "5.2.2.1"),
            SubjectRef::new(bid, format!("{bpath}.multipleResistingSystems"), blabel.clone()),
            lc("Multiple resisting systems / dual classification", "Mehrere Aussteifungssysteme / Dualklassifikation"),
        )
        .status(if ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Fail })
        .annex(annex)
        .explanation(lc(
            &format!("Multiple resisting systems declared: {}; frame: {}; wall: {}; regular in plan: {}; structural model: {}", yes_no(claimed).0, yes_no(has_frame).0, yes_no(has_wall).0, yes_no(building.plan_regular).0, model.0),
            &format!("Mehrere Aussteifungssysteme angegeben: {}; Rahmen: {}; Wand: {}; regelmässig im Grundriss: {}; Tragwerksmodell: {}", yes_no(claimed).1, yes_no(has_frame).1, yes_no(has_wall).1, yes_no(building.plan_regular).1, model.1),
        ));
        if claimed && !dual_ok {
            c = c.remedy(Remedy::exactly(
                SubjectRef::new(bid, format!("{bpath}.multipleResistingSystems"), lc("Multiple resisting systems", "Mehrere Aussteifungssysteme")),
                q_dim(1.0),
                q_dim(0.0),
                lc("Clear the entry on multiple resisting systems or provide frame+wall (dual) systems per §5.2.2.1.", "Angabe zu mehreren Aussteifungssystemen aufheben oder Rahmen+Wand (Dual) nach §5.2.2.1 vorsehen."),
            ));
        }
        if claimed && !tor_ok {
            c = c.remedy(Remedy::exactly(
                SubjectRef::new(bid, format!("{bpath}.planRegular"), lc("Plan regularity", "Regelmässigkeit im Grundriss")),
                q_dim(0.0),
                q_dim(1.0),
                lc("Restore plan regularity for multi-system torsional flexibility (§4.2.3.1).", "Grundrissregelmässigkeit für Torsion bei Mehrfachsystemen herstellen (§4.2.3.1)."),
            )).remedy(structural_model_remedy(bid, bpath));
        }
        report.push(c.build());
    }

    let lfm_ok = part_1::lateral_force_method_applicable(t1.longest(), tc, building.elevation_regular);
    let mut lfm = CheckResult::assess(
        format!("en1998.1.{bid}.lfm"),
        "DIN EN 1998-1",
        ClauseId::new("EN 1998-1", "1", "4.3.3.2"),
        SubjectRef::new(bid, format!("{bpath}.elevationRegular"), blabel.clone()),
        lc("Lateral force method applicability", "Anwendbarkeit des Kraftgrössenverfahrens"),
    )
    .status(match (lfm_ok, building.analysis_method) {
        (true, _) => semio_s_plugin_norm_compliance::CheckStatus::Pass,
        (false, AnalysisMethodChoice::Lf) => semio_s_plugin_norm_compliance::CheckStatus::Fail,
        (false, _) => semio_s_plugin_norm_compliance::CheckStatus::Warning,
    })
    .annex(annex)
    .explanation(lc(
        &format!("T1={t1_en} (method of T1: {}; given T1={:.3} s), TC={tc:.3} s, regular in elevation: {}", t1_method_name(building.t1_method).0, building.t1_given_s, yes_no(building.elevation_regular).0),
        &format!("T1={t1_de} (Verfahren für T1: {}; vorgegebenes T1={} s), TC={} s, regelmässig im Aufriss: {}", t1_method_name(building.t1_method).1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", building.t1_given_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{tc:.3}")), yes_no(building.elevation_regular).1),
    ));
    if building.analysis_method == AnalysisMethodChoice::Mrs {
        lfm = lfm.not_applicable(lc("The building declares a modal response spectrum analysis: the lateral force method is not used.", "Das Gebäude gibt eine Modalanalyse an: das Ersatzkraftverfahren wird nicht verwendet."));
    } else if !lfm_ok {
        let failing = building.analysis_method == AnalysisMethodChoice::Lf;
        lfm = lfm.remedy(button_while(failing, analysis_method_remedy(bid, bpath)));
        let subject = SubjectRef::new(bid, format!("{bpath}.elevationRegular"), blabel.clone());
        lfm = lfm.remedy(if building.elevation_regular {
            Remedy::advisory(subject, lc("Stiffen the structure so that T1 does not exceed 4 TC and 2.0 s, or use the modal response spectrum analysis instead of the lateral force method.", "Das Tragwerk so aussteifen, dass T1 weder 4 TC noch 2,0 s überschreitet, oder statt des Kraftgrössenverfahrens das multimodale Antwortspektrenverfahren verwenden."))
        } else {
            button_while(failing && part_1::lateral_force_method_applicable(t1.longest(), tc, true), Remedy::exactly(subject, q_dim(0.0), q_dim(1.0), lc("Make the building regular in elevation (§4.2.3.3) or use the modal response spectrum analysis instead of the lateral force method.", "Das Gebäude im Aufriss regelmässig ausbilden (§4.2.3.3) oder statt des Kraftgrössenverfahrens das multimodale Antwortspektrenverfahren verwenden.")))
        });
    }
    report.push(lfm.ndps(&ndps_ending(action, &[".tc"])).ndps(&period_ndps(building)).build());
    (masses, heights, total_mass, t1)
}
