//! 🔥️ EN 1991-1-2 catalogue entries E12.01 … E12.10: nominal and parametric fire curves, fire load, equivalent duration, localised fire, heat flux, fire combination, external flames, configuration factor and imported curves.

use super::*;
use std::ops::Bound;
use semio_s_artifact_norm_en1991_model::part_1_2::FireCurve;

fn kelvin(c: f64) -> f64 { c + 273.15 }

fn e12_01(c: &Case) -> R {
    let t = c.non_negative("t_min")?;
    let name = c.s("curve")?;
    let curve = match name { "standard" => FireCurve::Standard, "external" => FireCurve::External, "hydrocarbon" => FireCurve::Hydrocarbon, _ => return Err(Refusal::not_offered("curve", name)) };
    let theta = part_1_2::nominal_gas_temp_k(curve, t * 60.0).ok_or_else(|| Refusal::not_offered("curve", name))?;
    Ok(vec![
        Outcome::info("theta_g", "Gas temperature θ_g", "Gastemperatur θ_g", QuantityKind::Temperature, theta).steps(format!("θ_g({t:.1} min) = {:.1} °C.", theta - 273.15)).basis(&["ndp.en1991.e12.firecurves"]),
        Outcome::info("alpha_c", "Convection coefficient α_c", "Wärmeübergangskoeffizient α_c", QuantityKind::HeatTransferCoefficient, part_1_2::alpha_c_for_curve(curve)).steps("α_c = 25 W/m²K (50 for the hydrocarbon curve).").steps_de("α_c = 25 W/m²K (50 bei der Kohlenwasserstoffkurve)."),
    ])
}

fn e12_02(c: &Case) -> R {
    if c.de() { return Err(Refusal::not_applicable("annex.german-fire-compartment", &[], "In Germany, a fully developed compartment fire is calculated by Annex AA of the National Annex, not by this curve", "In Deutschland wird ein vollentwickelter Brand im Brandabschnitt nach Anhang AA des Nationalen Anhangs berechnet, nicht mit dieser Kurve")); }
    let (af, at, av, heq) = (c.pos("a_f")?, c.pos("a_t")?, c.pos("a_v")?, c.pos("h_eq")?);
    let bounds = part_1_2::parametric_bounds();
    let ((load_min, load_max), (opening_min, opening_max), (b_min, b_max)) = (bounds.fire_load_mj, bounds.opening, bounds.absorptivity);
    let b = c.within("b", b_min..=b_max)?;
    let qfd = c.pos("q_fd_mj")?;
    let t_lim = c.pos("t_lim_min")? / 60.0;
    let p = part_1_2::parametric_fire(af, at, av, heq, b, qfd, t_lim);
    let mut out = vec![
        Outcome::info("O", "Opening factor O", "Öffnungsfaktor O", QuantityKind::Dimensionless, p.o).steps(format!("O = A_v√h_eq/A_t = {:.5} m^½.", p.o)).basis(&["ndp.en1991.e12.annex-a", part_1_2::PARAMETRIC_CURVE_NDP]),
        Outcome::info("gamma", "Γ of the heating phase", "Γ der Erwärmungsphase", QuantityKind::Dimensionless, p.gamma_heating).steps(format!("Γ = {:.5}.", p.gamma_heating)).basis(&["ndp.en1991.e12.annex-a", part_1_2::PARAMETRIC_CURVE_NDP]),
        Outcome::info("q_td", "Design fire load q_t,d", "Bemessungsbrandlast q_t,d", QuantityKind::Dimensionless, p.q_td_mj).steps(format!("q_t,d = q_f,d·A_f/A_t = {:.3} MJ/m².", p.q_td_mj)).basis(&["ndp.en1991.e12.annex-a", part_1_2::PARAMETRIC_CURVE_NDP]),
        Outcome::info("t_max", "Time of maximum temperature t_max", "Zeitpunkt der Maximaltemperatur t_max", QuantityKind::Time, p.t_max_h * 3600.0).steps(format!("t_max = {:.4} h ({}).", p.t_max_h, if p.fuel_controlled { "fuel controlled" } else { "ventilation controlled" })).steps_de(format!("t_max = {} h ({}).", german_number(format_args!("{:.4}", p.t_max_h)), if p.fuel_controlled { "brennstoffkontrolliert" } else { "ventilationskontrolliert" })).basis(&["ndp.en1991.e12.annex-a", part_1_2::PARAMETRIC_CURVE_NDP]),
        Outcome::info("theta_max", "Maximum gas temperature θ_max", "Maximale Gastemperatur θ_max", QuantityKind::Temperature, kelvin(p.theta_max_c)).steps(format!("θ_max = {:.2} °C.", p.theta_max_c)).basis(&["ndp.en1991.e12.annex-a", part_1_2::PARAMETRIC_CURVE_NDP]),
    ];
    if let Some(t) = c.opt("t_min") {
        let th = part_1_2::parametric_theta_c(&p, t / 60.0);
        out.push(Outcome::info("theta_g", "Gas temperature θ_g(t)", "Gastemperatur θ_g(t)", QuantityKind::Temperature, kelvin(th)).steps(format!("θ_g({t:.1} min) = {th:.2} °C.")).basis(&["ndp.en1991.e12.annex-a", part_1_2::PARAMETRIC_CURVE_NDP]));
    }
    out.push(Outcome::model("validity_q", &format!("q_t,d within {load_min} to {load_max} MJ/m²"), &format!("q_t,d innerhalb {} bis {} MJ/m²", german_number(load_min), german_number(load_max)), QuantityKind::Dimensionless, if p.q_td_mj < load_min { load_min / p.q_td_mj } else { p.q_td_mj / load_max }, 1.0).steps(format!("q_t,d = {:.2} MJ/m².", p.q_td_mj)));
    out.push(Outcome::model("validity_o", &format!("O within {opening_min:.2} to {opening_max:.2}"), &format!("O innerhalb {} bis {}", german_number(format_args!("{opening_min:.2}")), german_number(format_args!("{opening_max:.2}"))), QuantityKind::Dimensionless, if p.o < opening_min { opening_min / p.o } else { p.o / opening_max }, 1.0).steps(format!("O = {:.4}.", p.o)));
    out.push(Outcome::model("validity_geometry", &format!("A_f ≤ {} m², h ≤ {} m", bounds.area, bounds.height), &format!("A_f ≤ {} m², h ≤ {} m", bounds.area, bounds.height), QuantityKind::Dimensionless, (af / bounds.area).max(heq / bounds.height), 1.0).steps(format!("A_f = {af:.1} m², h_eq = {heq:.2} m.")));
    Ok(out)
}

/// 🧯 Factor δ_n of the active measures (EN 1991-1-2 Table E.2): heat and smoke detection are alternatives, on-site and off-site brigade as well, so the stronger one counts alone; missing safe access routes raise the fire load. Fire fighting devices and smoke exhaust in staircases are taken as present.
fn delta_n(c: &Case) -> Result<f64, Refusal> {
    let water = match c.whole("water_supplies")? { 0 => 1.0, 1 => 0.87, 2 => 0.7, other => return Err(Refusal::not_offered("water_supplies", other)) };
    let of = |measure: &str, with: f64, without: f64| c.yes(measure).map(|present| if present { with } else { without });
    let detection = of("heat_detection", 0.87, 1.0)?.min(of("smoke_detection", 0.73, 1.0)?);
    let brigade = of("onsite_brigade", 0.61, 1.0)?.min(of("offsite_brigade", 0.78, 1.0)?);
    Ok(water * of("sprinkler", 0.61, 1.0)? * detection * of("alarm", 0.87, 1.0)? * brigade * of("safe_access", 1.0, 1.5)?)
}

fn e12_03(c: &Case) -> R {
    if c.de() { return german_fire_load(c); }
    let area = c.pos("area")?;
    let (qfk, source) = if c.opt("q_fk_mj").is_some() {
        (c.pos("q_fk_mj")? * 1e6, "given")
    } else {
        let occupancy = c.s("occupancy")?;
        (part_1_2::characteristic_fire_load_j_m2(c.annex, occupancy).ok_or_else(|| Refusal::not_offered("occupancy", occupancy))?, occupancy)
    };
    let dq2 = match c.opt("delta_q2") {
        Some(v) => v,
        None => {
            let occupancy = c.s("occupancy")?;
            part_1_2::occupancy_row(c.annex, occupancy).ok_or_else(|| Refusal::not_offered("occupancy", occupancy))?.1
        }
    };
    let dn = delta_n(c)?;
    let dq1 = part_1_2::delta_q1(area);
    let qfd = qfk * part_1_2::combustion_factor_m() * dq1 * dq2 * dn;
    Ok(vec![
        Outcome::info("delta_q1", "Compartment size factor δ_q1", "Abschnittsgrößenfaktor δ_q1", QuantityKind::Dimensionless, dq1).steps(format!("δ_q1({area:.0} m²) = {dq1:.4}.")).basis(&["ndp.en1991.e12.annex-e"]),
        Outcome::info("delta_n", "Active measures factor δ_n", "Faktor aktive Maßnahmen δ_n", QuantityKind::Dimensionless, dn).steps(format!("δ_n = {dn:.4}; fire fighting devices and smoke exhaust in staircases are taken as present.")).steps_de(format!("δ_n = {}; Geräte zur Brandbekämpfung und Rauchabzug in Treppenräumen sind als vorhanden angenommen.", german_number(format_args!("{dn:.4}")))).basis(&["ndp.en1991.e12.annex-e"]),
        Outcome::info("q_fd", "Design fire load q_f,d", "Bemessungsbrandlast q_f,d", QuantityKind::EnergyPerArea, qfd).steps(format!("q_f,d = q_f,k({})·m·δ_q1·δ_q2·δ_n = {:.3} MJ/m².", case_word("occupancy", source, false), qfd / 1e6)).steps_de(format!("q_f,d = q_f,k({})·m·δ_q1·δ_q2·δ_n = {} MJ/m².", if source == "given" { "eingegeben" } else { case_word("occupancy", source, true) }, german_number(format_args!("{:.3}", qfd / 1e6)))).basis(&["ndp.en1991.e12.annex-e"]),
    ])
}

/// 🎲 A share or probability above 0 and up to 1.
const SHARE: (Bound<f64>, Bound<f64>) = (Bound::Excluded(0.0), Bound::Included(1.0));

fn german_fire_load(c: &Case) -> R {
    let gamma = c.pos("bb_gamma")?;
    let (qfd, steps, occupancy) = match c.s("bb_source")? {
        "typical_use" => {
            let occupancy = c.s("occupancy")?;
            let q_occ = part_1_2::characteristic_fire_load_j_m2(AnnexChoice::De, occupancy)
                .ok_or_else(|| Refusal::not_offered("occupancy", occupancy))? / 1.0e6;
            let chi = c.within("bb_use_chi", SHARE)?;
            let construction = c.non_negative("bb_construction_mj")?;
            let load = gamma * (chi * q_occ + construction);
            (load, format!("BB.1 · {} · q_f,d = {gamma:.3} ({chi:.2} × {q_occ:.0} + {construction:.1}) = {load:.1} MJ/m².", case_word("occupancy", occupancy, false)), occupancy)
        }
        "survey" => {
            let survey = c.non_negative("bb_survey_mj")?;
            let load = (gamma * survey).max(50.0);
            (load, format!("BB.2 · q_f,d = max(50, {gamma:.3} × {survey:.1}) = {load:.1} MJ/m²."), "")
        }
        source => return Err(Refusal::not_offered("bb_source", source)),
    };
    Ok(vec![Outcome::info("q_fd", "Design fire load q_f,d", "Bemessungsbrandlast q_f,d", QuantityKind::EnergyPerArea, qfd * 1.0e6)
        .steps(steps.as_str()).steps_de(commas(&steps).replace(&format!("· {} ·", case_word("occupancy", occupancy, false)), &format!("· {} ·", case_word("occupancy", occupancy, true))))])
}

/// 🔢 Annual and conditional structural fire reliability under German Annex BB.5.
fn e12_03_1(c: &Case) -> R {
    use crate::annex_bb_reliability::{annual_failure_target, brigade_failure, ignition_model, ignition_probability, suppression_failure, CompartmentReliability, ONSITE_RESPONSE_MIN};

    if !c.de() { return Err(Refusal::not_applicable("annex.german-reliability", &[], "This method exists only in the German National Annex (Annex BB.5)", "Dieses Verfahren gibt es nur im deutschen Nationalen Anhang (Anhang BB.5)")); }
    let area = c.pos("area")?;
    let occupancy = c.s("bb_ignition_use")?;
    let (coefficient, exponent, average) = ignition_model(occupancy).ok_or_else(|| Refusal::not_offered("bb_ignition_use", occupancy))?;
    let area_probability = ignition_probability(area, coefficient, exponent);
    let p1 = match c.s("bb_probability_method")? {
        "area" => area_probability,
        "average" => average,
        "conservative" => area_probability.max(average),
        other => return Err(Refusal::not_offered("bb_probability_method", other)),
    };

    let occupants = c.within("bb_occupant_failure", SHARE)?;
    let service = c.s("bb_brigade")?;
    let brigade = brigade_failure(service, c.n("bb_response_min")?, c.n("bb_brigade_project")?).ok_or_else(|| match service {
        "public" => Refusal::out_of_range("bb_response_min", (Bound::Excluded(0.0), Bound::Unbounded)),
        "onsite_four" | "onsite_two" => Refusal::out_of_range("bb_response_min", (Bound::Excluded(0.0), Bound::Excluded(ONSITE_RESPONSE_MIN))),
        "project" => Refusal::out_of_range("bb_brigade_project", SHARE),
        _ => Refusal::not_offered("bb_brigade", service),
    })?;
    let system = c.s("bb_suppression")?;
    let automatic = suppression_failure(system).ok_or_else(|| Refusal::not_offered("bb_suppression", system))?;
    let (group, consequence) = (c.s("bb_failure_group")?, c.s("bb_consequence")?);
    let target = annual_failure_target(group, consequence, c.n("bb_project_failure")?).ok_or_else(|| match (group, consequence) {
        ("project", _) => Refusal::out_of_range("bb_project_failure", (Bound::Excluded(0.0), Bound::Excluded(1.0))),
        ("agricultural", "high") => Refusal::new("en1991.fire.no-target", &["bb_consequence"], "Table BB.5 has no target for agricultural buildings with high consequences; choose medium or low consequences", "Tabelle BB.5 hat keinen Zielwert für landwirtschaftliche Gebäude mit hohen Schadensfolgen; mittlere oder geringe Schadensfolgen wählen"),
        ("office" | "other" | "agricultural", _) => Refusal::not_offered("bb_consequence", consequence),
        _ => Refusal::not_offered("bb_failure_group", group),
    })?;
    let manual = occupants * brigade;
    let reliability = CompartmentReliability::evaluate(p1, manual, automatic, target)
        .ok_or_else(|| {
            let class = if group == "project" { "bb_project_failure" } else { "bb_consequence" };
            Refusal::new("en1991.fire.no-factor", &["bb_failure_group", class, "area", "bb_ignition_use", "bb_occupant_failure", "bb_brigade", "bb_suppression"], "The method gives no partial factor for these values; the target failure probability must be below the probability of a damaging fire", "Das Verfahren ergibt für diese Werte keinen Teilsicherheitsbeiwert; die Ziel-Versagenswahrscheinlichkeit muss unter der Wahrscheinlichkeit eines Schadenfeuers liegen")
        })?;

    Ok(vec![
        Outcome::info("p1", "Annual probability of an initial fire", "Jährliche Wahrscheinlichkeit eines Entstehungsbrandes", QuantityKind::Dimensionless, p1)
            .steps(format!("BB.10: p₁(A_f) = {area_probability:.5e}, Table BB.3 average = {average:.5e}.")).steps_de(format!("BB.10: p₁(A_f) = {}, Mittelwert nach Tabelle BB.3 = {}.", german_number(format_args!("{area_probability:.5e}")), german_number(format_args!("{average:.5e}")))),
        Outcome::info("p2", "Manual response failure probability", "Ausfallwahrscheinlichkeit der manuellen Brandbekämpfung", QuantityKind::Dimensionless, manual)
            .steps(format!("BB.11: p₂ = {occupants:.5e} × {brigade:.5e}.")),
        Outcome::info("pfi", "Annual probability of a damaging fire", "Jährliche Wahrscheinlichkeit eines Schadenfeuers", QuantityKind::Dimensionless, reliability.damaging_fire)
            .steps(format!("BB.9: p_fi = p₁·p₂·p₃, p₃ = {automatic:.5e}.")),
        Outcome::info("conditional_failure", "Conditional target failure probability", "Bedingte Ziel-Versagenswahrscheinlichkeit", QuantityKind::Dimensionless, reliability.conditional_failure)
            .steps(format!("BB.13: p_f,fi = p_f / p_fi, p_f = {target:.5e}.")),
        Outcome::info("beta", "Conditional reliability index", "Bedingter Zuverlässigkeitsindex", QuantityKind::Dimensionless, reliability.beta)
            .steps("BB.14: β_fi = −Φ⁻¹(p_f,fi)."),
        Outcome::info("gamma_classified", "Partial factor for classified fire load", "Teilsicherheitsbeiwert für klassifizierte Brandlast", QuantityKind::Dimensionless, reliability.classified_fire_load_factor)
            .steps("BB.15: V = 0.3, α = 0.6."),
        Outcome::info("gamma_surveyed", "Partial factor for surveyed fire load or heat release", "Teilsicherheitsbeiwert für erhobene Brandlast oder Wärmefreisetzung", QuantityKind::Dimensionless, reliability.surveyed_fire_load_factor)
            .steps("BB.15: V = 0.2, α = 0.6."),
    ])
}

fn e12_04(c: &Case) -> R {
    if c.de() { return Err(Refusal::not_applicable("annex.german-equivalent-duration", &[], "The German National Annex does not allow the equivalent fire duration of Annex F", "Der deutsche Nationale Anhang lässt die äquivalente Branddauer nach Anhang F nicht zu")); }
    let (qfd, h) = (c.pos("q_fd_mj")?, c.pos("height")?);
    let av = c.within("alpha_v", 0.025..=0.25)?;
    let kb = match c.opt("k_b") { Some(v) => v, None => { let b = c.n("b")?; if b > 2500.0 { 0.04 } else if b > 720.0 { 0.055 } else { 0.07 } } };
    let t = part_1_2::equivalent_duration_min(qfd, kb, h, av, c.n("alpha_h")?);
    let mut out = vec![Outcome::info("t_ed", "Equivalent fire duration t_e,d", "Äquivalente Branddauer t_e,d", QuantityKind::Time, t * 60.0).steps(format!("t_e,d = q_f,d·k_b·w_f·k_c = {t:.2} min with k_c = 1.0 for reinforced concrete and protected steel; unprotected steel needs k_c = 13.7·O, which is above 1 from O = 0.073 m½.")).steps_de(format!("t_e,d = q_f,d·k_b·w_f·k_c = {} min mit k_c = 1,0 für Stahlbeton und geschützten Stahl; ungeschützter Stahl braucht k_c = 13,7·O, das ab O = 0,073 m½ über 1 liegt.", german_number(format_args!("{t:.2}")))).basis(&["ndp.en1991.e12.annex-f"])];
    if let Some(r) = c.opt("resistance_min") { out.push(Outcome::limit("resistance", "t_e,d ≤ required resistance R", "t_e,d ≤ geforderte Feuerwiderstandsdauer R", QuantityKind::Time, t * 60.0, r * 60.0).steps(format!("t_e,d = {t:.2} min against R = {r:.0} min.")).steps_de(format!("t_e,d = {} min gegenüber R = {r:.0} min.", german_number(format_args!("{t:.2}")))).basis(&["ndp.en1991.e12.annex-f"])); }
    Ok(out)
}

fn e12_05(c: &Case) -> R {
    let d = match (c.opt("d"), c.opt("fire_area")) {
        (None, None) => return Err(Refusal::missing_any(&["d", "fire_area"])),
        (None, Some(_)) => (4.0 * c.pos("fire_area")? / std::f64::consts::PI).sqrt(),
        _ => c.pos("d")?,
    };
    let (q, z) = (c.pos("q_w")?, c.pos("z")?);
    let (lf, z0, th) = part_1_2::local_fire(d, q, z);
    if z <= z0 {
        let origin = format!("{z0:.3}");
        return Err(Refusal::new("en1991.fire.below-origin", &["z"], format!("The height z must lie above the virtual origin of the fire at {origin} m"), format!("Die Höhe z muss über dem virtuellen Ursprung des Brandes bei {} m liegen", german_number(&origin))));
    }
    let mut out = vec![
        Outcome::info("L_f", "Flame length L_f", "Flammenlänge L_f", QuantityKind::Length, lf).steps(format!("L_f = −1.02·D + 0.0148·Q^0.4 = {lf:.3} m (D = {d:.3} m).")).basis(&["ndp.en1991.e12.annex-c"]),
        Outcome::info("z_0", "Virtual origin z_0", "Virtueller Ursprung z_0", QuantityKind::Length, z0).steps(format!("z_0 = {z0:.4} m.")).basis(&["ndp.en1991.e12.annex-c"]),
        Outcome::info("theta", "Plume axis temperature θ(z)", "Plumetemperatur θ(z)", QuantityKind::Temperature, kelvin(th)).steps(format!("θ(z = {z:.2} m) = {th:.1} °C (≤ 900 °C).")).basis(&["ndp.en1991.e12.annex-c"]),
    ];
    if let Some([h, r, _, zp]) = c.together(["ceiling_height", "r", "l_h", "z_prime"])? {
        if lf >= h {
            let lh = c.pos("l_h")?;
            let y = (r + h + zp) / (lh + h + zp);
            let flux = part_1_2::hasemi_flux_w_m2(y);
            out.push(Outcome::info("hasemi", "Hasemi heat flux ĥ", "Hasemi-Wärmestrom ĥ", QuantityKind::Power, flux).steps(format!("y = {y:.4}: ĥ = {flux:.0} W/m².")).basis(&["ndp.en1991.e12.annex-c"]));
        }
    }
    Ok(out)
}

fn e12_06(c: &Case) -> R {
    let (tg, tm) = (c.n("theta_g_c")?, c.n("theta_m_c")?);
    let alpha_c = c.n("alpha_c")?;
    let h = part_1_2::h_net_w_m2(kelvin(tg), kelvin(tm), alpha_c, part_1_2::configuration_factor(), c.n("eps_m")?, part_1_2::flame_emissivity());
    Ok(vec![Outcome::info("h_net", "Net heat flux ĥ_net", "Nettowärmestrom ĥ_net", QuantityKind::Power, h).steps(format!("ĥ_net = α_c(θ_g−θ_m) + Φ ε_m ε_f σ(θ_g⁴−θ_m⁴) = {h:.0} W/m².")).basis(&["ndp.en1991.e12.firecurves"])])
}

fn e12_07(c: &Case) -> R {
    let (g, q, psi) = (c.pos("g_k")?, c.n("q_k")?, c.n("psi")?);
    let eta = part_1_2::eta_fi(g, q, psi, c.pos("gamma_g")?, c.pos("gamma_q")?);
    Ok(vec![Outcome::info("eta_fi", "Reduction factor η_fi", "Abminderungsfaktor η_fi", QuantityKind::Dimensionless, eta).steps(format!("η_fi = (G + ψ Q)/(γ_G G + γ_Q Q) = {eta:.5}."))])
}

fn e12_08(c: &Case) -> R {
    let tf = c.pos("t_f_c")? + 273.15;
    let flux = part_1_2::flame_emissivity() * part_1_2::STEFAN_BOLTZMANN * tf.powi(4);
    Ok(vec![Outcome::info("flux", "Flame radiation intensity I_f", "Flammenstrahlungsintensität I_f", QuantityKind::Power, flux).steps(format!("I_f = ε_f σ T_f⁴ = {flux:.0} W/m² (T_f = {tf:.1} K)."))])
}

fn e12_09(c: &Case) -> R {
    let (w, h, dist) = (c.pos("width")?, c.pos("height")?, c.pos("distance")?);
    let phi = part_1_2::rectangle_configuration_factor(h / dist, w / dist);
    Ok(vec![Outcome::info("phi", "Configuration factor Φ", "Konfigurationsfaktor Φ", QuantityKind::Dimensionless, phi).steps(format!("Φ({:.3}, {:.3}) = {phi:.5} (corner receiver; four of them for a centred receiver).", h / dist, w / dist)).steps_de(format!("Φ({}; {}) = {} (Eckempfänger; vier davon bei zentralem Empfänger).", german_number(format_args!("{:.3}", h / dist)), german_number(format_args!("{:.3}", w / dist)), german_number(format_args!("{phi:.5}"))))])
}

fn e12_10(c: &Case) -> R {
    let (times, temps) = (c.v("times_min")?, c.v("temps_c")?);
    if times.len() != temps.len() {
        let shorter = if times.len() < temps.len() { "times_min" } else { "temps_c" };
        return Err(Refusal::new("en1991.fire.series-unequal", &[shorter], format!("Every time needs one temperature; there are {} times and {} temperatures", times.len(), temps.len()), format!("Zu jeder Zeit gehört eine Temperatur; es sind {} Zeiten und {} Temperaturen", times.len(), temps.len())));
    }
    if times.len() < 2 { return Err(Refusal::new("en1991.fire.series-short", &["times_min", "temps_c"], "Enter at least two times with their temperatures", "Mindestens zwei Zeiten mit ihren Temperaturen eingeben")); }
    if times.windows(2).any(|w| w[1] <= w[0]) { return Err(Refusal::new("en1991.fire.series-order", &["times_min"], "The times must increase from value to value", "Die Zeiten müssen von Wert zu Wert zunehmen")); }
    let t = c.within("t_min", times[0]..=times[times.len() - 1])?;
    let rows: Vec<(f64, f64)> = times.iter().copied().zip(temps.iter().copied()).collect();
    let th = numeric::table(&rows, t);
    Ok(vec![Outcome::info("theta_g", "Imported gas temperature θ_g", "Importierte Gastemperatur θ_g", QuantityKind::Temperature, kelvin(th)).steps(format!("θ_g({t:.1} min) = {th:.1} °C by linear interpolation.")).steps_de(format!("θ_g({} min) = {} °C durch lineare Interpolation.", german_number(format_args!("{t:.1}")), german_number(format_args!("{th:.1}"))))])
}

pub(super) const ENTRIES: &[Entry] = &[
    Entry { id: "E12.01", standard: "EN 1991-1-2", clause: "3.2.1", en: "Nominal temperature-time curves", de: "Einheits-Temperaturzeitkurven", inputs: &["curve", "t_min"], eval: e12_01 },
    Entry { id: "E12.02", standard: "EN 1991-1-2", clause: "3.3 / A", en: "Parametric temperature-time curve", de: "Parametrische Temperaturzeitkurve", inputs: &["a_f", "a_t", "a_v", "h_eq", "b", "q_fd_mj", "t_lim_min", "t_min"], eval: e12_02 },
    Entry { id: "E12.03", standard: "EN 1991-1-2", clause: "3.3.2 / E / NA BB.3", en: "Design fire load density", de: "Brandlastdichte", inputs: &["area", "occupancy", "q_fk_mj", "delta_q2", "sprinkler", "water_supplies", "heat_detection", "smoke_detection", "alarm", "onsite_brigade", "offsite_brigade", "safe_access", "bb_source", "bb_gamma", "bb_use_chi", "bb_construction_mj", "bb_survey_mj"], eval: e12_03 },
    Entry { id: "E12.03.1", standard: "EN 1991-1-2", clause: "DIN NA BB.5", en: "Reliability and partial factors for a German compartment fire", de: "Zuverlässigkeit und Teilsicherheitsbeiwerte für einen Brandabschnitt nach deutschem NA", inputs: &["area", "bb_ignition_use", "bb_probability_method", "bb_occupant_failure", "bb_brigade", "bb_response_min", "bb_brigade_project", "bb_suppression", "bb_failure_group", "bb_consequence", "bb_project_failure"], eval: e12_03_1 },
    Entry { id: "E12.04", standard: "EN 1991-1-2", clause: "F", en: "Equivalent fire duration", de: "Äquivalente Branddauer", inputs: &["q_fd_mj", "height", "alpha_v", "alpha_h", "k_b", "b", "resistance_min"], eval: e12_04 },
    Entry { id: "E12.05", standard: "EN 1991-1-2", clause: "C", en: "Localised fires", de: "Lokale Brände", inputs: &["d", "fire_area", "q_w", "z", "ceiling_height", "r", "l_h", "z_prime"], eval: e12_05 },
    Entry { id: "E12.06", standard: "EN 1991-1-2", clause: "3.1 / 3.2", en: "Net heat flux", de: "Netto-Wärmestrom", inputs: &["theta_g_c", "theta_m_c", "alpha_c", "eps_m"], eval: e12_06 },
    Entry { id: "E12.07", standard: "EN 1991-1-2", clause: "4.3", en: "Actions in the fire design situation", de: "Einwirkungen im Brandfall", inputs: &["g_k", "q_k", "psi", "gamma_g", "gamma_q"], eval: e12_07 },
    Entry { id: "E12.08", standard: "EN 1991-1-2", clause: "B", en: "Thermal actions on external members", de: "Thermische Einwirkungen auf außenliegende Bauteile", inputs: &["t_f_c"], eval: e12_08 },
    Entry { id: "E12.09", standard: "EN 1991-1-2", clause: "G", en: "Configuration factor", de: "Konfigurationsfaktor", inputs: &["width", "height", "distance"], eval: e12_09 },
    Entry { id: "E12.10", standard: "EN 1991-1-2", clause: "3.3.3", en: "Imported temperature-time series", de: "Importierte Temperaturzeitreihe", inputs: &["times_min", "temps_c", "t_min"], eval: e12_10 },
];
