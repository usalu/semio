//! 📐️ Stability checks of EN 1995-1-1 6.3 and 5.4.4 as catalogue entries T-20 … T-24: column buckling, lateral-torsional buckling, biaxial interaction and second-order bow imperfection. Units: N, mm, N/mm². See [`super`].

use super::*;
use std::f64::consts::PI;

/// 🧮 Relative slenderness λ_rel = λ/π·√(f_c,0,k/E_0,05) (EN 1995-1-1 6.21).
pub fn lambda_rel_c(lef: f64, i: f64, fc0k: f64, e005: f64) -> f64 {
    lef / i / PI * (fc0k / e005).sqrt()
}

/// 🧮 Column buckling factor k_c of EN 1995-1-1 6.25 – 6.28 with imperfection factor β_c.
pub fn kc_factor(lambda_rel: f64, beta_c: f64) -> f64 {
    if lambda_rel <= 0.3 {
        return 1.0;
    }
    let k = 0.5 * (1.0 + beta_c * (lambda_rel - 0.3) + lambda_rel * lambda_rel);
    1.0 / (k + (k * k - lambda_rel * lambda_rel).max(0.0).sqrt())
}

/// 🧮 Lateral buckling factor k_crit of EN 1995-1-1 6.34.
pub fn kcrit_factor(lambda_rel_m: f64) -> f64 {
    if lambda_rel_m <= 0.75 {
        1.0
    } else if lambda_rel_m <= 1.4 {
        1.56 - 0.75 * lambda_rel_m
    } else {
        1.0 / (lambda_rel_m * lambda_rel_m)
    }
}

fn beta_c(c: &Case, row: &StrengthRow) -> f64 {
    c.most("beta_c", if row.product == TimberProduct::Solid { 0.2 } else { 0.1 })
}

struct Col {
    kcy: f64,
    kcz: f64,
    ly: f64,
    lz: f64,
    ry: f64,
    rz: f64,
}

fn column(c: &Case, row: &StrengthRow, s: &Sec) -> Result<Col, Refusal> {
    let (ly, lz) = (c.n("lef_y")? / (s.iy / s.a).sqrt(), c.n("lef_z")? / (s.iz / s.a).sqrt());
    let bc = beta_c(c, row);
    let ry = lambda_rel_c(c.n("lef_y")?, (s.iy / s.a).sqrt(), row.f_c_0_k, row.e_0_05);
    let rz = lambda_rel_c(c.n("lef_z")?, (s.iz / s.a).sqrt(), row.f_c_0_k, row.e_0_05);
    Ok(Col { kcy: kc_factor(ry, bc), kcz: kc_factor(rz, bc), ly, lz, ry, rz })
}

/// 🧭 One buckling axis of a column: the effective length in mm, the relative slenderness λ_rel (6.21) and the factor k_c (6.25 – 6.28).
#[derive(Clone, Copy, Debug)]
pub struct BucklingAxis {
    pub lef: f64,
    pub lambda_rel: f64,
    pub kc: f64,
}

/// 🧭 What the buckling diagram of T-20, T-21 and T-23 needs: the imperfection factor β_c and both axes.
#[derive(Clone, Copy, Debug)]
pub struct ColumnProbe {
    pub beta_c: f64,
    pub y: BucklingAxis,
    pub z: BucklingAxis,
}

/// 🧭 The [`ColumnProbe`] of a T-20 case.
pub fn column_probe(c: &Case) -> Result<ColumnProbe, Refusal> {
    let row = Mat::graded(c)?;
    let s = Sec::load(c)?;
    let col = column(c, &row, &s)?;
    Ok(ColumnProbe { beta_c: beta_c(c, &row), y: BucklingAxis { lef: c.n("lef_y")?, lambda_rel: col.ry, kc: col.kcy }, z: BucklingAxis { lef: c.n("lef_z")?, lambda_rel: col.rz, kc: col.kcz } })
}

fn t20(c: &Case) -> R {
    let s = Sec::load(c)?;
    let tilts = may_tilt(c, s.b, s.h, c.n("m_y")?);
    Ok(buckling_rows(c)?.into_iter().map(|row| if row.mode == Mode::Limit && row.key != "slenderness" { row.held(tilts, LATERAL) } else { row }).collect())
}

/// 🏛️ Column buckling about both axes with bending (6.19 – 6.24) and the slenderness, without lateral buckling.
fn buckling_rows(c: &Case) -> R {
    let m = Mat::load(c)?;
    let s = Sec::load(c)?;
    let col = column(c, &m.row, &s)?;
    let nc = c.n("n_c")?;
    let km = s.km(c);
    let (sy, sz) = (c.n("m_y")? / s.wy, c.n("m_z")? / s.wz);
    let fc = m.fd(m.row.f_c_0_k);
    let fmy = m.kh_bending(c, c.most("kh_dim", s.h)) * m.fd(m.row.f_m_k);
    let fmz = m.kh_bending(c, c.most("kh_dim_z", s.b)) * m.fd(m.row.f_m_k);
    let sc = nc / s.a;
    let (u1, u2, tag) = if col.ry <= 0.3 && col.rz <= 0.3 {
        ((sc / fc).powi(2) + sy / fmy + km * sz / fmz, (sc / fc).powi(2) + km * sy / fmy + sz / fmz, "6.19/6.20")
    } else {
        (sc / (col.kcy * fc) + sy / fmy + km * sz / fmz, sc / (col.kcz * fc) + km * sy / fmy + sz / fmz, "6.23/6.24")
    };
    let slender = col.ly.max(col.lz);
    let steps = both(|f| format!("λ_y={} λ_z={}", f(col.ly), f(col.lz)));
    let slenderness = match c.opt("lambda_max") {
        Some(limit) => Outcome::ratio("slenderness", "Slenderness against the entered limit", "Schlankheit gegen die eingegebene Grenze", slender, limit, said(|f| format!("{} ≤ {}", steps.en, f(limit)), |f| format!("{} ≤ {}", steps.de, f(limit)))),
        None => Outcome::info("slenderness", "Slenderness (no limit in the standard)", "Schlankheit (keine Grenze in der Norm)", QuantityKind::Dimensionless, slender, steps),
    };
    Ok(vec![
        Outcome::ratio("buckling_y", "Column buckling about y", "Knicken um y", u1, 1.0, both(|f| format!("[{tag}] λ_rel,y={} k_c,y={} → {}", f(col.ry), f(col.kcy), f(u1)))),
        Outcome::ratio("buckling_z", "Column buckling about z", "Knicken um z", u2, 1.0, both(|f| format!("[{tag}] λ_rel,z={} k_c,z={} → {}", f(col.rz), f(col.kcz), f(u2)))),
        slenderness,
    ])
}

fn t21(c: &Case) -> R {
    let mut out = t20(c)?;
    let (y, z) = (out[0].demand, out[1].demand);
    out.push(Outcome::info("governing", "Governing buckling axis (0 = y, 1 = z)", "Maßgebende Knickachse (0 = y, 1 = z)", QuantityKind::Dimensionless, if y >= z { 0.0 } else { 1.0 }, both(|f| format!("η_y={} η_z={}", f(y), f(z)))));
    Ok(out)
}

/// 🧷️ The load cases of EN 1995-1-1 Table 6.1; `udl_ss` keeps the full span, the ratio of a constant moment.
pub const LTB_LOAD_CASES: &[&str] = &["udl", "udl_ss", "point_mid", "cantilever_udl", "cantilever_point"];

/// 📏 Effective length of EN 1995-1-1 Table 6.1 as a function of span, load case, position of the load and depth: a load at the `top` edge, the compression edge of a simply supported beam, adds 2h; one at the `bottom` edge takes 0.5h off. The favourable edge of a cantilever is not credited: both edges add 2h. Read in EN 1995-1-1 6.3.3, Table 6.1 (secondary) and the [TEMTIS handbook 2](http://otto.vsb.cz/~acad/temtis/handbook2.pdf) (secondary).
pub fn lef_ltb(l: f64, h: f64, load_case: &str, load_pos: &str) -> f64 {
    let ratio = match load_case {
        "udl" => 0.9,
        "point_mid" => 0.8,
        "cantilever_udl" => 0.5,
        "cantilever_point" => 0.8,
        _ => 1.0,
    };
    let shift = match load_pos {
        "bottom" if !load_case.starts_with("cantilever") => -0.5 * h,
        "top" | "bottom" => 2.0 * h,
        _ => 0.0,
    };
    (ratio * l + shift).max(1.0)
}

/// 🧮 Critical bending stress σ_m,crit: simplified rectangular softwood form 0.78·b²·E_0,05/(h·l_ef) (EN 1995-1-1 6.32).
pub fn sigma_m_crit_simplified(b: f64, h: f64, lef: f64, e005: f64) -> f64 {
    0.78 * b * b * e005 / (h * lef)
}

/// 🌀️ G_0,05 in the unit of the moduli: G_mean · E_0,05/E_0,mean, at most E_0,05/16. Laminated veneer lumber and glued laminated timber lie below E_0,05/16.
pub fn shear_modulus_05(e_0_mean: f64, e_0_05: f64, g_mean: f64) -> f64 {
    (g_mean * e_0_05 / e_0_mean).min(e_0_05 / 16.0)
}

/// 🧮 Exact σ_m,crit = π·√(E_0,05·I_z·G_0,05·I_tor)/(l_ef·W_y) (EN 1995-1-1 6.31) with G_0,05 of [`shear_modulus_05`].
pub fn sigma_m_crit_exact(b: f64, h: f64, lef: f64, e005: f64, g005: f64) -> f64 {
    let iz = h * b.powi(3) / 12.0;
    let itor = h * b.powi(3) * (1.0 / 3.0 - 0.21 * b / h * (1.0 - b.powi(4) / (12.0 * h.powi(4))));
    PI * (e005 * iz * g005 * itor).sqrt() / (lef * (b * h * h / 6.0))
}

/// 🧭 What the lateral buckling diagram of T-22 needs: the effective length in mm, whether the compression edge is restrained, the section and the strengths; [`LtbProbe::at`] gives λ_rel,m and k_crit at another effective length.
#[derive(Clone, Copy, Debug)]
pub struct LtbProbe {
    pub lef: f64,
    pub restrained: bool,
    pub b: f64,
    pub h: f64,
    pub e_0_05: f64,
    pub g_0_05: f64,
    pub softwood: bool,
    pub f_m_k: f64,
}

impl LtbProbe {
    /// 🧭 σ_m,crit at the effective length `lef`: the simplified form 6.32 holds for softwood only, hardwood and laminated veneer lumber take the exact 6.31 where it is smaller.
    pub fn critical(&self, lef: f64) -> f64 {
        let simplified = sigma_m_crit_simplified(self.b, self.h, lef, self.e_0_05);
        if self.softwood { simplified } else { simplified.min(sigma_m_crit_exact(self.b, self.h, lef, self.e_0_05, self.g_0_05)) }
    }

    /// 🧭 λ_rel,m of 6.30 with σ_m,crit of [`LtbProbe::critical`] and k_crit of 6.34 at the effective length `lef`.
    pub fn at(&self, lef: f64) -> (f64, f64) {
        let rel = (self.f_m_k / self.critical(lef)).sqrt();
        (rel, if self.restrained { 1.0 } else { kcrit_factor(rel) })
    }
}

fn ltb_length(c: &Case, s: &Sec) -> Result<f64, Refusal> {
    match c.opt("l") {
        Some(l) => Ok(c.most("lef", lef_ltb(l, s.h, c.choice("load_case", LTB_LOAD_CASES)?, c.choice("load_pos", &["centroid", "top", "bottom"])?))),
        None => c.opt("lef").ok_or_else(|| Refusal::missing_any(&["l", "lef"])),
    }
}

/// 🧭 The [`LtbProbe`] of a T-22 case; the effective length is the larger of the input `lef` and Table 6.1 from the span `l`.
pub fn ltb_probe(c: &Case) -> Result<LtbProbe, Refusal> {
    let row = Mat::graded(c)?;
    let s = Sec::load(c)?;
    let lef = ltb_length(c, &s)?;
    Ok(LtbProbe { lef, restrained: c.n("restrained")? > 0.5, b: s.b, h: s.h, e_0_05: row.e_0_05, g_0_05: shear_modulus_05(row.e_0_mean, row.e_0_05, row.g_mean), softwood: !row.hardwood && row.product != TimberProduct::Lvl, f_m_k: row.f_m_k })
}

/// 🧷️ An outcome that uses the effective length of Table 6.1: the table and its rule for the position of the load are read from two secondary sources, not from the printed standard, so it gives no pass; without an entered span the table is not used.
fn on_table_6_1(c: &Case, outcome: Outcome) -> Outcome {
    if c.opt("l").is_none() {
        return outcome;
    }
    outcome.withheld(
        "unverified: l_ef from EN 1995-1-1 Table 6.1 with the position of the load rests on two secondary sources, not on the printed standard",
        "ungeprüft: l_ef nach EN 1995-1-1 Tabelle 6.1 mit dem Lastangriffspunkt stützt sich auf zwei Sekundärquellen, nicht auf die gedruckte Norm",
    )
}

fn t22(c: &Case) -> R {
    let m = Mat::load(c)?;
    let s = Sec::load(c)?;
    let p = ltb_probe(c)?;
    let lef = p.lef;
    let sc = p.critical(lef);
    let (rel, kcrit) = p.at(lef);
    let sm = c.n("m_y")? / s.wy;
    let fmd = m.kh_bending(c, c.most("kh_dim", s.h)) * m.fd(m.row.f_m_k);
    let mut out = vec![
        on_table_6_1(c, Outcome::stress("ltb", "Lateral-torsional buckling (6.33)", "Kippen (6.33)", sm, kcrit * fmd, both(|f| format!("l_ef={} σ_m,crit={} λ_rel,m={} k_crit={}", f(lef), f(sc), f(rel), f(kcrit))))),
        Outcome::info("sigma_m_crit_exact", "σ_m,crit from 6.31", "σ_m,crit aus 6.31", QuantityKind::Stress, sigma_m_crit_exact(s.b, s.h, lef, m.row.e_0_05, p.g_0_05) * 1e6, loc("π√(E I_z G I_tor)/(l_ef W_y)", "π√(E I_z G I_tor)/(l_ef W_y)")),
    ];
    if let Some(nc) = c.opt("n_c") {
        let col = column(c, &m.row, &s)?;
        let u = (sm / (kcrit * fmd)).powi(2) + nc / s.a / (col.kcz * m.fd(m.row.f_c_0_k));
        out.push(on_table_6_1(c, Outcome::ratio("ltb_compression", "Bending and compression (6.35)", "Biegung und Druck (6.35)", u, 1.0, both(|f| format!("(σ_m/(k_crit f_m))² + σ_c/(k_c,z f_c) = {}", f(u))))));
        let (pressed, bent, slender) = (nc / s.a / m.fd(m.row.f_c_0_k), sm / fmd, col.ry > 0.3 || col.rz > 0.3);
        let about = |kc: f64, share: f64| if slender { pressed / kc + share * bent } else { pressed.powi(2) + share * bent };
        let (y, z) = (about(col.kcy, 1.0), about(col.kcz, s.km(c)));
        out.extend([
            Outcome::ratio("buckling_y", "Column buckling about y", "Knicken um y", y, 1.0, both(|f| format!("λ_rel,y={} k_c,y={} → {}", f(col.ry), f(col.kcy), f(y)))),
            Outcome::ratio("buckling_z", "Column buckling about z", "Knicken um z", z, 1.0, both(|f| format!("λ_rel,z={} k_c,z={} → {}", f(col.rz), f(col.kcz), f(z)))),
        ]);
    }
    Ok(out)
}

/// 🏛️ The second-order check of one axis.
const ONE_AXIS: (&str, &str) = (
    "only buckling about y is verified, the member is assumed to be held about z; verify both axes as design case T-20",
    "nur das Knicken um y ist nachgewiesen, das Bauteil ist um z als gehalten angesetzt; beide Achsen als Einzelnachweis T-20 führen",
);

fn t23(c: &Case) -> R {
    let m = Mat::load(c)?;
    let s = Sec::load(c)?;
    let mut out = buckling_rows(c)?;
    let col = column(c, &m.row, &s)?;
    let p = ltb_probe(c)?;
    let (_, kcrit) = p.at(p.lef);
    let fmd = m.kh_bending(c, c.most("kh_dim", s.h)) * m.fd(m.row.f_m_k);
    let fmz = m.kh_bending(c, c.most("kh_dim_z", s.b)) * m.fd(m.row.f_m_k);
    let (strong, weak, pressed) = (c.n("m_y")? / s.wy / (kcrit * fmd), c.n("m_z")? / s.wz / fmz, c.n("n_c")? / s.a / m.fd(m.row.f_c_0_k));
    let u = (pressed / col.kcy + strong + weak.powi(2)).max(pressed / col.kcz + strong.powi(2) + weak);
    out.push(on_table_6_1(c, Outcome::ratio("biaxial_ltb", "Biaxial bending with lateral buckling and compression", "Zweiachsige Biegung mit Kippen und Druck", u, 1.0, both(|f| format!("k_crit={}: max(σ_c/(k_c,y f_c) + σ_my/(k_crit f_my) + (σ_mz/f_mz)²; σ_c/(k_c,z f_c) + (σ_my/(k_crit f_my))² + σ_mz/f_mz) = {}", f(kcrit), f(u))))));
    Ok(out)
}

/// 〰️ The initial bow of EN 1995-1-1 5.4.4 (2) is at least l/400 (0.0025 l), also where the straightness limit of 10.2 is smaller.
const LEAST_BOW_DIVISOR: f64 = 400.0;

fn t24(c: &Case) -> R {
    let m = Mat::load(c)?;
    let s = Sec::load(c)?;
    let lef = c.n("lef_y")?;
    let n = c.n("n_c")?;
    let bow = lef / ndp_common(if m.row.product == TimberProduct::Solid { "ndp.en1995.bow-divisor.solid" } else { "ndp.en1995.bow-divisor.glued" }).min(LEAST_BOW_DIVISOR);
    let ncr = PI * PI * m.row.e_0_05 * s.iy / (lef * lef);
    let amp = 1.0 / (1.0 - n / ncr).max(1e-6);
    let m2 = (c.n("m_y")? + n * bow) * amp;
    let sc = n / s.a;
    let fc = m.fd(m.row.f_c_0_k);
    let fm = m.kh_bending(c, c.most("kh_dim", s.h)) * m.fd(m.row.f_m_k);
    let u = (sc / fc).powi(2) + m2 / s.wy / fm;
    Ok(vec![
        Outcome::info("m_ii", "Second-order moment", "Moment nach Theorie II. Ordnung", QuantityKind::Moment, m2.abs() / 1e3, said(|f| format!("e0={} mm, N_cr={} N, amplification {}", f(bow), f(ncr), f(amp)), |f| format!("e0={} mm, N_cr={} N, Vergrößerung {}", f(bow), f(ncr), f(amp)))),
        Outcome::ratio("second_order", "Second-order resistance (6.19 without k_c)", "Nachweis nach Theorie II. Ordnung (6.19 ohne k_c)", if n >= ncr { 9.99 } else { u }, 1.0, both(|f| format!("(σ_c/f_c)² + σ_m,II/f_m = {}", f(u)))).held(n > 0.0, ONE_AXIS),
    ])
}

/// 🗂 Catalogue rows of the stability group.
pub const ENTRIES: &[Entry] = &[
    Entry { id: "T-20", part: "EN 1995-1-1", clause: "6.3.2", en: "Column buckling", de: "Knicken von Stäben", inputs: &["class", "n_c", "m_y", "m_z", "b", "h", "lef_y", "lef_z", "restrained", "sc", "duration", "lambda_max", "situation"], eval: t20 },
    Entry { id: "T-21", part: "EN 1995-1-1", clause: "6.3.2", en: "Compression with bending, governing axis", de: "Druck mit Biegung, maßgebende Achse", inputs: &["class", "n_c", "m_y", "m_z", "b", "h", "lef_y", "lef_z", "restrained", "sc", "duration", "lambda_max", "situation"], eval: t21 },
    Entry { id: "T-22", part: "EN 1995-1-1", clause: "6.3.3", en: "Lateral-torsional buckling", de: "Biegedrillknicken", inputs: &["class", "m_y", "b", "h", "l", "load_case", "load_pos", "lef", "restrained", "n_c", "sc", "duration", "lef_y", "lef_z", "situation"], eval: t22 },
    Entry { id: "T-23", part: "EN 1995-1-1", clause: "6.3.3", en: "Biaxial stability interaction", de: "Zweiachsige Stabilitätsinteraktion", inputs: &["class", "n_c", "m_y", "m_z", "b", "h", "lef_y", "lef_z", "l", "sc", "duration", "lef", "load_case", "load_pos", "restrained", "lambda_max", "situation"], eval: t23 },
    Entry { id: "T-24", part: "EN 1995-1-1", clause: "5.4.4", en: "Second-order analysis with bow imperfection", de: "Berechnung nach Theorie II. Ordnung mit Vorkrümmung", inputs: &["class", "n_c", "m_y", "b", "h", "lef_y", "sc", "duration", "situation"], eval: t24 },
];
