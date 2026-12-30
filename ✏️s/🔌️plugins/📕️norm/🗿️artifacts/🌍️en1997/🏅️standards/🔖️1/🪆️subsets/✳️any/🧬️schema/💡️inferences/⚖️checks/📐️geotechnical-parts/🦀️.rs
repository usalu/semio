//! 📐️ EN 1997 geotechnical parts: the clause modules of EN 1997-1 and EN 1997-2 with their shared subject helpers.

use super::*;

pub fn subject_entity(id: &str, path: &str, en: &str, de: &str) -> SubjectRef {
    SubjectRef::new(id, path, loc(en, de))
}

pub mod part_1 {
    use crate::*;
    use semio_s_artifact_norm_en1997_model::SoilType;
    use crate::catalogue::{earth_pressure as ep, foundations as fnd, piles as pl, settlement as sl, slopes::WaterTable};

    /// 🪨️ Bulk unit weight γ = (G_s + S_r e) γ_w/(1 + e) of a soil from the degree of saturation, void ratio and grain density ratio; any consistent unit of γ_w.
    pub fn bulk_unit_weight(s_r: f64, e: f64, g_s: f64, gamma_w: f64) -> f64 { (g_s + s_r * e) * gamma_w / (1.0 + e) }

    /// 🪨️ Effective (buoyant) unit weight γ' = γ − γ_w below the water table.
    pub fn buoyant_unit_weight(s_r: f64, e: f64, g_s: f64, gamma_w: f64) -> f64 { bulk_unit_weight(s_r, e, g_s, gamma_w) - gamma_w }

    /// 📐️ Annex D bearing factor N_q = e^(π·tanφ)·tan²(45+φ/2).
    pub fn bearing_factor_n_q(phi_deg: f64) -> f64 { fnd::n_q(phi_deg) }

    /// 📐️ Annex D bearing factor N_c = (N_q − 1)·cot φ.
    pub fn bearing_factor_n_c(phi_deg: f64) -> f64 { fnd::n_c(phi_deg) }

    /// 📐️ Annex D bearing factor N_γ = 2·(N_q − 1)·tan φ.
    pub fn bearing_factor_n_gamma(phi_deg: f64) -> f64 { fnd::n_gamma(phi_deg) }

    /// 📐️ Effective width B′ = B − 2|e| (Annex D.1).
    pub fn effective_width(b: f64, eccentricity: f64) -> f64 {
        (b - 2.0 * eccentricity.abs()).max(1e-6)
    }

    /// 📐️ Effective unit weight [N/m³] below foundation base with GWL interpolation over width B (Annex D γ′).
    pub fn effective_gamma_below_pa_m(gamma: f64, gamma_prime: f64, embedment: f64, gwl: f64, width: f64) -> f64 {
        let base = embedment;
        let zone = width.max(0.1);
        if gwl >= base + zone {
            gamma
        } else if gwl <= base {
            gamma_prime.max(1.0)
        } else {
            let wet = ((base + zone) - gwl) / zone;
            gamma * (1.0 - wet) + gamma_prime.max(1.0) * wet
        }
    }

    /// 📐️ Design drained bearing resistance R_d [N] of Annex D.4 with design values tan φ_d = tan φ′/γφ, c_d = c′/γc and R/γR,v; 0 when the inputs leave Annex D (H beyond the limit or φ_d < 0.5°).
    pub fn design_bearing_resistance_with_params(
        phi_deg: f64, c_pa: f64, gamma_over_pa_m: f64, gamma_below_pa_m: f64, b: f64, l: f64, embedment: f64,
        e_b: f64, e_l: f64, h: f64, h_l: f64, v: f64, base_inclination_deg: f64, p: &AnnexParams,
    ) -> f64 {
        let input = fnd::BearingIn {
            b, l, d: embedment, alpha_deg: base_inclination_deg, v, hb: h, hl: h_l, e_b, e_l,
            phi_deg: (phi_deg.to_radians().tan() / p.gamma_phi).atan().to_degrees(),
            c: c_pa / p.gamma_c,
            gamma_below: gamma_below_pa_m / p.gamma_gamma,
            q_over: gamma_over_pa_m / p.gamma_gamma * embedment,
            include_depth: false,
        };
        fnd::bearing_drained(&input).map(|o| o.r / p.gamma_r_v).unwrap_or(0.0)
    }

    /// 📐️ Passive earth-pressure force E_p,k [N] on the front face (curved failure surface, wall friction magnitude δ).
    pub fn passive_earth_force_n(phi_deg: f64, gamma_pa_m: f64, embedment: f64, length: f64, wall_friction_deg: f64) -> f64 {
        if embedment <= 0.0 || length <= 0.0 {
            return 0.0;
        }
        0.5 * gamma_pa_m * embedment * embedment * ep::kp_curved(phi_deg, wall_friction_deg) * length
    }

    /// 📐️ Design sliding resistance [N]: (c_d·A + V·tan φ_d)/γR,h plus the secured share of E_p,k over γR,e.
    pub fn sliding_resistance_with_params(
        phi_deg: f64, c_pa: f64, v_n: f64, a: f64, p: &AnnexParams,
        embedment: f64, length: f64, gamma_pa_m: f64, permanent_embedment: bool,
    ) -> f64 {
        let phi_d = (phi_deg.to_radians().tan() / p.gamma_phi).atan().to_degrees();
        let base = c_pa / p.gamma_c * a + v_n * phi_deg.to_radians().tan() / p.gamma_phi;
        let passive = if permanent_embedment && embedment > 0.0 {
            crate::catalogue::registered("9.5.passive-share") * passive_earth_force_n(phi_d, gamma_pa_m, embedment, length, 0.0) / p.gamma_r_e
        } else {
            0.0
        };
        base / p.gamma_r_h + passive
    }

    /// 📐️ Layer-wise stress-strain settlement [m] (EN 1997-1 §6.6, DIN 4019): Boussinesq stress under the centre of the rectangle in sublayers of at most 0.5 m, cut off at the registered ratio σz/σ′v0 (`6.6.settlement-cutoff-ratio`); returns (s, governing layer id).
    pub fn settlement_oedometric_m(layers: &[SoilLayer], width: f64, length: f64, embedment: f64, q_sls_pa: f64) -> (f64, String) {
        let (s, id, _) = settlement_oedometric_with_gwl(layers, width, length, embedment, q_sls_pa, f64::INFINITY);
        (s, id)
    }

    fn effective_stress_at(layers: &[SoilLayer], depth: f64, gwl: f64) -> f64 {
        let mut sigma = 0.0;
        for layer in layers {
            let top = layer.depth_top.min(depth);
            let bottom = layer.depth_bottom.min(depth);
            if bottom <= top {
                continue;
            }
            let dry = (gwl.min(bottom) - top).max(0.0).min(bottom - top);
            sigma += layer.gamma * dry + layer.gamma_prime * (bottom - top - dry);
        }
        sigma
    }

    /// 🧮️ Largest depth [m] below the base down to which our model sums a settlement; it bounds the number of sublayers and is no value of the standard.
    pub const DEEPEST_SUM_M: f64 = 1_000.0;

    /// 🧮️ Depth [m] below the ground at which the settlement sum ends when no stress limit ends it: the lower end of the entered layers, at most [`DEEPEST_SUM_M`] below the base.
    pub fn summed_depth(layers: &[SoilLayer], embedment: f64) -> f64 {
        layers.iter().map(|layer| layer.depth_bottom).fold(0.0, f64::max).min(embedment.max(0.0) + DEEPEST_SUM_M)
    }

    /// 🏔️ Stress ratio σ_z/σ′_v0 at which the settlement sum ends (EN 1997-1 6.6.2(6)), from the registry.
    pub fn settlement_cutoff_ratio() -> f64 {
        crate::catalogue::registered("6.6.settlement-cutoff-ratio")
    }

    /// 📏️ Averaging depth of the elastic stiffness below the base as a multiple of the width, an own assumption in the registry.
    pub fn elastic_averaging_factor() -> f64 {
        crate::catalogue::registered("6.6.elastic-averaging-depth")
    }

    /// 🏔️ Stress ratio σ_z/σ′_v0 at the lower end of the entered layers while it is still above the limit of the settlement sum (EN 1997-1 6.6.2(6)); `None` when the sum reaches its limit inside the layers.
    pub fn remaining_stress_ratio(layers: &[SoilLayer], width: f64, length: f64, embedment: f64, q_sls_pa: f64, gwl: f64) -> Option<f64> {
        let bottom = summed_depth(layers, embedment);
        let sigma_z = sl::sigma_z_rect_centre(q_sls_pa, width, length.max(width), (bottom - embedment).max(1e-3));
        let ratio = sigma_z / effective_stress_at(layers, bottom, gwl).max(1.0);
        (ratio > settlement_cutoff_ratio()).then_some(ratio)
    }

    /// 📐️ Stress-strain settlement with GWL; returns `(s, governing_layer_id, governing_layer_contribution)`.
    pub fn settlement_oedometric_with_gwl(
        layers: &[SoilLayer], width: f64, length: f64, embedment: f64, q_sls_pa: f64, gwl: f64,
    ) -> (f64, String, f64) {
        let cutoff = settlement_cutoff_ratio();
        let mut s = 0.0;
        let mut best_id = String::new();
        let mut best_contrib = 0.0;
        let mut cut = false;
        for layer in layers {
            if cut {
                break;
            }
            let z_top = (layer.depth_top - embedment).max(0.0);
            let z_bot = (layer.depth_bottom - embedment).clamp(0.0, DEEPEST_SUM_M);
            if z_bot <= z_top + 1e-12 {
                continue;
            }
            let parts = ((z_bot - z_top) / 0.5).ceil().max(1.0) as usize;
            let dz = (z_bot - z_top) / parts as f64;
            let e = layer.oedometric_modulus.max(1.0);
            let mut contrib = 0.0;
            for k in 0..parts {
                let z_mid = z_top + (k as f64 + 0.5) * dz;
                let sigma_z = sl::sigma_z_rect_centre(q_sls_pa, width, length.max(width), z_mid.max(1e-3));
                if sigma_z <= cutoff * effective_stress_at(layers, embedment + z_mid, gwl) {
                    cut = true;
                    break;
                }
                contrib += sigma_z / e * dz;
            }
            s += contrib;
            if contrib >= best_contrib {
                best_contrib = contrib;
                best_id = layer.id.clone();
            }
        }
        if best_id.is_empty() {
            if let Some(first) = layers.first() {
                best_id = first.id.clone();
            }
        }
        (s, best_id, best_contrib)
    }

    pub fn settlement_m(layers: &[SoilLayer], width: f64, q_pa: f64, _poisson: f64) -> f64 {
        settlement_oedometric_m(layers, width, width, 0.0, q_pa).0
    }

    pub fn shaft_resistance_n(alpha_s: f64, d: f64, q_s_pa: f64, l: f64) -> f64 {
        alpha_s * std::f64::consts::PI * d * q_s_pa * l
    }

    pub fn base_resistance_n(q_b_pa: f64, a_base: f64) -> f64 {
        q_b_pa * a_base
    }

    /// 📐️ Ground-test correlation factors (ξ3, ξ4) of EN 1997-1 Table A.10.
    pub fn pile_correlation_factors(n_profiles: u32) -> (f64, f64) {
        pl::xi_ground_tests(n_profiles)
    }

    pub fn pile_characteristic_resistance_n(mean: f64, min: f64, n: u32) -> f64 {
        let (xi3, xi4) = pile_correlation_factors(n);
        (mean / xi3).min(min / xi4)
    }

    pub fn pile_design_resistance_with_params(r_b_k: f64, r_s_k: f64, p: &AnnexParams) -> f64 {
        r_b_k / p.gamma_b + r_s_k / p.gamma_s
    }

    #[allow(clippy::too_many_arguments, reason = "the base, its loads along both axes and the factors are independent inputs")]
    /// 📐️ Undrained Annex D.3 design bearing resistance [N]; 0 when H exceeds A′·c_u.
    pub fn undrained_bearing_resistance_n(c_u: f64, gamma: f64, b: f64, l: f64, embedment: f64, e_b: f64, e_l: f64, h: f64, h_l: f64, v: f64, p: &AnnexParams) -> f64 {
        let cu_d = c_u / p.gamma_cu;
        let input = fnd::BearingIn { b, l, d: embedment, alpha_deg: 0.0, v, hb: h, hl: h_l, e_b, e_l, phi_deg: 0.0, c: 0.0, gamma_below: gamma, q_over: gamma / p.gamma_gamma * embedment, include_depth: false };
        fnd::bearing_undrained(&input, cu_d).map(|o| o.r / p.gamma_r_v).unwrap_or(0.0)
    }

    /// 📐️ Short-term undrained sliding R_d = A·c_u / (γcu·γR,h) [N].
    pub fn undrained_sliding_resistance_n(c_u: f64, a: f64, p: &AnnexParams) -> f64 {
        (c_u / p.gamma_cu) * a / p.gamma_r_h
    }

    /// 📐️ Immediate settlement of a flexible rectangle centre on the elastic half-space, s = 4·p·(B/2)·(1−ν²)/E·I(L/B) (Love's corner solution, Annex F.2 form s = p·b·f/E_m); the influence is symmetric in the sides, so the longer side may be given first.
    pub fn elastic_settlement_m(q_pa: f64, width: f64, length: f64, nu: f64, e_pa: f64) -> f64 {
        let (b, l) = (width.min(length).max(0.1), width.max(length));
        sl::displacement_rect_at(q_pa, b, l.max(b), 0.0, 0.0, nu, e_pa)
    }

    /// 📐️ Equivalent half-space of the ground below a base at `embedment` over the depth 2B: `(ν, E_m, governing layer id)` with E_m = Σh/Σ(h/E) and the mean ν; `None` when no layer lies within the depth.
    pub fn elastic_equivalent(layers: &[SoilLayer], width: f64, embedment: f64) -> Option<(f64, f64, String)> {
        let limit = elastic_averaging_factor() * width.max(0.1);
        let (mut sum_h, mut sum_h_over_e, mut sum_nu, mut best, mut best_id) = (0.0, 0.0, 0.0, 0.0, String::new());
        for layer in layers {
            let top = (layer.depth_top - embedment).max(0.0);
            if top >= limit {
                continue;
            }
            let h = ((layer.depth_bottom - embedment).max(top).min(limit) - top).max(0.0);
            if h < 1e-9 {
                continue;
            }
            let compliance = h / layer.oedometric_modulus.max(1.0);
            sum_h += h;
            sum_h_over_e += compliance;
            sum_nu += layer.poisson_ratio * h;
            if compliance >= best {
                best = compliance;
                best_id = layer.id.clone();
            }
        }
        (sum_h >= 1e-9).then(|| ((sum_nu / sum_h).clamp(0.0, 0.49), sum_h / sum_h_over_e, best_id))
    }

    /// 🏔️ Depth [m] below the ground down to which the equivalent modulus of [`elastic_equivalent`] is averaged (2B under the base) while the entered layers end above it; `None` when they reach it.
    pub fn uncovered_averaging_depth(layers: &[SoilLayer], width: f64, embedment: f64) -> Option<f64> {
        let needed = embedment + elastic_averaging_factor() * width.max(0.1);
        (layers.iter().map(|layer| layer.depth_bottom).fold(0.0, f64::max) + 1e-9 < needed).then_some(needed)
    }

    /// 📐️ Layered immediate settlement with the equivalent modulus E_m = Σh/Σ(h/E) and mean ν over the depth 2B; returns (s, governing layer id).
    pub fn elastic_settlement_layered(layers: &[SoilLayer], width: f64, length: f64, embedment: f64, q_pa: f64) -> (f64, String) {
        match elastic_equivalent(layers, width, embedment) {
            Some((nu, e_m, id)) => (elastic_settlement_m(q_pa, width, length, nu, e_m), id),
            None => (0.0, layers.first().map(|l| l.id.clone()).unwrap_or_default()),
        }
    }

    /// 📐️ Pile-type specific partial factors (γ_b, γ_s) and ground-test ξ3, ξ4: the sets R1 (bored 1.25/1.0, CFA 1.1/1.0, driven 1.0/1.0) and R4 (bored 1.6/1.3, CFA 1.45/1.3, driven 1.3/1.3) distinguish the pile type (EN 1997-1:2004 Tables A.6-A.8), all other sets use the approach value.
    pub fn pile_type_factors(pile_type: &str, n_profiles: u32, base: &AnnexParams, approach: DesignApproach) -> (f64, f64, f64, f64) {
        let (xi3, xi4) = pile_correlation_factors(n_profiles);
        let key = pile_type.trim().to_ascii_lowercase();
        let bored = matches!(key.as_str(), "bored" | "bohr" | "bohrpfahl");
        let cfa = matches!(key.as_str(), "cfa" | "sob" | "schnecke");
        match approach {
            DesignApproach::Da1Geo => if bored { (1.6, 1.3, xi3, xi4) } else if cfa { (1.45, 1.3, xi3, xi4) } else { (1.3, 1.3, xi3, xi4) },
            DesignApproach::Da1Str => if bored { (1.25, 1.0, xi3, xi4) } else if cfa { (1.1, 1.0, xi3, xi4) } else { (1.0, 1.0, xi3, xi4) },
            _ => (base.gamma_b, base.gamma_s, xi3, xi4),
        }
    }

    pub fn pile_design_resistance_typed(r_b_k: f64, r_s_k: f64, gamma_b: f64, gamma_s: f64) -> f64 {
        r_b_k / gamma_b + r_s_k / gamma_s
    }

    pub fn is_cohesive_layer(layer: &SoilLayer) -> bool {
        let t = layer.soil_type.as_str().to_ascii_lowercase();
        layer.cohesion_undrained > 1.0
            || t.contains("clay")
            || t.contains("ton")
            || t.contains("cohesive")
    }

    /// 📐️ Rankine active earth-pressure coefficient K_a = tan²(45°−φ′/2).
    pub fn ka_rankine(phi_deg: f64) -> f64 { ep::ka_rankine(phi_deg, 0.0) }

    /// 📐️ Jáky at-rest coefficient K₀ = (1−sin φ′)·√OCR (Mayne-Kulhawy form).
    pub fn k0_jaky(phi_deg: f64, ocr: f64) -> f64 { ep::k0(phi_deg, ocr, 0.0) }

    /// 📐️ Select earth-pressure coefficient by DIN 4085 wall-movement regime, for the batter of the wall back and the slope of the ground.
    pub fn earth_pressure_coefficient(phi_deg: f64, mode: &str, ocr: f64, delta_deg: f64, (batter_deg, slope_deg): (f64, f64)) -> (f64, &'static str) {
        let key = mode.trim().to_ascii_lowercase().replace(['-', '_', ' '], "");
        match key.as_str() {
            "atrest" | "k0" | "ruhe" => (ep::k0(phi_deg, ocr, slope_deg), "K0"),
            "increasedactive" | "erhohteaktiv" | "erhöhtaktiv" | "increased" => {
                (increased_active(ep::ka_coulomb(phi_deg, delta_deg, batter_deg, slope_deg), ep::k0(phi_deg, ocr, slope_deg)), "Ka*")
            }
            _ => (ep::ka_coulomb(phi_deg, delta_deg, batter_deg, slope_deg), "Ka-Coulomb"),
        }
    }

    /// 🧱️ Increased active coefficient between K_a and K_0 with the registered share of the at-rest pressure.
    pub fn increased_active(ka: f64, k0: f64) -> f64 {
        let share = crate::catalogue::registered("9.5.2.increased-active-share");
        (1.0 - share) * ka + share * k0
    }

    fn layer_containing(layers: &[SoilLayer], depth: f64) -> Option<&SoilLayer> {
        layers.iter().find(|l| depth >= l.depth_top - 1e-9 && depth <= l.depth_bottom + 1e-9)
    }

    /// ⛰️ Overall stability of one slope: the Bishop factor of its least favourable circle and water table, that table, the factor under the other table and the slice mobilisation `(s, μ)` of the governing circle (`s` in `[0, 1]` across the slip width).
    #[derive(Clone, Debug, PartialEq)]
    pub struct SlopeStability {
        pub factor: f64,
        pub water: WaterTable,
        pub other: Option<f64>,
        pub slices: Vec<(f64, f64)>,
        /// 🌀️ Centre abscissa from the crest, centre elevation above the toe and radius of the governing circle; `None` without a factor.
        pub circle: Option<[f64; 3]>,
        /// 🕳️ Greatest depth [m] below the crest that a circle reaches where no soil layer is entered; such circles have no factor, 0 when every circle stays in the entered ground.
        pub uncovered: f64,
    }

    /// 💧 The water tables a groundwater depth can mean at a slope. The document states a depth below the surface but neither the shape of the table nor free water in front of the slope, so both are computed and the less favourable one governs.
    pub const SLOPE_WATER_TABLES: [WaterTable; 2] = [WaterTable::Parallel, WaterTable::Horizontal];

    /// 🕳️ Lowest points of the searched circles below the toe, as multiples of the slope height.
    const SLOPE_TOE_DEPTHS: [f64; 5] = [0.0, 0.15, 0.3, 0.6, 1.0];

    /// 📏️ Depths a search follows at most below the toe; beyond that the deepest one of each equal part stands for its part.
    const SLOPE_LAYER_DEPTHS: usize = 24;

    /// 📏️ Thinnest searched slip body as a share of the slope height, measured vertically at its thickest place. Thinner skins belong to the infinite slope (SLOPE-03); a setting of this program, not of a standard.
    pub const SLIP_LEAST_THICKNESS: f64 = 0.05;

    /// 🪨️ Lowest points below the toe [m] of the circles that follow the ground: the middle and the lower end of every layer below the toe, down to the bottom of the entered layers or as far as a circle can reach. A circle whose centre lies at least as high above the toe as its lowest point lies below it cuts the toe level over more than 2·√3 times that depth, which has to fit between the ends of the slope.
    fn slope_layer_depths(layers: &[SoilLayer], height: f64, run: f64, margin: f64) -> Vec<f64> {
        let reach = (margin + 0.5 * run) / 3.0_f64.sqrt();
        let mut depths: Vec<f64> = layers.iter().map(|layer| ((layer.depth_top - height).max(0.0), (layer.depth_bottom - height).min(reach))).filter(|(top, bottom)| *bottom > *top + 1e-9).flat_map(|(top, bottom)| [0.5 * (top + bottom), bottom]).collect();
        depths.sort_by(f64::total_cmp);
        depths.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        if depths.len() <= SLOPE_LAYER_DEPTHS {
            return depths;
        }
        let parts: std::collections::BTreeMap<usize, f64> = depths.into_iter().map(|depth| ((depth / reach * SLOPE_LAYER_DEPTHS as f64).ceil() as usize, depth)).collect();
        parts.into_values().collect()
    }

    /// 🕳️ Lowest point [m] of the searched circles below the crest.
    pub fn slope_search_depth(layers: &[SoilLayer], height: f64, angle_deg: f64, length: f64) -> f64 {
        let run = height / angle_deg.to_radians().clamp(0.05, 1.45).tan();
        height + slope_layer_depths(layers, height, run, length.max(run)).last().map_or(height, |depth| depth.max(height))
    }

    /// 🌀️ Bishop factor of one circle `[xc, yc, r]` with the mobilisation of its slices.
    struct CircleFactor {
        factor: f64,
        slices: Vec<(f64, f64)>,
        circle: [f64; 3],
        thickness: f64,
    }

    fn less_favourable(found: [Option<CircleFactor>; 2], uncovered: f64) -> SlopeStability {
        let factor = |at: usize| found[at].as_ref().map(|found| found.factor);
        let governing = usize::from(factor(1).is_some_and(|horizontal| factor(0).is_none_or(|parallel| horizontal < parallel)));
        let other = factor(1 - governing);
        let water = SLOPE_WATER_TABLES[governing];
        match found.into_iter().nth(governing).flatten() {
            Some(CircleFactor { factor, slices, circle, .. }) => SlopeStability { factor, water, other, slices, circle: Some(circle), uncovered },
            None => SlopeStability { factor: f64::NAN, water, other, slices: Vec::new(), circle: None, uncovered },
        }
    }

    /// 📐️ Simplified Bishop factor of safety by slice equilibrium over a circle search (EN 1997-1 §11), the smaller one of [`SLOPE_WATER_TABLES`]; the partial factors are those of the overall-stability set (`Geo3`); NaN (indeterminate, never a pass) when no admissible circle exists; `None` when `governing_layer_id` is empty or not found among layers.
    pub fn bishop_fos_slices(
        layers: &[SoilLayer], governing_layer_id: &str, height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, gamma_phi: f64, gamma_c: f64,
    ) -> Option<f64> {
        bishop_search(layers, governing_layer_id, height, angle_deg, length, crest, gwl, gamma_phi, gamma_c, &mut |_| true).map(|found| found.factor)
    }

    /// 🏋️ Design load on the crest of a slope [Pa]: the entered characteristic load as a variable action of the GEO-3 set, 0 while it is not entered.
    pub fn design_crest_load(slope: &semio_s_artifact_norm_en1997_model::Slope, geo3: &AnnexParams) -> f64 {
        slope.crest_load.unwrap_or(0.0) * geo3.gamma_q
    }

    /// 📐️ The plane part of [`slope_search`].
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground and the factors are independent inputs")]
    pub fn bishop_search(
        layers: &[SoilLayer], governing_layer_id: &str, height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, gamma_phi: f64, gamma_c: f64, step: &mut dyn FnMut(f32) -> bool,
    ) -> Option<SlopeStability> {
        slope_search(layers, governing_layer_id, height, angle_deg, length, crest, gwl, gamma_phi, gamma_c, 0.0, step).map(|(plane, _)| plane)
    }

    /// ⚖️ Whether no searched plane circle has a factor below 1, the verdict of [`bishop_search`]; the first circle below 1 ends the search.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground and the factors are independent inputs")]
    pub fn slope_stands(
        layers: &[SoilLayer], governing_layer_id: &str, height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, gamma_phi: f64, gamma_c: f64, step: &mut dyn FnMut(f32) -> bool,
    ) -> bool {
        search_circles(layers, governing_layer_id, height, angle_deg, length, crest, gwl, gamma_phi, gamma_c, 0.0, 1.0, step).is_some_and(|(plane, _)| plane.factor >= 1.0)
    }

    /// 🔎️ The state of one circle search: the slope with its ground and factors, the least favourable plane circle under each of [`SLOPE_WATER_TABLES`] and the least favourable extruded body.
    struct SlopeSearch<'a> {
        layers: &'a [SoilLayer],
        height: f64,
        beta: f64,
        run: f64,
        margin: f64,
        crest: f64,
        gwl: f64,
        gamma_phi: f64,
        gamma_c: f64,
        width: f64,
        lowest: f64,
        best: [Option<CircleFactor>; 2],
        body: Option<SlipBody>,
        uncovered: f64,
    }

    impl SlopeSearch<'_> {
        fn ground(&self, x: f64) -> f64 {
            if x <= 0.0 { self.height } else { (self.height - x * self.beta.tan()).max(0.0) }
        }

        /// 🌀️ The circle that enters the ground at `entry` and leaves it at `exit`, either bulging by a share of the chord or touching a level above the toe from above; `None` when it would overhang at its entry or leave the searched depth.
        fn between(&self, [entry, exit, bulge]: [f64; 3], touching: Option<f64>) -> Option<[f64; 3]> {
            let (from, to) = (self.ground(entry), self.ground(exit));
            let dx = exit - entry;
            if dx <= 1e-6 || entry < -self.margin || entry > self.run || exit < 0.0 || exit > self.run + self.margin {
                return None;
            }
            let circle = if let Some(level) = touching {
                let (a, b) = (from - level, (to - level).max(0.0));
                if a <= 1e-6 || to < level - 1e-9 {
                    return None;
                }
                let spanned = |r: f64| (a * (2.0 * r - a)).max(0.0).sqrt() + (b * (2.0 * r - b)).max(0.0).sqrt();
                let (mut low, mut high) = (a, a + dx * dx / a);
                if spanned(low) > dx {
                    return None;
                }
                for _ in 0..50 {
                    let middle = 0.5 * (low + high);
                    if spanned(middle) < dx { low = middle } else { high = middle }
                }
                let r = 0.5 * (low + high);
                [entry + (a * (2.0 * r - a)).max(0.0).sqrt(), level + r, r]
            } else {
                if !(1e-3..=0.5).contains(&bulge) {
                    return None;
                }
                let dy = to - from;
                let chord = dx.hypot(dy);
                let depth = bulge * chord;
                let r = (0.25 * chord * chord + depth * depth) / (2.0 * depth);
                [0.5 * (entry + exit) - dy / chord * (r - depth), 0.5 * (from + to) + dx / chord * (r - depth), r]
            };
            (circle[1] >= from - 1e-9 && circle[2] - circle[1] <= self.lowest + 1e-9).then_some(circle)
        }

        /// 🌀️ The factor of `circle` under the water table `table`, infinite without one; a smaller one is kept as the governing plane circle or extruded body. Bodies thinner than [`SLIP_LEAST_THICKNESS`] do not count.
        fn factor(&mut self, circle: [f64; 3], table: usize) -> f64 {
            let water = SLOPE_WATER_TABLES[table];
            let found = bishop_circle_detail(self.layers, self.height, self.beta, self.run, self.margin, self.crest, circle, self.gwl, water, self.gamma_phi, self.gamma_c, 60, &mut self.uncovered);
            let Some(found) = found.filter(|found| found.thickness >= SLIP_LEAST_THICKNESS * self.height) else { return f64::INFINITY };
            let plane = found.factor;
            if self.width > 0.0 && self.body.is_none_or(|least| plane < least.extruded) {
                let body = extrude(self.layers, self.height, self.beta, self.crest, self.gwl, water, self.gamma_c, circle, self.width, plane);
                self.body = body.filter(|found| self.body.is_none_or(|least| found.extruded < least.extruded)).or(self.body);
            }
            if self.best[table].as_ref().is_none_or(|least| plane < least.factor) {
                self.best[table] = Some(found);
            }
            plane
        }

        /// 🌀️ The smallest plane factor found so far, infinite before the first.
        fn least(&self) -> f64 {
            self.best.iter().flatten().map(|found| found.factor).fold(f64::INFINITY, f64::min)
        }

        fn factor_between(&mut self, shape: [f64; 3], touching: Option<f64>, table: usize) -> f64 {
            self.between(shape, touching).map_or(f64::INFINITY, |circle| self.factor(circle, table))
        }
    }

    /// 📐️ The circle search of the overall stability: the least favourable plane circle and, for a `width` above 0, the least favourable extruded body, which can have another circle. Three families are searched: circles over a grid of centres with the lowest points [`SLOPE_TOE_DEPTHS`] and [`slope_layer_depths`]; circles between an entry on the crest or the face and an exit on the face, at the toe or in front of it, with several bulges and touching every layer boundary; and the best of these for each kind of exit and each boundary, varied in ever smaller steps by a fixed pseudorandom sequence, so equal slopes give equal numbers. `step(fraction)` is called while circles are searched and returns `false` to cancel; a cancelled search has no factor, so it never verifies. `None` for an unknown governing layer.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground and the factors are independent inputs")]
    pub fn slope_search(
        layers: &[SoilLayer], governing_layer_id: &str, height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, gamma_phi: f64, gamma_c: f64, width: f64, step: &mut dyn FnMut(f32) -> bool,
    ) -> Option<(SlopeStability, Option<SlipBody>)> {
        search_circles(layers, governing_layer_id, height, angle_deg, length, crest, gwl, gamma_phi, gamma_c, width, f64::NEG_INFINITY, step)
    }

    /// 📐️ [`slope_search`] that ends early with what it has as soon as a plane circle has a factor below `enough`.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground and the factors are independent inputs")]
    fn search_circles(
        layers: &[SoilLayer], governing_layer_id: &str, height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, gamma_phi: f64, gamma_c: f64, width: f64, enough: f64, step: &mut dyn FnMut(f32) -> bool,
    ) -> Option<(SlopeStability, Option<SlipBody>)> {
        const PARTS: usize = 8;
        const BULGES: [f64; 5] = [0.05, 0.1, 0.17, 0.26, 0.38];
        const KEPT: usize = 6;
        const ROUNDS: usize = 12;
        const VARIANTS: usize = 4;
        const SHRINK: f64 = 0.75;
        const WORTH_VARYING: f64 = 1.3;
        type Shapes = Vec<(f64, [f64; 3])>;
        fn keep(shapes: &mut Shapes, factor: f64, shape: [f64; 3]) {
            if factor.is_finite() && (shapes.len() < KEPT || shapes.last().is_some_and(|last| factor < last.0)) {
                shapes.insert(shapes.partition_point(|kept| kept.0 <= factor), (factor, shape));
                shapes.truncate(KEPT);
            }
        }
        if governing_layer_id.trim().is_empty() || !layers.iter().any(|l| l.id == governing_layer_id) {
            return None;
        }
        let beta = angle_deg.to_radians().clamp(0.05, 1.45);
        let run = height / beta.tan();
        let margin = length.max(run);
        let depths: Vec<(f64, f64)> = SLOPE_TOE_DEPTHS.iter().map(|depth| (depth * height, height)).chain(slope_layer_depths(layers, height, run, margin).into_iter().map(|depth| (depth, depth.max(height)))).collect();
        let lowest = depths.iter().map(|(depth, _)| *depth).fold(height, f64::max);
        let mut search = SlopeSearch { layers, height, beta, run, margin, crest, gwl, gamma_phi, gamma_c, width, lowest, best: [None, None], body: None, uncovered: 0.0 };
        let cancelled = || Some((less_favourable([None, None], 0.0), None));
        for (at, (depth, scale)) in depths.iter().enumerate() {
            if !step(0.3 * (at + 1) as f32 / depths.len() as f32) {
                return cancelled();
            }
            if search.least() < enough {
                return Some((less_favourable(search.best, search.uncovered), None));
            }
            for xc_f in [0.0, 0.15, 0.3, 0.45, 0.6, 0.75, 0.9, 1.05] {
                for yc_f in [1.0, 1.4, 1.8, 2.4, 3.2] {
                    for table in 0..SLOPE_WATER_TABLES.len() {
                        search.factor([xc_f * margin, yc_f * scale, yc_f * scale + depth], table);
                    }
                }
            }
        }
        let part = |index: usize| index as f64 / PARTS as f64;
        let entries: Vec<f64> = (0..=PARTS).map(|index| -part(PARTS - index).powi(2) * margin).chain((1..=PARTS).map(|index| part(index) * run)).collect();
        let exits: Vec<(usize, f64)> = (0..=PARTS).map(|index| (usize::from(index == PARTS), part(index) * run)).chain((1..=PARTS).map(|index| (2, run + part(index).powi(2) * margin))).collect();
        let mut levels: Vec<f64> = layers.iter().map(|layer| height - layer.depth_bottom).filter(|level| *level < height && *level >= -lowest - 1e-9).collect();
        levels.sort_by(|a, b| b.total_cmp(a));
        levels.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        levels.truncate(SLOPE_LAYER_DEPTHS);
        let families: Vec<Option<f64>> = std::iter::once(None).chain(levels.into_iter().map(Some)).collect();
        let mut kept = vec![Shapes::new(); 2 * 3 * families.len()];
        let place = |table: usize, kind: usize, family: usize| (table * 3 + kind) * families.len() + family;
        for (at, entry) in entries.iter().enumerate() {
            if !step(0.3 + 0.3 * (at + 1) as f32 / entries.len() as f32) {
                return cancelled();
            }
            if search.least() < enough {
                return Some((less_favourable(search.best, search.uncovered), None));
            }
            for (kind, exit) in exits.iter().filter(|(_, exit)| exit - entry >= 0.05 * run) {
                for (family, touching) in families.iter().enumerate() {
                    let bulges = if touching.is_some() { &BULGES[..1] } else { &BULGES[..] };
                    for bulge in bulges {
                        for table in 0..SLOPE_WATER_TABLES.len() {
                            let shape = [*entry, *exit, *bulge];
                            let factor = search.factor_between(shape, *touching, table);
                            keep(&mut kept[place(table, *kind, family)], factor, shape);
                        }
                    }
                }
            }
        }
        let mut state = 1997_u64;
        let mut random = move || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as f64 / 1_073_741_824.0 - 1.0
        };
        let groups = kept.len();
        for (at, mut shapes) in kept.into_iter().enumerate() {
            if !step(0.6 + 0.4 * (at + 1) as f32 / groups as f32) {
                return cancelled();
            }
            let governing = search.least();
            if governing < enough {
                return Some((less_favourable(search.best, search.uncovered), None));
            }
            let (table, touching) = (at / (3 * families.len()), families[at % families.len()]);
            if shapes.first().is_none_or(|best| best.0 > WORTH_VARYING * governing) {
                continue;
            }
            let mut stride = 1.0;
            for _ in 0..ROUNDS {
                for (_, [entry, exit, bulge]) in shapes.clone() {
                    for _ in 0..VARIANTS {
                        let across = [if entry <= 0.0 { margin } else { run }, if exit >= run { margin } else { run }].map(|length| stride * length / PARTS as f64);
                        let varied = [entry + across[0] * random(), exit + across[1] * random(), bulge + 0.08 * stride * random()];
                        let factor = search.factor_between(varied, touching, table);
                        keep(&mut shapes, factor, varied);
                    }
                }
                stride *= SHRINK;
            }
        }
        Some((less_favourable(search.best, search.uncovered), search.body))
    }

    /// 🧱️ Total weight [Pa] of the soil column between two depths below the crest, layer by layer with the saturated weight below the water depth; `None` when the entered layers do not fill the column.
    fn column_weight(layers: &[SoilLayer], top: f64, bottom: f64, water_depth: f64) -> Option<f64> {
        let (weight, filled) = layers.iter().fold((0.0, 0.0), |(weight, filled), layer| {
            let (from, to) = (layer.depth_top.max(top), layer.depth_bottom.min(bottom));
            let thickness = (to - from).max(0.0);
            let wet = (to - from.max(water_depth)).clamp(0.0, thickness);
            (weight + layer.gamma * (thickness - wet) + (layer.gamma_prime + 9_810.0) * wet, filled + thickness)
        });
        (filled + 1e-6 >= bottom - top).then_some(weight)
    }

    /// ↔️ The abscissas between which the lower arc of a circle lies below the ground, from its chords with the crest, the face and the toe level; `None` when the arc lies above the ground everywhere.
    fn arc_below_ground([xc, yc, r]: [f64; 3], height: f64, fall: f64, run: f64) -> Option<(f64, f64)> {
        [(f64::NEG_INFINITY, 0.0, height, 0.0), (0.0, run, height, -fall), (run, f64::INFINITY, 0.0, 0.0)]
            .into_iter()
            .filter_map(|(from, to, level, rise)| {
                let above = level + rise * xc - yc;
                let square = 1.0 + rise * rise;
                let reach = r * r * square - above * above;
                if reach < 0.0 {
                    return (above > 0.0).then_some(((xc - r).max(from), (xc + r).min(to)));
                }
                let [first, last] = [-1.0, 1.0].map(|side| (side * reach.sqrt() - rise * above) / square);
                let left = if above + rise * first > 0.0 { -r } else { first };
                let right = if above + rise * last > 0.0 { r } else { last };
                Some(((xc + left).max(from), (xc + right).min(to)))
            })
            .filter(|(left, right)| left <= right)
            .reduce(|(left, right), (from, to)| (left.min(from), right.max(to)))
    }

    /// 🍰️ Bishop factor of one circle with the local mobilisation F·d_i/r_i of every slice (`(s, μ)`, `s` in `[0, 1]` across the slip width); `None` when no sliding mass develops, a slice rests on a layer without an entered strength or a slice reaches a depth without a soil layer, which raises `uncovered`. The weight follows the layer at mid-height of the slice, the strength the layer at its base.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground, the circle and the factors are independent inputs")]
    fn bishop_circle_detail(
        layers: &[SoilLayer], height: f64, beta: f64, run: f64, margin: f64, crest: f64, circle: [f64; 3], gwl: f64, water: WaterTable,
        gamma_phi: f64, gamma_c: f64, n_slices: usize, uncovered: &mut f64,
    ) -> Option<CircleFactor> {
        let [xc, yc, r] = circle;
        let fall = beta.tan();
        let ground = |x: f64| if x <= 0.0 { height } else if x >= run { 0.0 } else { height - x * fall };
        let base = |x: f64| { let under = r * r - (x - xc).powi(2); if under < 0.0 { None } else { Some(yc - under.sqrt()) } };
        let (from, to) = arc_below_ground(circle, height, fall, run)?;
        let station = |x: f64| ((x - xc + r) / (2.0 * r) * 800.0).clamp(0.0, 800.0);
        let below = |i: usize| { let x = xc - r + 2.0 * r * i as f64 / 800.0; base(x).is_some_and(|y| y < ground(x)).then_some(x) };
        let stations = (station(from).floor() as usize).saturating_sub(1)..=(station(to).ceil() as usize + 1).min(800);
        let (xa, xb) = (stations.clone().find_map(below)?, stations.rev().find_map(below)?);
        if xb - xa < 1e-6 || xa < -margin - 1e-9 || xb > run + margin + 1e-9 {
            return None;
        }
        let dx = (xb - xa) / n_slices as f64;
        let mut slices = Vec::with_capacity(n_slices);
        let (mut drive, mut outside, mut thickness) = (0.0, false, 0.0_f64);
        for i in 0..n_slices {
            let x = xa + (i as f64 + 0.5) * dx;
            let (Some(yb), yg) = (base(x), ground(x)) else { return None };
            let h_slice = (yg - yb).max(0.0);
            if h_slice < 1e-9 {
                continue;
            }
            thickness = thickness.max(h_slice);
            let y_w = water.level(height - gwl, height, yg);
            let (Some(weight), Some(at_base)) = (column_weight(layers, height - yg, height - yb, height - y_w), layer_containing(layers, height - yb)) else {
                *uncovered = uncovered.max(height - yb);
                outside = true;
                continue;
            };
            if at_base.phi_prime_deg <= 0.0 && at_base.cohesion_effective <= 0.0 {
                return None;
            }
            let w = (weight + if x <= 0.0 { crest } else { 0.0 }) * dx;
            let u = 9_810.0 * (y_w - yb).max(0.0) * dx;
            let alpha = ((xc - x) / r).asin();
            drive += w * alpha.sin();
            let tan_phi = at_base.phi_prime_deg.to_radians().tan() / gamma_phi;
            slices.push(SliceForces { resisting: at_base.cohesion_effective / gamma_c * dx + (w - u).max(0.0) * tan_phi, sin: alpha.sin(), cos: alpha.cos(), tan_phi, weight: w, at: (x - xa) / (xb - xa) });
        }
        if outside || drive <= 1e-9 {
            return None;
        }
        let mut f = 1.5_f64;
        for _ in 0..200 {
            let mut resist = 0.0;
            for slice in &slices {
                let m_alpha = slice.cos + slice.sin * slice.tan_phi / f;
                if m_alpha <= 0.2 {
                    return None;
                }
                resist += slice.resisting / m_alpha;
            }
            let next = resist / drive;
            if !next.is_finite() || next <= 0.0 {
                return None;
            }
            if (next - f).abs() < 1e-9 {
                return Some(CircleFactor { factor: next, slices: mobilisation(&slices, next), circle, thickness });
            }
            f = next;
        }
        Some(CircleFactor { factor: f, slices: mobilisation(&slices, f), circle, thickness })
    }

    /// 🍰️ What the iteration for the factor needs of one slice: the resisting force before the division by `m_α`, the angle of its base, its weight and its place `at` in `[0, 1]` across the slip width.
    struct SliceForces {
        resisting: f64,
        sin: f64,
        cos: f64,
        tan_phi: f64,
        weight: f64,
        at: f64,
    }

    fn mobilisation(slices: &[SliceForces], f: f64) -> Vec<(f64, f64)> {
        slices.iter().map(|slice| {
            let resist = slice.resisting / (slice.cos + slice.sin * slice.tan_phi / f);
            (slice.at, if resist > 1e-9 { (f * slice.weight * slice.sin / resist).max(0.0) } else { 0.0 })
        }).collect()
    }

    /// 🎯️ [`SlopeStability`] of ONE user-chosen circle (centre abscissa from the crest, centre elevation above the toe, radius); `None` for an unknown governing layer, a NaN factor when the circle develops no sliding mass.
    #[allow(clippy::too_many_arguments)]
    pub fn bishop_circle(
        layers: &[SoilLayer], governing_layer_id: &str, height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, gamma_phi: f64, gamma_c: f64, centre_x: f64, centre_z: f64, radius: f64,
    ) -> Option<SlopeStability> {
        if governing_layer_id.trim().is_empty() || !layers.iter().any(|l| l.id == governing_layer_id) {
            return None;
        }
        let beta = angle_deg.to_radians().clamp(0.05, 1.45);
        let run = height / beta.tan();
        let mut uncovered = 0.0;
        let found = SLOPE_WATER_TABLES.map(|water| bishop_circle_detail(layers, height, beta, run, length.max(run), crest, [centre_x, centre_z, radius], gwl, water, gamma_phi, gamma_c, 60, &mut uncovered));
        Some(less_favourable(found, uncovered))
    }

    /// 🍰️ Layered Bishop factor of the circle `[xc, yc, r]` under one water table with a chosen number of slices; the checks use 60.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground, the circle and the factors are independent inputs")]
    pub fn circle_factor(layers: &[SoilLayer], height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, water: WaterTable, gamma_phi: f64, gamma_c: f64, circle: [f64; 3], slices: usize) -> Option<f64> {
        let beta = angle_deg.to_radians().clamp(0.05, 1.45);
        let run = height / beta.tan();
        bishop_circle_detail(layers, height, beta, run, length.max(run), crest, circle, gwl, water, gamma_phi, gamma_c, slices, &mut 0.0).map(|found| found.factor)
    }

    /// 🧱️ A slip circle extruded to a body of finite width in layered ground: the plane factor of the circle, the gain of its two end faces, their sum, the volume [m³], the circle `[xc, yc, r]` and its water table.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct SlipBody {
        pub plane: f64,
        pub gain: f64,
        pub extruded: f64,
        pub volume: f64,
        pub circle: [f64; 3],
        pub water: WaterTable,
    }

    /// 🧱️ [`SlipBody`] of the circle `[xc, yc, r]`: the layered Bishop factor plus `2 ∬ c_d ρ dA / (R Σ W sin α · B)`, where every part of an end face carries the cohesion of the layer it cuts. Friction on the end faces is left out, which is on the safe side; a layer without cohesion gives no gain. Own simplification for EN 1997-1 11.5, not stated in the standard.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground, the circle and the factors are independent inputs")]
    pub fn slip_body(layers: &[SoilLayer], height: f64, angle_deg: f64, length: f64, crest: f64, gwl: f64, water: WaterTable, gamma_phi: f64, gamma_c: f64, circle: [f64; 3], width: f64) -> Option<SlipBody> {
        let plane = circle_factor(layers, height, angle_deg, length, crest, gwl, water, gamma_phi, gamma_c, circle, 60)?;
        extrude(layers, height, angle_deg.to_radians().clamp(0.05, 1.45), crest, gwl, water, gamma_c, circle, width, plane)
    }

    /// 🧱️ The body of a circle whose plane factor is known.
    #[allow(clippy::too_many_arguments, reason = "the slope, its ground, the circle and the factors are independent inputs")]
    fn extrude(layers: &[SoilLayer], height: f64, beta: f64, crest: f64, gwl: f64, water: WaterTable, gamma_c: f64, circle: [f64; 3], width: f64, plane: f64) -> Option<SlipBody> {
        const COLUMNS: usize = 400;
        let [xc, yc, r] = circle;
        let dx = 2.0 * r / COLUMNS as f64;
        let (mut drive, mut moment, mut area) = (0.0, 0.0, 0.0);
        for column in 0..COLUMNS {
            let x = xc - r + (column as f64 + 0.5) * dx;
            let ground = if x <= 0.0 { height } else { (height - x * beta.tan()).max(0.0) };
            let base = yc - (r * r - (x - xc).powi(2)).max(0.0).sqrt();
            if base >= ground {
                continue;
            }
            let water_depth = height - water.level(height - gwl, height, ground);
            drive += (column_weight(layers, height - ground, height - base, water_depth)? + if x <= 0.0 { crest } else { 0.0 }) * dx * (xc - x) / r;
            area += (ground - base) * dx;
            for layer in layers {
                let (top, bottom) = ((height - layer.depth_top).min(ground), (height - layer.depth_bottom).max(base));
                if top > bottom {
                    moment += layer.cohesion_effective.max(0.0) / gamma_c * (top - bottom) * dx * (x - xc).hypot(0.5 * (top + bottom) - yc);
                }
            }
        }
        let gain = 2.0 * moment / (r * drive * width);
        (drive > 0.0 && width > 0.0 && gain.is_finite()).then_some(SlipBody { plane, gain, extruded: plane + gain, volume: area * width, circle, water })
    }

    /// 📐️ Registry key of the soil class in the GK1 presumptive bearing table; fill has none, its strength differs from place to place.
    pub fn presumptive_soil_key(soil_type: SoilType) -> Option<&'static str> {
        match soil_type {
            SoilType::Gravel => Some("gravel"),
            SoilType::Sand => Some("sand"),
            SoilType::Silt => Some("silt"),
            SoilType::Clay => Some("clay"),
            SoilType::Fill => None,
        }
    }

    /// 📐️ DIN 1054 Table A.6.10-style presumptive design bearing pressure [Pa] for GK1 from the unverified registry rows `ndp.en1997.gk1.presumptive.*`; `None` for a soil without a row.
    pub fn presumptive_bearing_pa(soil_type: SoilType, embedment: f64) -> Option<f64> {
        let base = semio_s_plugin_norm_compliance::ndp_cell_common("ndp.en1997.gk1.presumptive", &[presumptive_soil_key(soil_type)?]);
        let gain = semio_s_plugin_norm_compliance::ndp_cell_common("ndp.en1997.gk1.presumptive", &["embedment-gain"]);
        let cap = semio_s_plugin_norm_compliance::ndp_cell_common("ndp.en1997.gk1.presumptive", &["embedment-cap"]);
        Some(base * (1.0 + gain * embedment.min(cap)))
    }
}

pub mod part_2 {
    use crate::*;
    pub use crate::catalogue::investigation::{min_investigation_depth_m, min_pile_investigation_depth_m, n1_60, phi_from_cpt_deg, phi_from_n1_60_deg};

    /// 📐️ φ′ [°] from the SPT blow count: (N1)60 = N·C_N and [`phi_from_n1_60_deg`].
    pub fn phi_from_spt_deg(n_spt: f64, sigma_v0_eff_pa: f64) -> f64 {
        phi_from_n1_60_deg(n1_60(n_spt, sigma_v0_eff_pa))
    }

    /// 📐️ Minimum investigation depth by geotechnical category: the depth rule is category independent, GK 3 additionally tightens the point spacing.
    pub fn min_investigation_depth_for_gk(b: f64, _gk: u8) -> f64 { min_investigation_depth_m(b) }

    /// 📐️ Effective overburden [Pa] the correlations use: the given one, at least the registered minimum (own assumption).
    pub fn correlation_overburden_pa(overburden_pa: f64) -> f64 {
        overburden_pa.max(crate::catalogue::registered("2.phi-correlation.overburden-min"))
    }

    /// 📐️ Investigation-only φ′ from CPT/SPT correlations (EN 1997-2); ignores stated φ′.
    pub fn investigation_phi_deg(layer: &SoilLayer, overburden_pa: f64) -> Option<(f64, &'static str)> {
        let sigma = correlation_overburden_pa(overburden_pa);
        let mut best: Option<(f64, &'static str)> = None;
        if layer.cpt_qc > 0.0 {
            best = Some((phi_from_cpt_deg(layer.cpt_qc, sigma), "cpt"));
        }
        if layer.spt_n > 0.0 {
            let derived = phi_from_spt_deg(layer.spt_n, sigma);
            best = match best {
                Some((phi, _)) if derived + 1e-9 < phi => Some((derived, "spt")),
                Some(other) => Some(other),
                None => Some((derived, "spt")),
            };
        }
        best
    }

    /// 📐️ Cautious characteristic φ′ = min(stated, investigation) per EN 1997-1 §2.4.5.2.
    pub fn characteristic_phi_deg(layer: &SoilLayer, overburden_pa: f64) -> (f64, &'static str) {
        let mut phi = layer.phi_prime_deg;
        let mut src = "stated";
        if let Some((derived, dsrc)) = investigation_phi_deg(layer, overburden_pa) {
            if derived + 1e-9 < phi {
                phi = derived;
                src = dsrc;
            }
        }
        (phi, src)
    }
}
