//! 🧮️ DIN V 18599 balance model: usage profiles, zone transmission and ventilation, solar gains, utilization and the zone balances.

use super::*;
use semio_s_artifact_norm_din18599_model::POTSDAM_HORIZONTAL_IRRADIANCE_W_M2;

#[path = "🌉️thermal-bridge-correction.rs"]
mod thermal_bridge_correction;
pub use thermal_bridge_correction::{extended_bridge_surcharge, BridgeCategory, BridgeCorrection};

#[path = "🌬️air-treatment-evidence.rs"]
mod air_treatment_evidence;
pub use air_treatment_evidence::documented_air_treatment_kwh;

const RHO_CA: f64 = DIN_V_18599_1_RHO_CA;

/// 🏷️ The Nutzungsprofile of DIN V 18599-10 by wire code.
pub const USAGE_PROFILE_CHOICES: [(&str, (&str, &str)); 3] = [("WFH", ("Residential", "Wohnen")), ("Office", ("Office", "Büro")), ("School", ("School", "Schule"))];

/// ⛽️ The energy carriers of GEG Annex 4 by wire code.
pub const CARRIER_CHOICES: [(&str, (&str, &str)); 10] = [
    ("natural_gas", ("Natural gas", "Erdgas")),
    ("heating_oil", ("Heating oil", "Heizöl")),
    ("electricity", ("Electricity (grid mix)", "Strom (Netzmix)")),
    ("district_heating", ("District heating", "Fernwärme")),
    ("biomass", ("Wood", "Holz")),
    ("lpg", ("Liquid petroleum gas", "Flüssiggas")),
    ("hard_coal", ("Hard coal", "Steinkohle")),
    ("lignite", ("Lignite", "Braunkohle")),
    ("biogas", ("Biogas", "Biogas")),
    ("bio_oil", ("Bio-oil", "Bioöl")),
];

/// 🔎️ The name of a wire code in both languages, the code itself when it is not listed.
fn choice_copy(choices: &[(&str, (&str, &str))], code: &str) -> LocalizedCopy {
    let (en, de) = choices.iter().find(|(listed, _)| *listed == code).map_or((code, code), |(_, names)| *names);
    copy(en, de)
}

/// 🏠️ The name of a usage profile as the form shows it.
pub(crate) fn profile_name(profile: UsageProfile) -> LocalizedCopy {
    choice_copy(&USAGE_PROFILE_CHOICES, &format!("{profile:?}"))
}

/// ⛽️ The name of an energy carrier as the form shows it.
pub(crate) fn carrier_name(carrier: &str) -> LocalizedCopy {
    choice_copy(&CARRIER_CHOICES, annex_energy_carrier(carrier))
}

/// ⚡️ GEG Annex 4 / DIN V 18599-10 primary energy factors f_p (non-renewable).
pub fn primary_energy_factor(carrier: &str) -> f64 {
    use geg_anlage4_primary_energy_factors as f;
    let code = annex_energy_carrier(carrier);
    f::ROWS.iter()
        .find(|row| row.carrier == code)
        .and_then(|row| row.factor)
        .unwrap_or(if code == "district_heating" { 0.7 } else { f::NATURAL_GAS })
}

fn annex_energy_carrier(carrier: &str) -> &str {
    match carrier {
        "gas" => "natural_gas",
        "oil" => "heating_oil",
        "heat_pump_electric" => "electricity",
        "wood" => "biomass",
        _ => carrier,
    }
}

/// 🔎 The supplied carrier supports an Annex 4 screening value without plant or network-specific evidence.
pub fn has_direct_primary_energy_factor(carrier: &str) -> bool {
    matches!(annex_energy_carrier(carrier), "heating_oil" | "natural_gas" | "lpg" | "hard_coal" | "lignite" | "biogas" | "bio_oil" | "biomass" | "electricity")
}

pub(super) fn uses_grid_electricity(carrier: &str) -> bool {
    annex_energy_carrier(carrier) == "electricity"
}

/// 🎛️ DIN V 18599-11 automation / BACS factor on final energy.
pub fn automation_factor(class: AutomationClass) -> f64 {
    use din_v_18599_11_automation_factor as f;
    match class {
        AutomationClass::A => f::CLASS_A,
        AutomationClass::B => f::CLASS_B,
        AutomationClass::C => f::CLASS_C,
        AutomationClass::D => f::CLASS_D,
    }
}

pub(super) fn adjacency_factor(a: Adjacency) -> f64 {
    use din_v_18599_2_adjacency_fx as f;
    match a {
        Adjacency::Outdoor => f::OUTDOOR,
        Adjacency::Ground => f::GROUND,
        Adjacency::Unheated | Adjacency::UnheatedAttic => f::UNHEATED,
        Adjacency::Heated => f::HEATED,
    }
}

pub(super) fn heat_transferring_envelope_area(elements: &[EnvelopeElement]) -> f64 {
    elements.iter().filter(|e| e.adjacency != Adjacency::Heated).map(|e| e.area_m2).sum()
}

fn transmission_coefficient(elements: &[EnvelopeElement], area_m2: f64, delta_u: f64, u: impl Fn(&EnvelopeElement) -> f64) -> f64 {
    elements
        .iter()
        .filter(|e| e.adjacency != Adjacency::Heated)
        .map(|e| adjacency_factor(e.adjacency) * u(e) * e.area_m2)
        .sum::<f64>() + delta_u * area_m2
}

fn bridge_category(category: semio_s_artifact_norm_din18599_model::ThermalBridgeCategory) -> BridgeCategory {
    use semio_s_artifact_norm_din18599_model::ThermalBridgeCategory;
    match category { ThermalBridgeCategory::A => BridgeCategory::A, ThermalBridgeCategory::B => BridgeCategory::B }
}

/// 🌉️ The category and the surcharge its evidence adds up to, only when completeness, sources and envelope area are explicit.
fn evidenced_bridge_surcharge(doc: &Din18599Snapshot) -> Option<(BridgeCategory, f64)> {
    let evidence = doc.thermal_bridge_correction.as_ref()?;
    if !evidence.coverage_confirmed { return None; }
    let mut ids = std::collections::HashSet::new();
    let mut bridges = Vec::with_capacity(evidence.bridges.len());
    for bridge in &evidence.bridges {
        if bridge.id.trim().is_empty() || bridge.source.trim().is_empty() || !ids.insert(bridge.id.as_str()) { return None; }
        bridges.push(BridgeCorrection { length_m: bridge.length_m, actual_psi_w_mk: bridge.actual_psi_w_mk, reference_psi_w_mk: bridge.reference_psi_w_mk });
    }
    if doc.elements.iter().filter(|e| e.adjacency != Adjacency::Heated).any(|e| !e.area_m2.is_finite() || e.area_m2 < 0.0) { return None; }
    let category = bridge_category(evidence.category);
    extended_bridge_surcharge(category, heat_transferring_envelope_area(&doc.elements), &bridges).map(|surcharge| (category, surcharge))
}

/// 🌉️ The documented surcharge, never below the value of its category: that value belongs to the whole envelope, so negative Ψ values of single bridges offset other bridges only.
pub fn documented_bridge_surcharge(doc: &Din18599Snapshot) -> Option<f64> {
    evidenced_bridge_surcharge(doc).map(|(category, surcharge)| surcharge.max(category.base_surcharge()))
}

/// 🌉️ The surcharge the documented Ψ values add up to, where the category value replaces it because it is lower.
pub fn bridge_surcharge_below_category(doc: &Din18599Snapshot) -> Option<f64> {
    evidenced_bridge_surcharge(doc).filter(|(category, surcharge)| *surcharge < category.base_surcharge()).map(|(_, surcharge)| surcharge)
}

/// 🌉️ Explicit evidence takes precedence only when complete; otherwise retain the entered scalar.
pub fn effective_thermal_bridge_surcharge(doc: &Din18599Snapshot) -> f64 {
    documented_bridge_surcharge(doc).unwrap_or(doc.delta_u_wb_w_m2k)
}

/// 🌉️ The document with the flat surcharge for unproven details, when it records a lower one without complete evidence.
pub fn without_unproven_bridge_relief(doc: &Din18599Snapshot) -> Option<Din18599Snapshot> {
    (documented_bridge_surcharge(doc).is_none() && doc.delta_u_wb_w_m2k < UNVERIFIED_DELTA_U_WB_WITHOUT_PROOF)
        .then(|| Din18599Snapshot { delta_u_wb_w_m2k: UNVERIFIED_DELTA_U_WB_WITHOUT_PROOF, ..doc.clone() })
}

/// 🧱 Transmission heat transfer coefficient H_T [W/K] from the heat-transferring envelope and thermal bridges.
pub fn transmission_loss_coefficient(doc: &Din18599Snapshot) -> f64 {
    transmission_coefficient(&doc.elements, heat_transferring_envelope_area(&doc.elements), effective_thermal_bridge_surcharge(doc), |e| e.u_value_w_m2k)
}

/// 🌬️ Ventilation heat transfer coefficient H_V [W/K] (DIN V 18599-6).
pub fn ventilation_loss_coefficient(doc: &Din18599Snapshot) -> f64 {
    zone_balances(doc, &doc.elements, effective_thermal_bridge_surcharge(doc)).iter().map(|z| z.h_v).sum()
}

/// 🏠️ Specific transmission heat loss H′T [W/(m²·K)] through the heat-transferring envelope.
pub fn h_t_prime(doc: &Din18599Snapshot) -> f64 {
    let area_m2 = heat_transferring_envelope_area(&doc.elements);
    transmission_coefficient(&doc.elements, area_m2, effective_thermal_bridge_surcharge(doc), |e| e.u_value_w_m2k) / area_m2.max(1e-9)
}

/// 📏 GEG § 16 limit H′T for the same-geometry residential reference envelope under Annex 1.
pub fn geg_ht_prime_limit(doc: &Din18599Snapshot) -> Option<f64> {
    let area_m2 = heat_transferring_envelope_area(&doc.elements);
    if !area_m2.is_finite() || area_m2 <= 0.0 {
        return None;
    }
    let reference_ht = transmission_coefficient(&doc.elements, area_m2, GEG_ANLAGE1_DELTA_U_WB_REF, reference_u);
    Some(GEG_SECTION_16_HT_PRIME_RATIO * reference_ht / area_m2)
}

/// 🪟️ GModG Annex 1 reference transmittance of a residential envelope component with the registry row that carries it; `None` as row where Annex 1 names no such component. Walls and ceilings to an unheated attic belong to item 1.3.
/// 🔗️ https://www.gesetze-im-internet.de/geg/anlage_1.html
pub fn reference_u_row(element: &EnvelopeElement) -> (f64, Option<&'static str>) {
    use geg_anlage1_reference_u as u;
    match (element.kind, element.adjacency) {
        (ElementKind::Roof, _) | (ElementKind::Wall | ElementKind::Floor, Adjacency::UnheatedAttic) => (u::ROOF, Some("ndp.din18599.gmodg.annex1.u.roof")),
        (ElementKind::Wall | ElementKind::Floor | ElementKind::GroundSlabPerimeter | ElementKind::GroundSlabInterior, Adjacency::Outdoor) => (u::WALL_AND_FLOOR_TO_OUTDOORS, Some("ndp.din18599.gmodg.annex1.u.wall-outdoor")),
        (ElementKind::Wall | ElementKind::Floor | ElementKind::GroundSlabPerimeter | ElementKind::GroundSlabInterior, _) => (u::WALL_AND_FLOOR_TO_GROUND_OR_UNHEATED, Some("ndp.din18599.gmodg.annex1.u.ground-unheated")),
        (ElementKind::Window | ElementKind::GlazedDoor, _) => (u::WINDOW, Some("ndp.din18599.gmodg.annex1.u.window")),
        (ElementKind::CurtainWall, _) => (u::WINDOW, None),
        (ElementKind::RoofGlazing | ElementKind::RoofWindow | ElementKind::RooflightStrip, _) => (u::ROOF_GLAZING, Some("ndp.din18599.gmodg.annex1.u.roof-glazing")),
        (ElementKind::RoofDome, _) => (u::ROOF_DOME, Some("ndp.din18599.gmodg.annex1.u.roof-dome")),
        (ElementKind::Door, _) => (u::DOOR, Some("ndp.din18599.gmodg.annex1.u.door")),
    }
}

/// 🪟️ The reference transmittance alone; see [`reference_u_row`].
pub fn reference_u(element: &EnvelopeElement) -> f64 {
    reference_u_row(element).0
}

/// ⚖️ The least and the greatest excess of H′T over its limit in W/(m²·K) when the temperature factor F_x of every component not facing outdoor air takes any value from 0 to 1.
pub fn ht_prime_excess(doc: &Din18599Snapshot) -> (f64, f64) {
    let area_m2 = heat_transferring_envelope_area(&doc.elements).max(1e-9);
    let bridges = effective_thermal_bridge_surcharge(doc) - GEG_SECTION_16_HT_PRIME_RATIO * GEG_ANLAGE1_DELTA_U_WB_REF;
    doc.elements.iter().filter(|e| e.adjacency != Adjacency::Heated).fold((bridges, bridges), |(least, greatest), e| {
        let excess = (e.u_value_w_m2k - GEG_SECTION_16_HT_PRIME_RATIO * reference_u(e)) * e.area_m2 / area_m2;
        if e.adjacency == Adjacency::Outdoor { (least + excess, greatest + excess) } else { (least + excess.min(0.0), greatest + excess.max(0.0)) }
    })
}

/// 🏷️ DIN V 18599-10 profile row for a zone usage profile.
pub struct UsageProfileRow {
    pub fan_hours_a: f64,
    pub lighting_hours_a: f64,
    pub outdoor_air_change_1_h: f64,
    pub lighting_lpd_comparison_w_m2: f64,
}

/// 🌡️ Cooling setpoint [°C] of the usage boundary conditions, DIN V 18599-10:2018-09 (dena guide 2023, tables 3 and 6).
pub fn profile_cooling_setpoint_c(profile: UsageProfile) -> f64 {
    use din_v_18599_10_zone_defaults as z;
    match profile {
        UsageProfile::WFH => z::THETA_I_COOL_RESIDENTIAL_C,
        UsageProfile::Office | UsageProfile::School => z::THETA_I_COOL_NON_RESIDENTIAL_C,
    }
}

/// 📋 Resolve DIN V 18599-10 defaults for a typed zone usage profile.
pub fn usage_profile_row(profile: UsageProfile) -> UsageProfileRow {
    match profile {
        UsageProfile::WFH => UsageProfileRow {
            fan_hours_a: din_v_18599_10_fan_hours::RESIDENTIAL_WFH,
            lighting_hours_a: din_v_18599_10_lighting_hours::WFH,
            outdoor_air_change_1_h: din_v_18599_10_outdoor_air_change::WFH,
            lighting_lpd_comparison_w_m2: own_lighting_power_density::RESIDENTIAL,
        },
        UsageProfile::Office => UsageProfileRow {
            fan_hours_a: din_v_18599_10_fan_hours::OFFICE,
            lighting_hours_a: din_v_18599_10_lighting_hours::OFFICE,
            outdoor_air_change_1_h: din_v_18599_10_outdoor_air_change::OFFICE,
            lighting_lpd_comparison_w_m2: own_lighting_power_density::OFFICE,
        },
        UsageProfile::School => UsageProfileRow {
            fan_hours_a: din_v_18599_10_fan_hours::SCHOOL,
            lighting_hours_a: din_v_18599_10_lighting_hours::SCHOOL,
            outdoor_air_change_1_h: din_v_18599_10_outdoor_air_change::SCHOOL,
            lighting_lpd_comparison_w_m2: own_lighting_power_density::SCHOOL,
        },
    }
}

/// 👥️ All occupants of the building, summed wide enough that no entered count can overflow.
pub(super) fn occupants(doc: &Din18599Snapshot) -> u64 {
    doc.zones.iter().map(|z| u64::from(z.occupants)).sum()
}

fn elements_for_zone<'a>(elements: &'a [EnvelopeElement], zone_id: &str) -> Vec<&'a EnvelopeElement> {
    elements.iter().filter(|e| e.zone_id == zone_id).collect()
}

/// 🧮 Per-zone monthly balance (DIN V 18599-1/-2).
#[derive(Clone, Debug)]
pub struct ZoneBalance {
    pub zone_id: String,
    pub h_t: f64,
    pub h_v: f64,
    pub q_h_nd_kwh: f64,
    pub q_c_nd_kwh: f64,
    pub q_l_kwh: f64,
    pub area_m2: f64,
    pub volume_m3: f64,
    pub months: Vec<HeatingMonth>,
}

fn zone_transmission(elements: &[&EnvelopeElement], thermal_bridge_w_k: f64) -> f64 {
    let sum_ua: f64 = elements.iter().filter(|e| e.adjacency != Adjacency::Heated).map(|e| adjacency_factor(e.adjacency) * e.u_value_w_m2k * e.area_m2).sum();
    sum_ua + thermal_bridge_w_k
}

pub(super) fn heat_recovery_efficiency(value: f64) -> Option<f64> {
    (0.0..=1.0).contains(&value).then_some(value)
}

/// 🏡 Indicative reference ventilation loss with the Annex 1 minimum air change and modelled infiltration.
pub fn residential_reference_ventilation_hv(net_volume_m3: f64, gross_volume_m3: f64) -> f64 {
    RHO_CA * (GEG_ANLAGE1_REFERENCE_OUTDOOR_AIR_CHANGE_1_H * net_volume_m3
        + DIN_V_18599_2_INFILTRATION_N_INF * gross_volume_m3)
}

/// 🌬️ Ventilation heat transfer coefficient [W/K] from the plant, window and infiltration airflows [m³/h]. Windows supply only the outdoor air the plant leaves open and heat recovery acts on the plant airflow alone (dena guide 2023 §9.4 on DIN V 18599-2 and -6).
pub fn ventilation_hv(plant_m3_h: f64, required_m3_h: f64, infiltration_m3_h: f64, recovery: f64) -> f64 {
    RHO_CA * (plant_m3_h * (1.0 - recovery) + (required_m3_h - plant_m3_h).max(0.0) + infiltration_m3_h)
}

fn zone_ventilation_hv(zone: &ThermalZone, doc: &Din18599Snapshot, volume_share: f64) -> f64 {
    ventilation_hv(
        doc.ventilation.airflow_m3_h.max(0.0) * volume_share,
        usage_profile_row(zone.usage_profile).outdoor_air_change_1_h * zone.volume_m3,
        DIN_V_18599_2_INFILTRATION_N_INF * doc.heated_volume_m3.max(1e-9) * volume_share,
        heat_recovery_efficiency(doc.ventilation.heat_recovery_eta).unwrap_or(0.0),
    )
}

/// 📅 One month of the DIN V 18599-2 balance of a zone: transmission and ventilation losses, internal and solar gains, utilisation factor and the resulting net heating and cooling demand, all in kWh.
#[derive(Clone, Debug, PartialEq)]
pub struct HeatingMonth {
    pub q_t_kwh: f64,
    pub q_v_kwh: f64,
    pub q_i_kwh: f64,
    pub q_s_kwh: f64,
    pub eta_utilisation: f64,
    pub q_h_kwh: f64,
    pub q_c_kwh: f64,
}

/// 📅 The twelve monthly balances of `zone` against `climate`.
fn heating_months(doc: &Din18599Snapshot, zone: &ThermalZone, z_elems: &[&EnvelopeElement], h_t: f64, h_v: f64) -> Vec<HeatingMonth> {
    let climate = &doc.climate;
    let a = utilization_parameter(zone, h_t + h_v);
    let internal_gains = internal_gains_w_m2(doc, zone);
    (0..12)
        .map(|m| {
            let hours = 24.0 * DIN_V_18599_1_DAYS_PER_MONTH[m];
            let te = climate.theta_e_c[m];
            let dt = (zone.theta_i_heat_c - te).max(0.0);
            let q_t = h_t * dt * hours / 1000.0;
            let q_v = h_v * dt * hours / 1000.0;
            let q_i = internal_gains * zone.area_m2 * hours / 1000.0;
            let q_s: f64 = z_elems.iter().map(|element| solar_gain_for_element(climate, m, element)).sum();
            let loss = q_t + q_v;
            let gain = q_i + q_s;
            let gamma = if loss <= 1e-9 { 1e9 } else { gain / loss };
            let eta = heating_utilization(gamma, a);
            let loss_c = (h_t + h_v) * (zone.theta_i_cool_c - te).max(0.0) * hours / 1000.0;
            let over_c = (h_t + h_v) * (te - zone.theta_i_cool_c).max(0.0) * hours / 1000.0;
            let gamma_c = if loss_c <= 1e-9 { 1e9 } else { gain / loss_c };
            let q_c = (gain - cooling_utilization(gamma_c, a) * loss_c).max(0.0) + over_c;
            HeatingMonth { q_t_kwh: q_t, q_v_kwh: q_v, q_i_kwh: q_i, q_s_kwh: q_s, eta_utilisation: eta, q_h_kwh: (loss - eta * gain).max(0.0), q_c_kwh: q_c }
        })
        .collect()
}

/// 🧮 Zone-level balances; building totals aggregate these.
pub fn zone_balances(doc: &Din18599Snapshot, elements: &[EnvelopeElement], delta_u: f64) -> Vec<ZoneBalance> {
    let a_env_total = heat_transferring_envelope_area(elements);
    zone_balances_with_bridges(doc, elements, |_, _, share| delta_u * a_env_total * share)
}

pub(super) fn zone_balances_with_bridges(
    doc: &Din18599Snapshot,
    elements: &[EnvelopeElement],
    thermal_bridge_w_k: impl Fn(&ThermalZone, &[&EnvelopeElement], f64) -> f64,
) -> Vec<ZoneBalance> {
    zone_balances_using(doc, elements, thermal_bridge_w_k, zone_ventilation_hv)
}

pub(super) fn residential_reference_zone_balances(doc: &Din18599Snapshot, elements: &[EnvelopeElement]) -> Vec<ZoneBalance> {
    let bridge = GEG_ANLAGE1_DELTA_U_WB_REF * heat_transferring_envelope_area(elements);
    zone_balances_using(doc, elements, |_, _, share| bridge * share, |zone, building, share| {
        residential_reference_ventilation_hv(zone.volume_m3, building.heated_volume_m3 * share)
    })
}

fn zone_balances_using(
    doc: &Din18599Snapshot,
    elements: &[EnvelopeElement],
    thermal_bridge_w_k: impl Fn(&ThermalZone, &[&EnvelopeElement], f64) -> f64,
    ventilation_w_k: impl Fn(&ThermalZone, &Din18599Snapshot, f64) -> f64,
) -> Vec<ZoneBalance> {
    let v_net: f64 = doc.zones.iter().map(|z| z.volume_m3).sum::<f64>().max(1e-9);
    let mut out = Vec::with_capacity(doc.zones.len());
    for zone in &doc.zones {
        let z_elems = elements_for_zone(elements, &zone.id);
        let share = zone.volume_m3 / v_net;
        let h_t = zone_transmission(&z_elems, thermal_bridge_w_k(zone, &z_elems, share)).max(0.0);
        let h_v = ventilation_w_k(zone, doc, share).max(0.0);
        let row = usage_profile_row(zone.usage_profile);
        let months = heating_months(doc, zone, &z_elems, h_t, h_v);
        let q_h: f64 = months.iter().map(|m| m.q_h_kwh).sum();
        let q_c: f64 = months.iter().map(|m| m.q_c_kwh).sum();
        let q_l = zone.lighting_power_w_m2 * zone.area_m2 * row.lighting_hours_a * doc.lighting.control_factor.max(0.0) / 1000.0;
        out.push(ZoneBalance {
            zone_id: zone.id.clone(),
            h_t,
            h_v,
            q_h_nd_kwh: q_h,
            q_c_nd_kwh: q_c,
            q_l_kwh: q_l,
            area_m2: zone.area_m2,
            volume_m3: zone.volume_m3,
            months,
        });
    }
    out
}

/// 📅 The monthly heating balance of every zone of the actual building, by zone id.
pub fn zone_heating_months(doc: &Din18599Snapshot) -> Vec<(String, Vec<HeatingMonth>)> {
    zone_balances(doc, &doc.elements, effective_thermal_bridge_surcharge(doc))
        .into_iter()
        .map(|balance| (balance.zone_id, balance.months))
        .collect()
}

fn solar_irradiance_for_element(climate: &MonthlyClimate, month: usize, element: &EnvelopeElement) -> f64 {
    let horizontal_reference = POTSDAM_HORIZONTAL_IRRADIANCE_W_M2[month];
    potsdam_irradiance_w_m2(month, element.orientation_deg, element.tilt_deg)
        .map_or(0.0, |plane| climate.g_h_w_m2[month] * (plane / horizontal_reference))
}

fn solar_gain_for_element(climate: &MonthlyClimate, month: usize, element: &EnvelopeElement) -> f64 {
    if element.adjacency == Adjacency::Heated || !(element.kind.transmits_solar_radiation() && element.g_value > 0.0) {
        return 0.0;
    }
    let hours = 24.0 * DIN_V_18599_1_DAYS_PER_MONTH[month];
    let transparent_area = element.area_m2 * element.verified_transparent_area_ratio().unwrap_or(1.0);
    solar_irradiance_for_element(climate, month, element) * transparent_area * element.g_value * element.fc.clamp(0.0, 1.0) * hours / 1000.0
}

/// ☀️ Monthly solar gains Q_S,m [kWh] from fenestration using DIN V 18599-2:2018-09 §6.4.1.
/// A missing ratio uses the gross area for an indicative balance.
pub fn solar_gains_month_kwh(doc: &Din18599Snapshot, climate: &MonthlyClimate, month: usize) -> f64 {
    doc.elements
        .iter()
        .map(|element| solar_gain_for_element(climate, month, element))
        .sum()
}

/// 🧱 Effective heat storage capacity C_wirk [Wh/K] of a zone: the class value of DIN V 18599-2 per net floor area, or the explicit value for the custom class.
pub fn zone_heat_capacity_wh_k(zone: &ThermalZone) -> f64 {
    use din_v_18599_2_c_wirk_wh_m2k as c;
    zone.area_m2 * match zone.thermal_mass_class {
        ThermalMassClass::Light => c::LIGHT,
        ThermalMassClass::Medium => c::MEDIUM,
        ThermalMassClass::Heavy => c::HEAVY,
        ThermalMassClass::Custom if zone.c_wirk_wh_m2k > 0.0 => zone.c_wirk_wh_m2k,
        ThermalMassClass::Custom => c::MEDIUM,
    }
}

/// ⏲️ Numerical parameter a = a0 + τ/τ0 of the utilisation factor, with the time constant τ = C_wirk / H [h] (DIN V 18599-2, EN ISO 13790 12.2.1.1).
pub fn utilization_parameter(zone: &ThermalZone, h_w_k: f64) -> f64 {
    let tau_h = zone_heat_capacity_wh_k(zone) / h_w_k.max(1e-9);
    DIN_V_18599_2_UTILIZATION_A0 + tau_h / DIN_V_18599_2_UTILIZATION_TAU0_H
}

/// 🔥 Gain utilisation factor of the heating balance, η = (1 − γ^a) / (1 − γ^(a+1)), a/(a+1) at γ = 1 (EN ISO 13790 12.2.1.1).
pub fn heating_utilization(gamma: f64, a: f64) -> f64 {
    if gamma.abs() < 1e-9 {
        1.0
    } else if (gamma - 1.0).abs() < 1e-9 {
        a / (a + 1.0)
    } else if gamma < 1.0 {
        (1.0 - gamma.powf(a)) / (1.0 - gamma.powf(a + 1.0))
    } else {
        (1.0 / gamma - gamma.powf(-(a + 1.0))) / (1.0 - gamma.powf(-(a + 1.0)))
    }
}

/// ❄️ Loss utilisation factor of the cooling balance, η = (1 − γ^−a) / (1 − γ^−(a+1)), a/(a+1) at γ = 1 (EN ISO 13790 12.2.2).
pub fn cooling_utilization(gamma: f64, a: f64) -> f64 {
    if gamma.abs() < 1e-9 {
        1.0
    } else if (gamma - 1.0).abs() < 1e-9 {
        a / (a + 1.0)
    } else if gamma > 1.0 {
        (1.0 - gamma.powf(-a)) / (1.0 - gamma.powf(-(a + 1.0)))
    } else {
        (gamma - gamma.powf(a + 1.0)) / (1.0 - gamma.powf(a + 1.0))
    }
}

/// ☀️ Modelled renewable electricity generation, eligible electricity demand and bounded credit for a month.
#[derive(Clone, Copy, Debug)]
pub struct RenewableElectricityMonth {
    pub generation_kwh: f64,
    pub eligible_electricity_kwh: f64,
    pub credit_kwh: f64,
}

/// ☀️ Source of the photovoltaic generation used in the indicative balance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PvGenerationBasis {
    NoPv,
    HorizontalEstimate,
    ModulePlane,
    Unverified,
}

/// 🧮 Derived monthly / annual balance quantities.
#[derive(Clone, Debug)]
pub struct BalanceDerived {
    pub h_t: f64,
    pub h_v: f64,
    pub h_t_prime: f64,
    pub a_over_v_e: f64,
    pub q_h_nd_kwh: f64,
    pub q_c_nd_kwh: f64,
    pub q_w_useful_kwh: f64,
    pub q_w_kwh: f64,
    pub q_l_kwh: f64,
    pub q_f_heat_kwh: f64,
    pub q_f_dhw_kwh: f64,
    pub q_f_cool_kwh: f64,
    pub q_f_light_kwh: f64,
    pub q_f_aux_kwh: f64,
    pub q_pv_kwh: f64,
    pub pv_generation_basis: PvGenerationBasis,
    pub renewable_electricity_months: [RenewableElectricityMonth; 12],
    pub q_p_kwh: f64,
    pub q_p_ref_kwh: f64,
    pub q_p_limit_kwh: f64,
    pub q_h_ref_kwh: f64,
}

/// 🔥️ The highest generation efficiency the balance credits: burning a fuel yields no more than its energy, and a heat pump stays below the Carnot limit of about 12 (308 K room side, 283 K source).
pub(super) fn highest_generation_efficiency(carrier: &str) -> f64 {
    if uses_grid_electricity(carrier) { 10.0 } else { 1.0 }
}

pub(super) fn heating_system_efficiency(doc: &Din18599Snapshot) -> f64 {
    let heating = &doc.heating;
    (heating.generation_efficiency.min(highest_generation_efficiency(&heating.energy_carrier)) * heating.distribution_efficiency.min(1.0) * heating.storage_efficiency.min(1.0) * heating.transfer_efficiency.min(1.0)).max(DIN_V_18599_5_ETA_SYS_FLOOR)
}
