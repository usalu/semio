//! 🌬️ EN 1991-1-4 catalogue entries E14.01 … E14.16: basic wind, profiles, orography, turbulence, peak pressure, return period factor, wall and roof coefficients, internal pressure, free-standing signs, forces, dynamic response, bridges, vortex shedding, dynamic parameters and friction.

use super::*;
use std::ops::Bound;
use part_1_4::TerrainCategory;

fn terrain(c: &Case) -> Result<TerrainCategory, Refusal> { let t = c.whole("terrain")?; TerrainCategory::from_u8(t).ok_or_else(|| Refusal::not_offered("terrain", t)) }

fn e14_01(c: &Case) -> R {
    let (vb0, name) = if c.de() {
        let z = c.whole("zone")?;
        (na_de::WindZone::from_u8(z).ok_or_else(|| Refusal::not_offered("zone", z))?.v_b0_m_s(), ("NA-DE wind zone", "NA-DE Windzone"))
    } else { (c.pos("v_b0")?, ("EN v_b,0", "EN v_b,0")) };
    let vb = c.pos("c_dir")? * c.pos("c_season")? * vb0;
    let qb = part_1_4::basic_velocity_pressure_pa(c.pos("rho")?, vb);
    Ok(vec![
        Outcome::info("v_b", "Basic wind velocity v_b", "Basisgeschwindigkeit v_b", QuantityKind::Dimensionless, vb).steps(format!("{}: v_b = c_dir·c_season·v_b,0 = {vb:.3} m/s.", name.0)).steps_de(format!("{}: v_b = c_dir·c_season·v_b,0 = {} m/s.", name.1, german_number(format_args!("{vb:.3}")))),
        Outcome::info("q_b", "Basic velocity pressure q_b", "Basisgeschwindigkeitsdruck q_b", QuantityKind::Pressure, qb).steps(format!("q_b = ½ρv_b² = {:.4} kN/m².", qb / 1000.0)),
    ])
}

fn simplified_qp_pa(zone: u8, height: f64, coast: bool) -> Option<f64> {
    let band = if height <= 10.0 { 0 } else if height <= 18.0 { 1 } else if height <= 25.0 { 2 } else { return None };
    let row = if coast { match zone { 2 => [0.85, 1.00, 1.10], 3 => [1.05, 1.20, 1.30], 4 => [1.25, 1.40, 1.55], _ => return None } } else { match zone { 1 => [0.50, 0.65, 0.75], 2 => [0.65, 0.80, 0.90], 3 => [0.80, 0.95, 1.10], 4 => [0.95, 1.15, 1.30], _ => return None } };
    Some(row[band] * 1000.0)
}

fn e14_02(c: &Case) -> R {
    let z = c.pos("z")?;
    let zone = c.whole("zone")?;
    let w = na_de::WindZone::from_u8(zone).ok_or_else(|| Refusal::not_offered("zone", zone))?;
    let coast = c.yes("coast")?;
    let qb0 = part_1_4::basic_velocity_pressure_pa(1.25, w.v_b0_m_s());
    let qp = part_1_4::na_profile_pa(qb0, z, coast);
    let mut out = vec![Outcome::info("q_p", "NA-DE profile q_p(z)", "NA-DE Profil q_p(z)", QuantityKind::Pressure, qp).steps(format!("{} profile at z = {z:.1} m: q_p = {:.4} kN/m².", if coast { "coast" } else { "inland" }, qp / 1000.0)).steps_de(format!("{} bei z = {} m: q_p = {} kN/m².", if coast { "Küstenprofil" } else { "Binnenlandprofil" }, german_number(format_args!("{z:.1}")), german_number(format_args!("{:.4}", qp / 1000.0)))).basis(&["ndp.en1991.e14.na-profile"])];
    let altitude = part_1_4::NA_ALTITUDE_BOUNDS_M.0;
    out[0].steps.push_str(&format!(" Valid up to {altitude:.0} m above sea level; a higher site needs a larger value."));
    out[0].steps_de.push_str(&format!(" Gültig bis {altitude:.0} m über dem Meeresspiegel; ein höherer Standort braucht einen größeren Wert."));
    if let Some(s) = simplified_qp_pa(zone, z, coast) { out.push(Outcome::info("simplified", "Simplified q_p", "Vereinfachter q_p", QuantityKind::Pressure, s).steps(format!("Simplified table value {:.3} kN/m²; profile/simplified = {:.3}.", s / 1000.0, qp / s)).steps_de(format!("Vereinfachter Tabellenwert {} kN/m²; Profil/vereinfacht = {}.", german_number(format_args!("{:.3}", s / 1000.0)), german_number(format_args!("{:.3}", qp / s)))).basis(&["ndp.en1991.e14.na-profile"])); }
    Ok(out)
}

fn e14_03(c: &Case) -> R {
    let (phi, s) = (c.n("phi")?, c.n("s")?);
    let co = part_1_4::orography_factor(phi, s);
    Ok(vec![Outcome::info("c_o", "Orography factor c_o", "Orographiebeiwert c_o", QuantityKind::Dimensionless, co).steps(format!("Φ = {phi}, s = {s}: c_o = {co:.4}."))])
}

fn e14_04(c: &Case) -> R {
    let (z, t, co) = (c.pos("z")?, terrain(c)?, c.pos("c_o")?);
    let iv = part_1_4::turbulence_intensity(z, t, co);
    Ok(vec![Outcome::info("I_v", "Turbulence intensity I_v", "Turbulenzintensität I_v", QuantityKind::Dimensionless, iv).steps(format!("I_v(z) = k_I/(c_o ln(z/z₀)) = {iv:.5}."))])
}

fn e14_05(c: &Case) -> R {
    let (z, t, vb, co) = (c.pos("z")?, terrain(c)?, c.pos("v_b")?, c.pos("c_o")?);
    let (kr, cr) = (part_1_4::k_r(t), part_1_4::c_r(z, t));
    let vm = cr * co * vb;
    let iv = part_1_4::turbulence_intensity(z, t, co);
    let qp = part_1_4::en_peak_pressure_pa(z, t, vb, c.pos("rho")?, co);
    Ok(vec![
        Outcome::info("k_r", "Terrain factor k_r", "Geländefaktor k_r", QuantityKind::Dimensionless, kr).steps(format!("k_r = 0.19(z₀/0.05)^0.07 = {kr:.6}.")),
        Outcome::info("c_r", "Roughness factor c_r(z)", "Rauigkeitsbeiwert c_r(z)", QuantityKind::Dimensionless, cr).steps(format!("c_r = k_r ln(z/z₀) = {cr:.6}.")),
        Outcome::info("v_m", "Mean wind velocity v_m(z)", "Mittlere Windgeschwindigkeit v_m(z)", QuantityKind::Dimensionless, vm).steps(format!("v_m = c_r c_o v_b = {vm:.4} m/s.")),
        Outcome::info("I_v", "Turbulence intensity I_v", "Turbulenzintensität I_v", QuantityKind::Dimensionless, iv).steps(format!("I_v = {iv:.5}.")),
        Outcome::info("q_p", "Peak velocity pressure q_p(z)", "Böengeschwindigkeitsdruck q_p(z)", QuantityKind::Pressure, qp).steps(format!("q_p = (1 + 7I_v)·½ρv_m² = {:.4} kN/m².", qp / 1000.0)),
    ])
}

fn e14_06(c: &Case) -> R {
    let p = if c.opt("p").is_some() { c.within("p", (Bound::Excluded(0.0), Bound::Excluded(1.0)))? } else { 1.0 / c.within("n_years", (Bound::Excluded(1.0), Bound::Unbounded))? };
    let f = part_1_6::c_prob(p, c.annex);
    Ok(vec![Outcome::info("c_prob", "Probability factor c_prob", "Wahrscheinlichkeitsbeiwert c_prob", QuantityKind::Dimensionless, f).steps(format!("p = {p}: c_prob = ((1 − K ln(−ln(1−p)))/(1 − K ln(−ln 0.98)))^n = {f:.6}.")).basis(&["ndp.en1991.e16.returns"])])
}

fn e14_07(c: &Case) -> R {
    let (b, h, d) = (c.pos("b")?, c.pos("h")?, c.pos("d")?);
    let e = part_1_4::reference_e(b, h);
    let (a, bz, cz) = part_1_4::wall_zone_widths(e, d);
    let ze = part_1_4::reference_height_ze(h, h, b);
    Ok(vec![
        Outcome::info("e", "Reference dimension e = min(b, 2h)", "Bezugsmaß e = min(b, 2h)", QuantityKind::Length, e).steps(format!("e = {e:.3} m.")),
        Outcome::info("A", "Zone A width", "Breite Zone A", QuantityKind::Length, a).steps(format!("A = {a:.3} m.")),
        Outcome::info("B", "Zone B width", "Breite Zone B", QuantityKind::Length, bz).steps(format!("B = {bz:.3} m.")),
        Outcome::info("C", "Zone C width", "Breite Zone C", QuantityKind::Length, cz).steps(format!("C = {cz:.3} m.")),
        Outcome::info("z_e", "Reference height of the top strip", "Bezugshöhe des obersten Streifens", QuantityKind::Length, ze).steps(format!("z_e = {ze:.3} m.")),
    ])
}

fn e14_08(c: &Case) -> R {
    let zone = c.s("zone")?;
    let roof_type = c.text.get("roof_type").map(String::as_str);
    let wall = matches!(zone.trim().to_ascii_uppercase().as_str(), "A" | "B" | "C" | "D" | "E");
    let roof = if wall { "" } else { c.s("roof_type")? };
    let no_zone = || Refusal::new("en1991.wind.no-zone", &["zone"], "The chosen roof type has no zone {value} with external pressure coefficients", "Die gewählte Dachform hat keinen Bereich {value} mit Außendruckbeiwerten").with_value(zone);
    let cands = if wall {
        part_1_4::face_cpe_candidates(zone, c.pos("h_over_d")?, None, 0.0, 0.0, c.annex).ok_or_else(no_zone)?
    } else if part_1_4::roof_table_gap(roof).is_some() {
        let gap = part_1_4::roof_zone_gap(roof, zone).ok_or_else(no_zone)?;
        let registered = if part_1_4::is_hipped_roof(roof) { part_1_4::hipped_cpe(c.annex, zone) } else { None };
        vec![registered.ok_or_else(|| Refusal::unconfirmed("en1991.wind.no-roof-table", &["roof_type"], format!("For {} the program lacks external pressure coefficients: {} of EN 1991-1-4", gap.shape_en, gap.table_en), format!("Für den Außendruck {} fehlen dem Programm Werte: {} der EN 1991-1-4", gap.shape_de, gap.table_de)))?]
    } else {
        let (pitch, hp_over_h) = if roof.contains("flat") { (0.0, c.n("hp_over_h")?) } else { (c.n("pitch")?, 0.0) };
        part_1_4::face_cpe_candidates(zone, 0.0, Some(roof), pitch, hp_over_h, c.annex).ok_or_else(no_zone)?
    };
    let area = c.pos("area")?;
    let mut out = Vec::new();
    let basis: &[&'static str] = if wall { &[] } else if roof_type.map_or(false, |k| k.contains("flat")) { &["ndp.en1991.e14.cpe-flat"] } else { &["ndp.en1991.e14.cpe-pitched"] };
    let along_ridge = |i: usize| !wall && i > 0 && i + 1 == cands.len() && part_1_4::crosswind_roof_cpe(zone, 0.0).is_some() && !roof.contains("flat");
    for (i, (c10, c1)) in cands.iter().enumerate() {
        let (wind_en, wind_de) = if along_ridge(i) { (" (wind direction 90°)", " (Windrichtung 90°)") } else { ("", "") };
        out.push(Outcome::info(&format!("c_pe10_{i}"), "c_pe,10", "c_pe,10", QuantityKind::Dimensionless, *c10).steps(format!("Zone {zone}, load case {i}{wind_en}: c_pe,10 = {c10:.4}.")).steps_de(format!("Zone {zone}, Lastfall {i}{wind_de}: c_pe,10 = {}.", german_number(format_args!("{c10:.4}")))).basis(basis));
        out.push(Outcome::info(&format!("c_pe1_{i}"), "c_pe,1", "c_pe,1", QuantityKind::Dimensionless, *c1).steps(format!("Zone {zone}, load case {i}: c_pe,1 = {c1:.4}.")).steps_de(format!("Zone {zone}, Lastfall {i}: c_pe,1 = {}.", german_number(format_args!("{c1:.4}")))));
        let a = part_1_4::area_cpe(*c1, *c10, area);
        out.push(Outcome::info(&format!("c_pe_area_{i}"), "c_pe(A)", "c_pe(A)", QuantityKind::Dimensionless, a).steps(format!("A = {area:.2} m²: c_pe = c_pe,1 − (c_pe,1 − c_pe,10)·log₁₀A = {a:.4}.")));
    }
    if let Some([e, b, d]) = c.together(["e", "b", "d"])? {
        let (f, g, h, i) = part_1_4::flat_roof_zone_areas(e, b, d);
        for (k, v) in [("area_f", f), ("area_g", g), ("area_h", h), ("area_i", i)] { out.push(Outcome::info(k, "Flat roof zone area", "Flachdach Zonenfläche", QuantityKind::Area, v).steps(format!("{k} = {v:.3} m² (F per corner).")).steps_de(format!("{k} = {} m² (F je Ecke).", german_number(format_args!("{v:.3}"))))); }
    }
    Ok(out)
}

fn e14_09(c: &Case) -> R {
    let (qp, cpe, cs, cd) = (c.pos("q_p")?, c.n("c_pe")?, c.pos("c_s")?, c.pos("c_d")?);
    let mut out = Vec::new();
    for (i, cpi) in part_1_4::c_pi_cases().iter().enumerate() {
        let w = part_1_4::wind_pressure_pa(qp, cpe, *cpi, cs, cd);
        out.push(Outcome::info(&format!("w_{i}"), &format!("Net pressure for c_pi = {cpi:+.1}"), &format!("Nettodruck für c_pi = {}", german_number(format_args!("{cpi:+.1}"))), QuantityKind::Pressure, w).steps(format!("w = q_p (c_pe − c_pi) c_s c_d = {:.4} kN/m².", w / 1000.0)));
    }
    if let Some((ratio, cpi)) = c.opt("dominant_ratio").and_then(|ratio| part_1_4::dominant_opening_cpi(cpe, ratio).map(|cpi| (ratio, cpi))) {
        out.push(Outcome::info("c_pi_dominant", "Internal pressure of a dominant opening", "Innendruck bei dominanter Öffnung", QuantityKind::Dimensionless, cpi).steps(format!("Opening ratio {ratio}: c_pi = {cpi:.4}.")).steps_de(format!("Öffnungsverhältnis {}: c_pi = {}.", german_number(ratio), german_number(format_args!("{cpi:.4}")))));
    }
    out.push(Outcome::info("w_governing", "Governing net pressure magnitude", "Maßgebender Nettodruck", QuantityKind::Pressure, part_1_4::governing_wind_pressure_pa(qp, cpe, c.n("c_pi")?, cs, cd)).steps("Maximum of |w| over c_pi = +0.2, −0.3 and the given c_pi.").steps_de("Maximum von |w| über c_pi = +0,2; −0,3 und das gegebene c_pi."));
    Ok(out)
}

fn e14_10(c: &Case) -> R {
    let (qp, a_ref) = (c.pos("q_p")?, c.pos("a_ref")?);
    let cf = c.n("c_f")?;
    let f = c.pos("c_s")? * c.pos("c_d")? * cf * qp * a_ref;
    let ze = c.n("z_g")? + c.pos("h")? / 2.0;
    Ok(vec![
        Outcome::info("F_w", "Signboard force F_w", "Anzeigetafel Windkraft F_w", QuantityKind::Force, f).steps(format!("F_w = c_s c_d c_f q_p A_ref = {:.3} kN (c_f = {cf}).", f / 1000.0)),
        Outcome::info("z_e", "Reference height z_e = z_g + h/2", "Bezugshöhe z_e = z_g + h/2", QuantityKind::Length, ze).steps(format!("z_e = {ze:.3} m.")),
    ])
}

fn e14_11(c: &Case) -> R {
    let (qp, a_ref) = (c.pos("q_p")?, c.pos("a_ref")?);
    let cf = match c.opt("c_f") {
        Some(v) => v,
        None => {
            let (cf0, b) = (c.pos("c_f0")?, c.pos("b")?);
            let psi_r = (1.0 - 1.9 * c.n("r")? / b).max(0.5);
            cf0 * psi_r * c.pos("psi_lambda")?
        }
    };
    let f = c.pos("c_s")? * c.pos("c_d")? * cf * qp * a_ref;
    let mut out = vec![Outcome::info("F_w", "Wind force F_w", "Windkraft F_w", QuantityKind::Force, f).steps(format!("F_w = c_s c_d c_f q_p A_ref = {:.3} kN with c_f = {cf:.4}.", f / 1000.0)).steps_de(format!("F_w = c_s c_d c_f q_p A_ref = {} kN mit c_f = {}.", german_number(format_args!("{:.3}", f / 1000.0)), german_number(format_args!("{cf:.4}"))))];
    let slender = if c.opt("c_f").is_some() { c.together(["length", "b"])? } else { c.opt("length").map(|l| Ok::<_, Refusal>([l, c.pos("b")?])).transpose()? };
    if let Some([l, b]) = slender {
        let lambda = if l >= 50.0 { (1.4 * l / b).min(70.0) } else if l <= 15.0 { (2.0 * l / b).min(70.0) } else { numeric::table(&[(15.0, (2.0 * 15.0 / b).min(70.0)), (50.0, (1.4 * 50.0 / b).min(70.0))], l) };
        out.push(Outcome::info("lambda", "Effective slenderness λ", "Wirksame Schlankheit λ", QuantityKind::Dimensionless, lambda).steps(format!("λ = {lambda:.3} for l = {l} m, b = {b} m.")).steps_de(format!("λ = {} für l = {} m, b = {} m.", german_number(format_args!("{lambda:.3}")), german_number(l), german_number(b))));
    }
    Ok(out)
}

fn e14_12(c: &Case) -> R {
    let (h, b, t, vb) = (c.pos("h")?, c.pos("b")?, terrain(c)?, c.pos("v_b")?);
    let delta = c.pos("delta")?;
    let n1 = c.pos("n_1")?;
    let r = part_1_4::structural_factor(h, b, t, vb, delta, n1);
    let rows = [("z_s", "Reference height z_s", "Bezugshöhe z_s", QuantityKind::Length), ("L", "Turbulent length scale L(z_s)", "Turbulenzlänge L(z_s)", QuantityKind::Length), ("B2", "Background factor B²", "Hintergrundfaktor B²", QuantityKind::Dimensionless), ("n_1", "Natural frequency n₁", "Eigenfrequenz n₁", QuantityKind::Dimensionless), ("S_L", "Spectral density S_L", "Spektraldichte S_L", QuantityKind::Dimensionless), ("R2", "Resonance factor R²", "Resonanzfaktor R²", QuantityKind::Dimensionless), ("nu", "Up-crossing frequency ν", "Nulldurchgangsfrequenz ν", QuantityKind::Dimensionless), ("k_p", "Peak factor k_p", "Spitzenfaktor k_p", QuantityKind::Dimensionless), ("cscd", "Structural factor c_s c_d", "Strukturbeiwert c_s c_d", QuantityKind::Dimensionless)];
    Ok(rows.iter().zip(r.iter()).map(|((k, en, de, kind), v)| Outcome::info(k, en, de, *kind, *v).steps(format!("{k} = {v:.6}.")).basis(&["ndp.en1991.e14.annex-b"])).collect())
}

fn e14_13(c: &Case) -> R {
    let (vb, ce, cf, a) = (c.pos("v_b")?, c.pos("c_e")?, c.pos("c_fx")?, c.pos("a_ref")?);
    let f = 0.5 * c.pos("rho")? * vb * vb * ce * cf * a;
    Ok(vec![Outcome::info("F_w", "Bridge wind force F_W", "Brücken-Windkraft F_W", QuantityKind::Force, f).steps(format!("F_W = ½ρv_b² C A_ref = {:.3} kN with C = {:.3}.", f / 1000.0, ce * cf)).steps_de(format!("F_W = ½ρv_b² C A_ref = {} kN mit C = {}.", german_number(format_args!("{:.3}", f / 1000.0)), german_number(format_args!("{:.3}", ce * cf)))).basis(&["ndp.en1991.e14.bridge"])])
}

fn e14_14(c: &Case) -> R {
    let (b, n) = (c.pos("b")?, c.pos("n")?);
    let st = c.pos("st")?;
    let vcrit = part_1_4::vortex_critical_velocity(b, n, st);
    let mut out = vec![Outcome::info("v_crit", "Critical velocity v_crit", "Kritische Geschwindigkeit v_crit", QuantityKind::Dimensionless, vcrit).steps(format!("v_crit = b n/St = {vcrit:.4} m/s.")).basis(&["ndp.en1991.e14.annex-e"])];
    if let Some([ds, me, _]) = c.together(["delta_s", "m_e", "rho"])? {
        let sc = 2.0 * ds * me / (c.pos("rho")? * b * b);
        out.push(Outcome::info("Sc", "Scruton number Sc", "Scruton-Zahl Sc", QuantityKind::Dimensionless, sc).steps(format!("Sc = 2δ_s m_e/(ρ b²) = {sc:.3}.")).basis(&["ndp.en1991.e14.annex-e"]));
    }
    if let Some(vm) = c.opt("v_m") { out.push(Outcome::warn("relevance", "Vortex shedding relevant when v_crit ≤ 1.25 v_m", "Wirbelerregung relevant bei v_crit ≤ 1,25 v_m", QuantityKind::Dimensionless, 1.25 * vm / vcrit, 1.0).steps(format!("1.25·v_m = {:.3} m/s against v_crit = {vcrit:.3} m/s.", 1.25 * vm)).steps_de(format!("1,25·v_m = {} m/s gegenüber v_crit = {} m/s.", german_number(format_args!("{:.3}", 1.25 * vm)), german_number(format_args!("{vcrit:.3}")))).basis(&["ndp.en1991.e14.annex-e"])); }
    Ok(out)
}

fn e14_15(c: &Case) -> R {
    let h = c.pos("h")?;
    let n1 = 46.0 / h;
    let zeta = match c.s("mode")? { mode @ ("framed" | "core" | "cantilever" | "lattice") => semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1991.1-4.mode-exponent.{mode}")), other => return Err(Refusal::not_offered("mode", other)) };
    let delta_s = match c.s("structure")? { structure @ ("concrete" | "steel" | "mixed") => semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1991.1-4.delta-s.{structure}")), other => return Err(Refusal::not_offered("structure", other)) };
    let phi = (c.n("z")? / h).powf(zeta);
    Ok(vec![
        Outcome::info("n_1", "Natural frequency n₁ = 46/h", "Eigenfrequenz n₁ = 46/h", QuantityKind::Dimensionless, n1).steps(format!("n₁ = {n1:.4} Hz.")).basis(&["ndp.en1991.e14.annex-b"]),
        Outcome::info("phi", "Mode shape Φ₁(z)", "Eigenform Φ₁(z)", QuantityKind::Dimensionless, phi).steps(format!("Φ₁ = (z/h)^{zeta} = {phi:.4}.")),
        Outcome::info("delta_s", "Structural damping δ_s", "Strukturdämpfung δ_s", QuantityKind::Dimensionless, delta_s).steps(format!("δ_s = {delta_s}.")).basis(&["ndp.en1991.e14.annex-b"]),
    ])
}

fn e14_16(c: &Case) -> R {
    let qp = c.pos("q_p")?;
    let mut out = Vec::new();
    if let Some([b, _]) = c.together(["b", "rho"])? {
        let v = (2.0 * qp / c.pos("rho")?).sqrt();
        let re = b * v / 15e-6;
        out.push(Outcome::info("Re", "Reynolds number Re", "Reynolds-Zahl Re", QuantityKind::Dimensionless, re).steps(format!("v = √(2q_p/ρ) = {v:.3} m/s, Re = b v/ν = {re:.4e}.")));
    }
    if let Some([cfr, a]) = c.together(["c_fr", "a_fr"])? {
        let f = part_1_4::friction_force_n(cfr, qp, a);
        out.push(Outcome::info("F_fr", "Frictional drag F_fr", "Reibungskraft F_fr", QuantityKind::Force, f).steps(format!("F_fr = c_fr q_p A_fr = {:.3} kN.", f / 1000.0)));
    }
    if out.is_empty() { return Err(Refusal::new("input.missing-any", &["b", "rho", "c_fr", "a_fr"], "Enter the width and the air density for the Reynolds number, or the friction coefficient and the friction surface for the friction force", "Breite und Luftdichte für die Reynolds-Zahl angeben oder Reibungsbeiwert und Reibungsfläche für die Reibungskraft")); }
    Ok(out)
}

pub(super) const ENTRIES: &[Entry] = &[
    Entry { id: "E14.01", standard: "EN 1991-1-4", clause: "4.2", en: "Basic wind velocity and pressure", de: "Basiswindgeschwindigkeit und -druck", inputs: &["zone", "v_b0", "c_dir", "c_season", "rho"], eval: e14_01 },
    Entry { id: "E14.02", standard: "EN 1991-1-4", clause: "4.3.2 / NA.B", en: "NA-DE wind profiles", de: "NA-DE Windprofile", inputs: &["zone", "z", "coast"], eval: e14_02 },
    Entry { id: "E14.03", standard: "EN 1991-1-4", clause: "4.3.3 / A.3", en: "Orography", de: "Orographie", inputs: &["phi", "s"], eval: e14_03 },
    Entry { id: "E14.04", standard: "EN 1991-1-4", clause: "4.4", en: "Turbulence intensity", de: "Turbulenzintensität", inputs: &["z", "terrain", "c_o"], eval: e14_04 },
    Entry { id: "E14.05", standard: "EN 1991-1-4", clause: "4.5", en: "Peak velocity pressure", de: "Böengeschwindigkeitsdruck", inputs: &["z", "terrain", "v_b", "rho", "c_o"], eval: e14_05 },
    Entry { id: "E14.06", standard: "EN 1991-1-4", clause: "4.2(2)", en: "Probability factor", de: "Wahrscheinlichkeitsbeiwert", inputs: &["p", "n_years"], eval: e14_06 },
    Entry { id: "E14.07", standard: "EN 1991-1-4", clause: "7.2.2", en: "Vertical wall zones", de: "Zonen der Außenwände", inputs: &["b", "h", "d"], eval: e14_07 },
    Entry { id: "E14.08", standard: "EN 1991-1-4", clause: "7.2", en: "External pressure coefficients", de: "Außendruckbeiwerte", inputs: &["zone", "roof_type", "pitch", "h_over_d", "hp_over_h", "area", "e", "b", "d"], eval: e14_08 },
    Entry { id: "E14.09", standard: "EN 1991-1-4", clause: "7.2.9", en: "Internal pressure and net pressure", de: "Innendruck und Nettodruck", inputs: &["q_p", "c_pe", "c_s", "c_d", "dominant_ratio", "c_pi"], eval: e14_09 },
    Entry { id: "E14.10", standard: "EN 1991-1-4", clause: "7.4", en: "Free-standing signboards", de: "Freistehende Anzeigetafeln", inputs: &["q_p", "a_ref", "c_f", "h", "z_g", "c_s", "c_d"], eval: e14_10 },
    Entry { id: "E14.11", standard: "EN 1991-1-4", clause: "7.6–7.8", en: "Force coefficients and wind force", de: "Kraftbeiwerte und Windkraft", inputs: &["q_p", "a_ref", "c_f", "c_f0", "b", "r", "psi_lambda", "length", "c_s", "c_d"], eval: e14_11 },
    Entry { id: "E14.12", standard: "EN 1991-1-4", clause: "B", en: "Structural factor c_s c_d", de: "Strukturbeiwert c_s c_d", inputs: &["h", "b", "terrain", "v_b", "delta", "n_1"], eval: e14_12 },
    Entry { id: "E14.13", standard: "EN 1991-1-4", clause: "8", en: "Wind on bridges", de: "Windwirkungen auf Brücken", inputs: &["v_b", "c_e", "c_fx", "a_ref", "rho"], eval: e14_13 },
    Entry { id: "E14.14", standard: "EN 1991-1-4", clause: "E", en: "Vortex shedding", de: "Wirbelerregung", inputs: &["b", "n", "st", "delta_s", "m_e", "v_m", "rho"], eval: e14_14 },
    Entry { id: "E14.15", standard: "EN 1991-1-4", clause: "F", en: "Dynamic characteristics", de: "Dynamische Kenngrößen", inputs: &["h", "mode", "structure", "z"], eval: e14_15 },
    Entry { id: "E14.16", standard: "EN 1991-1-4", clause: "7.5", en: "Friction and Reynolds number", de: "Reibung und Reynolds-Zahl", inputs: &["q_p", "b", "c_fr", "a_fr", "rho"], eval: e14_16 },
];
