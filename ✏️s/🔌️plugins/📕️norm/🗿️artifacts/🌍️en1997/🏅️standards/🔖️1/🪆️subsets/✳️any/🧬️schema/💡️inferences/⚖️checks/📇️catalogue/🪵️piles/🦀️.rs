//! 🪵️ Piles, catalogue entries PILE-01 … PILE-11 (EN 1997-1 §7, Tables A.9-A.11, DIN 1054 §7, EA-Pfähle).

use super::*;

pub use semio_s_artifact_norm_en1997_pile_factors::*;

fn pile_01(c: &Case) -> R {
    let r = c.series("rm")?;
    gate(!r.is_empty(), || Refusal::new("input.missing", &["rm1"], "Enter at least one measured resistance: {label}", "Mindestens einen gemessenen Widerstand angeben: {label}"))?;
    let p = c.factors()?;
    let (x1, x2) = xi_static_tests(r.len() as u32, c.annex, c.n("stiff")? > 0.5);
    let (mean, min, rk) = characteristic_from_series(&r, x1, x2);
    let rd = rk / p.gamma_t;
    let mut out = vec![
        Outcome::newton("mean", "Mean measured resistance", "Mittelwert Probebelastung", mean),
        Outcome::newton("min", "Minimum measured resistance", "Minimalwert Probebelastung", min),
        Outcome::number("xi1", "ξ1", "ξ1", x1),
        Outcome::number("xi2", "ξ2", "ξ2", x2),
        Outcome::newton("r_c_k", "R_c,k", "R_c,k", rk),
        Outcome::newton("r_c_d", "R_c,d = R_c,k/γt", "R_c,d = R_c,k/γt", rd),
    ];
    if let Some(f) = c.opt("f_cd") {
        out.insert(0, Outcome::force("compression", "Compression F_c,d vs R_c,d", "Drucknachweis F_c,d gegen R_c,d", f, rd));
    }
    Ok(out)
}

fn pile_02(c: &Case) -> R {
    let rb = c.series("rb")?;
    let rs = c.series("rs")?;
    gate(!rb.is_empty() && rb.len() == rs.len(), || Refusal::new("series.lengths", &["rb1", "rs1"], "Enter at least one profile, each with both values: {label}", "Mindestens ein Profil angeben, jedes mit beiden Werten: {label}"))?;
    let p = c.factors()?;
    let n = rb.len() as u32;
    let (x3, x4) = if c.n("empirical")? > 0.5 { (1.0, 1.0) } else { xi_ground_tests(n) };
    let (_, _, rbk) = characteristic_from_series(&rb, x3, x4);
    let (_, _, rsk) = characteristic_from_series(&rs, x3, x4);
    let rd = rbk / p.gamma_b + rsk / p.gamma_s;
    let mut out = vec![
        Outcome::number("xi3", "ξ3", "ξ3", x3),
        Outcome::number("xi4", "ξ4", "ξ4", x4),
        Outcome::newton("r_b_k", "R_b,k", "R_b,k", rbk),
        Outcome::newton("r_s_k", "R_s,k", "R_s,k", rsk),
        Outcome::newton("r_c_d", "R_c,d = R_b,k/γb + R_s,k/γs", "R_c,d = R_b,k/γb + R_s,k/γs", rd),
    ];
    if let Some(f) = c.opt("f_cd") {
        out.insert(0, Outcome::force("compression", "Compression F_c,d vs R_c,d", "Drucknachweis F_c,d gegen R_c,d", f, rd));
    }
    Ok(out)
}

fn pile_03(c: &Case) -> R {
    let p = c.factors()?;
    let rt_k = match c.opt("rt_k") {
        Some(v) => v,
        None => {
            let r = c.series("rt")?;
            gate(!r.is_empty(), || Refusal::missing_any(&["rt_k", "rt1"]))?;
            let (x1, x2) = xi_static_tests(r.len() as u32, c.annex, false);
            characteristic_from_series(&r, x1, x2).2
        }
    };
    let rd = rt_k / p.gamma_st;
    let g_stb = c.n("g_pile")?;
    let f_td = c.positive("f_td")?;
    Ok(vec![Outcome::force("tension", "Tension F_t,d vs R_t,d + G_stb,d", "Zug F_t,d gegen R_t,d + G_stb,d", f_td, rd + g_stb), Outcome::newton("r_t_d", "R_t,d", "R_t,d", rd)])
}

/// 🪵️ Characteristic length parameter λ = (k_h·D / 4EI)^¼ [1/m] of the Winkler pile (Hetényi).
pub fn lateral_lambda(k_h: f64, d: f64, ei: f64) -> f64 {
    (k_h * d / (4.0 * ei)).powf(0.25)
}

/// 🪵️ Lateral deflection line y(x) [m] of a long free-head pile on a Winkler foundation under the head load `h` [N]: y = 2Hλ/(k_h·D)·e^(−λx)·cos(λx), `x` the depth below the head.
pub fn lateral_deflection(h: f64, lambda: f64, k_h: f64, d: f64, x: f64) -> f64 {
    2.0 * h * lambda / (k_h * d) * (-lambda * x).exp() * (lambda * x).cos()
}

/// 🪵️ Head deflection y(0) [m] of a free-head pile of finite length `length` with a free tip on a Winkler foundation under the head load `h`: the four-constant solution `y = Σ c_i φ_i` of `EI y'''' + k_h·D y = 0` with `y'' = 0`, `EI y''' = H` at the head and `y'' = y''' = 0` at the tip, solved by Gaussian elimination; beyond `λ·L = 24` the tip no longer matters and the long-pile closed form is exact to double precision.
pub fn lateral_head_deflection(h: f64, lambda: f64, k_h: f64, d: f64, length: f64) -> f64 {
    let long = lateral_deflection(h, lambda, k_h, d, 0.0);
    let x = lambda * length;
    if !(x > 0.0 && x < 24.0) {
        return long;
    }
    let ei = k_h * d / (4.0 * lambda.powi(4));
    let (p, q) = (x.exp(), (-x).exp());
    let (c, s) = (x.cos(), x.sin());
    let (f1, f2, f3, f4) = (p * c, p * s, q * c, q * s);
    let mut m = [[0.0, 1.0, 0.0, -1.0, 0.0], [-2.0, 2.0, 2.0, 2.0, h / (ei * lambda.powi(3))], [-f2, f1, f4, -f3, 0.0], [-f1 - f2, f1 - f2, f3 - f4, f3 + f4, 0.0]];
    for col in 0..4 {
        let pivot = (col..4).max_by(|a, b| m[*a][col].abs().total_cmp(&m[*b][col].abs())).unwrap_or(col);
        m.swap(col, pivot);
        for row in col + 1..4 {
            let factor = m[row][col] / m[col][col];
            for k in col..5 {
                m[row][k] -= factor * m[col][k];
            }
        }
    }
    let mut c_i = [0.0; 4];
    for row in (0..4).rev() {
        c_i[row] = (m[row][4] - (row + 1..4).map(|k| m[row][k] * c_i[k]).sum::<f64>()) / m[row][row];
    }
    c_i[0] + c_i[2]
}

/// 🪵️ Bending moment line M(x) [N·m] of the same pile: M = −(H/λ)·e^(−λx)·sin(λx), extremum 0.3224·H/λ at λx = π/4.
pub fn lateral_moment(h: f64, lambda: f64, x: f64) -> f64 {
    -(h / lambda) * (-lambda * x).exp() * (lambda * x).sin()
}

/// 🪵️ Elastic critical load [N] of a pinned pile of length `l` on a Winkler foundation of line stiffness k_h·D: the minimum over the mode numbers m of m²π²EI/L² + k_h·D·L²/(m²π²); without soil stiffness the Euler load.
pub fn winkler_buckling_load(ei: f64, l: f64, k_h: f64, d: f64) -> f64 {
    let pi2 = std::f64::consts::PI.powi(2);
    (1..=400).map(|m| f64::from(m).powi(2) * pi2 * ei / (l * l) + k_h * d * l * l / (f64::from(m).powi(2) * pi2)).fold(f64::INFINITY, f64::min)
}

fn pile_04(c: &Case) -> R {
    let (d, h) = (c.positive("d")?, c.positive("h_d")?);
    let gr = c.factors()?.gamma_r_e;
    let mut out = Vec::new();
    if c.opt("y_lim").is_some() {
        c.n("k_s")?;
    }
    if let Some([k, ei]) = c.group(["k_s", "ei"])? {
        let lambda = (k * d / (4.0 * ei)).powf(0.25);
        let y0 = 2.0 * h * lambda / (k * d);
        let m_max = 0.322 * h / lambda;
        out.push(Outcome::metre("y0", "Head deflection y0 (long pile)", "Kopfverschiebung y0 (lang)", y0));
        out.push(Outcome::newton_metre("m_max", "Maximum moment 0.322·H/λ", "Maximales Moment 0,322·H/λ", m_max));
        out.push(Outcome::number("lambda", "Characteristic length parameter λ", "Charakteristischer Längenparameter λ", lambda));
        if let Some(lim) = c.opt("y_lim") {
            out.insert(0, Outcome::length("deflection", "Deflection y0 vs limit", "Verschiebung y0 gegen Grenzwert", y0, lim));
        }
    }
    if let Some([gamma, l, phi, e]) = c.group(["gamma", "l", "phi_deg", "e"])? {
        let kp = earth_pressure::kp_rankine(phi);
        let hu = 0.5 * gamma * d * l.powi(3) * kp / (e + l);
        out.insert(0, Outcome::force("transverse", "Transverse H_d vs H_u/γR,e (Broms)", "Querkraft H_d gegen H_u/γR,e (Broms)", h, hu / gr));
        out.push(Outcome::newton("h_u", "Ultimate transverse force H_u", "Grenzquerkraft H_u", hu));
    }
    gate(!out.is_empty(), || Refusal::new("input.missing-any", &["k_s", "ei", "gamma", "l", "phi_deg"], "Enter the bedding with the bending stiffness, or the soil weight with length and friction angle: {label}", "Bettung mit Biegesteifigkeit oder Bodenwichte mit Länge und Reibungswinkel angeben: {label}"))?;
    if let Some(row) = c.opt("row") {
        let mult = if row <= 1.0 { 0.8 } else if row <= 2.0 { 0.4 } else { 0.3 };
        out.push(Outcome::number("p_multiplier", "Group p-multiplier", "Gruppen-p-Multiplikator", mult));
    }
    Ok(out)
}

fn pile_05(c: &Case) -> R {
    let (d, beta) = (c.positive("d")?, c.n("beta")?);
    let h = c.series("h")?;
    let sv = c.series("sv")?;
    gate(!h.is_empty() && h.len() == sv.len(), || Refusal::new("series.lengths", &["h1", "sv1"], "Enter at least one layer, each with both values: {label}", "Mindestens eine Schicht angeben, jede mit beiden Werten: {label}"))?;
    let neg: f64 = h.iter().zip(&sv).map(|(hi, si)| std::f64::consts::PI * d * beta * si * hi).sum();
    let p = c.factors()?;
    let f_neg_d = p.gamma_g * neg;
    let mut out = vec![Outcome::newton("f_neg_k", "Drag load F_neg,k", "Negative Mantelreibung F_neg,k", neg), Outcome::newton("f_neg_d", "Drag load F_neg,d", "Negative Mantelreibung F_neg,d", f_neg_d)];
    if let Some([fc, rcd]) = c.group(["f_cd", "r_c_d"])? {
        out.insert(0, Outcome::force("downdrag", "F_c,d + F_neg,d vs R_c,d", "F_c,d + F_neg,d gegen R_c,d", fc + f_neg_d, rcd));
    }
    Ok(out)
}

fn pile_06(c: &Case) -> R {
    let (m, n, s, d) = (c.positive("m")?, c.positive("n")?, c.positive("s")?, c.positive("d")?);
    let theta = (d / s).atan().to_degrees();
    let eta = 1.0 - theta * ((m - 1.0) * n + (n - 1.0) * m) / (90.0 * m * n);
    let count = m * n;
    let (sx, sy) = (c.n("sx")?, c.n("sy")?);
    let (v, mx, my) = (c.n("v")?, c.n("mx")?.abs(), c.n("my")?.abs());
    let squares = |n: f64, spacing: f64| spacing * spacing * n * (n * n - 1.0) / 12.0;
    let (sum_x2, sum_y2) = (m * squares(n, sx), n * squares(m, sy));
    let (x_max, y_max) = ((n - 1.0) / 2.0 * sx.abs(), (m - 1.0) / 2.0 * sy.abs());
    let term = |sum: f64, arm: f64, moment: f64| if sum > 0.0 { moment * arm / sum } else { 0.0 };
    let n_max = v / count + term(sum_y2, y_max, mx) + term(sum_x2, x_max, my);
    let n_min = v / count - term(sum_y2, y_max, mx) - term(sum_x2, x_max, my);
    let mut out = vec![
        Outcome::number("eta", "Converse-Labarre efficiency η", "Converse-Labarre-Wirkungsgrad η", eta),
        Outcome::newton("n_max", "Maximum pile load", "Maximale Pfahlkraft", n_max),
        Outcome::newton("n_min", "Minimum pile load", "Minimale Pfahlkraft", n_min),
    ];
    if let Some([bl, ll, cu_h, cu_b, nc]) = c.group(["block_b", "block_l", "cu_h_sum", "cu_b", "nc"])? {
        let r_block = 2.0 * (bl + ll) * cu_h + bl * ll * nc * cu_b;
        let rd = r_block / c.factors()?.gamma_b;
        out.push(Outcome::newton("r_block_d", "Block resistance R_block,d", "Blockwiderstand R_block,d", rd));
        if v > 0.0 {
            out.insert(0, Outcome::force("block", "Block failure V_d vs R_block,d", "Blockversagen V_d gegen R_block,d", v, rd));
        }
    }
    if let Some(rc) = c.opt("r_c_d") {
        out.insert(0, Outcome::force("max_pile", "Maximum pile load vs R_c,d", "Maximale Pfahlkraft gegen R_c,d", n_max.max(0.0), rc));
    }
    Ok(out)
}

fn pile_07(c: &Case) -> R {
    let (ei, l_eff, n_ed) = (c.positive("ei")?, c.positive("l_eff")?, c.positive("n_ed")?);
    let n_cr = std::f64::consts::PI.powi(2) * ei / (l_eff * l_eff);
    Ok(vec![Outcome::force("buckling", "N_Ed vs N_cr", "N_Ed gegen N_cr", n_ed, n_cr).unsourced("N_cr is the elastic critical load of the calculation model, without imperfection and without a partial factor", "N_cr die elastische Verzweigungslast des Rechenmodells ist, ohne Imperfektion und ohne Teilsicherheitsbeiwert"), Outcome::newton("n_cr", "Critical load π²EI/L²", "Kritische Last π²EI/L²", n_cr)])
}

fn pile_08(c: &Case) -> R {
    let r = c.series("rm")?;
    gate(!r.is_empty(), || Refusal::new("input.missing", &["rm1"], "Enter at least one resistance from the dynamic tests: {label}", "Mindestens einen Widerstand aus den dynamischen Prüfungen angeben: {label}"))?;
    let (x5, x6) = xi_dynamic_tests(r.len() as u32);
    let (_, _, rk) = characteristic_from_series(&r, x5, x6);
    let rd = rk / c.factors()?.gamma_t;
    let mut out = vec![Outcome::number("xi5", "ξ5", "ξ5", x5), Outcome::number("xi6", "ξ6", "ξ6", x6), Outcome::newton("r_c_k", "R_c,k", "R_c,k", rk), Outcome::newton("r_c_d", "R_c,d", "R_c,d", rd)];
    if let Some([eta, w, hf, s, se]) = c.group(["eta_h", "w", "h_drop", "s_set", "s_e"])? {
        out.push(Outcome::newton("r_driving", "Driving formula R = η·W·h/(s + 0.5 s_e)", "Rammformel R = η·W·h/(s + 0,5 s_e)", eta * w * hf / (s + 0.5 * se)));
    }
    if let Some(f) = c.opt("f_cd") {
        out.insert(0, Outcome::force("compression", "Compression F_c,d vs R_c,d", "Drucknachweis F_c,d gegen R_c,d", f, rd));
    }
    Ok(out)
}

/// 📐️ Pile head settlement `(mobilisation, elastic shortening)` in m under the load `n`: shaft and base resistance mobilise linearly up to the reference settlements `s_ref_s` and `s_ref_b`, the elastic shortening is `(n − R_s,mob / 2) L / EA`; `None` when `n` reaches the sum of the capacities. The reference settlement of the shaft defaults to 1 % of the diameter, a convention without a source, that of the base to the registered ratio `7.6.pile-base-settlement-ratio`.
pub fn resistance_settlement(n: f64, rs_max: f64, rb_max: f64, ea: f64, l: f64, s_ref: (f64, f64)) -> Option<(f64, f64)> {
    if n >= rs_max + rb_max {
        return None;
    }
    let (s_ref_s, s_ref_b) = s_ref;
    let total = |s: f64| rs_max * (s / s_ref_s).min(1.0) + rb_max * (s / s_ref_b).min(1.0);
    let (mut lo, mut hi) = (0.0, s_ref_b.max(s_ref_s));
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if total(mid) < n { lo = mid } else { hi = mid }
    }
    let s_mob = 0.5 * (lo + hi);
    let rs_mob = rs_max * (s_mob / s_ref_s).min(1.0);
    Some((s_mob, (n - 0.5 * rs_mob) * l / ea))
}

fn pile_09(c: &Case) -> R {
    let (n, rs_max, rb_max, d) = (c.positive("n")?, c.positive("rs_max")?, c.positive("rb_max")?, c.positive("d")?);
    let l = c.positive("l")?;
    let ea = if c.opt("ea").is_none() && (c.text.contains_key("concrete_class") || c.opt("area").is_some()) {
        let class = c.s("concrete_class")?;
        concrete_modulus_pa(class).ok_or_else(|| Refusal::new("input.no-table-value", &["concrete_class"], "No elastic modulus is on record for “{value}” in “{label}”; choose another one or enter the axial stiffness instead", "Für „{value}“ in „{label}“ ist kein Elastizitätsmodul hinterlegt; anders wählen oder stattdessen die Dehnsteifigkeit angeben").with_value(class))? * c.positive("area")?
    } else {
        c.positive("ea")?
    };
    let (s_ref_s, s_ref_b) = (c.opt("s_ref_s").unwrap_or(0.01 * d), c.opt("s_ref_b").unwrap_or_else(|| crate::catalogue::registered("7.6.pile-base-settlement-ratio") * d));
    gate(n < rs_max + rb_max, || Refusal::new("resistance.load-exceeds", &["n", "rs_max", "rb_max"], "The load is larger than shaft and base resistance together, so no settlement exists; check {label}", "Die Last ist größer als Mantel- und Fußwiderstand zusammen, daher gibt es keine Setzung; zu prüfen: {label}"))?;
    let (s_mob, s_el) = resistance_settlement(n, rs_max, rb_max, ea, l, (s_ref_s, s_ref_b)).ok_or_else(|| Refusal::new("resistance.load-exceeds", &["n", "rs_max", "rb_max"], "The load is larger than shaft and base resistance together, so no settlement exists; check {label}", "Die Last ist größer als Mantel- und Fußwiderstand zusammen, daher gibt es keine Setzung; zu prüfen: {label}"))?;
    let s_total = s_mob + s_el;
    let mut out = vec![Outcome::metre("s_mobilised", "Mobilisation settlement", "Mobilisierungssetzung", s_mob), Outcome::metre("s_elastic", "Elastic shortening", "Elastische Stauchung", s_el), Outcome::metre("s_total", "Pile head settlement", "Pfahlkopfsetzung", s_total)];
    if let Some(lim) = c.opt("s_lim") {
        let limit = Outcome::length("serviceability", "Pile settlement vs limit", "Pfahlsetzung gegen Grenzwert", s_total, lim);
        out.insert(0, if c.opt("s_ref_s").is_some() { limit } else { limit.unsourced("the reference settlement of the shaft of 1 % of the pile diameter is a default of this program without a source; enter that of the project", "die Bezugssetzung des Mantels von 1 % des Pfahldurchmessers ein Vorgabewert dieses Programms ohne Quelle ist; die des Projekts eingeben") });
    }
    Ok(out)
}

/// 📐️ Load at the settlement `s_g` on the piecewise-linear load-settlement curve; `None` when the curve never reaches it.
pub fn load_at_settlement(settlement: &[f64], load: &[f64], s_g: f64) -> Option<f64> {
    settlement.windows(2).zip(load.windows(2)).find(|(s, _)| s[0] <= s_g && s_g <= s[1]).map(|(s, q)| if s[1] - s[0] <= f64::EPSILON { q[1] } else { q[0] + (q[1] - q[0]) * (s_g - s[0]) / (s[1] - s[0]) })
}

fn pile_10(c: &Case) -> R {
    let (ts, tq) = (c.series("ts")?, c.series("tq")?);
    gate(ts.len() >= LEAST_TEST_STEPS && ts.len() == tq.len() && ts.windows(2).all(|w| w[1] > w[0]), || too_few(LEAST_TEST_STEPS, &["ts1", "tq1"], ("load steps with increasing settlement", "Laststufen mit zunehmender Setzung")))?;
    let d = c.positive("d")?;
    let s_g = c.positive("s_crit_factor")? * d;
    let s_max = ts[ts.len() - 1];
    let r_m = load_at_settlement(&ts, &tq, s_g).unwrap_or_else(|| tq.iter().copied().fold(0.0, f64::max));
    let mut all = vec![r_m];
    all.extend(c.series("rm")?);
    let p = c.factors()?;
    let (x1, x2) = xi_static_tests(all.len() as u32, c.annex, c.n("stiff")? > 0.5);
    let (mean, min, rk) = characteristic_from_series(&all, x1, x2);
    let rd = rk / p.gamma_t;
    let mut out = vec![
        Outcome::length("criterion_reached", "Failure settlement s_g = 0.1·D vs largest test settlement", "Grenzsetzung s_g = 0,1·D gegen größte Versuchssetzung", s_g, s_max),
        Outcome::metre("s_g", "Failure settlement s_g", "Grenzsetzung s_g", s_g),
        Outcome::newton("r_c_m", "Measured resistance R_c,m at s_g", "Gemessener Widerstand R_c,m bei s_g", r_m),
        Outcome::newton("mean", "Mean over all tests", "Mittelwert aller Versuche", mean),
        Outcome::newton("min", "Minimum over all tests", "Minimum aller Versuche", min),
        Outcome::number("xi1", "ξ1", "ξ1", x1),
        Outcome::number("xi2", "ξ2", "ξ2", x2),
        Outcome::newton("r_c_k", "R_c,k", "R_c,k", rk),
        Outcome::newton("r_c_d", "R_c,d = R_c,k/γt", "R_c,d = R_c,k/γt", rd),
        Outcome::number("xi_basis_unverified", "1 = ξ table basis not yet verified against the licensed DIN 1054:2021 / NA-DE text", "1 = ξ-Tabellengrundlage noch nicht gegen den lizenzierten Text DIN 1054:2021 / NA-DE geprüft", if c.de() { 1.0 } else { 0.0 }),
    ];
    if let Some(f) = c.opt("f_cd") {
        out.insert(0, Outcome::force("compression", "Compression F_c,d vs R_c,d", "Drucknachweis F_c,d gegen R_c,d", f, rd));
    }
    Ok(out)
}

/// 🗂️ Layer thicknesses, unit shaft resistances and unit base resistance of the ground test profile `j`.
fn ground_test_profile(c: &Case, j: u32) -> Result<(Vec<f64>, Vec<f64>, f64), Refusal> {
    let [first, shaft] = ["h1", "qs1"].map(|field| format!("p{j}_{field}"));
    c.positive(&first)?;
    let (h, qs) = (c.series(&format!("p{j}_h"))?, c.series(&format!("p{j}_qs"))?);
    gate(h.len() == qs.len(), || Refusal::new("series.lengths", &[&first, &shaft], "Every layer needs both values: {label}", "Jede Schicht braucht beide Werte: {label}"))?;
    Ok((h, qs, c.positive(&format!("p{j}_qb"))?))
}

/// 🗂️ `refusal` for the profile `j`. The input vocabulary names the inputs of the first profile only, so for a further one the sentence names the profile and its values in words and the row advises on the case.
fn of_profile(j: u32, refusal: Refusal) -> Refusal {
    if j == 1 {
        return refusal;
    }
    let words = |names: [&str; 3]| {
        let word = |field: &String| {
            let value = field.split_once('_').map_or(field.as_str(), |(_, value)| value);
            [("qs", names[1]), ("qb", names[2]), ("h", names[0])].into_iter().find_map(|(key, name)| value.strip_prefix(key).map(|number| format!("{name} {number}").trim_end().to_owned())).unwrap_or_else(|| value.to_owned())
        };
        refusal.fields.iter().map(word).collect::<Vec<_>>().join(", ")
    };
    let en = format!("Profile {j}: {}", refusal.en.replace("{label}", &words(["layer thickness", "unit shaft resistance", "unit base resistance"])).replace("{unit}", ""));
    let de = format!("Profil {j}: {}", refusal.de.replace("{label}", &words(["Schichtdicke", "Mantelreibung", "Spitzendruck"])).replace("{unit}", ""));
    Refusal { fields: Vec::new(), en, de, ..refusal }
}

/// 📐️ Depth factor of an equivalent raft that lies at the pile toe; the raft of a group lies above it.
const RAFT_AT_PILE_TOE: f64 = 1.0;

/// 🔢️ The load steps a load-settlement curve needs.
const LEAST_TEST_STEPS: usize = 2;

fn pile_11(c: &Case) -> R {
    let d = c.positive("d")?;
    let (perimeter, area) = (std::f64::consts::PI * d, std::f64::consts::FRAC_PI_4 * d * d);
    let mut derived = c.clone();
    let mut out = Vec::new();
    let profiles = c.num.keys().filter_map(|key| key.strip_prefix('p')?.split_once('_')?.0.parse::<u32>().ok()).max().unwrap_or(0);
    for j in 1..=profiles {
        let (h, qs, q_b) = ground_test_profile(c, j).map_err(|refusal| of_profile(j, refusal))?;
        let rs: f64 = h.iter().zip(&qs).map(|(h, q)| perimeter * h * q).sum();
        let rb = q_b * area;
        derived.num.insert(format!("rb{j}"), rb);
        derived.num.insert(format!("rs{j}"), rs);
        out.push(Outcome::newton(&format!("r_b_cal{j}"), &format!("Calculated base resistance, profile {j}"), &format!("Berechneter Spitzenwiderstand, Profil {j}"), rb));
        out.push(Outcome::newton(&format!("r_s_cal{j}"), &format!("Calculated shaft resistance, profile {j}"), &format!("Berechneter Mantelwiderstand, Profil {j}"), rs));
    }
    gate(!out.is_empty(), || Refusal::new("input.missing", &["p1_h1", "p1_qs1", "p1_qb"], "Enter at least one profile with these values: {label}", "Mindestens ein Profil mit diesen Werten angeben: {label}"))?;
    let mut result = pile_02(&derived)?;
    result.extend(out);
    Ok(result)
}

fn pile_12(c: &Case) -> R {
    let (m, n, s, d, l, v) = (c.positive("m")?, c.positive("n")?, c.positive("s")?, c.positive("d")?, c.positive("l")?, c.positive("v")?);
    let (spread, factor) = (c.positive("spread")?, c.positive("raft_depth_factor")?);
    gate(factor < RAFT_AT_PILE_TOE, || Refusal::out_of_range("raft_depth_factor", ..RAFT_AT_PILE_TOE))?;
    let (heights, moduli) = (c.series("h")?, c.series("e")?);
    gate(!heights.is_empty() && heights.len() == moduli.len(), || Refusal::new("series.lengths", &["h1", "e1"], "Enter at least one layer below the equivalent raft, each with both values: {label}", "Mindestens eine Schicht unter dem Ersatzfundament angeben, jede mit beiden Werten: {label}"))?;
    let grow = 2.0 * spread * factor * l;
    let (b, length) = ((n - 1.0) * c.n("sx")? + d + grow, (m - 1.0) * c.n("sy")? + d + grow);
    let p = v / (b * length);
    let mut z_top = 0.0;
    let mut total = 0.0;
    for (h, e) in heights.iter().zip(&moduli) {
        total += super::settlement::sigma_z_rect_centre(p, b, length, z_top + 0.5 * h) * h / e;
        z_top += h;
    }
    let mut out = vec![
        Outcome::metre("b_raft", "Equivalent raft width", "Breite des Ersatzfundaments", b),
        Outcome::metre("l_raft", "Equivalent raft length", "Länge des Ersatzfundaments", length),
        Outcome::pascal("p_raft", "Pressure on the equivalent raft", "Pressung auf dem Ersatzfundament", p),
        Outcome::metre("s_group", "Pile group settlement", "Pfahlgruppensetzung", total),
    ];
    if let Some(limit) = c.opt("s_lim") {
        out.insert(0, Outcome::length("serviceability", "Group settlement vs limit", "Gruppensetzung gegen Grenzwert", total, limit));
    }
    Ok(out)
}

pub const ENTRIES: &[Entry] = &[
    Entry { id: "PILE-01", part: "EN 1997-1", clause: "7.6.2.2", en: "Pile compression from static load tests", de: "Pfahldruck aus statischen Probebelastungen", inputs: &["rm1", "stiff", "f_cd", "approach", "situation"], eval: pile_01 },
    Entry { id: "PILE-02", part: "EN 1997-1", clause: "7.6.2.3", en: "Pile compression from ground tests", de: "Pfahldruck aus Baugrunderkundung", inputs: &["rb1", "rs1", "empirical", "f_cd", "approach", "situation"], eval: pile_02 },
    Entry { id: "PILE-03", part: "EN 1997-1", clause: "7.6.3", en: "Pile tension resistance", de: "Pfahlzugwiderstand", inputs: &["rt_k", "rt1", "g_pile", "f_td", "approach", "situation"], eval: pile_03 },
    Entry { id: "PILE-04", part: "EN 1997-1", clause: "7.7", en: "Transversely loaded piles", de: "Horizontal belastete Pfähle", inputs: &["d", "h_d", "e", "k_s", "ei", "y_lim", "gamma", "l", "phi_deg", "row", "approach", "situation"], eval: pile_04 },
    Entry { id: "PILE-05", part: "EN 1997-1", clause: "7.3.2.2", en: "Negative skin friction", de: "Negative Mantelreibung", inputs: &["d", "beta", "h1", "sv1", "f_cd", "r_c_d", "approach", "situation"], eval: pile_05 },
    Entry { id: "PILE-06", part: "EN 1997-1", clause: "7.6.2", en: "Pile group effects", de: "Pfahlgruppenwirkung", inputs: &["m", "n", "s", "d", "sx", "sy", "v", "mx", "my", "r_c_d", "block_b", "block_l", "cu_h_sum", "cu_b", "nc", "approach", "situation"], eval: pile_06 },
    Entry { id: "PILE-07", part: "EN 1997-1", clause: "7.8", en: "Structural pile interface, buckling", de: "Schnittstelle Pfahltragwerk, Knicken", inputs: &["ei", "l_eff", "n_ed"], eval: pile_07 },
    Entry { id: "PILE-08", part: "EN 1997-1", clause: "7.6.2.4", en: "Dynamic tests and driving formulae", de: "Dynamische Tests und Rammformeln", inputs: &["rm1", "f_cd", "eta_h", "w", "h_drop", "s_set", "s_e", "approach", "situation"], eval: pile_08 },
    Entry { id: "PILE-09", part: "EN 1997-1", clause: "7.6.4", en: "Pile settlement, resistance-settlement", de: "Pfahlsetzung, Widerstands-Setzungs-Linie", inputs: &["n", "rs_max", "rb_max", "d", "ea", "concrete_class", "area", "l", "s_ref_s", "s_ref_b", "s_lim"], eval: pile_09 },
    Entry { id: "PILE-10", part: "EN 1997-1", clause: "7.6.2.2", en: "Pile load-settlement test, failure settlement criterion", de: "Pfahlprobebelastung, Grenzsetzungskriterium", inputs: &["ts1", "tq1", "d", "s_crit_factor", "rm1", "stiff", "f_cd", "approach", "situation"], eval: pile_10 },
    Entry { id: "PILE-11", part: "EN 1997-1", clause: "7.6.2.3", en: "Pile compression from ground-test profiles (unit resistances)", de: "Pfahldruck aus Erkundungsprofilen (Einheitswiderstände)", inputs: &["d", "p1_h1", "p1_qs1", "p1_qb", "empirical", "f_cd", "approach", "situation"], eval: pile_11 },
    Entry { id: "PILE-12", part: "EN 1997-1", clause: "7.6.4", en: "Pile group settlement, equivalent raft", de: "Pfahlgruppensetzung, Ersatzfundament", inputs: &["m", "n", "s", "sx", "sy", "d", "l", "v", "spread", "raft_depth_factor", "h1", "e1", "s_lim"], eval: pile_12 },
];
