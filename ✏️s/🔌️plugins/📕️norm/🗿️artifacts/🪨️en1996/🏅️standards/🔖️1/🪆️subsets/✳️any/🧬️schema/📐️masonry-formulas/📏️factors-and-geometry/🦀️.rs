//! 📏️ Factors and geometry of the EN 1996 masonry checks: the annex parameters, the characteristic strengths and the slenderness, eccentricity and reduction factors. See [`super`].

use super::*;

//#region ⚖️AnnexParams
#[derive(Clone, Copy, Debug)]
pub struct AnnexParams {
    pub annex: AnnexChoice,
    pub masonry_class: MasonryClass,
    pub reduced: bool,
}

impl AnnexParams {
    pub fn for_document(annex: AnnexChoice, masonry_class: MasonryClass, design_situation: DesignSituation) -> Self {
        Self {
            annex,
            masonry_class,
            reduced: match design_situation {
                DesignSituation::Persistent | DesignSituation::Transient | DesignSituation::Seismic => false,
                DesignSituation::Accidental => true,
            },
        }
    }

    /// 🏋️ The parameters of one load case: an accidental or seismic load case brings its own situation, a persistent or transient one takes that of the document.
    pub fn for_load_case(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, lc: &WallLoadCase) -> Self {
        let own = DesignSituation::from(lc.design_situation);
        Self::for_document(annex, masonry_class, if matches!(own, DesignSituation::Persistent | DesignSituation::Transient) { default_situation } else { own })
    }

    pub fn gamma_m(self) -> f64 {
        match self.annex {
            AnnexChoice::En => self.masonry_class.gamma_m_en(),
            AnnexChoice::De => self.masonry_class.gamma_m_de(self.reduced),
        }
    }

    /// 🔖️ Registry id of the γ_M row [`Self::gamma_m`] reads, so a check cites exactly the factor it used.
    pub fn gamma_m_ndp(self) -> &'static str {
        match self.annex {
            AnnexChoice::En => self.masonry_class.gamma_m_id(),
            AnnexChoice::De if self.reduced => "ndp.en1996.gamma-m.accidental",
            AnnexChoice::De => self.masonry_class.gamma_m_id(),
        }
    }
}
//#endregion

//#region 📐Strength
/// 📐️ Normalised unit strength f_b [Pa] of the wall: declared strength times the shape factor of EN 772-1.
pub fn f_b_normalised_pa(wall: &MasonryWall) -> f64 {
    wall.f_b_pa.max(0.0) * shape_factor_delta(wall.unit_height_m, wall.unit_width_m.min(wall.unit_length_m))
}

/// 🧈 Mortar strength f_m [MPa] of the wall: the declared value, else the class value.
pub fn f_m_mpa(wall: &MasonryWall) -> f64 {
    if wall.mortar_strength_pa > 0.0 { wall.mortar_strength_pa / 1e6 } else { wall.mortar_class.f_m_mpa() }
}

/// 🧱️ Whether a mortar joint runs parallel to the face through the wall, because its units are narrower than the wall.
pub fn has_longitudinal_joint(wall: &MasonryWall) -> bool {
    wall.unit_width_m < wall.thickness_m - 1e-9
}

/// 📐️ Factor on K for a joint parallel to the face of masonry with general purpose mortar: 0.8, else 1 (EN 1996-1-1 3.6.1.2(6)).
pub fn longitudinal_joint_factor(mortar: MortarType, joint: bool) -> f64 {
    if joint && mortar == MortarType::GeneralPurpose { 0.8 } else { 1.0 }
}

pub fn f_k_pa(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    longitudinal_joint_factor(wall.mortar_type, has_longitudinal_joint(wall)) * f_k_mpa_from(annex, wall.unit_material, wall.unit_group, wall.mortar_type, f_b_normalised_pa(wall) / 1e6, f_m_mpa(wall)) * 1e6
}

/// ✂️ Characteristic shear strength f_vk [Pa] = min(f_vk0 + 0.4 σ_d, f_vlt).
pub fn f_vk_pa(annex: AnnexChoice, wall: &MasonryWall, sigma_d_pa: f64) -> f64 {
    let sigma = sigma_d_pa.max(0.0);
    let raw = f_vk0_mpa(annex, wall.unit_material, wall.mortar_type, wall.mortar_class) * 1e6 + 0.4 * sigma;
    raw.min(f_vlt_mpa(annex, wall.unit_group, f_b_normalised_pa(wall) / 1e6, sigma / 1e6) * 1e6)
}

/// 🧱️ Design compressive strength f_d [Pa] = ζ f_k/γ_M, ζ by whether the combination holds `short` loads ([`long_term_factor`]).
pub fn f_d_pa(annex: AnnexChoice, wall: &MasonryWall, gamma_m: f64, short: bool) -> f64 {
    long_term_factor(annex, short) * f_k_pa(annex, wall) / gamma_m
}

/// 🇩🇪️ Whether tension across the bed joints counts at all: in the German annex not in a load-bearing or shear wall (DIN EN 1996-1-1/NA:2019-12, NDP 3.6.4(3)).
pub fn bed_joint_tension_counts(annex: AnnexChoice, wall: &MasonryWall) -> bool {
    annex == AnnexChoice::En || matches!(wall.wall_type, WallType::NonLoadBearing)
}

/// 🧱️ Characteristic flexural strength f_xk1 (direction 1) or f_xk2 [Pa]; f_xk1 is 0 where [`bed_joint_tension_counts`] denies it.
pub fn f_xk_pa(annex: AnnexChoice, direction: u8, wall: &MasonryWall) -> f64 {
    if direction == 1 && !bed_joint_tension_counts(annex, wall) {
        return 0.0;
    }
    f_xk_mpa(direction, f_m_mpa(wall), wall.unit_material) * 1e6
}
//#endregion

//#region 📐Geometry
pub fn t_ef_m(wall: &MasonryWall) -> f64 {
    wall.thickness_m
}

/// 🪟 Net loaded length ℓ_ef: the wall length less the width of every opening, since the piers carry the vertical load.
pub fn effective_length_m(wall: &MasonryWall) -> f64 {
    (wall.length_m - wall.openings.iter().map(|o| o.width_m).sum::<f64>()).max(1e-3)
}

/// 🚪️ The strips of wall that stand beside the openings, each as its start and end along the wall [m]; openings one above the other count as one.
pub fn standing_spans_m(wall: &MasonryWall) -> Vec<(f64, f64)> {
    const LEAST: f64 = 1e-6;
    let length = wall.length_m.max(0.0);
    let mut spans: Vec<(f64, f64)> = wall.openings.iter().map(|o| (o.position_m.clamp(0.0, length), (o.position_m + o.width_m).clamp(0.0, length))).filter(|(start, end)| end > start).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut standing = Vec::new();
    let mut from = 0.0;
    for (start, end) in spans {
        if start - from > LEAST {
            standing.push((from, start));
        }
        from = end.max(from);
    }
    if length - from > LEAST {
        standing.push((from, length));
    }
    standing
}

/// 🌬️ The strips of wall that stand beside the openings, each as `(strip, load)` in metres: a strip carries the load on its own width and on half of every adjacent opening, on the whole opening where no strip stands on its other side ([`standing_spans_m`]). An assumption, no clause states this width.
pub fn wall_strips_m(wall: &MasonryWall) -> Vec<(f64, f64)> {
    let standing = standing_spans_m(wall);
    let border = |at: usize| match at {
        0 => 0.0,
        _ if at == standing.len() => wall.length_m,
        _ => 0.5 * (standing[at - 1].1 + standing[at].0),
    };
    standing.iter().enumerate().map(|(at, (start, end))| (end - start, border(at + 1) - border(at))).collect()
}

/// 🌬️ The most loaded strip of wall beside the openings as `(strip, load)` in metres ([`wall_strips_m`]).
pub fn loaded_strip_m(wall: &MasonryWall) -> (f64, f64) {
    let net = effective_length_m(wall);
    wall_strips_m(wall).into_iter().max_by(|a, b| (a.1 / a.0).total_cmp(&(b.1 / b.0))).unwrap_or((net, wall.length_m.max(net)))
}

/// 🧱️ Length [m] over which the vertical force of the whole wall may be spread evenly so that the stress is that of the most loaded strip ([`loaded_strip_m`]), at most the net length: the load above an opening stands on the strips beside it.
pub fn bearing_length_m(wall: &MasonryWall) -> f64 {
    (wall.length_m / strip_load_factor(wall)).min(effective_length_m(wall))
}

/// 🧱️ Factor on f_d of a loaded cross-section below 0.1 m²: 0.7 + 3 A (EN 1996-1-1 6.1.2.1(3)), at most 0.8 for perforated units in the German annex (NCI 6.1.2.1), whose limit of 35 % voids the unit groups do not tell apart; else 1.
pub fn small_area_factor(annex: AnnexChoice, group: UnitGroup, area_m2: f64) -> f64 {
    let most = if annex == AnnexChoice::De && group != UnitGroup::Group1 { 0.8 } else { 1.0 };
    if area_m2 < 0.1 { (0.7 + 3.0 * area_m2.max(0.0)).min(most) } else { 1.0 }
}

/// 🧱️ Loaded area [m²] that carries the vertical force of the whole wall evenly with the stress of the strip that governs beside the openings ([`wall_strips_m`]), each strip with its [`small_area_factor`].
pub fn bearing_area_m2(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    let t = wall.thickness_m;
    let relative = wall_strips_m(wall).into_iter().map(|(strip, load)| load / (strip * small_area_factor(annex, wall.unit_group, strip * t))).fold(0.0, f64::max);
    if relative > 0.0 { (wall.length_m / relative).min(effective_length_m(wall)) * t } else { effective_length_m(wall) * t }
}

/// 🪵️ Compressed length [m] of the wall under an in-plane eccentricity `e_m`: 3 (l/2 − e) of every strip beside the openings, none more than its length; the strips act without coupling, an assumption on the safe side.
pub fn compressed_length_m(wall: &MasonryWall, e_m: f64) -> f64 {
    wall_strips_m(wall).into_iter().map(|(strip, _)| (3.0 * (strip / 2.0 - e_m)).clamp(0.0, strip)).sum::<f64>().min(effective_length_m(wall)).max(1e-3)
}

/// 📏️ The longest strip of wall beside the openings [m].
pub fn longest_strip_m(wall: &MasonryWall) -> f64 {
    wall_strips_m(wall).into_iter().map(|(strip, _)| strip).fold(0.0, f64::max).min(effective_length_m(wall)).max(1e-3)
}

/// 🌬️ How much more wind a metre of the most loaded strip carries than a metre of a wall without openings, at least 1.
pub fn strip_load_factor(wall: &MasonryWall) -> f64 {
    let (strip, load) = loaded_strip_m(wall);
    (load / strip).max(1.0)
}

/// 🌬️ Mid-height moment per metre [N·m/m] of the most loaded strip ([`loaded_strip_m`]) under the wind pressure `w_pa` and the earth pressure moment `earth_nm` of the whole wall.
pub fn lateral_moment_per_m(wall: &MasonryWall, w_pa: f64, earth_nm: f64) -> f64 {
    (w_pa * wall.height_m.powi(2) / 8.0 + earth_nm / wall.length_m.max(1e-3)) * strip_load_factor(wall)
}

/// 🌬️ Mid-height moment [N·m] as the net loaded length would feel it if every metre were loaded like the most loaded strip ([`lateral_moment_per_m`]).
pub fn lateral_moment_nm(wall: &MasonryWall, w_pa: f64, earth_nm: f64) -> f64 {
    lateral_moment_per_m(wall, w_pa, earth_nm) * effective_length_m(wall)
}

/// 🧱️ Restraint factor ρ₂ of two-side held walls below concrete floors: 0.75 when the slab bears at least 2t/3 and the load at the head is no more than 0.25 t off the axis, else 1.0 (EN 1996-1-1 5.5.1.2(11)); in the German annex 0.75 up to e = t/6 and 1.0 from t/3 with a straight line between, below 125 mm for a bearing of 100 mm or more (DIN EN 1996-1-1/NA:2019-12, NA.16 and NA.17).
pub fn rho_2(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    rho_2_of(annex, wall.thickness_m, wall.slab_bearing_depth_m, governing_eccentricity_m(wall.eccentricity_top_m, eccentricity_from_slab_bearing_m(wall)))
}

/// 🧱️ [`rho_2`] for a wall of the thickness `t_m`, a floor bearing of `bearing_m` and the eccentricity `e_top_m` of the load at the head.
pub fn rho_2_of(annex: AnnexChoice, t_m: f64, bearing_m: f64, e_top_m: f64) -> f64 {
    let bears = bearing_m >= if annex == AnnexChoice::De && t_m < 0.125 { 0.1 } else { 2.0 * t_m / 3.0 };
    let e = e_top_m.abs() / t_m.max(1e-6);
    match annex {
        _ if !bears => 1.0,
        AnnexChoice::En if e <= 0.25 => 0.75,
        AnnexChoice::En => 1.0,
        AnnexChoice::De => 0.75 + 0.25 * ((e - 1.0 / 6.0) * 6.0).clamp(0.0, 1.0),
    }
}

/// 🚪️ Whether an opening makes the wall end at its edge for the effective height: higher than a quarter of the wall height, wider than a quarter of its length or larger than a tenth of its area (EN 1996-1-1 5.5.1.2(9)).
pub fn opening_frees_edge(wall: &MasonryWall) -> bool {
    wall.openings.iter().any(|o| o.height_m > 0.25 * wall.height_m || o.width_m > 0.25 * wall.length_m || o.width_m * o.height_m > 0.1 * wall.length_m * wall.height_m)
}

/// 📐️ The held edges and the length [m] that govern the effective height: vertical edges count only on a wall shorter than 30 t between two of them or 15 t beside one (EN 1996-1-1 5.5.1.2(7)), and an opening that frees an edge ([`opening_frees_edge`]) leaves strips held at most at the wall end; it never makes the wall stiffer than without it. Of a wall held on three sides the strip on the free side governs, because the model does not say which end is held.
pub fn governing_restraint(annex: AnnexChoice, wall: &MasonryWall) -> (u8, f64) {
    let (sides, length, t) = (wall.support_sides, wall.length_m, wall.thickness_m);
    let counted = |sides: u8, length: f64| match sides {
        3 if length >= 15.0 * t => 2,
        4.. if length >= 30.0 * t => 2,
        held => held,
    };
    let whole = (counted(sides, length), length);
    if sides < 3 || !opening_frees_edge(wall) {
        return whole;
    }
    let strips = standing_spans_m(wall).into_iter().map(|(start, end)| {
        let at_end = usize::from(start <= 1e-6) + usize::from(end >= length - 1e-6);
        (if sides >= 4 && at_end > 0 { counted(3, end - start) } else { 2 }, end - start)
    });
    let rho = |(sides, strip): &(u8, f64)| rho_n(*sides, rho_2(annex, wall), wall.height_m, *strip);
    strips.chain([whole]).max_by(|a, b| rho(a).total_cmp(&rho(b))).unwrap_or(whole)
}

/// 📐️ Restraint factor ρ_n for two, three or four held sides (EN 1996-1-1 5.5.1.2).
pub fn rho_n(support_sides: u8, rho2: f64, h_m: f64, l_m: f64) -> f64 {
    let h = h_m.max(1e-6);
    let l = l_m.max(1e-6);
    match support_sides {
        0 | 1 => 2.0,
        2 => rho2,
        3 if h > 3.5 * l => (1.5 * l / h).max(0.3),
        3 => (rho2 / (1.0 + (rho2 * h / (3.0 * l)).powi(2))).max(0.3),
        _ if h > 1.15 * l => 0.5 * l / h,
        _ => rho2 / (1.0 + (rho2 * h / l).powi(2)),
    }
}

pub fn h_ef_m(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    let (sides, length) = governing_restraint(annex, wall);
    rho_n(sides, rho_2(annex, wall), wall.height_m, length) * wall.height_m
}

pub fn slenderness(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    h_ef_m(annex, wall) / t_ef_m(wall).max(1e-6)
}

/// 🪟 Net loaded area A = ℓ_ef·t.
pub fn area_m2(wall: &MasonryWall) -> f64 {
    effective_length_m(wall) * wall.thickness_m
}

pub fn section_modulus_m3(wall: &MasonryWall) -> f64 {
    effective_length_m(wall) * wall.thickness_m.powi(2) / 6.0
}

/// 🔩️ Largest diameter [m] of the standing bars of the wall (kind `Anchorage`); `None` while none is entered.
pub fn standing_bar_diameter_m(wall: &MasonryWall) -> Option<f64> {
    wall.bars.iter().filter(|bar| bar.kind == BarKind::Anchorage).map(|bar| bar.diameter_m).reduce(f64::max)
}

/// 📏️ Effective depth d = t − c − Ø/2 [m] of the vertical reinforcement, zero or less when the cover leaves no room; `None` while no standing bar states its diameter.
pub fn effective_depth_m(wall: &MasonryWall) -> Option<f64> {
    standing_bar_diameter_m(wall).map(|diameter| wall.thickness_m - wall.cover_m - 0.5 * diameter)
}

/// 🪝️ Lever arm z = d (1 − 0.5 F/(b d f_d)) ≤ 0.95 d [m] of a steel force F in a section b × d (EN 1996-1-1 6.6.2).
pub fn lever_arm_m(b_m: f64, d_m: f64, force_n: f64, f_d_pa: f64) -> f64 {
    (d_m * (1.0 - 0.5 * force_n / (b_m * d_m * f_d_pa))).min(0.95 * d_m)
}

/// 🪢️ Moment resistance [N·m] of the cracked section, without tension in the masonry: A_s f_yd z ≤ 0.4 f_d b d² (EN 1996-1-1 6.6.2); the steel force stays below the largest force of the compression zone.
pub fn reinforced_moment_nm(b_m: f64, d_m: f64, a_s_m2: f64, f_yd_pa: f64, f_d_pa: f64) -> f64 {
    let block = b_m * d_m * f_d_pa;
    if d_m <= 0.0 || block <= 0.0 {
        return 0.0;
    }
    let force = (a_s_m2 * f_yd_pa).clamp(0.0, block);
    (force * lever_arm_m(b_m, d_m, force, f_d_pa)).min(0.4 * block * d_m)
}

/// 🧱️ Moment [N·m] a section b × t carries beside the vertical force `n_n` without tension in the masonry, the force pressing on a block under f_d: N (t − N/(b f_d))/2, 0 without a pressing force or beyond the crushing load (EN 1996-1-1 6.1.2.2).
pub fn cracked_moment_nm(n_n: f64, b_m: f64, t_m: f64, f_d_pa: f64) -> f64 {
    (0.5 * n_n * (t_m - n_n / (b_m * f_d_pa).max(1e-9))).max(0.0) * f64::from(u8::from(n_n > 0.0))
}

/// 🏋️ Wall self-weight [N] (density × g × net volume).
pub fn self_weight_n(wall: &MasonryWall) -> f64 {
    let vol_gross = wall.thickness_m * wall.length_m * wall.height_m;
    let vol_open: f64 = wall.openings.iter().map(|o| o.width_m * o.height_m * wall.thickness_m).sum();
    wall.density_kg_m3 * 9.81 * (vol_gross - vol_open).max(0.0)
}

/// ↘️ Eccentricity from slab bearing (t/2 − a/2) per §6.1.2.2 / Annex C.
pub fn eccentricity_from_slab_bearing_m(wall: &MasonryWall) -> f64 {
    let t = wall.thickness_m;
    let a = wall.slab_bearing_depth_m.clamp(0.0, t);
    (t / 2.0 - a / 2.0).abs()
}

/// 🔄 NA-DE slab-end rotation eccentricity e_θ = (N_floor,Ed/N_Ed)·ℓ_f/25, both forces from the same design combination, with ℓ_f capped at 6 m and e_θ at 0.05 t (NA-DE Annex C).
pub fn eccentricity_from_slab_rotation_m(annex: AnnexChoice, wall: &MasonryWall, slab_span_m: f64, n_floor_ed: f64, n_ed: f64) -> f64 {
    if annex != AnnexChoice::De {
        return 0.0;
    }
    let l_f = slab_span_m.clamp(0.0, 6.0);
    let e_full = l_f / 25.0;
    let share = if n_ed.abs() > 1e-6 { (n_floor_ed / n_ed.abs()).clamp(0.0, 1.0) } else { 1.0 };
    (e_full * share).min(0.05 * wall.thickness_m.max(1e-6))
}

/// 📉 NA-DE slab-span reduction Φ₂ = min(0.9, 1.6 − ℓ_f/6) for ℓ_f > 4.2 m, else 1.0; ℓ_f/5 for masonry below f_k = 1.8 N/mm² and then already above 3.5 m (NA-DE).
pub fn phi_2_slab_span(annex: AnnexChoice, slab_span_m: f64, f_k_pa: f64) -> f64 {
    if annex != AnnexChoice::De {
        return 1.0;
    }
    let l_f = slab_span_m.clamp(0.0, 6.0);
    let divisor = if f_k_pa < 1.8e6 { 5.0 } else { 6.0 };
    if l_f <= 0.7 * divisor { 1.0 } else { (1.6 - l_f / divisor).clamp(0.0, 0.9) }
}
//#endregion

//#region 📉Phi
/// 📉 Reduction factor Φ_i = 1 − 2e/t at the top or bottom with e ≥ 0.05 t.
pub fn phi_i(eccentricity_m: f64, t_m: f64) -> f64 {
    let t = t_m.max(1e-6);
    let e = eccentricity_m.abs().max(0.05 * t);
    (1.0 - 2.0 * e / t).clamp(0.0, 1.0)
}

/// 📉 The terms of the mid-height factor of Annex G as `(λ, A1, u, Φ_m)` with λ = (h_ef/t_ef)/√K_E, A1 = 1 − 2 e_mk/t and u = (λ − 0.063)/(0.73 − 1.17 e_mk/t); Φ_m = A1·exp(−u²/2), zero when A1 ≤ 0 (λ and u are then still reported).
pub fn phi_m_terms(slenderness: f64, e_mk_m: f64, t_m: f64, k_e: f64) -> (f64, f64, f64, f64) {
    let t = t_m.max(1e-6);
    let e_mk = e_mk_m.abs().max(0.05 * t);
    let a1 = 1.0 - 2.0 * e_mk / t;
    let lambda = slenderness / k_e.max(1e-9).sqrt();
    let u = (lambda - 0.063) / (0.73 - 1.17 * e_mk / t);
    (lambda, a1, u, if a1 <= 0.0 { 0.0 } else { a1 * (-0.5 * u * u).exp() })
}

/// 📉 Mid-height factor Φ_m = A1·exp(−u²/2) of Annex G with λ = (h_ef/t_ef)/√K_E.
pub fn phi_m(slenderness: f64, e_mk_m: f64, t_m: f64, k_e: f64) -> f64 {
    phi_m_terms(slenderness, e_mk_m, t_m, k_e).3
}

/// 📉 Reduction factor of the simplified method for a wall that ends a floor of the span `span_m`, taken for every wall because the model does not say which wall stands inside: EN 1996-3 4.2.2.3 with 1.3 − ℓ_f/8 ≤ 0.85 and the whole span as effective span, NA-DE with (1.6 − ℓ_f/6) a/t (ℓ_f/5 below f_k = 1.8 N/mm²) ≤ 0.9 a/t (DIN EN 1996-3/NA:2019-12, NA.1 and NA.2). The smaller factor of the top floor is not applied, because the wall does not name its floor.
pub fn phi_end_support(annex: AnnexChoice, span_m: f64, bearing_m: f64, t_m: f64, f_k_pa: f64) -> f64 {
    let span = span_m.max(0.0);
    match annex {
        AnnexChoice::En => (1.3 - span / 8.0).clamp(0.0, 0.85),
        AnnexChoice::De => (1.6 - span / if f_k_pa < 1.8e6 { 5.0 } else { 6.0 }).clamp(0.0, 0.9) * (bearing_m / t_m.max(1e-6)).min(1.0),
    }
}

/// 📉 Simplified Φ_s = 0.85 − 0.0011 (h_ef/t)² of EN 1996-3.
pub fn phi_s(lambda: f64) -> f64 {
    (0.85 - 0.0011 * lambda * lambda).max(0.0)
}

/// 📉 Buckling factor of the simplified method: [`phi_s`], in the German annex 0.85 a/t − 0.0011 (h_ef/t)² with the bearing ratio a/t (DIN EN 1996-3/NA:2019-12, NA.4).
pub fn phi_s_buckling(annex: AnnexChoice, lambda: f64, bearing_m: f64, t_m: f64) -> f64 {
    match annex {
        AnnexChoice::En => phi_s(lambda),
        AnnexChoice::De => (0.85 * (bearing_m / t_m.max(1e-6)).min(1.0) - 0.0011 * lambda * lambda).max(0.0),
    }
}

/// 🪵️ Factor c of the German annex for the uneven spread of the shear stress: 1.5 across the wall and for a wall twice as high as long, 1 for one no higher than long, a straight line between (DIN EN 1996-1-1/NA:2019-12, NA.12 and NA.15); 1 in the base text.
pub fn shear_spread_factor(annex: AnnexChoice, across: bool, height_m: f64, length_m: f64) -> f64 {
    match annex {
        AnnexChoice::En => 1.0,
        AnnexChoice::De if across => 1.5,
        AnnexChoice::De => 1.0 + 0.5 * (height_m / length_m.max(1e-6) - 1.0).clamp(0.0, 1.0),
    }
}

/// ♾️ Final creep coefficient φ∞ that governs: the declared value, at least the table value of the unit material, so that a low entry cannot hide the creep eccentricity.
pub fn governing_phi_infinity(wall: &MasonryWall) -> f64 {
    wall.phi_infinity.max(phi_infinity_table(wall.unit_material))
}

/// 📉 Creep eccentricity e_k = 0.002·φ∞·(h_ef/t_ef)·√(t·e_m) (§6.1.2.2) with the governing φ∞.
pub fn creep_eccentricity_m(annex: AnnexChoice, wall: &MasonryWall, e_m: f64) -> f64 {
    let t = wall.thickness_m.max(1e-6);
    0.002 * governing_phi_infinity(wall) * (h_ef_m(annex, wall) / t) * (t * e_m.abs().max(1e-9)).sqrt()
}

/// 📐️ Horizontal extent of the 60° spread at the depth `drop` below a bearing centred at `centre`: half the bearing plus `drop / tan 60°` on both sides, ending at the wall ends.
pub fn spread_extent(centre: f64, bearing: f64, drop: f64, length: f64) -> (f64, f64) {
    let reach = bearing * 0.5 + drop / 3f64.sqrt();
    ((centre - reach).max(0.0), (centre + reach).min(length))
}

/// 📐️ Extent along the wall of the 60° spread of a concentrated load at mid-height, within the wall ends.
pub fn mid_spread_m(wall: &MasonryWall, c: &ConcentratedLoad) -> (f64, f64) {
    spread_extent(c.position_m.min(wall.length_m).max(0.0), c.bearing_length_m, 0.5 * wall.height_m, wall.length_m)
}

/// 📐️ Effective length l_efm of the bearing [m]: the spread at mid-height within the wall ends, at most the net loaded length.
pub fn effective_bearing_length_m(wall: &MasonryWall, c: &ConcentratedLoad) -> f64 {
    let (start, end) = mid_spread_m(wall, c);
    (end - start).max(0.0).min(effective_length_m(wall))
}

/// 📏️ Distance a₁ [m] from the wall end to the nearer edge of the loaded area: the entered one, at most the one the position of the load leaves.
pub fn end_distance_m(wall: &MasonryWall, c: &ConcentratedLoad) -> f64 {
    let gap = c.position_m.min(wall.length_m - c.position_m) - 0.5 * c.bearing_length_m;
    c.distance_a1_m.min(gap).max(0.0)
}

/// ⚙️ Area A_b [m²] a concentrated load bears on: the entered one, at most the bearing length times the wall thickness.
pub fn bearing_contact_m2(wall: &MasonryWall, c: &ConcentratedLoad) -> f64 {
    c.bearing_area_m2.min(c.bearing_length_m * wall.thickness_m)
}

/// 🏋️ Concentrated-load factor β = (1 + 0.3 a1/hc)(1.5 − 1.1 Ab/Aef), at most min(1.25 + a1/(2 hc), 1.5) and at least 1; 1 for units of Group 2 to 4 (EN 1996-1-1 6.1.3).
pub fn concentrated_beta(group: UnitGroup, a1_m: f64, hc_m: f64, ab_m2: f64, a_ef_m2: f64) -> f64 {
    let hc = hc_m.max(1e-6);
    if group != UnitGroup::Group1 || ab_m2 > 0.45 * a_ef_m2 {
        return 1.0;
    }
    let beta = (1.0 + 0.3 * a1_m / hc) * (1.5 - 1.1 * ab_m2 / a_ef_m2.max(1e-9));
    beta.min((1.25 + a1_m / (2.0 * hc)).min(1.5)).max(1.0)
}

/// 🔧 Smallest multiple of `step` that is at least `x`, so a remedy lands on the passing side of its limit.
pub fn ceil_to(x: f64, step: f64) -> f64 {
    (x / step - 1e-9).ceil() * step
}
/// 🔧 Largest multiple of `step` that is at most `x`, so a remedy lands on the passing side of its limit.
pub fn floor_to(x: f64, step: f64) -> f64 {
    (x / step + 1e-9).floor() * step
}

/// 🔧 Smallest (or largest, when `bound < x0`) value between `x0` and `bound` for which `passes` holds, rounded to `step` on the passing side; `None` when even `bound` fails.
pub fn solve_threshold(x0: f64, bound: f64, step: f64, passes: impl Fn(f64) -> bool) -> Option<f64> {
    if passes(x0) {
        return Some(x0);
    }
    if !passes(bound) {
        return None;
    }
    let (mut bad, mut good) = (x0, bound);
    for _ in 0..60 {
        let mid = 0.5 * (bad + good);
        if passes(mid) { good = mid } else { bad = mid }
    }
    let rounded = if good >= x0 { ceil_to(good, step) } else { -ceil_to(-good, step) };
    Some(if passes(rounded) { rounded } else { good })
}
//#endregion
