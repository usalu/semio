//! 🧮️ Pure DIN 4108 and EN ISO 6946 helpers of the compliance checks: the surface resistances, the layer and total resistances, the U-value and the insulation thickness. See [`super`].

use super::*;

//#region 🔖️ComplianceHelpers
/// 🧱 Interior surface resistance for walls (EN ISO 6946 / DIN 4108-2), horizontal heat flow [m²K/W].
pub const R_SI_WALL: f64 = 0.13;

/// 🧱 Exterior surface resistance (EN ISO 6946) [m²K/W].
pub const R_SE: f64 = 0.04;

/// 🧱 Interior surface resistance for roofs (upward heat flow) [m²K/W].
pub const R_SI_ROOF: f64 = 0.10;

/// 🧱 Interior surface resistance for floors (downward heat flow) [m²K/W].
pub const R_SI_FLOOR: f64 = 0.17;

/// 📐️ Inclination [°] above which the heat flow counts as horizontal: EN ISO 6946 uses the value of horizontal flow up to 30° from the horizontal.
pub const UPRIGHT_ABOVE_DEG: f64 = 60.0;

/// 🦠 DIN 4108-2 §6.2 surface resistance of the mould criterion [m²K/W].
pub const R_SI_MOULD: f64 = 0.25;

/// 🦠 DIN 4108-2 §6.2 reference interior temperature of the mould criterion [°C].
pub const MOULD_T_INT_C: f64 = 20.0;

/// 🦠 DIN 4108-2 §6.2 reference interior relative humidity of the mould criterion [-].
pub const MOULD_RH_INT: f64 = 0.50;

/// 🦠 DIN 4108-2 §6.2 exterior temperature of the mould criterion [°C].
pub const MOULD_T_EXT_C: f64 = -5.0;

/// 📐️ EN ISO 6946 §6.7.2.4 largest R'_T/R''_T ratio for which the combined method is valid.
pub const COMBINED_METHOD_MAX_RATIO: f64 = 1.5;

/// 🦠 DIN 4108-2 mould criterion — temperature factor at interior surface for the reference climate (`MOULD_T_INT_C`, `MOULD_RH_INT`).
pub const F_RSI_MINIMUM: f64 = 0.70;

/// 🦠 Minimum temperature factor `f_Rsi,min = (θ_si,min − θ_e)/(θ_i − θ_e)` of the room climate: `θ_si,min` is the surface temperature at which the air of `rh_int` reaches the registered humidity `ndp.din4108-2.mould.surface-humidity` (Magnus inverse over water, rounded to 0.1 K), the factor is rounded to 0.01; 20 °C / 50 % gives exactly [`F_RSI_MINIMUM`] (θ_si,min = 12.6 °C).
pub fn f_rsi_minimum(t_int_c: f64, rh_int: f64) -> f64 {
    let ln = (rh_int * crate::part_3::saturation_vapor_pressure_pa(t_int_c) / semio_s_plugin_norm_compliance::ndp_common("ndp.din4108-2.mould.surface-humidity") / 610.5).ln();
    let theta_si_min = (237.3 * ln / (17.269 - ln) * 10.0).round() / 10.0;
    (((theta_si_min - MOULD_T_EXT_C) / (t_int_c - MOULD_T_EXT_C)) * 100.0).round() / 100.0
}

/// ❄️ DIN 4108-3 winter condensed mass limit for most constructions [kg/m²].
pub const GLASER_MASS_LIMIT: f64 = 1.0;

pub(super) fn loc(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

pub(super) fn entity_path(collection: &str, id: &str) -> String {
    format!("{collection}[id={id}]")
}

pub(super) fn entity_field_path(collection: &str, id: &str, field: &str) -> String {
    format!("{collection}[id={id}].{field}")
}

pub(super) fn layer_field_path(element_id: &str, layer_id: &str, field: &str) -> String {
    format!("elements[id={element_id}].layers[id={layer_id}].{field}")
}

pub(super) fn segment_field_path(element_id: &str, layer_id: &str, segment_id: &str, field: &str) -> String {
    format!("elements[id={element_id}].layers[id={layer_id}].segments[id={segment_id}].{field}")
}

pub(super) fn window_field_path(zone_id: &str, window_id: &str, field: &str) -> String {
    format!("zones[id={zone_id}].windows[id={window_id}].{field}")
}

pub(super) fn bridge_field_path(bridge_id: &str, field: &str) -> String {
    format!("thermalBridges[id={bridge_id}].{field}")
}

/// 🧱 ISO 6946 surface resistances: an element steeper than [`UPRIGHT_ABOVE_DEG`] has horizontal heat flow, a flatter one upward flow, or downward flow as a floor.
pub fn surface_resistances_inclined(kind: &str, adjacent: &str, inclination_deg: f64) -> (f64, f64) {
    let folded = inclination_deg.abs() % 180.0;
    let r_si = match kind {
        _ if folded.min(180.0 - folded) > UPRIGHT_ABOVE_DEG => R_SI_WALL,
        "floor" => R_SI_FLOOR,
        _ => R_SI_ROOF,
    };
    let r_se = match adjacent {
        "ground" | "cellar" | "unheated" | "otherHeated" => 0.0,
        _ => R_SE,
    };
    (r_si, r_se)
}

/// 📐️ Homogeneous layer thermal resistance R = d/λ [m²K/W] (EN ISO 6946 §6.1).
pub fn layer_resistance(layer: &LayerDocument) -> f64 {
    if layer.lambda <= 0.0 {
        return f64::INFINITY;
    }
    layer.thickness_m / layer.lambda
}

/// 🚫️ The citation of a comparison for which no demanding clause is known: the family alone, without part and section.
pub(super) fn no_clause() -> ClauseId {
    ClauseId::new("DIN 4108", "", "")
}

/// ⚖️ The closing sentence of a derived comparison: neither meeting nor exceeding it is a verdict until its clause is confirmed in print.
pub(super) fn derived_comparison_note(exceeded: bool) -> (&'static str, &'static str) {
    if exceeded {
        (" The comparison value is exceeded. It is derived, and no clause that demands it is known, so this is not a failure but an unverified point.", " Der Vergleichswert ist überschritten. Er ist abgeleitet, und eine Bestimmung, die ihn fordert, ist nicht bekannt; das ist daher kein Nichtbestehen, sondern ein ungeprüfter Punkt.")
    } else {
        (" The comparison value is met. It is derived, and no clause that demands it is known, so this proves nothing.", " Der Vergleichswert ist eingehalten. Er ist abgeleitet, und eine Bestimmung, die ihn fordert, ist nicht bekannt; das ist daher kein Nachweis.")
    }
}

/// 📖️ Leaves a met comparison open when its limit is fixed only in the program: `limit` names that limit, and a failure stays a failure.
pub fn limit_not_read(mut check: CheckResult, limit: (&str, &str)) -> CheckResult {
    use semio_s_plugin_norm_compliance::CheckStatus;
    if matches!(check.status, CheckStatus::Pass | CheckStatus::Warning) {
        check.status = CheckStatus::UnverifiedBasis;
        check.explanation = loc(
            &format!("{} The comparison is met, but {} has not been compared with the printed standard, so this proves nothing yet.", check.explanation.en, limit.0),
            &format!("{} Der Vergleich ist eingehalten, aber {} ist nicht mit der gedruckten Norm abgeglichen; das ist daher noch kein Nachweis.", check.explanation.de, limit.1),
        );
    }
    check
}

/// 📐️ ISO 6946 §6.7 lower bound — isothermal planes; inhomogeneous R_i = 1/Σ(f_j/R_ij).
pub fn layer_resistance_lower(layer: &LayerDocument) -> f64 {
    if layer.segments.is_empty() {
        return layer_resistance(layer);
    }
    let mut sum = 0.0;
    for seg in &layer.segments {
        if seg.fraction <= 0.0 || seg.lambda <= 0.0 {
            continue;
        }
        let r_ij = layer.thickness_m / seg.lambda;
        sum += seg.fraction / r_ij;
    }
    if sum <= 0.0 {
        f64::INFINITY
    } else {
        1.0 / sum
    }
}

/// 🔢 Largest number of section combinations through a segmented stack that the upper limit R'_T sums; the bound of this model, not of EN ISO 6946.
pub const SECTION_COMBINATION_LIMIT: usize = 4096;

/// 🔢 Number of section combinations through a stack: the product of the segments with a share of every layer. `None` above [`SECTION_COMBINATION_LIMIT`].
pub fn section_combinations(layers: &[LayerDocument]) -> Option<usize> {
    layers.iter().try_fold(1usize, |count, layer| {
        let choices = layer.segments.iter().filter(|segment| segment.fraction > 0.0).count().max(1);
        count.checked_mul(choices).filter(|count| *count <= SECTION_COMBINATION_LIMIT)
    })
}

/// 📐️ EN ISO 6946 §6.7.2 upper limit R'_T = 1/Σ(f_a·f_b·…/R_T,combination) over every section combination of all inhomogeneous layers (homogeneous layers form one section); not a number above [`SECTION_COMBINATION_LIMIT`] combinations, which [`resistance_gap`] reports.
pub fn total_resistance_upper(layers: &[LayerDocument], r_si: f64, r_se: f64) -> f64 {
    if section_combinations(layers).is_none() {
        return f64::NAN;
    }
    let sections: Vec<Vec<(f64, f64)>> = layers
        .iter()
        .map(|layer| {
            if layer.segments.is_empty() {
                vec![(1.0, layer_resistance(layer))]
            } else {
                layer
                    .segments
                    .iter()
                    .filter(|seg| seg.fraction > 0.0)
                    .map(|seg| (seg.fraction, if seg.lambda > 0.0 { layer.thickness_m / seg.lambda } else { f64::INFINITY }))
                    .collect()
            }
        })
        .collect();
    if sections.iter().any(Vec::is_empty) {
        return f64::INFINITY;
    }
    let mut index = vec![0usize; sections.len()];
    let mut sum_f_over_r = 0.0;
    loop {
        let (fraction, r_t) = sections
            .iter()
            .zip(&index)
            .fold((1.0, r_si + r_se), |(f, r), (options, i)| (f * options[*i].0, r + options[*i].1));
        if r_t > 0.0 && r_t.is_finite() {
            sum_f_over_r += fraction / r_t;
        }
        let mut k = 0;
        while k < index.len() {
            index[k] += 1;
            if index[k] < sections[k].len() {
                break;
            }
            index[k] = 0;
            k += 1;
        }
        if k == index.len() {
            break;
        }
    }
    if sum_f_over_r <= 0.0 {
        f64::INFINITY
    } else {
        1.0 / sum_f_over_r
    }
}

/// 📐️ ISO 6946 §6.7 lower bound R_T,lower = R_si + Σ R_i + R_se.
pub fn total_resistance_lower(layers: &[LayerDocument], r_si: f64, r_se: f64) -> f64 {
    r_si + r_se + layers.iter().map(layer_resistance_lower).sum::<f64>()
}

/// 📐️ EN ISO 6946 §6.7.2.4 ratio R'_T/R''_T of the upper to the lower limit; `None` for homogeneous stacks.
pub fn combined_method_ratio(layers: &[LayerDocument], r_si: f64, r_se: f64) -> Option<f64> {
    if layers.iter().all(|layer| layer.segments.is_empty()) {
        return None;
    }
    let ratio = total_resistance_upper(layers, r_si, r_se) / total_resistance_lower(layers, r_si, r_se);
    ratio.is_finite().then_some(ratio)
}

/// 📐️ Total resistance R_T [m²K/W] — series for homogeneous stacks; (R'_T+R''_T)/2 of EN ISO 6946 §6.7.2.4 otherwise.
pub fn total_resistance(layers: &[LayerDocument], r_si: f64, r_se: f64) -> f64 {
    if layers.iter().any(|layer| !layer.segments.is_empty()) {
        0.5 * (total_resistance_upper(layers, r_si, r_se) + total_resistance_lower(layers, r_si, r_se))
    } else {
        r_si + r_se + layers.iter().map(layer_resistance).sum::<f64>()
    }
}

/// ✂️ The one-dimensional section through a stack that takes the segment of greatest `rank` in every segmented layer: the greatest share gives the infill of a frame, the greatest conductivity the weakest point.
pub fn section_through(layers: &[LayerDocument], rank: impl Fn(&LayerSegment) -> f64) -> Vec<LayerDocument> {
    layers
        .iter()
        .map(|layer| match layer.segments.iter().filter(|segment| segment.fraction > 0.0).max_by(|a, b| rank(a).total_cmp(&rank(b))) {
            Some(segment) => LayerDocument { material_id: segment.material_id.clone(), lambda: segment.lambda, mu: segment.mu, density: segment.density, segments: Vec::new(), ..layer.clone() },
            None => LayerDocument { segments: Vec::new(), ..layer.clone() },
        })
        .collect()
}

/// ⚠️ The warning that the upper and lower limit of a stack lie too far apart for the combined method; `None` where the method holds.
pub(super) fn combined_method_warning(layers: &[LayerDocument], r_si: f64, r_se: f64) -> Option<LocalizedCopy> {
    combined_method_ratio(layers, r_si, r_se).filter(|ratio| *ratio > COMBINED_METHOD_MAX_RATIO).map(|ratio| {
        loc(
            &format!(" Validity warning: R'_T/R''_T = {ratio:.2} > {COMBINED_METHOD_MAX_RATIO} (EN ISO 6946 §6.7.2.4), the combined method is not applicable; use a numerical calculation (EN ISO 10211)."),
            &format!(" Gültigkeitswarnung: R'_T/R''_T = {} > {} (EN ISO 6946 §6.7.2.4), das Berechnungsverfahren ist nicht anwendbar; numerische Berechnung (EN ISO 10211) verwenden.", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")), semio_s_plugin_norm_compliance::german_number(COMBINED_METHOD_MAX_RATIO)),
        )
    })
}

/// 🧱️ Resistance R [m²K/W] of the component without its surface resistances, R_T − R_si − R_se of EN ISO 6946: the value that DIN 4108-2 Table 3 limits.
pub fn component_resistance(layers: &[LayerDocument], r_si: f64, r_se: f64) -> f64 {
    if layers.iter().any(|layer| !layer.segments.is_empty()) {
        total_resistance(layers, r_si, r_se) - r_si - r_se
    } else {
        total_resistance(layers, 0.0, 0.0)
    }
}

/// 📉️ U = 1/R_T [W/(m²K)].
pub fn u_value(r_total: f64) -> f64 {
    if r_total <= 0.0 {
        f64::INFINITY
    } else {
        1.0 / r_total
    }
}

/// 🌉️ Σ(ψ·l) [W/K].
pub fn psi_l_sum(bridges: &[ThermalBridge]) -> f64 {
    bridges.iter().map(|b| b.psi * b.length_m).sum()
}

/// 🎯️ The bridge with the greatest loss ψ·l and the largest ψ from 0 on with which the sum Σ(ψ·l) clears; `None` when even ψ = 0 does not, because then no single bridge can.
pub(super) fn clearing_psi(bridges: &[ThermalBridge], clears: impl Fn(f64) -> bool) -> Option<(&ThermalBridge, f64)> {
    let bridge = bridges.iter().filter(|bridge| bridge.psi > 0.0 && bridge.length_m > 0.0).max_by(|a, b| (a.psi * a.length_m).total_cmp(&(b.psi * b.length_m)))?;
    let clears_at = |psi: f64| clears(bridges.iter().map(|other| (if std::ptr::eq(other, bridge) { psi } else { other.psi }) * other.length_m).sum());
    if clears_at(bridge.psi) || !clears_at(0.0) {
        return None;
    }
    let (mut low, mut high) = (0.0, bridge.psi);
    for _ in 0..PSI_BISECTIONS {
        let middle = f64::midpoint(low, high);
        if clears_at(middle) { low = middle } else { high = middle }
    }
    Some((bridge, low))
}

/// 🔁️ Halvings of the ψ interval, enough to reach neighbouring floating-point numbers for every ψ that matters.
const PSI_BISECTIONS: usize = 80;

/// 📐️ Envelope area of opaque elements [m²].
pub fn opaque_envelope_area(elements: &[EnvelopeElement]) -> f64 {
    elements.iter().filter(|e| e.kind != "window" && e.kind != "door").map(|e| e.area_m2).sum()
}

pub(super) fn insulation_layer_index(layers: &[LayerDocument]) -> Option<usize> {
    layers
        .iter()
        .enumerate()
        .filter(|(_, l)| l.lambda > 0.0 && l.lambda < 0.1)
        .min_by(|a, b| a.1.lambda.partial_cmp(&b.1.lambda).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
}

/// 🪜️ Rounding steps that the search for a thickness takes at most.
const THICKNESS_STEPS: u32 = 64;

/// 📏️ Smallest thickness [m] of the insulation layer with which the layers reach `r_min` [m²K/W] together with `r_si` and `r_se`, summed in the order of [`total_resistance`]; `None` when [`THICKNESS_STEPS`] rounding steps do not reach it.
pub(super) fn required_insulation_thickness(layers: &[LayerDocument], r_si: f64, r_se: f64, r_min: f64) -> Option<(usize, f64)> {
    let idx = insulation_layer_index(layers)?;
    let lambda = layers[idx].lambda;
    let resistance = |thickness_m: f64| r_si + r_se + layers.iter().enumerate().map(|(i, layer)| if i == idx { thickness_m / lambda } else { layer_resistance(layer) }).sum::<f64>();
    let shortfall = (r_min - resistance(0.0)).max(0.0) * lambda;
    let step = f64::EPSILON * r_min * lambda;
    (0..=THICKNESS_STEPS).map(|count| shortfall + f64::from(count) * step).find(|thickness_m| thickness_m.is_finite() && resistance(*thickness_m) >= r_min).map(|thickness_m| (idx, thickness_m))
}

/// ✅️ Same Pass predicate as `CheckBuilder::utilization` (≤ 1), not a printed 4-decimal tie.
pub(super) fn u_prime_utilization_clears(u_prime: f64, u_max: f64) -> bool {
    u_max > 0.0 && u_prime.is_finite() && (u_prime / u_max) <= 1.0
}

/// 🧮 U′ with candidate insulation thickness using the same R_T sum as `total_resistance`.
pub(super) fn u_prime_at_insulation_thickness(element: &EnvelopeElement, idx: usize, thickness_m: f64, r_si: f64, r_se: f64, bridge_add: f64) -> f64 {
    let lambda = element.layers[idx].lambda;
    if lambda <= 0.0 {
        return f64::INFINITY;
    }
    let r_tot = r_si
        + r_se
        + element
            .layers
            .iter()
            .enumerate()
            .map(|(i, layer)| {
                if i == idx {
                    thickness_m / lambda
                } else {
                    layer_resistance(layer)
                }
            })
            .sum::<f64>();
    let u = u_value(r_tot) + element.delta_u_g + element.delta_u_f + element.delta_u_r;
    u + bridge_add
}
//#endregion 🔖️ComplianceHelpers
