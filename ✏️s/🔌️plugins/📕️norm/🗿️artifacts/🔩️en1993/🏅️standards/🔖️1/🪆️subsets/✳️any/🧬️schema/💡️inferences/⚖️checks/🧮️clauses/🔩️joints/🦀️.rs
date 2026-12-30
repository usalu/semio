//! 🔩️ EN 1993-1-8 fasteners, welds and component method (mm, N, MPa, Nmm). See [EN 1993-1-8](https://eurocodes.jrc.ec.europa.eu/).

use std::f64::consts::PI;

/// 🔖️ Number of the registry row `ndp.en1993.1-8.<key>`.
fn row(key: &str) -> f64 {
    semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1993.1-8.{key}"))
}

/// 🔖️ Key of a bolt class in the rows `3.1.f-yb.*` and `3.1.f-ub.*` (Table 3.1); an unknown class takes 8.8.
fn class_key(class: &str) -> &'static str {
    match class {
        "4.6" => "4-6",
        "4.8" => "4-8",
        "5.6" => "5-6",
        "5.8" => "5-8",
        "6.8" => "6-8",
        "10.9" => "10-9",
        _ => "8-8",
    }
}

/// 🔖️ Whether Table 3.1 has the bolt class.
pub fn known_bolt_class(class: &str) -> bool {
    class == "8.8" || class_key(class) != "8-8"
}

pub fn bolt_fyb(class: &str) -> f64 {
    row(&format!("3.1.f-yb.{}", class_key(class)))
}

pub fn bolt_fub(class: &str) -> f64 {
    row(&format!("3.1.f-ub.{}", class_key(class)))
}

/// 🔩️ Tensile stress areas A_s (mm²) of the standard bolt diameters (mm).
const STRESS_AREAS: [(f64, f64); 11] = [(12.0, 84.3), (14.0, 115.0), (16.0, 157.0), (18.0, 192.0), (20.0, 245.0), (22.0, 303.0), (24.0, 353.0), (27.0, 459.0), (30.0, 561.0), (33.0, 694.0), (36.0, 817.0)];

fn standard_stress_area(d: f64) -> Option<f64> {
    STRESS_AREAS.iter().find(|(size, _)| (d - size).abs() < 1e-6).map(|(_, area)| *area)
}

/// 🔖️ Whether the diameter `d` (mm) is a standard size with a tabulated stress area.
pub fn known_bolt_size(d: f64) -> bool {
    standard_stress_area(d).is_some()
}

/// 🔩️ Tensile stress area of a bolt; a diameter without a tabulated area takes the thread core of an assumed pitch 0.15 d, which a check may only show as open (see `stand_ins`).
pub fn bolt_as(d: f64) -> f64 {
    standard_stress_area(d).unwrap_or_else(|| PI / 4.0 * (d - 0.9382 * (d * 0.15)).powi(2))
}

pub fn hole_diameter(d: f64) -> f64 {
    if d <= 14.0 { d + 1.0 } else if d <= 24.0 { d + 2.0 } else { d + 3.0 }
}

pub fn alpha_v(class: &str, thread_in_shear_plane: bool) -> f64 {
    let brittle = thread_in_shear_plane && !matches!(class, "4.6" | "5.6" | "8.8");
    row(if brittle { "3.6.alpha-v.brittle" } else { "3.6.alpha-v" })
}

pub fn fv_rd(class: &str, d: f64, thread_in_plane: bool, gm2: f64) -> f64 {
    let area = if thread_in_plane { bolt_as(d) } else { PI * d * d / 4.0 };
    alpha_v(class, thread_in_plane) * bolt_fub(class) * area / gm2
}

pub fn beta_lf(lj: f64, d: f64) -> f64 {
    if lj <= 15.0 * d { 1.0 } else { (1.0 - (lj - 15.0 * d) / (200.0 * d)).clamp(0.75, 1.0) }
}

pub fn beta_packing(d: f64, tp: f64) -> f64 {
    (9.0 * d / (8.0 * d + 3.0 * tp)).min(1.0)
}

pub fn alpha_b(end_bolt: bool, e1: f64, p1: f64, d0: f64, fub: f64, fu: f64) -> f64 {
    let ad = if end_bolt { e1 / (3.0 * d0) } else { p1 / (3.0 * d0) - inner_bolt_constant() };
    ad.min(fub / fu).min(1.0)
}

pub fn k1_bearing(edge_bolt: bool, e2: f64, p2: f64, d0: f64) -> f64 {
    let constant = row("3.6.bearing.k1-constant");
    let inner = (row("3.6.bearing.k1-inner") * p2 / d0 - constant).min(row("3.6.bearing.k1-cap"));
    if edge_bolt { (row("3.6.bearing.k1-edge") * e2 / d0 - constant).min(inner) } else { inner }
}

/// 🔩️ k_1 of an edge bolt in a single line across the load, without the p_2 term (Table 3.4).
pub fn k1_edge(e2: f64, d0: f64) -> f64 {
    (row("3.6.bearing.k1-edge") * e2 / d0 - row("3.6.bearing.k1-constant")).min(row("3.6.bearing.k1-cap"))
}

/// 🔩️ k_2 of F_t,Rd of a bolt that is not countersunk (Table 3.4) from `3.6.k2`.
pub fn k2() -> f64 {
    row("3.6.k2")
}

pub fn fb_rd(k1: f64, alpha_b: f64, fu: f64, d: f64, t: f64, gm2: f64, hole_factor: f64) -> f64 {
    hole_factor * k1 * alpha_b * fu * d * t / gm2
}

pub fn hole_bearing_factor(oversize: bool, slotted: bool) -> f64 {
    if slotted { 0.6 } else if oversize { 0.8 } else { 1.0 }
}

pub fn ft_rd(class: &str, d: f64, countersunk: bool, gm2: f64) -> f64 {
    row(if countersunk { "3.6.k2.countersunk" } else { "3.6.k2" }) * bolt_fub(class) * bolt_as(d) / gm2
}

pub fn bp_rd(dm: f64, tp: f64, fu: f64, gm2: f64) -> f64 {
    row("3.6.punching") * PI * dm * tp * fu / gm2
}

/// 🔩️ Divisor of the tension term in the shear/tension interaction of Table 3.4 from `3.6.interaction`.
pub fn interaction_divisor() -> f64 {
    row("3.6.interaction")
}

/// 🔧️ Factor of the σ⊥ limit of the directional method from `4.5.normal-stress`.
pub fn normal_stress_factor() -> f64 {
    row("4.5.normal-stress")
}

/// 🔩️ Constant subtracted from p_1/(3 d_0) in α_d of inner bolts (Table 3.4) from `3.6.bearing.inner-constant`.
pub fn inner_bolt_constant() -> f64 {
    row("3.6.bearing.inner-constant")
}

/// 🔩️ Table 3.4 shear/tension interaction as one utilisation, max with the tension-only ratio.
pub fn shear_tension_utilisation(fv_ed: f64, fv_rd: f64, ft_ed: f64, ft_rd: f64) -> f64 {
    (fv_ed / fv_rd + ft_ed / (interaction_divisor() * ft_rd)).max(ft_ed / ft_rd)
}

pub fn fp_c(class: &str, d: f64) -> f64 {
    row("3.9.preload") * bolt_fub(class) * bolt_as(d)
}

/// 🔩️ Slip factor of friction surfaces of class A, the largest of Table 3.7.
pub fn mu_class_a() -> f64 {
    row("3.9.mu.a")
}

/// 🔩️ Share of the bolt tension that reduces the clamping force (§3.9.2).
pub fn tension_relief() -> f64 {
    row("3.9.tension-relief")
}

/// 🔩️ Preload left for friction under the tension `ft_ed` (§3.9.2), both of the whole joint; none is left when the tension takes all of it.
pub fn clamping_force(preload: f64, ft_ed: f64) -> f64 {
    (preload - tension_relief() * ft_ed.max(0.0)).max(0.0)
}

/// 🔩️ F_s,Rd = k_s n μ F/γ_M3 of the clamping force `clamping` (§3.9).
pub fn slip_resistance(ks: f64, surfaces: f64, mu: f64, clamping: f64, gm3: f64) -> f64 {
    ks * surfaces * mu * clamping / gm3
}

pub fn block_tearing(fu: f64, fy: f64, a_nt: f64, a_nv: f64, concentric: bool, gm0: f64, gm2: f64) -> f64 {
    (if concentric { 1.0 } else { 0.5 }) * fu * a_nt / gm2 + fy * a_nv / (3.0_f64.sqrt() * gm0)
}

pub fn angle_beta(n_bolts: usize, p1: f64, d0: f64) -> f64 {
    let (b_lo, b_hi, pitch) = (row(if n_bolts == 2 { "3.10.3.beta-2.short" } else { "3.10.3.beta-3.short" }), row("3.10.3.beta.long"), row("3.10.3.pitch"));
    b_lo + ((p1 - pitch * d0) / (pitch * d0)).clamp(0.0, 1.0) * (b_hi - b_lo)
}

pub fn angle_net_resistance(n_bolts: usize, p1: f64, d0: f64, a_net: f64, e2: f64, t: f64, fu: f64, gm2: f64) -> f64 {
    if n_bolts == 1 { 2.0 * (e2 - 0.5 * d0) * t * fu / gm2 } else { angle_beta(n_bolts, p1, d0) * a_net * fu / gm2 }
}

pub struct SpacingCheck {
    pub name: &'static str,
    pub value: f64,
    pub limit: f64,
    pub is_minimum: bool,
    pub ok: bool,
    pub rows: Vec<&'static str>,
}

/// 📏️ Table 3.3 minimum and maximum end/edge distances and spacings (steel not exposed), each with the registry rows of its limit.
pub fn spacing_checks(e1: f64, e2: f64, p1: f64, p2: f64, d0: f64, t: f64) -> Vec<SpacingCheck> {
    let mut v = Vec::new();
    let mut add = |name: &'static str, value: f64, limit: &dyn Fn() -> f64, is_min: bool| {
        let (limit, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(limit);
        let ok = if is_min { value >= limit } else { value <= limit };
        v.push(SpacingCheck { name, value, limit, is_minimum: is_min, ok, rows });
    };
    let e_max = || row("3.5.e-max.t-factor") * t + row("3.5.e-max.constant");
    let p_max = || (row("3.5.p-max.t-factor") * t).min(row("3.5.p-max.cap"));
    add("e1,min", e1, &|| row("3.5.e1-min") * d0, true);
    add("e2,min", e2, &|| row("3.5.e2-min") * d0, true);
    add("p1,min", p1, &|| row("3.5.p1-min") * d0, true);
    add("p2,min", p2, &|| row("3.5.p2-min") * d0, true);
    add("e1,max", e1, &e_max, false);
    add("e2,max", e2, &e_max, false);
    add("p1,max", p1, &p_max, false);
    add("p2,max", p2, &p_max, false);
    v
}

/// 🔩️ Elastic bolt-group shear on bolt `i` from centroid-relative coordinates, force (fx, fy) and moment about the centroid.
pub fn bolt_group_force(points: &[(f64, f64)], fx: f64, fy: f64, mz: f64, i: usize) -> f64 {
    let n = points.len() as f64;
    let ip: f64 = points.iter().map(|(x, y)| x * x + y * y).sum();
    let (x, y) = points[i];
    let k = if ip > 0.0 { mz / ip } else { 0.0 };
    let rx = fx / n - k * y;
    let ry = fy / n + k * x;
    (rx * rx + ry * ry).sqrt()
}

/// 🔖️ Key of a steel grade in the rows `4.5.beta-w.*` (Table 4.1); a grade without a row takes S460.
fn weld_key(grade: &str) -> &'static str {
    match grade {
        "S235" | "S235W" => "4.5.beta-w.s235",
        "S275" | "S275N" | "S275NL" | "S275M" | "S275ML" => "4.5.beta-w.s275",
        "S355" | "S355W" | "S355N" | "S355NL" | "S355M" | "S355ML" => "4.5.beta-w.s355",
        "S420N" | "S420NL" | "S420M" | "S420ML" | "S420" => "4.5.beta-w.s420",
        _ => "4.5.beta-w.s460",
    }
}

/// 🔖️ Whether Table 4.1 has the steel grade.
pub fn known_weld_grade(grade: &str) -> bool {
    grade.starts_with("S460") || weld_key(grade) != "4.5.beta-w.s460"
}

pub fn beta_w(grade: &str) -> f64 {
    row(weld_key(grade))
}

pub fn fvw_d(fu: f64, beta_w: f64, gm2: f64) -> f64 {
    fu / (3.0_f64.sqrt() * beta_w * gm2)
}

/// 🔧️ Both criteria of the directional method (EN 1993-1-8 4.5.3.2, Eq. 4.1 and the σ⊥ limit) as utilisations: (`[σ⊥² + 3 (τ⊥² + τ∥²)]^0.5 / (f_u / (β_w γ_M2))`, `|σ⊥| / (k f_u / γ_M2)` with k of `4.5.normal-stress`).
pub fn weld_directional_criteria(sigma_perp: f64, tau_perp: f64, tau_par: f64, fu: f64, beta_w: f64, gm2: f64) -> (f64, f64) {
    let equiv = (sigma_perp * sigma_perp + 3.0 * (tau_perp * tau_perp + tau_par * tau_par)).sqrt();
    (equiv / (fu / (beta_w * gm2)), sigma_perp.abs() / (normal_stress_factor() * fu / gm2))
}

/// 🔧️ Directional method (4.5.3.2): the governing utilisation of both criteria for the throat stresses.
pub fn weld_directional(sigma_perp: f64, tau_perp: f64, tau_par: f64, fu: f64, beta_w: f64, gm2: f64) -> f64 {
    let (c1, c2) = weld_directional_criteria(sigma_perp, tau_perp, tau_par, fu, beta_w, gm2);
    c1.max(c2)
}

/// 🔧️ Throat stresses (σ⊥, τ⊥, τ∥) of a fillet weld (EN 1993-1-8 Figure 4.5): the force `f_parallel` along the weld axis acts as τ∥ on the throat area a ℓ; the force `f_transverse` perpendicular to the axis, in the weld cross-section and at angle `psi` to the throat-plane normal, splits into σ⊥ = F cos ψ / (a ℓ) and τ⊥ = F sin ψ / (a ℓ). An equal-leg fillet has ψ = 45° for a force along either leg.
pub fn weld_throat_stresses(f_parallel: f64, f_transverse: f64, psi: f64, a: f64, l: f64) -> (f64, f64, f64) {
    let area = a * l;
    (f_transverse * psi.cos() / area, f_transverse * psi.sin() / area, f_parallel / area)
}

pub fn l_eff_circular(m: f64) -> f64 {
    2.0 * PI * m
}

pub fn l_eff_noncircular_end_plate_row(m: f64, e: f64) -> f64 {
    4.0 * m + 1.25 * e
}

pub fn k10_bolts(as_: f64, lb: f64, n_bolts: f64) -> f64 {
    1.6 * as_ * n_bolts / lb
}

pub fn k_eq(ks: &[f64]) -> f64 {
    1.0 / ks.iter().map(|k| 1.0 / k).sum::<f64>()
}

pub fn s_j_ini(e: f64, z: f64, k_eq: f64) -> f64 {
    e * z * z * k_eq
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointStiffnessClass {
    Rigid,
    SemiRigid,
    Pinned,
}

pub fn classify_stiffness(s_j_ini: f64, e: f64, ib: f64, lb: f64, kb: f64) -> JointStiffnessClass {
    if s_j_ini >= kb * e * ib / lb {
        JointStiffnessClass::Rigid
    } else if s_j_ini <= 0.5 * e * ib / lb {
        JointStiffnessClass::Pinned
    } else {
        JointStiffnessClass::SemiRigid
    }
}

pub fn classify_strength(m_j_rd: f64, m_pl_beam: f64) -> &'static str {
    if m_j_rd >= m_pl_beam { "full" } else if m_j_rd <= 0.25 * m_pl_beam { "nominally-pinned" } else { "partial" }
}

/// 🧱️ Column web panel in shear V_wp,Rd = 0.9 fy Avc/(√3 γM0).
pub fn v_wp_rd(fy: f64, avc: f64, gm0: f64) -> f64 {
    0.9 * fy * avc / (3.0_f64.sqrt() * gm0)
}

/// 🧱️ Compression flange and web of the beam F_c,fb,Rd = M_c,Rd/(h − t_fb).
pub fn fc_fb_rd(mc_rd: f64, h: f64, tfb: f64) -> f64 {
    mc_rd / (h - tfb)
}

/// 🧊 Net tension and net shear areas (A_nt, A_nv) of the block that governs (§3.10.2). With several lines of bolts it is either the block between the outer lines with two shear faces, or the plate tears out to its edge: beside both outer lines with two shear faces when the force acts at the centre, across all lines with one shear face when it acts beside them. Of the block: `n1` rows along the load with pitch `p1`, `n2` bolts across with spacing `p2`, end distance `e1`, edge distance `e2`, hole `d0`, plate thickness `t`.
pub fn block_tearing_areas(n1: u32, n2: u32, p1: f64, p2: f64, e1: f64, e2: f64, d0: f64, t: f64, concentric: bool, fu: f64, fy: f64, gm0: f64, gm2: f64) -> (f64, f64) {
    let rows = n1.max(1) as f64;
    let l_v = (e1 + (rows - 1.0) * p1 - (rows - 0.5) * d0).max(0.0);
    if n2 <= 1 {
        (((e2 - 0.5 * d0) * t).max(0.0), l_v * t)
    } else {
        let between = (n2 - 1) as f64 * (p2 - d0);
        let edge = e2 - 0.5 * d0;
        let middle = ((between * t).max(0.0), 2.0 * l_v * t);
        let outside = if concentric { ((2.0 * edge * t).max(0.0), 2.0 * l_v * t) } else { (((between + edge) * t).max(0.0), l_v * t) };
        let resistance = |(a_nt, a_nv): (f64, f64)| block_tearing(fu, fy, a_nt, a_nv, concentric, gm0, gm2);
        if resistance(outside) < resistance(middle) { outside } else { middle }
    }
}

/// 🔘 Designation `m<size>` of a bolt diameter in metres for the registry rows of the head and nut widths (`ndp.en1993.1-8.3.6.head-nut.m20.across-flats`); a diameter that is not a whole millimetre keeps its decimals and so has no row.
pub fn bolt_size_designation(d: f64) -> String {
    let mm = d * 1e3;
    if (mm - mm.round()).abs() < 1e-6 { format!("m{}", mm.round() as i64) } else { format!("m{mm}") }
}

/// 🔘 Mean diameter d_m of the bolt head or nut, whichever is smaller, for the punching resistance (Table 3.4): the mean of the across-points and across-flats dimensions.
pub fn punching_mean_diameter(across_flats: f64, across_points: f64) -> f64 {
    0.5 * (across_flats + across_points)
}

/// 🧵️ Effective width b_eff = t_w + 2 s + 7 k t_f of a plate welded to an unstiffened flange (§4.10), k = (t_f/t_p)(f_y,f/f_y,p) ≤ 1, capped by the plate width `b`.
pub fn weld_flange_beff(tw: f64, s: f64, tf: f64, tp: f64, fy_f: f64, fy_p: f64, b: f64) -> f64 {
    let k = (tf / tp * fy_f / fy_p).min(1.0);
    (tw + 2.0 * s + 7.0 * k * tf).min(b)
}

/// 🪡 Flange thickness t_f at which b_eff reaches `required` (§4.10): linear branch for k = 1, quadratic branch for k < 1.
pub fn weld_flange_thickness_for(required: f64, tw: f64, s: f64, tp: f64, fy_f: f64, fy_p: f64) -> f64 {
    let need = (required - tw - 2.0 * s).max(0.0);
    let linear = need / 7.0;
    if linear * fy_f >= tp * fy_p { linear } else { (need * tp * fy_p / (7.0 * fy_f)).sqrt() }
}

