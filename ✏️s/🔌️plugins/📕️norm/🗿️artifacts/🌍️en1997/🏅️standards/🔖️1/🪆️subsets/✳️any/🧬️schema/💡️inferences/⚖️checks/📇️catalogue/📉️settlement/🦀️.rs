//! 📉️ Settlement and consolidation, catalogue entries SLS-01 … SLS-04 (EN 1997-1 §6.6 and Annex F, DIN 4019).

use super::*;
pub use semio_s_artifact_norm_en1997_settlement_formulas::*;

fn sls_01(c: &Case) -> R {
    let sigma0 = c.positive("sigma0")?;
    let shape = c.choice("shape", &["rect", "circle", "strip", "two_to_one"])?;
    let heights = c.series("h")?;
    let moduli = c.series("e")?;
    gate(!heights.is_empty() && heights.len() == moduli.len(), || Refusal::new("series.lengths", &["h1", "e1"], "Enter at least one layer, each with both values: {label}", "Mindestens eine Schicht angeben, jede mit beiden Werten: {label}"))?;
    let mut z_top = c.n("z_start")?;
    let mut total = 0.0;
    let mut out = Vec::new();
    for (i, (h, e)) in heights.iter().zip(&moduli).enumerate() {
        let z = z_top + 0.5 * h;
        let sigma = match shape {
            "circle" => sigma_z_circle(sigma0, c.positive("a")?, z),
            "strip" => sigma_z_strip_centre(sigma0, c.positive("b")?, z),
            "two_to_one" => sigma0 * c.positive("b")? * c.positive("l")? / ((c.n("b")? + z) * (c.n("l")? + z)),
            _ => sigma_z_rect_centre(sigma0, c.positive("b")?, c.positive("l")?, z),
        };
        let s_i = sigma * h / e;
        total += s_i;
        out.push(Outcome::pascal(&format!("sigma_z{}", i + 1), "Vertical stress at mid-layer", "Vertikalspannung Schichtmitte", sigma));
        z_top += h;
    }
    total *= c.n("rigid_factor")?;
    let mut res = vec![Outcome::metre("s", "Settlement Σσz·h/E", "Setzung Σσz·h/E", total)];
    if let Some(limit) = c.opt("s_lim") {
        res.insert(0, Outcome::length("serviceability", "Settlement s vs limit", "Setzung s gegen Grenzwert", total, limit));
    }
    res.extend(out);
    Ok(res)
}

fn sls_01b(c: &Case) -> R {
    let (p, e) = (c.positive("p")?, c.positive("e_m")?);
    let s = match c.choice("shape", &["circle_flexible", "circle_rigid", "factor"])? {
        "factor" => p * c.positive("b")? * c.positive("f")? / e,
        circle => {
            let (a, nu) = (c.positive("a")?, c.n("nu")?);
            if circle == "circle_rigid" { std::f64::consts::PI * p * a * (1.0 - nu * nu) / (2.0 * e) } else { 2.0 * p * a * (1.0 - nu * nu) / e }
        }
    };
    Ok(vec![Outcome::metre("s", "Elastic settlement", "Elastische Setzung", s)])
}

fn sls_02(c: &Case) -> R {
    let (h, cc, e0, s0, ds) = (c.positive("h")?, c.positive("cc")?, c.positive("e0")?, c.positive("sigma0")?, c.n("dsigma")?);
    let sigma_p = c.n("sigma_p")?;
    let cs = if sigma_p > s0 || s0 + ds <= sigma_p { c.n("cs")? } else { 0.0 };
    let s = if s0 + ds <= sigma_p {
        cs * h / (1.0 + e0) * ((s0 + ds) / s0).log10()
    } else if sigma_p > s0 {
        cs * h / (1.0 + e0) * (sigma_p / s0).log10() + cc * h / (1.0 + e0) * ((s0 + ds) / sigma_p).log10()
    } else {
        cc * h / (1.0 + e0) * ((s0 + ds) / s0).log10()
    };
    let mut out = vec![Outcome::metre("s_c", "Primary consolidation settlement", "Konsolidationssetzung", s)];
    let time = c.opt("t");
    if time.is_some() || c.group(["cv", "h_dr"])?.is_some() {
        let (cv, hdr) = (c.n("cv")?, c.n("h_dr")?);
        let t90 = t90_factor() * hdr * hdr / cv;
        out.push(Outcome::info(QuantityKind::Time, "t90", "Time to 90 % consolidation", "Zeit bis 90 % Konsolidation", t90));
        if let Some(t) = time {
            let tv = cv * t / (hdr * hdr);
            let u = if tv < std::f64::consts::FRAC_PI_4 * 0.36 { (4.0 * tv / std::f64::consts::PI).sqrt() } else { 1.0 - 10f64.powf(-(tv + 0.0851) / 0.9332) };
            out.push(Outcome::number("u_avg", "Average degree of consolidation", "Mittlerer Konsolidationsgrad", u));
            out.push(Outcome::metre("s_t", "Settlement at time t", "Setzung zur Zeit t", s * u));
        }
    }
    Ok(out)
}

fn sls_03(c: &Case) -> R {
    let (h, ca, e0, t1, t2) = (c.positive("h")?, c.positive("c_alpha")?, c.positive("e0")?, c.positive("t1")?, c.positive("t2")?);
    gate(t2 > t1, || Refusal::new("input.order", &["t1", "t2"], "The second time must be later than the first; check {label}", "Der zweite Zeitpunkt muss nach dem ersten liegen; zu prüfen: {label}"))?;
    Ok(vec![Outcome::metre("s_sec", "Secondary settlement", "Sekundärsetzung", ca * h / (1.0 + e0) * (t2 / t1).log10())])
}

fn sls_04(c: &Case) -> R {
    let (sa, sb, l) = (c.n("s_a")?, c.n("s_b")?, c.positive("l")?);
    let tilt = (sa - sb).abs() / l;
    let limit = c.opt("limit_den").map_or_else(|| semio_s_plugin_norm_compliance::ndp_number("ndp.en1997.sls.angular-distortion-limit", c.annex), |den| 1.0 / den);
    Ok(vec![Outcome::ratio("tilt", "Angular distortion vs limit", "Winkelverdrehung gegen Grenzwert", tilt, limit), Outcome::number("tan_omega", "Tilt tan ω", "Schiefstellung tan ω", tilt)])
}

fn sls_05(c: &Case) -> R {
    let (s_final, h_dr) = (c.positive("s_final")?, c.positive("h_dr")?);
    let laboratory = c.group(["t90_lab", "h_dr_lab"])?;
    let cv = if laboratory.is_some() && c.opt("cv").is_none() {
        let (t90, h) = (c.positive("t90_lab")?, c.positive("h_dr_lab")?);
        time_factor_exact(0.9) * h * h / t90
    } else {
        gate(c.opt("cv").is_some(), || Refusal::missing_any(&["cv", "t90_lab", "h_dr_lab"]))?;
        c.positive("cv")?
    };
    let time_of = |u: f64| time_factor_exact(u) * h_dr * h_dr / cv;
    let mut out = vec![
        Outcome::number("cv", "Coefficient of consolidation c_v (m²/s)", "Konsolidierungsbeiwert c_v (m²/s)", cv),
        Outcome::info(QuantityKind::Time, "t50", "Time to 50 % consolidation", "Zeit bis 50 % Konsolidation", time_of(0.5)),
        Outcome::info(QuantityKind::Time, "t90", "Time to 90 % consolidation", "Zeit bis 90 % Konsolidation", time_of(0.9)),
    ];
    if c.opt("s_res_lim").is_some() {
        c.n("t")?;
    }
    if let Some(t) = c.opt("t") {
        let u = degree_exact(cv * t / (h_dr * h_dr));
        out.push(Outcome::number("u_avg", "Average degree of consolidation U(t)", "Mittlerer Konsolidationsgrad U(t)", u));
        out.push(Outcome::metre("s_t", "Settlement at time t", "Setzung zur Zeit t", s_final * u));
        out.push(Outcome::metre("s_remaining", "Remaining settlement after t", "Restsetzung nach t", s_final * (1.0 - u)));
        if let Some(limit) = c.opt("s_res_lim") {
            out.insert(0, Outcome::length("residual", "Remaining settlement vs admissible residual", "Restsetzung gegen zulässige Restsetzung", s_final * (1.0 - u), limit));
        }
    }
    Ok(out)
}

pub const ENTRIES: &[Entry] = &[
    Entry { id: "SLS-01", part: "EN 1997-1", clause: "6.6.2", en: "Settlement, stress-strain method", de: "Setzung, Spannungs-Dehnungs-Verfahren", inputs: &["sigma0", "shape", "a", "b", "l", "h1", "e1", "z_start", "rigid_factor", "s_lim"], eval: sls_01 },
    Entry { id: "SLS-01B", part: "EN 1997-1", clause: "F.2", en: "Elastic settlement (Annex F.2)", de: "Elastische Setzung (Anhang F.2)", inputs: &["p", "e_m", "nu", "shape", "a", "b", "f"], eval: sls_01b },
    Entry { id: "SLS-02", part: "EN 1997-1", clause: "6.6.2", en: "Primary consolidation and time-settlement", de: "Primärkonsolidation und Zeit-Setzung", inputs: &["h", "cc", "cs", "e0", "sigma0", "dsigma", "sigma_p", "cv", "h_dr", "t"], eval: sls_02 },
    Entry { id: "SLS-03", part: "EN 1997-1", clause: "6.6.3", en: "Secondary settlement (creep)", de: "Sekundärsetzung (Kriechen)", inputs: &["h", "c_alpha", "e0", "t1", "t2"], eval: sls_03 },
    Entry { id: "SLS-04", part: "EN 1997-1", clause: "H", en: "Differential settlement and tilt", de: "Setzungsdifferenz und Schiefstellung", inputs: &["s_a", "s_b", "l", "limit_den"], eval: sls_04 },
    Entry { id: "SLS-05", part: "EN 1997-1", clause: "6.6.2", en: "Consolidation time curve, exact series and oedometer c_v", de: "Konsolidationszeitverlauf, exakte Reihe und Ödometer-c_v", inputs: &["s_final", "h_dr", "cv", "t90_lab", "h_dr_lab", "t", "s_res_lim"], eval: sls_05 },
];
