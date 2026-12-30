//! 🛋️ Serviceability of EN 1995-1-1 chapter 7 as catalogue entries T-60 … T-65: instantaneous and final deflection, slip, floor vibration frequency, unit point load deflection and unit impulse velocity response. See [`super`].

use super::*;
use std::f64::consts::PI;

/// 📐 Bending plus shear midspan or tip deflection in mm for a standard load case (E, G in N/mm², sections in mm).
pub fn deflection_case(case: &str, load: f64, l: f64, e: f64, i: f64, g: f64, a: f64, kappa: f64) -> f64 {
    let (ei, ga) = (e * i, g * a);
    match case {
        "udl_ss" => 5.0 * load * l.powi(4) / (384.0 * ei) + kappa * load * l * l / (8.0 * ga),
        "point_mid" => load * l.powi(3) / (48.0 * ei) + kappa * load * l / (4.0 * ga),
        "cantilever_udl" => load * l.powi(4) / (8.0 * ei) + kappa * load * l * l / (2.0 * ga),
        "cantilever_point" => load * l.powi(3) / (3.0 * ei) + kappa * load * l / ga,
        _ => 0.0,
    }
}

/// 🔢 The deflection at midspan and the largest one in mm of a simply supported beam under a uniform load with linearly varying depth, by unit-load integration (bending and shear); the largest one lies towards the shallow end.
fn tapered_udl(q: f64, l: f64, b: f64, h_a: f64, h_b: f64, e: f64, g: f64, kappa: f64) -> (f64, f64) {
    let n = 4000;
    let dx = l / n as f64;
    let parts: Vec<[f64; 3]> = (0..n)
        .map(|k| {
            let x = (k as f64 + 0.5) * dx;
            let h = h_a + (h_b - h_a) * x / l;
            let (bent, sheared) = (q * x * (l - x) / 2.0 / (e * b * h.powi(3) / 12.0) * dx, kappa * q * (l / 2.0 - x) / (g * b * h) * dx);
            [x * bent, (l - x) * bent, sheared]
        })
        .collect();
    let mut after = parts.iter().fold([0.0; 2], |sum, part| [sum[0] + part[1], sum[1] + part[2]]);
    let (mut before, mut middle, mut largest) = ([0.0; 2], 0.0, 0.0_f64);
    for (k, part) in parts.iter().enumerate() {
        before = [before[0] + part[0], before[1] + part[2]];
        after = [after[0] - part[1], after[1] - part[2]];
        let at = (k as f64 + 1.0) / n as f64;
        let w = (1.0 - at) * (before[0] + before[1]) + at * (after[0] - after[1]);
        largest = if w.abs() > largest.abs() { w } else { largest };
        if k + 1 == n / 2 {
            middle = w;
        }
    }
    (middle, largest)
}

/// 🔢 Midspan deflection in mm of a simply supported beam under a uniform load with linearly varying depth (bending and shear).
pub fn deflection_tapered_udl(q: f64, l: f64, b: f64, h_a: f64, h_b: f64, e: f64, g: f64, kappa: f64) -> f64 {
    tapered_udl(q, l, b, h_a, h_b, e, g, kappa).0
}

struct Defl {
    wg: f64,
    wq: f64,
    leff: f64,
}

/// 🧷️ The load cases with a deflection formula.
const DEFLECTION_LOAD_CASES: &[&str] = &["udl_ss", "udl_ss_tapered", "point_mid", "cantilever_udl", "cantilever_point"];

/// 📏️ The entered limit divisor n of L/n, never below the registry row; the standard gives a range (EN 1995-1-1 Table 7.2), so it is not taken for granted.
pub(super) fn limit_divisor(c: &Case, key: &str, row: &str) -> Result<f64, Refusal> {
    c.n(key)?;
    Ok(c.most(key, ndp_number(row, c.annex)))
}

fn deflections(c: &Case) -> Result<(Defl, StrengthRow), Refusal> {
    let row = Mat::graded(c)?;
    let s = Sec::load(c)?;
    let l = c.n("l")?;
    if c.st("load_case").is_some_and(|case| case.starts_with("two_span")) {
        return Err(Refusal::new("value.no-deflection", &["load_case"], "A two-span load case gives a moment line and no deflection; choose a single-span or cantilever load case", "Ein Lastfall für den Zweifeldträger ergibt eine Momentenlinie und keine Durchbiegung; einen Lastfall für einen Einfeld- oder Kragträger wählen"));
    }
    let case = c.choice("load_case", DEFLECTION_LOAD_CASES)?;
    let kappa = c.most("kappa", 1.2);
    let (h_a, h_b) = if case == "udl_ss_tapered" { (c.n("h_a")?, c.n("h_b")?) } else { (s.h, s.h) };
    let (e, g) = (row.e_0_mean, row.g_mean);
    let one = |load: f64| {
        if case == "udl_ss_tapered" {
            tapered_udl(load, l, s.b, h_a, h_b, e, g, kappa).1
        } else {
            deflection_case(case, load, l, e, s.iy, g, s.a, kappa)
        }
    };
    let leff = if case.starts_with("cantilever") { 2.0 * l } else { l };
    Ok((Defl { wg: one(c.n("load_g")?), wq: one(c.n("load_q")?), leff }, row))
}

fn t60(c: &Case) -> R {
    let (d, _) = deflections(c)?;
    let div = limit_divisor(c, "limit_divisor", "ndp.en1995.w-inst-divisor")?;
    Ok(vec![
        Outcome::info("w_inst_g", "w_inst,G permanent", "w_inst,G ständig", QuantityKind::Length, d.wg / 1e3, both(|f| format!("w_inst,G = {} mm", f(d.wg)))),
        Outcome::length("w_inst_q", "w_inst,Q variable (7.2)", "w_inst,Q veränderlich (7.2)", d.wq, d.leff / div, both(|f| format!("w_inst,Q = {} mm ≤ L_eff/{} = {} mm", f(d.wq), f(div), f(d.leff / div)))),
    ])
}

/// 🧭 What the deflection diagram of T-61 needs: the instantaneous parts in mm, the combination factors, the camber and the two limits in mm; [`DeflectionProbe::at`] gives the final and net final deflection at another k_def.
#[derive(Clone, Copy, Debug)]
pub struct DeflectionProbe {
    pub w_g: f64,
    pub w_q: f64,
    pub w_q2: f64,
    pub psi_2: f64,
    pub psi_0_2: f64,
    pub psi_2_2: f64,
    pub k_def: f64,
    pub w_c: f64,
    pub limit_fin: f64,
    pub limit_net: f64,
}

impl DeflectionProbe {
    /// 🧭 w_fin = w_G(1 + k_def) + w_Q(1 + ψ₂ k_def) + w_Q2(ψ₀ + ψ₂ k_def) and w_net,fin = w_fin − w_c (EN 1995-1-1 2.2.3, 7.2) in mm.
    pub fn at(&self, k_def: f64) -> (f64, f64) {
        let fin = self.w_g * (1.0 + k_def) + self.w_q * (1.0 + self.psi_2 * k_def) + self.w_q2 * (self.psi_0_2 + self.psi_2_2 * k_def);
        (fin, fin - self.w_c)
    }
}

/// 🧭 The [`DeflectionProbe`] of a T-61 case; `k_def` is the larger of the input and Table 3.2 for the material and service class.
pub fn deflection_probe(c: &Case) -> Result<DeflectionProbe, Refusal> {
    let (d, row) = deflections(c)?;
    let k_def = match c.opt("k_def").filter(|_| c.opt("sc").is_none()) {
        Some(k) => k,
        None => {
            let sc = c.n("sc")? as u8;
            c.most("k_def", c.worse_material("material", product_key(row.product), |material| k_def_for(material, sc), f64::max).ok_or_else(|| Refusal::new("value.k-def-not-given", &["sc"], "The standard gives no k_def for this material in the entered service class", "Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_def an"))?)
        }
    };
    let w_q2 = c.n("w_q2")?;
    let second = |key: &str| if w_q2 == 0.0 { Ok(0.0) } else { c.n(key) };
    let div_net = limit_divisor(c, "limit_net_divisor", "ndp.en1995.w-fin-divisor")?;
    Ok(DeflectionProbe { w_g: d.wg, w_q: d.wq, w_q2, psi_2: if d.wq == 0.0 { 0.0 } else { c.psi_2()? }, psi_0_2: second("psi_0_2")?, psi_2_2: second("psi_2_2")?, k_def, w_c: c.n("w_c")?, limit_fin: d.leff / limit_divisor(c, "limit_fin_divisor", "ndp.en1995.w-fin-gross-divisor")?, limit_net: d.leff / div_net })
}

/// 📏 Final and net final deflection; a camber above w_fin leaves the beam hogging, and its size is compared with the same limit.
fn t61(c: &Case) -> R {
    let p = deflection_probe(c)?;
    let (w_fin, net) = p.at(p.k_def);
    Ok(vec![
        Outcome::length("w_fin", "Final deflection w_fin", "Enddurchbiegung w_fin", w_fin, p.limit_fin, both(|f| format!("w_fin = w_G(1+k_def) + w_Q(1+ψ₂k_def) = {} mm", f(w_fin)))),
        Outcome::length("w_net_fin", "Net final deflection w_net,fin (7.2)", "Netto-Enddurchbiegung w_net,fin (7.2)", net.abs(), p.limit_net, both(|f| format!("|w_net,fin| = |{} − w_c| = {} mm ≤ {} mm", f(w_fin), f(net.abs()), f(p.limit_net)))),
    ])
}

fn t62(c: &Case) -> R {
    let (l, q) = (c.n("l")?, c.n("load_g")?);
    let parts = components::parts_from(c)?;
    let k = c.n("k_ser")?;
    let g = gamma_beam(&parts, k, l);
    let w = 5.0 * q * l.powi(4) / (384.0 * g.ei_ef);
    let rigid = g.ei_rigid;
    let w0 = 5.0 * q * l.powi(4) / (384.0 * rigid);
    Ok(vec![
        Outcome::length("w_slip", "Deflection with slip (EI)_ef", "Durchbiegung mit Nachgiebigkeit (EI)_ef", w, l / limit_divisor(c, "limit_divisor", "ndp.en1995.w-inst-divisor")?, said(|f| format!("(EI)_ef = {} N·mm², w = {} mm (rigid {} mm)", f(g.ei_ef), f(w), f(w0)), |f| format!("(EI)_ef = {} N·mm², w = {} mm (starr {} mm)", f(g.ei_ef), f(w), f(w0)))),
        Outcome::info("slip_stiffness_ratio", "(EI)_ef/(EI)_rigid", "(EI)_ef/(EI)_starr", QuantityKind::Dimensionless, g.ei_ef / rigid.max(1.0), said(|f| format!("(EI)_ef/(EI)_rigid = {}", f(g.ei_ef / rigid.max(1.0))), |f| format!("(EI)_ef/(EI)_starr = {}", f(g.ei_ef / rigid.max(1.0))))),
    ])
}

/// 🌊 Fundamental floor frequency f₁ = π/(2ℓ²)·√((EI)_ℓ/m) (EN 1995-1-1 7.5), ℓ in m, (EI)_ℓ in N·m²/m, m in kg/m².
pub fn floor_f1(span: f64, ei_l: f64, mass: f64) -> f64 {
    PI / (2.0 * span * span) * (ei_l / mass).sqrt()
}

fn t63(c: &Case) -> R {
    let (l, ei, m) = (c.n("span_m")?, c.n("ei_l")?, c.n("mass_kg_m2")?);
    let f1 = floor_f1(l, ei, m);
    let lim = c.most("f1_limit", ndp_number("ndp.en1995.floor.f1-limit", c.annex));
    let mut out = vec![Outcome::ratio("f1", "Fundamental frequency f₁ ≥ limit (7.3.3)", "Eigenfrequenz f₁ ≥ Grenze (7.3.3)", lim, f1, said(|f| format!("f₁ = π/(2·{}²)·√({}/{}) = {} Hz, limit {} Hz", f(l), f(ei), f(m), f(f1), f(lim)), |f| format!("f₁ = π/(2·{}²)·√({}/{}) = {} Hz, Grenze {} Hz", f(l), f(ei), f(m), f(f1), f(lim))))];
    if c.de() && f1 >= lim && f1 < ndp_number("ndp.en1995.floor.na-de-additional-criterion", c.annex) {
        out.push(Outcome::info("additional_criterion", "6 Hz ≤ f₁ < 8 Hz: unit-load criterion T-64 mandatory", "6 Hz ≤ f₁ < 8 Hz: Einzellastkriterium T-64 erforderlich", QuantityKind::Dimensionless, 1.0, loc("NCI to 7.3.3", "NCI zu 7.3.3")));
    }
    Ok(out)
}

/// 📏 Deflection in mm of a floor strip under a point load F: w = F·ℓ³/(48·(EI)_ℓ·b_ef) with b_ef = min(b, ℓ/1.1·((EI)_b/(EI)_ℓ)^0.25) (ℓ, b in m).
pub fn unit_point_deflection(force: f64, span: f64, width: f64, ei_l: f64, ei_b: f64) -> f64 {
    let bef = width.min(span / 1.1 * (ei_b / ei_l).powf(0.25));
    force * span.powi(3) / (48.0 * ei_l * bef) * 1e3
}

fn t64(c: &Case) -> R {
    let force = c.o("force_n", 1000.0);
    let w = unit_point_deflection(force, c.n("span_m")?, c.n("width_m")?, c.n("ei_l")?, c.n("ei_b")?) * 1000.0 / force;
    let a = c.least("a_mm_per_kn", ndp_number("ndp.en1995.floor.unit-load-a", c.annex));
    Ok(vec![Outcome::ratio("w_unit", "Unit point load deflection w ≤ a (7.3.3)", "Verformung unter Einzellast w ≤ a (7.3.3)", w, a, said(|f| format!("w = {} mm per kN ≤ a = {}", f(w), f(a)), |f| format!("w = {} mm je kN ≤ a = {}", f(w), f(a))))])
}

/// 🌊 Velocity response v = 4(0.4 + 0.6·n₄₀)/(m·b·ℓ + 200) with n₄₀ = {[(40/f₁)² − 1]·(b/ℓ)⁴·(EI)_ℓ/(EI)_b}^0.25 (EN 1995-1-1 7.6, 7.7); zero modes for f₁ ≥ 40 Hz.
pub fn velocity_response(f1: f64, span: f64, width: f64, mass: f64, ei_l: f64, ei_b: f64) -> (f64, f64) {
    let n40 = (((40.0 / f1).powi(2) - 1.0).max(0.0) * (width / span).powi(4) * ei_l / ei_b).powf(0.25);
    (4.0 * (0.4 + 0.6 * n40) / (mass * width * span + 200.0), n40)
}

/// 🏢 Exact first frequency of a simply supported orthotropic floor plate without torsion, f₁ = π/2·√((EI)_ℓ/m)·√(1/ℓ⁴ + (EI)_b/((EI)_ℓ b⁴)) (ℓ span and b width in m, stiffnesses in N·m²/m, m in kg/m²); the mode is [`floor_plate_mode`].
pub fn floor_plate_f1(span: f64, width: f64, ei_l: f64, ei_b: f64, mass: f64) -> f64 {
    PI / 2.0 * (ei_l / mass).sqrt() * (span.powi(-4) + ei_b / ei_l * width.powi(-4)).sqrt()
}

/// 🏢 First mode shape sin(πx/ℓ)·sin(πy/b) of the floor plate at the plan point (x, y) in m, largest value 1.
pub fn floor_plate_mode(x: f64, y: f64, span: f64, width: f64) -> f64 {
    (PI * x / span).sin() * (PI * y / width).sin()
}

/// 🌡 Peak acceleration per unit impulse at the antinode in m/s² per N·s: the unit impulse velocity response v of 7.3.3 (with the beam frequency of the check) times the angular frequency 2π f₁ of the plate mode; the value at a plan point is this times |φ|.
pub fn floor_plate_peak_acceleration(span: f64, width: f64, ei_l: f64, ei_b: f64, mass: f64) -> f64 {
    let (v, _) = velocity_response(floor_f1(span, ei_l, mass), span, width, mass, ei_l, ei_b);
    2.0 * PI * floor_plate_f1(span, width, ei_l, ei_b, mass) * v
}

/// 🌊️ The base b of the velocity limit b^(f₁ζ−1) of a floor in the annex (EN 1995-1-1 7.3.3 (2)); Figure 7.2 pairs it with the unit load limit a, so it differs where a does.
pub fn velocity_base(annex: AnnexChoice) -> f64 {
    ndp_number("ndp.en1995.floor.velocity-b", annex)
}

/// 🌊️ The damping ratio ζ of a floor without an entered one (EN 1995-1-1 7.3.1 (3)).
pub fn floor_damping() -> f64 {
    ndp_common("ndp.en1995.floor.damping")
}

/// 🐢️ A floor whose velocity response the standard does not judge.
const SLOW_FLOOR: (&str, &str) = (
    "the floor has at most 8 Hz, and there the standard asks for a special investigation instead of this check (EN 1995-1-1 7.3.3 (1))",
    "die Decke hat höchstens 8 Hz, und dort verlangt die Norm statt dieses Nachweises eine besondere Untersuchung (EN 1995-1-1 7.3.3 (1))",
);

fn t65(c: &Case) -> R {
    let (l, bw, ei_l, ei_b, m, z) = (c.n("span_m")?, c.n("width_m")?, c.n("ei_l")?, c.n("ei_b")?, c.n("mass_kg_m2")?, c.n("zeta")?);
    let f1 = floor_f1(l, ei_l, m);
    let (v, n40) = velocity_response(f1, l, bw, m, ei_l, ei_b);
    let lim = c.o_most("b_vel", velocity_base(c.annex)).powf(f1 * z - 1.0);
    let slow = f1 <= ndp_number("ndp.en1995.floor.f1-limit", AnnexChoice::En);
    Ok(vec![Outcome::ratio("velocity", "Unit impulse velocity v ≤ b^(f₁ζ−1) (7.3.3)", "Einheitsimpuls-Geschwindigkeit v ≤ b^(f₁ζ−1) (7.3.3)", v * 1e3, lim * 1e3, said(|f| format!("f₁={} Hz n₄₀={} v={} m/(Ns²) limit {}", f(f1), f(n40), f(v), f(lim)), |f| format!("f₁={} Hz n₄₀={} v={} m/(Ns²), Grenze {}", f(f1), f(n40), f(v), f(lim)))).held(slow, SLOW_FLOOR)])
}

/// ⏳ Creep factor φ(t) = k_def (1 − e^(−t/τ)) of the deflection time curve; the end value φ(∞) = k_def is the normative one of EN 1995-1-1 2.3.2.2, the time constant τ is the registry value `ndp.en1995.creep.time-constant-years` (an own assumption: no standard gives the shape of the curve).
pub fn creep_factor(k_def: f64, years: f64) -> f64 {
    k_def * (1.0 - (-years.max(0.0) / ndp_common("ndp.en1995.creep.time-constant-years")).exp())
}

/// ⏳ Deflection at age `years` of a member with instantaneous permanent and variable parts: w(t) = w_G (1 + φ) + w_Q (1 + ψ₂ φ); at t = 0 the instantaneous sum, for t → ∞ the final deflection of 7.2 (2).
pub fn creep_deflection(w_g: f64, w_q: f64, psi_2: f64, k_def: f64, years: f64) -> f64 {
    let phi = creep_factor(k_def, years);
    w_g * (1.0 + phi) + w_q * (1.0 + psi_2 * phi)
}

/// 📏 Midspan deflection in m of a simply supported floor strip of width 1 m under the area load `q` in N/m²: 5 q ℓ⁴/(384 (EI)_ℓ) with (EI)_ℓ in N·m²/m.
pub fn floor_strip_deflection(q: f64, span: f64, ei_l: f64) -> f64 {
    5.0 * q * span.powi(4) / (384.0 * ei_l)
}

/// 🗂 Catalogue rows of the serviceability group.
pub const ENTRIES: &[Entry] = &[
    Entry { id: "T-60", part: "EN 1995-1-1", clause: "7.2", en: "Instantaneous deflection", de: "Anfangsdurchbiegung", inputs: &["class", "l", "b", "h", "load_case", "load_g", "load_q", "h_a", "h_b", "limit_divisor"], eval: t60 },
    Entry { id: "T-61", part: "EN 1995-1-1", clause: "7.2", en: "Final and net final deflection", de: "Enddurchbiegung und Netto-Enddurchbiegung", inputs: &["class", "sc", "l", "b", "h", "load_case", "load_g", "load_q", "category", "psi_2", "w_c", "w_q2", "psi_0_2", "psi_2_2", "h_a", "h_b", "limit_fin_divisor", "limit_net_divisor"], eval: t61 },
    Entry { id: "T-62", part: "EN 1995-1-1", clause: "7.2", en: "Slip contribution", de: "Nachgiebigkeit der Verbindung", inputs: &["l", "load_g", "k_ser", "a1", "i1", "e1", "h1", "a2", "i2", "e2", "h2", "a3", "i3", "e3", "h3", "s1", "s3", "limit_divisor"], eval: t62 },
    Entry { id: "T-63", part: "EN 1995-1-1", clause: "7.3.3", en: "Floor vibration frequency", de: "Eigenfrequenz der Decke", inputs: &["span_m", "ei_l", "mass_kg_m2", "f1_limit"], eval: t63 },
    Entry { id: "T-64", part: "EN 1995-1-1", clause: "7.3.3", en: "Unit point load deflection", de: "Verformung unter Einheitslast", inputs: &["span_m", "width_m", "ei_l", "ei_b", "force_n", "a_mm_per_kn"], eval: t64 },
    Entry { id: "T-65", part: "EN 1995-1-1", clause: "7.3.3", en: "Unit impulse velocity response", de: "Einheitsimpuls-Geschwindigkeitsantwort", inputs: &["span_m", "width_m", "ei_l", "ei_b", "mass_kg_m2", "zeta", "b_vel"], eval: t65 },
];
