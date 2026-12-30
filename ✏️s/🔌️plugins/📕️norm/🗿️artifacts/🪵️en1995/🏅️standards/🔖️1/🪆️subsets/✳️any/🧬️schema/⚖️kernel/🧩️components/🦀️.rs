//! 🧩️ Components and assemblies of EN 1995-1-1 chapter 9 and Annexes B and C as catalogue entries T-90 … T-98: γ-method, glued thin-web and thin-flange beams, spaced columns, diaphragms, trusses, bracing, CLT and the timber behaviour factor. Units: N, mm, N/mm². See [`super`].

use super::*;
use super::serviceability::limit_divisor;
use std::f64::consts::PI;

/// 🧱 One part of a mechanically jointed beam in the γ-method (Annex B): area, inertia, modulus, depth and fastener spacing to the web.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub a: f64,
    pub i: f64,
    pub e: f64,
    pub h: f64,
    pub s: f64,
}

/// 🧮 Result of the γ-method: γᵢ, distances aᵢ, (EI)_ef and the rigid (EI) with γ = 1.
#[derive(Clone, Copy, Debug)]
pub struct GammaOut {
    pub gamma: [f64; 3],
    pub a: [f64; 3],
    pub ei_ef: f64,
    pub ei_rigid: f64,
}

fn arrange(parts: &[Part]) -> [Part; 3] {
    let zero = Part { a: 0.0, i: 0.0, e: 0.0, h: 0.0, s: 1.0 };
    [parts[0], parts[1], parts.get(2).copied().unwrap_or(zero)]
}

fn gamma_with(p: &[Part; 3], g: [f64; 3]) -> ([f64; 3], f64) {
    let sum: f64 = (0..3).map(|i| g[i] * p[i].e * p[i].a).sum();
    let a2 = (g[0] * p[0].e * p[0].a * (p[0].h + p[1].h) - g[2] * p[2].e * p[2].a * (p[1].h + p[2].h)) / (2.0 * sum);
    let a = [(p[0].h + p[1].h) / 2.0 - a2, a2, (p[1].h + p[2].h) / 2.0 + a2];
    let ei = (0..3).map(|i| p[i].e * p[i].i + g[i] * p[i].e * p[i].a * a[i] * a[i]).sum();
    (a, ei)
}

/// 🧮 γ-method of EN 1995-1-1 Annex B for two or three parts (part 2 is the web, γ₂ = 1) under a sinusoidal load with slip modulus `k` per fastener row.
pub fn gamma_beam(parts: &[Part], k: f64, l: f64) -> GammaOut {
    let p = arrange(parts);
    let gi = |q: &Part| if q.a > 0.0 { 1.0 / (1.0 + PI * PI * q.e * q.a * q.s / (k * l * l)) } else { 0.0 };
    let gamma = [gi(&p[0]), 1.0, gi(&p[2])];
    let (a, ei_ef) = gamma_with(&p, gamma);
    let (_, ei_rigid) = gamma_with(&p, [1.0, 1.0, if p[2].a > 0.0 { 1.0 } else { 0.0 }]);
    GammaOut { gamma, a, ei_ef, ei_rigid }
}

/// 🏗️ Fibre stresses of one part of a jointed beam in N/mm², tension positive: at its top and its bottom face.
#[derive(Clone, Copy, Debug, Default)]
pub struct FibreStress {
    pub top: f64,
    pub bottom: f64,
}

/// 🏗️ Stresses and slip of a mechanically jointed beam under a sinusoidal load with the design moment `m` and shear `v` at the support (EN 1995-1-1 Annex B): part 1 on top, part 3 at the bottom, fibre stresses of every part, the fastener force of the interfaces of part 1 and 3 and the slip `F/K` they produce.
#[derive(Clone, Copy, Debug)]
pub struct JointProfile {
    pub gamma: [f64; 3],
    pub ei_ef: f64,
    pub fibres: [FibreStress; 3],
    pub fastener: [f64; 3],
    pub slip: [f64; 3],
}

impl JointProfile {
    /// 🏗️ Slip of the interface of part `i` (0 or 2) at `x` along the span `l`: V(x) follows cos(πx/l), so u(x) = u₀·|cos(πx/l)|.
    pub fn slip_at(&self, i: usize, x: f64, l: f64) -> f64 {
        self.slip[i] * (PI * x / l).cos().abs()
    }
}

/// 🏗️ The [`JointProfile`] of `parts` with slip modulus `k` per fastener row; with `rigid` the interfaces carry no slip (γ = 1) for the comparison. Part heights are measured on the neutral axis as in [`gamma_beam`]: the centroids lie at +a₁, −a₂, −a₃ from the neutral axis, so σ = −M·Eᵢ(γᵢ zᵢ ± hᵢ/2)/(EI)_ef.
pub fn joint_profile(parts: &[Part], k: f64, l: f64, m: f64, v: f64, rigid: bool) -> JointProfile {
    let p = arrange(parts);
    let g = gamma_beam(parts, k, l);
    let (gamma, a, ei) = if rigid {
        let unit = [1.0, 1.0, if p[2].a > 0.0 { 1.0 } else { 0.0 }];
        let (a, ei) = gamma_with(&p, unit);
        (unit, a, ei)
    } else {
        (g.gamma, g.a, g.ei_ef)
    };
    let z = [a[0], -a[1], -a[2]];
    let fibre = |i: usize| FibreStress { top: -m * p[i].e * (gamma[i] * z[i] + p[i].h / 2.0) / ei, bottom: -m * p[i].e * (gamma[i] * z[i] - p[i].h / 2.0) / ei };
    let force = |i: usize| gamma[i] * p[i].e * p[i].a * a[i] * p[i].s * v / ei;
    let fastener = [force(0), 0.0, force(2)];
    let slip = if rigid || k <= 0.0 { [0.0; 3] } else { [fastener[0].abs() / k, 0.0, fastener[2].abs() / k] };
    JointProfile { gamma, ei_ef: ei, fibres: [fibre(0), fibre(1), fibre(2)], fastener, slip }
}

/// 🏗️ The ultimate slip modulus K_u = 2/3 K_ser of EN 1995-1-1 2.2.2 (2) for the verifications at the ultimate limit state, K_ser being the modulus of the serviceability verifications (the same rule as the output `k_u` of T-83).
pub fn ultimate_slip_modulus(k_ser: f64) -> f64 {
    2.0 / 3.0 * k_ser
}

/// 🏗️ True when a part of modulus `e` in N/mm² is stiffer than every strength class of the tables, i.e. a mineral (concrete) flange of a timber-concrete composite beam and no timber part; used only to pick the material of the 3D picture.
pub fn is_mineral_part(e: f64) -> bool {
    strength_class_names().iter().filter_map(|n| strength_row(n)).all(|r| e > r.e_0_mean)
}

/// 🧱 Parts from the keys a1,i1,e1,h1,s1 / a2,i2,e2,h2 / a3,i3,e3,h3,s3 (part 3 optional).
pub fn parts_from(c: &Case) -> Result<Vec<Part>, Refusal> {
    let get = |n: u8, need_s: bool| -> Result<Part, Refusal> {
        Ok(Part { a: c.n(&format!("a{n}"))?, i: c.n(&format!("i{n}"))?, e: c.n(&format!("e{n}"))?, h: c.n(&format!("h{n}"))?, s: if need_s { c.n(&format!("s{n}"))? } else { 1.0 } })
    };
    let mut v = vec![get(1, true)?, get(2, false)?];
    if ["a3", "i3", "e3", "h3", "s3"].iter().any(|key| c.opt(key).is_some()) {
        v.push(get(3, true)?);
    }
    Ok(v)
}

fn t90(c: &Case) -> R {
    let parts = parts_from(c)?;
    let (k, l, mom, shear) = (c.n("k")?, c.n("l")?, c.n("m_d")?, c.n("v_d")?);
    let (g, uls) = (gamma_beam(&parts, k, l), gamma_beam(&parts, ultimate_slip_modulus(k), l));
    let p = arrange(&parts);
    let ei = g.ei_ef;
    let sig = |u: &GammaOut, i: usize| u.gamma[i] * p[i].e * u.a[i] * mom / u.ei_ef;
    let sigm = |u: &GammaOut, i: usize| 0.5 * p[i].e * p[i].h * mom / u.ei_ef;
    let softer = |u: f64, service: f64| if u > service { "K_u = 2/3 K" } else { "K" };
    let mut out = vec![Outcome::info("ei_ef", "Effective stiffness (EI)_ef", "Wirksame Biegesteifigkeit (EI)_ef", QuantityKind::Dimensionless, ei, both(|f| format!("γ₁={} γ₃={} a₁={} a₂={} a₃={} (EI)_ef={} N·mm²", f(g.gamma[0]), f(g.gamma[2]), f(g.a[0]), f(g.a[1]), f(g.a[2]), f(ei))))];
    for (i, key) in [(0usize, "1"), (1, "2"), (2, "3")] {
        let (axial, bending) = (format!("fd_a{key}"), format!("fd_m{key}"));
        if let Some([fd_a, fd_m]) = c.together([axial.as_str(), bending.as_str()])?.filter(|_| p[i].a > 0.0) {
            let used = |u: &GammaOut| sig(u, i).abs() / fd_a + sigm(u, i).abs() / fd_m;
            let (at, slip) = (if used(&uls) > used(&g) { &uls } else { &g }, softer(used(&uls), used(&g)));
            out.push(Outcome::ratio(&format!("fibre_{key}"), &format!("Part {key}: axial plus bending (B.3)"), &format!("Teil {key}: Normalkraft plus Biegung (B.3)"), used(at), 1.0, both(|f| format!("[{slip}] σ_{key}={} σ_m,{key}={}", f(sig(at, i)), f(sigm(at, i))))));
        }
    }
    if let Some(fv) = c.opt("fv_d_2") {
        let tau = |u: &GammaOut| (u.gamma[2] * p[2].e * p[2].a * u.a[2] / (p[1].a / p[1].h) + 0.5 * p[1].e * (p[1].h / 2.0 + u.a[1]).powi(2)) * shear / u.ei_ef;
        let (soft, stiff) = (tau(&uls), tau(&g));
        out.push(Outcome::stress("web_shear", "Web shear τ₂,max (Annex B)", "Stegschub τ₂,max", soft.max(stiff), fv, both(|f| format!("[{}] τ₂,max = (γ₃E₃A₃a₃/b₂ + E₂h²/2)·V/(EI)_ef = {} N/mm²", softer(soft, stiff), f(soft.max(stiff))))));
    }
    if shear > 0.0 {
        let u = joint_profile(&parts, k, l, mom, shear, false);
        out.push(Outcome::info("ei_ef_u", "Effective stiffness (EI)_ef with K_u = 2/3 K_ser", "Wirksame Biegesteifigkeit (EI)_ef mit K_u = 2/3 K_ser", QuantityKind::Dimensionless, uls.ei_ef, said(|f| format!("γ₁={} (EI)_ef,u={} N·mm² for the verifications at the ultimate limit state", f(uls.gamma[0]), f(uls.ei_ef)), |f| format!("γ₁={} (EI)_ef,u={} N·mm² für die Nachweise im Grenzzustand der Tragfähigkeit", f(uls.gamma[0]), f(uls.ei_ef)))));
        out.push(Outcome::info("slip_support", "Slip of the fasteners at the support u = F/K", "Schlupf der Verbindungsmittel am Auflager u = F/K", QuantityKind::Length, u.slip[0].max(u.slip[2]) / 1e3, said(|f| format!("u = {} mm at the support, zero at midspan", f(u.slip[0].max(u.slip[2]))), |f| format!("u = {} mm am Auflager, null in Feldmitte", f(u.slip[0].max(u.slip[2]))))));
    }
    out.push(Outcome::info("slip_efficiency", "Efficiency (EI)_ef / (EI) of the rigid composite", "Wirkungsgrad (EI)_ef / (EI) des starren Verbunds", QuantityKind::Dimensionless, g.ei_ef / g.ei_rigid, said(|f| format!("(EI)_ef/(EI)_rigid = {}", f(g.ei_ef / g.ei_rigid)), |f| format!("(EI)_ef/(EI)_starr = {}", f(g.ei_ef / g.ei_rigid)))));
    if let Some(q) = c.opt("q_d") {
        let w = 5.0 * q * l.powi(4) / (384.0 * ei);
        let (divisor, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| limit_divisor(c, "limit_divisor", "ndp.en1995.w-inst-divisor"));
        let divisor = divisor?;
        out.push(Outcome::length("deflection", "Deflection with slip, 5 q l⁴/(384 (EI)_ef)", "Durchbiegung mit Nachgiebigkeit, 5 q l⁴/(384 (EI)_ef)", w, l / divisor, said(|f| format!("w = {} mm, rigid {} mm", f(w), f(5.0 * q * l.powi(4) / (384.0 * g.ei_rigid))), |f| format!("w = {} mm, starr {} mm", f(w), f(5.0 * q * l.powi(4) / (384.0 * g.ei_rigid))))).citing(&reads));
    }
    for (i, key) in [(0usize, "1"), (2, "3")] {
        if let Some(rd) = c.opt(&format!("r_d{key}")) {
            let fi = g.gamma[i] * p[i].e * p[i].a * g.a[i] * p[i].s * shear / ei;
            out.push(Outcome::force(&format!("fastener_{key}"), &format!("Fastener load part {key}"), &format!("Verbindungsmittelkraft Teil {key}"), fi, rd, both(|f| format!("F_{key} = {} N", f(fi)))));
        }
    }
    Ok(out)
}

struct Thin {
    ei: f64,
    z: f64,
}

fn thin_i_section(bf: f64, hf: f64, bw: f64, hw: f64, n_web: f64) -> Thin {
    let z = (hw + hf) / 2.0;
    Thin { ei: 2.0 * (bf * hf.powi(3) / 12.0 + bf * hf * z * z) + n_web * bw * hw.powi(3) / 12.0, z }
}

/// 🏛️ The compression flange of a thin-webbed beam.
const FLANGE_HELD: (&str, &str) = (
    "this case has no spacing of lateral restraints, so the compression flange is assumed to be held laterally, k_c = 1",
    "dieser Fall enthält keinen Abstand seitlicher Halterungen, daher ist der Druckgurt als seitlich gehalten angesetzt, k_c = 1",
);

fn t91(c: &Case) -> R {
    let m = Mat::load(c)?;
    let (bf, hf, bw, hw) = (c.n("b_f")?, c.n("h_f")?, c.n("b_w")?, c.n("h_w")?);
    let nw = c.n("e_w")? / c.n("e_f")?;
    let t = thin_i_section(bf, hf, bw, hw, nw);
    let (mom, v) = (c.n("m_d")?, c.n("v_d")?);
    let s_f = bf * hf * t.z;
    let s_max = s_f + nw * bw * hw * hw / 8.0;
    let mean = mom * t.z / t.ei;
    let ext = mom * (hw / 2.0 + hf) / t.ei;
    let stocky = (35.0 * bw / hw).min(1.0);
    let fwv = stocky * c.n("f_v_web_d")?;
    let (slenderness, reads) = record_ndp_reads(|| ndp_common("ndp.en1995.web.slenderness"));
    let mut out = vec![
        Outcome::stress("flange_mean_c", "Flange mean stress (9.1.1)", "Mittlere Gurtspannung (9.1.1)", mean, m.fd(m.row.f_c_0_k).min(m.fd(m.row.f_t_0_k)), both(|f| format!("σ_f,mean = {} N/mm²", f(mean)))).held(mom > 0.0 && !c.opt("restrained").is_some_and(|held| held > 0.5), FLANGE_HELD),
        Outcome::stress("flange_max", "Flange extreme fibre stress (9.1.1)", "Gurtrandspannung (9.1.1)", ext, m.kh_bending(c, hf) * m.fd(m.row.f_m_k), both(|f| format!("σ_f,max = {} N/mm²", f(ext)))).held(mom > 0.0 && !c.opt("restrained").is_some_and(|held| held > 0.5), FLANGE_HELD),
        Outcome::stress("web_shear", "Web shear stress (9.1.1)", "Stegschubspannung (9.1.1)", v * s_max / (t.ei * bw), fwv, said(|f| format!("S_max = {} mm³, (EI) = {} N·mm², strength times min(1, 35 b_w/h_w) = {} against web buckling (9.9)", f(s_max), f(t.ei), f(stocky)), |f| format!("S_max = {} mm³, (EI) = {} N·mm², Festigkeit mal min(1; 35 b_w/h_w) = {} gegen Stegbeulen (9.9)", f(s_max), f(t.ei), f(stocky)))),
        Outcome::ratio("web_slenderness", &format!("Web slenderness h_w ≤ {slenderness} b_w"), &format!("Stegschlankheit h_w ≤ {} b_w", decimal_comma(slenderness)), hw, slenderness * bw, loc("web buckling limit", "Grenze gegen Stegbeulen")).citing(&reads),
    ];
    if let Some(fg) = c.opt("f_glue_d") {
        let even = (2.0 * bw / hf).min(1.0).powf(0.8);
        out.push(Outcome::stress("glue_line", "Glue line shear", "Klebfugenschub", v * s_f / (t.ei * c.n("b_glue")?), even * fg, said(|f| format!("τ_gl = V S_f/(I b_gl), strength times min(1, 4 b_ef/h_f)^0.8 = {} with b_ef = b_w/2 (9.10, 9.11)", f(even)), |f| format!("τ_gl = V S_f/(I b_gl), Festigkeit mal min(1; 4 b_ef/h_f)^0,8 = {} mit b_ef = b_w/2 (9.10, 9.11)", f(even)))));
    }
    out.push(Outcome::info("ei", "Section stiffness (EI)", "Querschnittssteifigkeit (EI)", QuantityKind::Dimensionless, t.ei, both(|f| format!("{} N·mm²", f(t.ei)))));
    Ok(out)
}

/// 🧮 Effective flange outstand in mm on each side of the web: half of the width min(0.1·ℓ, k·h_f) that EN 1995-1-1 9.1.2 Table 9.1 gives an I-section for both sides together (9.12), k = 20 in compression and 25 in tension, at most the outstand.
pub fn flange_outstand(span: f64, hf: f64, outstand: f64, compression: bool) -> f64 {
    (0.05 * span).min(if compression { 10.0 } else { 12.5 } * hf).min(outstand)
}

fn t92(c: &Case) -> R {
    let m = Mat::load(c)?;
    let (span, hf, bw, hw, out_w) = (c.n("l")?, c.n("h_f")?, c.n("b_w")?, c.n("h_w")?, c.n("outstand")?);
    let n = c.n("e_f")? / c.n("e_w")?;
    let mom = c.n("m_d")?;
    let bc = bw + 2.0 * flange_outstand(span, hf, out_w, true);
    let bt = bw + 2.0 * flange_outstand(span, hf, out_w, false);
    let comp_top = c.choice("flange_side", &["compression", "tension"])? == "compression";
    let bef = if comp_top { bc } else { bt };
    let af = n * bef * hf;
    let aw = bw * hw;
    let y_f = hw + hf / 2.0;
    let na = (af * y_f + aw * hw / 2.0) / (af + aw);
    let i = n * bef * hf.powi(3) / 12.0 + af * (y_f - na).powi(2) + bw * hw.powi(3) / 12.0 + aw * (hw / 2.0 - na).powi(2);
    let sf = n * mom * (y_f - na) / i;
    let sw = mom * na / i;
    let ffl = c.n("f_flange_d")?;
    Ok(vec![
        Outcome::info("b_ef", "Effective flange width b_ef", "Mitwirkende Gurtbreite b_ef", QuantityKind::Length, bef / 1e3, both(|f| format!("b_c,ef={} mm b_t,ef={} mm", f(bc), f(bt)))),
        Outcome::stress("flange", "Panel flange stress (9.1.2)", "Plattenspannung im Gurt (9.1.2)", sf.abs(), ffl, both(|f| format!("σ_f = {} N/mm², (EI)={}", f(sf), f(i)))),
        Outcome::stress("web_edge", "Web extreme fibre stress (9.1.2)", "Stegrandspannung (9.1.2)", sw.abs(), m.fd(m.row.f_t_0_k).min(m.fd(m.row.f_c_0_k)), both(|f| format!("σ_w = {} N/mm²", f(sw)))),
    ])
}

/// 🏛️ The axis a mechanically jointed column is not checked about.
const OTHER_AXIS: (&str, &str) = (
    "only the axis of the effective slenderness λ_ef is verified, the column is assumed to be held about the other one; verify that axis as design case T-20",
    "nur die Achse der wirksamen Schlankheit λ_ef ist nachgewiesen, der Stab ist um die andere als gehalten angesetzt; diese Achse als Einzelnachweis T-20 führen",
);

fn t93(c: &Case) -> R {
    let m = Mat::load(c)?;
    let (lef, i_tot, l1, i1, n) = (c.n("lef")?, c.n("i_tot")?, c.n("l1")?, c.n("i1")?, c.n("n_parts")?);
    let eta = match (c.opt("eta"), c.st("joint")) {
        (Some(eta), None) => eta,
        _ => c.most("eta", ndp_common(match c.choice("joint", &["nailed", "bolted", "glued", "connectors"])? {
            "glued" => "ndp.en1995.annex-c.eta.glued",
            "bolted" => "ndp.en1995.annex-c.eta.bolted",
            "connectors" => "ndp.en1995.annex-c.eta.connectors",
            _ => "ndp.en1995.annex-c.eta.nailed",
        })),
    };
    let lam = lef / i_tot;
    let lam1 = (l1 / i1).max(30.0);
    let lef_eff = (lam * lam + eta * n / 2.0 * lam1 * lam1).sqrt();
    let rel = lef_eff / PI * (m.row.f_c_0_k / m.row.e_0_05).sqrt();
    let kc = kc_factor(rel, if m.row.product == TimberProduct::Solid { 0.2 } else { 0.1 });
    let sc = c.n("n_c")? / c.n("area")?;
    Ok(vec![
        Outcome::info("lambda_ef", "Effective slenderness λ_ef", "Wirksamer Schlankheitsgrad λ_ef", QuantityKind::Dimensionless, lef_eff, said(|f| format!("λ_ef = √(λ² + η n/2 λ₁²) = {} with λ₁ ≥ 30, rigid λ = {}", f(lef_eff), f(lam)), |f| format!("λ_ef = √(λ² + η n/2 λ₁²) = {} mit λ₁ ≥ 30, starr λ = {}", f(lef_eff), f(lam)))),
        Outcome::info("lambda_rel", "Relative slenderness λ_rel,c", "Bezogener Schlankheitsgrad λ_rel,c", QuantityKind::Dimensionless, rel, both(|f| format!("λ_rel,c = {}", f(rel)))),
        Outcome::info("k_c", "Buckling factor k_c", "Knickbeiwert k_c", QuantityKind::Dimensionless, kc, both(|f| format!("k_c = {}", f(kc)))),
        Outcome::stress("spaced_column", "Mechanically jointed column (Annex C)", "Mechanisch verbundener Druckstab (Anhang C)", sc, kc * m.fd(m.row.f_c_0_k), both(|f| format!("η={} λ_ef={} λ_rel={} k_c={}", f(eta), f(lef_eff), f(rel), f(kc)))).held(sc > 0.0, OTHER_AXIS),
    ])
}

/// 🧮 Racking resistance per wall panel by Method A: F_i,v,Rd = F_f,Rd·b_i·c_i/s with c_i = 1 for b_i ≥ b₀ else b_i/b₀, b₀ the wall height h over the divisor of the registry; a panel narrower than h/4 does not count (EN 1995-1-1 9.2.4.2).
pub fn wall_panel_racking(ff_rd: f64, b_i: f64, h: f64, s: f64) -> f64 {
    let b0 = h / ndp_common("ndp.en1995.racking.b0-divisor");
    if b_i < 0.25 * h { 0.0 } else { ff_rd * b_i * (b_i / b0).min(1.0) / s }
}

/// 🧮 Method factor of the wall racking resistance: 1 for Method A, the entered k_d·k_q·k_n·k_op for Method B (EN 1995-1-1 9.2.4.3).
pub fn racking_factor(c: &Case) -> Result<f64, Refusal> {
    Ok(if c.choice("method", &["A", "B"])? == "B" { c.n("k_d")? * c.n("k_q")? * c.n("k_n")? * c.n("k_op")? } else { 1.0 })
}

fn t94(c: &Case) -> R {
    let mut out = Vec::new();
    if ["f_v_ed", "f_f_rd", "r_hold_down"].iter().any(|key| c.opt(key).is_some()) {
        let (ff, bi, h, s) = (c.n("f_f_rd")?, c.n("b_i")?, c.n("h")?, c.n("s")?);
        let kk = racking_factor(c)?;
        let (panel, reads) = record_ndp_reads(|| wall_panel_racking(ff, bi, h, s));
        let fi = kk * c.n("n_panels")? * panel;
        if c.opt("f_v_ed").is_some() || c.opt("r_hold_down").is_some() {
            let fed = c.n("f_v_ed")?;
            let (method, narrow) = (input_choice_label("method", c.s("method")?), bi < 0.25 * h);
            out.push(Outcome::force("racking", "Wall racking resistance (9.2.4)", "Wandscheibentragfähigkeit (9.2.4)", fed, fi, said(|f| format!("{}: ΣF_i,v,Rd = {} N{}", method.en, f(fi), if narrow { "; panels narrower than h/4 do not count" } else { "" }), |f| format!("{}: ΣF_i,v,Rd = {} N{}", method.de, f(fi), if narrow { "; Tafeln schmaler als h/4 zählen nicht" } else { "" }))).citing(&reads));
            if let Some(hd) = c.opt("r_hold_down") {
                let q = c.n("q_v")?;
                let ft = fed * h / bi - q * bi / 2.0;
                out.push(Outcome::force("hold_down", "Hold-down tension", "Zuganker", ft.max(0.0), hd, both(|f| format!("F_t,Ed = F h/b − q b/2 = {} N, q = {} N/mm", f(ft), f(q)))));
            }
        }
    }
    if ["f_d", "l_dia", "q_v_rd", "m_dia", "b_dia", "n_chord_rd"].iter().any(|key| c.opt(key).is_some()) {
        let fd = c.n("f_d")?;
        let (l, q_rd) = (c.n("l_dia")?, c.n("q_v_rd")?);
        let q = fd / l;
        out.push(Outcome::force("diaphragm_shear", "Diaphragm shear flow (9.2.3)", "Schubfluss der Scheibe (9.2.3)", q, q_rd, both(|f| format!("q_v,Ed = {} N/mm", f(q)))));
        if let Some([mom, b, nrd]) = c.together(["m_dia", "b_dia", "n_chord_rd"])? {
            out.push(Outcome::force("chord", "Chord force", "Gurtkraft", mom / b, nrd, loc("N = M/b", "N = M/b")));
        }
    }
    if out.is_empty() {
        return Err(Refusal::new("input.missing-any", &["f_f_rd", "b_i", "h", "s", "f_d", "l_dia", "q_v_rd"], "For a wall, enter the fastener capacity, the panel width, the height and the fastener spacing; for a floor or roof, enter the diaphragm force, length and shear capacity", "Für eine Wand die Tragfähigkeit des Verbindungsmittels, die Tafelbreite, die Höhe und den Verbindungsmittelabstand angeben; für eine Decke oder ein Dach Scheibenkraft, Scheibenlänge und Schubtragfähigkeit"));
    }
    Ok(out)
}

/// 🧮 Stabilising load of a series of compression members q_d = k_l·N_d/(k_f,3·l) in N/m with k_l = min(1, √(15/l)), l in m, `n` the number of members to be braced and `nd` the design compression force N_d of each member (EN 1995-1-1 9.2.5.3(1), Expressions 9.37 and 9.38); k_f,3 (30 recommended) and the constant 15 are registry rows `ndp.en1995.bracing.*`, unverified for the DE annex. The single-member force F_d = N_d/k_f,1 (50, solid) or N_d/k_f,2 (80, glulam and LVL) is 9.2.5.2(3), Expression 9.35.
pub fn bracing_qd(n: f64, nd: f64, l_m: f64) -> f64 {
    (ndp_common("ndp.en1995.bracing.kl-reference-length") / l_m).sqrt().min(1.0) * n * nd / (ndp_common("ndp.en1995.bracing.stabilising-divisor") * l_m)
}

fn t95(c: &Case) -> R {
    let (n, nd, l) = (c.n("n_braced")?, c.n("n_d")?, c.n("l_m")?);
    let qd = bracing_qd(n, nd, l);
    let fd = nd / ndp_common(if c.choice("product", &["solid", "glulam", "lvl", "clt"])? == "solid" { "ndp.en1995.bracing.force-divisor-solid" } else { "ndp.en1995.bracing.force-divisor-engineered" });
    let mut out = vec![
        Outcome::info("q_d", "Stabilising load q_d", "Stabilisierungslast q_d", QuantityKind::Dimensionless, qd, both(|f| format!("q_d = k_l n N_d/(k_f,3 l) = {} N/m", f(qd)))),
        Outcome::info("f_d", "Stabilising force F_d", "Stabilisierungskraft F_d", QuantityKind::Force, fd, both(|f| format!("F_d = {} N", f(fd)))),
    ];
    if let Some(r) = c.opt("q_rd") {
        out.push(Outcome::ratio("bracing_capacity", "Bracing system capacity", "Tragfähigkeit des Aussteifungssystems", qd, r, loc("q_d ≤ q_Rd (N/m)", "q_d ≤ q_Rd (N/m)")));
    }
    Ok(out)
}

/// 🪢 T-96 bracing force ΣF_d = q_d·l and the horizontal deflection of the bracing system F/k_br against l/500 (EN 1995-1-1 9.2.5.3(2)); `k_br` is the lateral stiffness of the whole bracing system for the resultant ΣF_d, the clause names no spring layout.
fn t96(c: &Case) -> R {
    let (n, nd, l) = (c.n("n_braced")?, c.n("n_d")?, c.n("l_m")?);
    let fd = bracing_qd(n, nd, l) * l;
    let mut out = vec![Outcome::force("bracing_force", "Bracing force", "Aussteifungskraft", fd, c.n("f_rd")?, both(|f| format!("ΣF_d = q_d·l = {} N", f(fd))))];
    if let Some(k) = c.opt("k_br") {
        out.push(Outcome::length("bracing_deflection", "Bracing deflection ≤ L/500", "Aussteifungsverformung ≤ L/500", fd / k, l * 1e3 / ndp_common("ndp.en1995.bracing.deflection-limit-divisor"), both(|f| format!("δ = F/k = {} mm", f(fd / k)))));
    }
    Ok(out)
}

/// 🧮 γ-method for symmetric CLT per metre width: returns (EI_ef, γ per layer, centre distance per layer) in N·mm² per mm... layers `(thickness, longitudinal)`, E and rolling shear modulus in N/mm², span in mm.
pub fn clt_gamma(layers: &[(f64, bool)], e: f64, g_r: f64, span: f64) -> (f64, Vec<f64>, Vec<f64>) {
    let n = layers.len();
    let total: f64 = layers.iter().map(|l| l.0).sum();
    let mut z = Vec::new();
    let mut acc = 0.0;
    for l in layers {
        z.push(acc + l.0 / 2.0 - total / 2.0);
        acc += l.0;
    }
    let mid = (n - 1) as f64 / 2.0;
    let mut gam = vec![0.0; n];
    for i in 0..n {
        if !layers[i].1 {
            continue;
        }
        let (lo, hi) = ((i as f64).min(mid) as usize, (i as f64).max(mid) as usize);
        let mut d = 0.0;
        for k in lo..=hi {
            if k != i && !layers[k].1 {
                d += if k as f64 == mid { layers[k].0 / 2.0 } else { layers[k].0 };
            }
        }
        gam[i] = if d == 0.0 { 1.0 } else { 1.0 / (1.0 + PI * PI * e * layers[i].0 * d / (g_r * span * span)) };
    }
    let ei = (0..n).filter(|&i| layers[i].1).map(|i| e * layers[i].0.powi(3) / 12.0 + gam[i] * e * layers[i].0 * z[i] * z[i]).sum();
    (ei, gam, z)
}

/// 🥪️ A lay-up without a plane of symmetry.
const LOPSIDED: (&str, &str) = (
    "the γ-method of this program needs a lay-up with an odd number of layers symmetric about its middle; the stiffness of another one is too large",
    "das γ-Verfahren dieses Programms braucht einen zur Mitte symmetrischen Aufbau mit ungerader Lagenzahl; für einen anderen ist die Steifigkeit zu groß",
);

fn t97(c: &Case) -> R {
    let n = c.n("n_layers")? as usize;
    if n == 0 {
        return Err(Refusal::out_of_range("n_layers", 1.0..));
    }
    let mut layers = Vec::new();
    for k in 1..=n {
        layers.push((c.n(&format!("t{k}"))?, c.n(&format!("o{k}"))? > 0.5));
    }
    let row = strength_row(c.s("class")?).ok_or_else(|| Refusal::new("value.lamination-class", &["class"], "The strength class of the laminations does not exist{offers}", "Die Festigkeitsklasse der Lamellen gibt es nicht{offers}"))?;
    let kmod = entered_kmod(c, |duration, sc| k_mod_for("clt", sc, duration))?;
    let gm = c.o_most("gamma_m", gamma_m_for(c.annex, "clt", false).unwrap_or(f64::NAN));
    let g_r = c.n("g_r")?;
    let span = c.n("l")?;
    let (ei, gam, z) = clt_gamma(&layers, row.e_0_mean, g_r, span);
    let (mom, v) = (c.n("m_d")?, c.n("v_d")?);
    let total: f64 = layers.iter().map(|l| l.0).sum();
    let mut smax: f64 = 0.0;
    for i in 0..n {
        if layers[i].1 {
            smax = smax.max(row.e_0_mean * (gam[i] * z[i].abs() + layers[i].0 / 2.0) * mom / ei);
        }
    }
    let mut static_moment = 0.0;
    let mut tau_r: f64 = 0.0;
    for i in 0..n {
        if layers[i].1 {
            static_moment += gam[i] * row.e_0_mean * layers[i].0 * z[i];
        }
        if z[i] <= 0.0 && !layers[i].1 {
            tau_r = tau_r.max(v * static_moment.abs() / ei);
        }
    }
    let mut out = vec![
        Outcome::info("ei_ef", "Effective bending stiffness per mm width", "Wirksame Biegesteifigkeit je mm Breite", QuantityKind::Dimensionless, ei, both(|f| format!("(EI)_ef = {} N·mm²/mm, G_R = {} N/mm², γ = [{}]", f(ei), f(g_r), gam.iter().map(|g| f(*g)).collect::<Vec<_>>().join("; ")))),
        Outcome::stress("bending", "Outer layer bending stress", "Randspannung Decklage", smax, kmod * row.f_m_k / gm, both(|f| format!("σ = {} N/mm²", f(smax)))),
        Outcome::stress("rolling_shear", "Rolling shear in cross layers", "Rollschub in Querlagen", tau_r, kmod * c.n("f_r_k")? / gm, both(|f| format!("τ_R = {} N/mm²", f(tau_r)))),
        Outcome::stress("gross_shear", "Gross shear", "Brutto-Schub", 1.5 * v / total, kmod * c.n("f_v_clt_k")? / gm, loc("τ = 1.5 V/h", "τ = 1,5 V/h")),
    ];
    if let Some(q) = c.opt("q_k") {
        let w = 5.0 * q * span.powi(4) / (384.0 * ei);
        out.push(Outcome::length("deflection", "CLT deflection", "BSP-Durchbiegung", w, span / limit_divisor(c, "limit_divisor", "ndp.en1995.w-inst-divisor")?, both(|f| format!("w = {} mm", f(w)))));
    }
    let mirrored = n % 2 == 1 && layers.iter().zip(layers.iter().rev()).all(|(a, b)| (a.0 - b.0).abs() < 1e-9 && a.1 == b.1);
    Ok(out.into_iter().map(|row| if row.mode == Mode::Limit { row.held(!mirrored, LOPSIDED) } else { row }).collect())
}

fn t98(c: &Case) -> R {
    let system = c.s("system")?;
    let class = c.choice("ductility", &["DCL", "DCM", "DCH"])?;
    let table: &[(&str, [f64; 3])] = &[("portal_dowelled", [1.5, 2.5, 4.0]), ("nailed_wall", [1.5, 3.0, 5.0]), ("glued_wall", [1.5, 2.0, 2.0]), ("truss_nailed", [1.5, 2.0, 3.0]), ("cantilever", [1.5, 2.0, 2.0])];
    let q = table.iter().find(|r| r.0 == system).map(|r| r.1[match class { "DCL" => 0, "DCM" => 1, _ => 2 }]).ok_or_else(|| Refusal::not_offered("system", system))?;
    Ok(vec![Outcome::info("q", "Behaviour factor q (EN 1998-1 Table 8.1)", "Verhaltensbeiwert q (EN 1998-1 Tabelle 8.1)", QuantityKind::Dimensionless, q, said(|f| format!("q({}, {class}) = {}; k_mod for instantaneous load duration", input_choice_label("system", system).en, f(q)), |f| format!("q({}, {class}) = {}; k_mod für die Lasteinwirkungsdauer sehr kurz", input_choice_label("system", system).de, f(q))))])
}

/// 🗂 Catalogue rows of the component group.
pub const ENTRIES: &[Entry] = &[
    Entry { id: "T-90", part: "EN 1995-1-1", clause: "B", en: "Mechanically jointed beams (γ-method)", de: "Nachgiebig verbundene Biegeträger (γ-Verfahren)", inputs: &["a1", "i1", "e1", "h1", "s1", "a2", "i2", "e2", "h2", "a3", "i3", "e3", "h3", "s3", "k", "l", "m_d", "v_d", "q_d", "fd_a1", "fd_m1", "fd_a2", "fd_m2", "fd_a3", "fd_m3", "fv_d_2", "r_d1", "r_d3", "limit_divisor"], eval: t90 },
    Entry { id: "T-91", part: "EN 1995-1-1", clause: "9.1.1", en: "Glued thin-webbed beams", de: "Geklebte Träger mit dünnem Steg", inputs: &["class", "b_f", "h_f", "b_w", "h_w", "e_f", "e_w", "m_d", "v_d", "f_glue_d", "sc", "duration", "f_v_web_d", "b_glue", "restrained", "situation"], eval: t91 },
    Entry { id: "T-92", part: "EN 1995-1-1", clause: "9.1.2", en: "Glued thin-flanged beams", de: "Geklebte Träger mit dünnem Gurt", inputs: &["class", "l", "h_f", "b_w", "h_w", "outstand", "e_f", "e_w", "m_d", "f_flange_d", "sc", "duration", "flange_side", "situation"], eval: t92 },
    Entry { id: "T-93", part: "EN 1995-1-1", clause: "C", en: "Mechanically jointed columns", de: "Mechanisch verbundene Druckstäbe", inputs: &["class", "lef", "i_tot", "l1", "i1", "n_parts", "joint", "n_c", "area", "sc", "duration", "situation"], eval: t93 },
    Entry { id: "T-94", part: "EN 1995-1-1", clause: "9.2.4", en: "Roof, floor and wall diaphragms", de: "Dach-, Decken- und Wandscheiben", inputs: &["f_f_rd", "b_i", "h", "s", "n_panels", "method", "f_v_ed", "r_hold_down", "f_d", "l_dia", "q_v_rd", "k_d", "k_q", "k_n", "k_op", "q_v", "m_dia", "b_dia", "n_chord_rd"], eval: t94 },
    Entry { id: "T-95", part: "EN 1995-1-1", clause: "9.2.5", en: "Trusses and stabilising loads", de: "Fachwerkträger und Stabilisierungslasten", inputs: &["n_braced", "n_d", "l_m", "product", "q_rd", "kind", "span", "height", "bays", "chord_b", "chord_h", "web_b", "web_h"], eval: t95 },
    Entry { id: "T-96", part: "EN 1995-1-1", clause: "9.2.5", en: "Bracing systems and restraints", de: "Aussteifungssysteme und Halterungen", inputs: &["n_braced", "n_d", "l_m", "f_rd", "k_br", "kind", "spacing", "member_b", "member_h", "brace_b", "brace_h"], eval: t96 },
    Entry { id: "T-97", part: "EN 1995-1-1", clause: "Annex CLT", en: "Cross-laminated timber", de: "Brettsperrholz", inputs: &["n_layers", "t1", "o1", "l", "m_d", "v_d", "q_k", "class", "sc", "duration", "g_r", "t2", "o2", "t3", "o3", "t4", "o4", "t5", "o5", "t6", "o6", "t7", "o7", "f_r_k", "f_v_clt_k", "limit_divisor", "t8", "o8", "t9", "o9"], eval: t97 },
    Entry { id: "T-98", part: "EN 1998-1", clause: "8", en: "Timber behaviour factor q", de: "Verhaltensbeiwert q für Holz", inputs: &["system", "ductility"], eval: t98 },
];
