//! 📊 DIN 4108-3:2024-03 Annex A period balance with fixed standard boundary pressures.

use super::{LayerDocument, VapourProfile, DELTA_0_KG_M_S_PA, GLASER_WINTER, profile_with_boundary, saturation_vapor_pressure_pa, sd_m};
use crate::layer_resistance;
use std::collections::VecDeque;

pub const ANNEX_A_WINTER_INTERIOR_PA: f64 = 1168.0;
pub const ANNEX_A_WINTER_EXTERIOR_PA: f64 = 321.0;
pub const ANNEX_A_SUMMER_BOUNDARY_PA: f64 = 1200.0;
pub const ANNEX_A_PERIOD_SECONDS: f64 = 7_776_000.0;
pub const ANNEX_A_R_SI: f64 = 0.25;
pub const ANNEX_A_R_SE: f64 = 0.04;

pub use semio_s_artifact_norm_din4108_moisture_catalogue::{AnnexADryingExposure, annex_a_elevation_in_scope};

/// 💧 Condensed mass in one plane during the normative winter period: at the layer interface `interface_index`, or inside the layer that starts there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnexACondensationPlane {
    pub interface_index: usize,
    pub inside_a_layer: bool,
    pub sd_m: f64,
    pub condensed_kg_m2: f64,
}

/// 🌦️ Mass accumulating in winter and potential evaporation from those same layer locations.
#[derive(Clone, Debug, PartialEq)]
pub struct AnnexAPeriodBalance {
    pub planes: Vec<AnnexACondensationPlane>,
    pub condensed_kg_m2: f64,
    pub evaporation_capacity_kg_m2: f64,
}

/// 🧮️ Whether every layer has the thickness, conductivity and equivalent air layer thickness that the period balance needs.
pub fn annex_a_computable(layers: &[LayerDocument]) -> bool {
    let whole = |sum: f64| sum.is_finite();
    !layers.is_empty() && layers.iter().all(|layer| [layer.thickness_m, layer.lambda, sd_m(layer)].into_iter().all(|value| value.is_finite() && value > 0.0)) && whole(layers.iter().map(layer_resistance).sum()) && whole(layers.iter().map(sd_m).sum())
}

/// 📈 Annex A.2.2 winter profile at the layer interfaces, with the first and the last condensation plane inside a layer as further points. The measured or declared equivalent air layer thicknesses are positive.
pub fn annex_a_winter_profile(layers: &[LayerDocument]) -> Option<VapourProfile> {
    if !annex_a_computable(layers) {
        return None;
    }
    let nodes = saturation_nodes(layers);
    let hull = vapour_line(&nodes);
    let ends = |at: usize| {
        let node = &nodes[hull[at]];
        let same = |other: usize| nodes[hull[other]].inside && nodes[hull[other]].interface == node.interface;
        node.inside && !(same(at - 1) && same(at + 1))
    };
    let inside: Vec<usize> = (1..hull.len() - 1).filter(|at| ends(*at)).map(|at| hull[at]).collect();
    if inside.is_empty() {
        let thicknesses = (0..layers.len()).map(|index| layer_sd(layers, index));
        return Some(profile_with_boundary(layers, ANNEX_A_R_SI, ANNEX_A_R_SE, GLASER_WINTER, ANNEX_A_WINTER_INTERIOR_PA, ANNEX_A_WINTER_EXTERIOR_PA, thicknesses));
    }
    let shown: Vec<usize> = (0..nodes.len()).filter(|index| !nodes[*index].inside || inside.contains(index)).collect();
    let pressure = |index: usize| {
        let after = hull.partition_point(|node| *node < index).max(1);
        let (a, b) = (&nodes[hull[after - 1]], &nodes[hull[after]]);
        a.pressure_pa + (b.pressure_pa - a.pressure_pa) * (nodes[index].sd_m - a.sd_m) / (b.sd_m - a.sd_m)
    };
    Some(VapourProfile {
        sd_m: shown.iter().map(|index| nodes[*index].sd_m).collect(),
        p_pa: shown.iter().map(|index| pressure(*index)).collect(),
        p_sat_pa: shown.iter().map(|index| saturation_vapor_pressure_pa(nodes[*index].t_c)).collect(),
        t_c: shown.iter().map(|index| nodes[*index].t_c).collect(),
        planes: (1..shown.len() - 1).filter(|at| hull.contains(&shown[*at])).collect(),
    })
}

/// 🔪️ Number of partial layers over the whole thermal resistance of a stack, at most one more per layer: Annex A.2.4 allows a straight saturation line only in partial layers of small resistance.
const PARTIAL_LAYERS: f64 = 200.0;

struct SaturationNode {
    interface: usize,
    inside: bool,
    sd_m: f64,
    t_c: f64,
    pressure_pa: f64,
}

/// 🌬️ Smallest s_d [m] that Annex A.2.3 trusts as measured.
const SMALLEST_SD_M: f64 = 0.1;

fn layer_sd(layers: &[LayerDocument], index: usize) -> f64 {
    let sd = sd_m(&layers[index]);
    if index + 1 == layers.len() { sd.max(SMALLEST_SD_M) } else { sd }
}

/// 📈️ The winter saturation pressure at every partial layer, between the fixed vapour pressures at both surfaces.
fn saturation_nodes(layers: &[LayerDocument]) -> Vec<SaturationNode> {
    let resistance: Vec<f64> = layers.iter().map(layer_resistance).collect();
    let layers_r: f64 = resistance.iter().sum();
    let total = ANNEX_A_R_SI + layers_r + ANNEX_A_R_SE;
    let temperature = |inward: f64| GLASER_WINTER.t_int_c - (GLASER_WINTER.t_int_c - GLASER_WINTER.t_ext_c) * inward / total;
    let mut nodes = vec![SaturationNode { interface: 0, inside: false, sd_m: 0.0, t_c: temperature(ANNEX_A_R_SI), pressure_pa: ANNEX_A_WINTER_INTERIOR_PA }];
    let (mut inward, mut depth) = (ANNEX_A_R_SI, 0.0);
    for (index, r) in resistance.iter().enumerate() {
        let sd = layer_sd(layers, index);
        let parts = (PARTIAL_LAYERS * r / layers_r).ceil().clamp(1.0, PARTIAL_LAYERS) as usize;
        for part in 1..=parts {
            let share = part as f64 / parts as f64;
            let t_c = temperature(inward + r * share);
            let whole = part == parts;
            nodes.push(SaturationNode { interface: if whole { index + 1 } else { index }, inside: !whole, sd_m: depth + sd * share, t_c, pressure_pa: saturation_vapor_pressure_pa(t_c) });
        }
        inward += r;
        depth += sd;
    }
    if let Some(surface) = nodes.last_mut() {
        surface.pressure_pa = ANNEX_A_WINTER_EXTERIOR_PA;
    }
    nodes
}

/// 🧵️ The vapour pressure as the taut line below the saturation pressures: the indices of the nodes it touches, both surfaces included.
fn vapour_line(nodes: &[SaturationNode]) -> Vec<usize> {
    let mut line: Vec<usize> = Vec::new();
    for index in 0..nodes.len() {
        while let [.., a, b] = line[..] {
            let (start, middle, end) = (&nodes[a], &nodes[b], &nodes[index]);
            if (middle.pressure_pa - start.pressure_pa) * (end.sd_m - middle.sd_m) < (end.pressure_pa - middle.pressure_pa) * (middle.sd_m - start.sd_m) {
                break;
            }
            line.pop();
        }
        line.push(index);
    }
    line
}

/// ☀️ Annex A.2.6 evaporation capacity with the winter condensate as the initial water inventory.
pub fn annex_a_evaporation_capacity_kg_m2(
    total_sd_m: f64,
    planes: &[AnnexACondensationPlane],
    exposure: AnnexADryingExposure,
) -> Option<f64> {
    if !total_sd_m.is_finite() || total_sd_m <= 0.0 || planes.iter().any(|plane| {
        !plane.sd_m.is_finite() || plane.sd_m <= 0.0 || plane.sd_m >= total_sd_m
            || !plane.condensed_kg_m2.is_finite() || plane.condensed_kg_m2 < 0.0
    }) || planes.windows(2).any(|pair| pair[0].sd_m >= pair[1].sd_m) {
        return None;
    }
    let factor = DELTA_0_KG_M_S_PA * (exposure.pressure_pa() - ANNEX_A_SUMMER_BOUNDARY_PA);
    let mut wet: VecDeque<_> = planes.iter().copied().filter(|plane| plane.condensed_kg_m2 > 0.0).collect();
    let mut time = ANNEX_A_PERIOD_SECONDS;
    let mut capacity = 0.0;
    while time > 0.0 && !wet.is_empty() {
        let (first, last) = (*wet.front()?, *wet.back()?);
        let inward = factor / first.sd_m;
        let outward = factor / (total_sd_m - last.sd_m);
        if wet.len() == 1 {
            capacity += (inward + outward) * time;
            break;
        }
        let first_dry = first.condensed_kg_m2 / inward;
        let last_dry = last.condensed_kg_m2 / outward;
        let step = time.min(first_dry).min(last_dry);
        capacity += (inward + outward) * step;
        if step >= time {
            break;
        }
        time -= step;
        if step >= first_dry && step >= last_dry && wet.len() == 2 {
            break;
        }
        if step >= first_dry {
            wet.pop_front();
        } else {
            wet.front_mut()?.condensed_kg_m2 -= inward * step;
        }
        if step >= last_dry {
            wet.pop_back();
        } else {
            wet.back_mut()?.condensed_kg_m2 -= outward * step;
        }
    }
    capacity.is_finite().then_some(capacity)
}

/// 🧮 Normative period balance, including both condensation interfaces of Annex B.
pub fn annex_a_period_balance(layers: &[LayerDocument], exposure: AnnexADryingExposure) -> Option<AnnexAPeriodBalance> {
    if !annex_a_computable(layers) {
        return None;
    }
    let nodes = saturation_nodes(layers);
    let total = nodes.last()?.sd_m;
    let planes = vapour_line(&nodes).windows(3).map(|window| {
        let [inside, plane, outside] = [&nodes[window[0]], &nodes[window[1]], &nodes[window[2]]];
        let inward = (inside.pressure_pa - plane.pressure_pa) / (plane.sd_m - inside.sd_m);
        let outward = (plane.pressure_pa - outside.pressure_pa) / (outside.sd_m - plane.sd_m);
        AnnexACondensationPlane {
            interface_index: plane.interface,
            inside_a_layer: plane.inside,
            sd_m: plane.sd_m,
            condensed_kg_m2: (DELTA_0_KG_M_S_PA * (inward - outward) * ANNEX_A_PERIOD_SECONDS).max(0.0),
        }
    }).collect::<Vec<_>>();
    let condensed_kg_m2 = planes.iter().fold(0.0, |sum, plane| sum + plane.condensed_kg_m2);
    let evaporation_capacity_kg_m2 = annex_a_evaporation_capacity_kg_m2(total, &planes, exposure)?;
    Some(AnnexAPeriodBalance { planes, condensed_kg_m2, evaporation_capacity_kg_m2 })
}

/// 🔢 Largest number of sections through a segmented stack that the period balance calculates.
pub const ANNEX_A_SECTION_LIMIT: usize = 32;

/// 🔪 Every one-dimensional section through a stack: a layer with segments contributes one section per segment that has a share, with the conductivity and vapour resistance of that segment instead of those of the layer. `None` above [`ANNEX_A_SECTION_LIMIT`] sections.
pub fn annex_a_sections(layers: &[LayerDocument]) -> Option<Vec<Vec<LayerDocument>>> {
    layers.iter().try_fold(vec![Vec::new()], |sections: Vec<Vec<LayerDocument>>, layer| {
        let mut choices: Vec<LayerDocument> = layer
            .segments
            .iter()
            .filter(|segment| segment.fraction > 0.0)
            .map(|segment| LayerDocument { material_id: segment.material_id.clone(), lambda: segment.lambda, mu: segment.mu, density: segment.density, segments: Vec::new(), ..layer.clone() })
            .collect();
        if choices.is_empty() {
            choices.push(layer.clone());
        }
        if sections.len() * choices.len() > ANNEX_A_SECTION_LIMIT {
            return None;
        }
        Some(sections.iter().flat_map(|section| choices.iter().map(move |choice| section.iter().chain([choice]).cloned().collect())).collect())
    })
}

/// 🌧️ The governing balances of all sections: the one with the most condensate and the one whose evaporation capacity is smallest against its condensate.
#[derive(Clone, Debug, PartialEq)]
pub struct AnnexAGoverningBalances {
    pub section_count: usize,
    pub wettest_section: usize,
    pub wettest_stack: Vec<LayerDocument>,
    pub condensation: AnnexAPeriodBalance,
    pub drying: AnnexAPeriodBalance,
}

/// 🌬️ The stacks to try for a section: as entered and, when a layer between the first and the last has an s_d below [`SMALLEST_SD_M`], with s_d of almost 0 and of [`SMALLEST_SD_M`] in all such layers, because so small a value is measured too inaccurately (Annex A.2.3).
fn stacks_to_try(section: &[LayerDocument]) -> Vec<Vec<LayerDocument>> {
    let thin = |index: usize| index > 0 && index + 1 < section.len() && sd_m(&section[index]) < SMALLEST_SD_M;
    let with = |sd: f64| section.iter().enumerate().map(|(index, layer)| if thin(index) { LayerDocument { mu: sd / layer.thickness_m, ..layer.clone() } } else { layer.clone() }).collect();
    if (0..section.len()).any(thin) { vec![section.to_vec(), with(1e-6), with(SMALLEST_SD_M)] } else { vec![section.to_vec()] }
}

/// ⚖️ Balances every section in every stack of [`stacks_to_try`] and keeps the worst for condensation and for drying separately; `None` when one of them cannot be calculated.
pub fn annex_a_governing_balances(sections: &[Vec<LayerDocument>], exposure: AnnexADryingExposure) -> Option<AnnexAGoverningBalances> {
    let mut balances = Vec::new();
    for (index, section) in sections.iter().enumerate() {
        for stack in stacks_to_try(section) {
            balances.push((index, annex_a_period_balance(&stack, exposure)?, stack));
        }
    }
    let demand = |balance: &AnnexAPeriodBalance| balance.condensed_kg_m2 / balance.evaporation_capacity_kg_m2.max(1e-9);
    let (wettest_section, condensation, wettest_stack) = balances.iter().max_by(|a, b| a.1.condensed_kg_m2.total_cmp(&b.1.condensed_kg_m2))?.clone();
    let drying = balances.iter().map(|(_, balance, _)| balance).max_by(|a, b| demand(a).total_cmp(&demand(b)))?.clone();
    Some(AnnexAGoverningBalances { section_count: sections.len(), wettest_section, wettest_stack, condensation, drying })
}

/// 📈️ The section through a stack with the most winter condensate, the one its vapour-pressure diagram shows.
pub fn annex_a_wettest_section(layers: &[LayerDocument]) -> Option<Vec<LayerDocument>> {
    let sections = annex_a_sections(layers)?;
    let governing = annex_a_governing_balances(&sections, AnnexADryingExposure::WallOrAtticCeiling)?;
    Some(governing.wettest_stack)
}


