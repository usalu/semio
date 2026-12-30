//! 🔥️ DIN V 18599 derived balance: domestic hot water, element paths, the whole-building balance and the required U-value for H_T'.

use super::*;
use semio_s_artifact_norm_din18599_model::PvMonthlyEvidence;

/// 🚿 DIN V 18599-10 Nutzenergie Trinkwarmwasser [kWh/(Person·a)] by use class.
pub fn dhw_profile_specific_kwh_person_a(use_class: UseClass) -> f64 {
    match use_class {
        UseClass::Residential | UseClass::ResidentialUpToTwoDwellings | UseClass::ResidentialMultifamily => din_v_18599_10_dhw_specific::RESIDENTIAL,
        UseClass::Office => din_v_18599_10_dhw_specific::OFFICE,
        UseClass::School => din_v_18599_10_dhw_specific::SCHOOL,
    }
}

/// 🏘️ Annual useful domestic hot-water energy for residential buildings per DIN V 18599-10 Table 4.
pub fn residential_dhw_useful_kwh_a(net_floor_area_m2: f64, dwelling_count: u32) -> Option<f64> {
    if !net_floor_area_m2.is_finite() || net_floor_area_m2 <= 0.0 || dwelling_count == 0 {
        return None;
    }
    let mean_dwelling_area = net_floor_area_m2 / f64::from(dwelling_count);
    let useful = net_floor_area_m2 * (16.5 - 0.05 * mean_dwelling_area).max(8.5);
    useful.is_finite().then_some(useful)
}

/// 🏠 Residential hot-water energy where the entered building geometry supports the standard profile.
pub fn residential_dhw_profile_kwh_a(doc: &Din18599Snapshot) -> Option<f64> {
    match doc.building_category {
        BuildingCategory::Residential => residential_dhw_useful_kwh_a(doc.net_floor_area_m2, doc.dhw.dwelling_count),
        BuildingCategory::NonResidential => None,
    }
}

/// 🚿 This model's own comparison value: useful energy with assumed storage and distribution allowances.
pub fn dhw_comparison_kwh_a(doc: &Din18599Snapshot) -> f64 {
    let q_nd = residential_dhw_profile_kwh_a(doc)
        .unwrap_or_else(|| occupants(doc) as f64 * dhw_profile_specific_kwh_person_a(doc.use_class));
    let storage_cap = (own_dhw_loss_allowances::STORAGE_OF_USEFUL * q_nd).max(own_dhw_loss_allowances::STORAGE_FLOOR_KWH_A);
    let dist_cap = (own_dhw_loss_allowances::DISTRIBUTION_OF_USEFUL * q_nd).max(own_dhw_loss_allowances::DISTRIBUTION_FLOOR_KWH_A);
    q_nd + storage_cap + dist_cap
}

pub(super) fn element_u_path(e: &EnvelopeElement) -> String {
    format!("elements[id={}].uValueWM2k", e.id)
}

/// 🗓️ Applicable 2018 named fan schedule in daily hours and yearly days.
pub fn zone_fan_schedule(zone: &ThermalZone) -> Option<(u16, u16)> {
    match (zone.usage_profile, zone.fan_schedule.as_ref()) {
        (UsageProfile::Office, Some(FanOperatingSchedule::IndividualOffice2018 | FanOperatingSchedule::GroupOffice2018)) => Some((13, 250)),
        (UsageProfile::School, Some(FanOperatingSchedule::ClassroomOrKindergarten2018)) => Some((9, 200)),
        _ => None,
    }
}

/// 🌀 Annual zone fan hours, with the generic usage estimate when the selected schedule is unavailable or mismatched.
pub fn zone_fan_hours_a(zone: &ThermalZone) -> f64 {
    zone_fan_schedule(zone).map(|(hours, days)| f64::from(hours) * f64::from(days)).unwrap_or_else(|| usage_profile_row(zone.usage_profile).fan_hours_a)
}

fn fan_operating_hours_weighted(doc: &Din18599Snapshot) -> f64 {
    let v: f64 = doc.zones.iter().map(|z| z.volume_m3).sum::<f64>().max(1e-9);
    doc.zones.iter().map(|z| zone_fan_hours_a(z) * z.volume_m3 / v).sum()
}

/// ⚡ GModG §23 monthly limit for qualified generation and eligible electricity demand in kWh.
pub fn monthly_renewable_electricity_credit_kwh(generation_kwh: f64, eligible_electricity_kwh: f64) -> Option<f64> {
    (generation_kwh.is_finite() && generation_kwh >= 0.0
        && eligible_electricity_kwh.is_finite() && eligible_electricity_kwh >= 0.0)
        .then(|| generation_kwh.min(eligible_electricity_kwh))
}

/// ☀️ Selects finite monthly PV generation on the documented module plane or the indicative horizontal basis.
pub(super) fn pv_balance_generation(area_m2: f64, efficiency: f64, horizontal_w_m2: &[f64; 12], evidence: Option<&PvMonthlyEvidence>) -> (PvGenerationBasis, [f64; 12]) {
    let (basis, generation) = if let Some(evidence) = evidence {
        let mut generation = [0.0; 12];
        for (result, irradiation) in generation.iter_mut().zip(evidence.plane_irradiation_kwh_m2) {
            let Some(value) = monthly_photovoltaic_yield_kwh(irradiation, evidence.mean_peak_power_kw, evidence.performance_factor) else {
                return (PvGenerationBasis::Unverified, [0.0; 12]);
            };
            *result = value;
        }
        (PvGenerationBasis::ModulePlane, generation)
    } else {
        if ![area_m2, efficiency].into_iter().chain(horizontal_w_m2.iter().copied()).all(|value| value.is_finite() && value >= 0.0) {
            return (PvGenerationBasis::Unverified, [0.0; 12]);
        }
        if area_m2 == 0.0 { return (PvGenerationBasis::NoPv, [0.0; 12]); }
        let generation = std::array::from_fn(|month| area_m2 * efficiency * horizontal_w_m2[month] * 24.0 * DIN_V_18599_1_DAYS_PER_MONTH[month] / 1000.0);
        (PvGenerationBasis::HorizontalEstimate, generation)
    };
    if generation.iter().sum::<f64>().is_finite() { (basis, generation) } else { (PvGenerationBasis::Unverified, [0.0; 12]) }
}

/// 🧮️ Balance of one building model. Hot water from another carrier than the heating gets no efficiency above 1, so the heat pump of the heating never heats it. The residential reference takes its hot-water carrier, automation class and missing cooling from GModG Annex 1 items 6–10; hot-water losses and fan power stay as entered.
fn balance_for(doc: &Din18599Snapshot, elements: &[EnvelopeElement], zones: Vec<ZoneBalance>, heat_eff: f64, carrier: &str, (pv_generation_basis, pv_generation): (PvGenerationBasis, [f64; 12]), residential_reference: bool) -> BalanceDerived {
    let dhw_carrier = if residential_reference { "natural_gas" } else { doc.dhw.energy_carrier.as_str() };
    let cooled = doc.cooling.is_installed() && !residential_reference;
    let h_t: f64 = zones.iter().map(|z| z.h_t).sum();
    let h_v: f64 = zones.iter().map(|z| z.h_v).sum();
    let q_h: f64 = zones.iter().map(|z| z.q_h_nd_kwh).sum();
    let q_c: f64 = zones.iter().map(|z| z.q_c_nd_kwh).sum();
    let q_l: f64 = if doc.building_category == BuildingCategory::NonResidential {
        zones.iter().map(|z| z.q_l_kwh).sum()
    } else {
        0.0
    };
    let a_env = heat_transferring_envelope_area(elements).max(1e-9);
    let v_e = doc.heated_volume_m3.max(1e-9);
    let q_w_useful = residential_dhw_profile_kwh_a(doc).unwrap_or_else(|| occupants(doc) as f64 * doc.dhw.specific_demand_kwh_person_a.max(0.0));
    let q_w = q_w_useful + doc.dhw.storage_loss_kwh_a.max(0.0) + doc.dhw.distribution_loss_kwh_a.max(0.0);
    let auto = automation_factor(if residential_reference { AutomationClass::C } else { doc.automation_class });
    let q_f_heat = q_h / heat_eff * auto;
    let dhw_eff = if dhw_carrier == carrier { heat_eff } else { heat_eff.min(1.0) };
    let q_f_dhw = q_w / dhw_eff * auto;
    let q_f_cool = if cooled {
        q_c / doc.cooling.eer().max(COOLING_EER_FLOOR) * auto
    } else {
        0.0
    };
    let q_f_light = q_l.max(0.0) * auto;
    let q_f_aux = doc.ventilation.fan_power_w.max(0.0) * fan_operating_hours_weighted(doc).max(0.0) / 1000.0;
    let fixed_electricity = q_f_light + q_f_aux
        + if uses_grid_electricity(dhw_carrier) { q_f_dhw } else { 0.0 };
    let annual_days: f64 = DIN_V_18599_1_DAYS_PER_MONTH.iter().sum();
    let renewable_electricity_months = std::array::from_fn(|month| {
        let days = DIN_V_18599_1_DAYS_PER_MONTH[month];
        let heating = if uses_grid_electricity(carrier) {
            zones.iter().map(|z| z.months[month].q_h_kwh).sum::<f64>() / heat_eff * auto
        } else { 0.0 };
        let cooling = if cooled && uses_grid_electricity(doc.cooling.energy_carrier()) {
            zones.iter().map(|z| z.months[month].q_c_kwh).sum::<f64>() / doc.cooling.eer().max(COOLING_EER_FLOOR) * auto
        } else { 0.0 };
        let generation_kwh = pv_generation[month];
        let eligible_electricity_kwh = heating + cooling + fixed_electricity * days / annual_days;
        let credit_kwh = monthly_renewable_electricity_credit_kwh(generation_kwh, eligible_electricity_kwh).unwrap_or(0.0);
        RenewableElectricityMonth { generation_kwh, eligible_electricity_kwh, credit_kwh }
    });
    let q_pv = renewable_electricity_months.iter().map(|month| month.credit_kwh).sum::<f64>();
    let q_p = q_f_heat * primary_energy_factor(carrier)
        + q_f_dhw * primary_energy_factor(dhw_carrier)
        + q_f_cool * primary_energy_factor(doc.cooling.energy_carrier())
        + (q_f_light + q_f_aux) * primary_energy_factor("electricity")
        - q_pv * primary_energy_factor("electricity");
    BalanceDerived {
        h_t,
        h_v,
        h_t_prime: h_t / a_env,
        a_over_v_e: a_env / v_e,
        q_h_nd_kwh: q_h,
        q_c_nd_kwh: q_c,
        q_w_useful_kwh: q_w_useful,
        q_w_kwh: q_w,
        q_l_kwh: q_l,
        q_f_heat_kwh: q_f_heat,
        q_f_dhw_kwh: q_f_dhw,
        q_f_cool_kwh: q_f_cool,
        q_f_light_kwh: q_f_light,
        q_f_aux_kwh: q_f_aux,
        q_pv_kwh: q_pv,
        pv_generation_basis,
        renewable_electricity_months,
        q_p_kwh: q_p,
        q_p_ref_kwh: 0.0,
        q_p_limit_kwh: 0.0,
        q_h_ref_kwh: 0.0,
    }
}

/// 🏠 Reference envelope element in the assigned building category. Non-residential solar shading uses the recorded factor.
pub fn energy_reference_element(doc: &Din18599Snapshot, element: &EnvelopeElement) -> EnvelopeElement {
    let mut reference = element.clone();
    match doc.building_category {
        BuildingCategory::Residential => {
            reference.u_value_w_m2k = reference_u(element);
            if element.kind.transmits_solar_radiation() {
                reference.g_value = if element.kind == ElementKind::RoofDome { 0.64 } else { GEG_ANLAGE1_WINDOW_G_REF };
                reference.fc = 1.0;
            }
        }
        BuildingCategory::NonResidential => {
            let values = doc.zones.iter().find(|zone| zone.id == element.zone_id)
                .and_then(|zone| annex2_reference_values(element.kind, element.adjacency, zone.theta_i_heat_c));
            if let Some(values) = values {
                reference.u_value_w_m2k = values.u_value_w_m2k;
                if let Some(g) = values.solar_transmittance {
                    reference.g_value = g;
                }
            }
        }
    }
    reference
}

/// ⚖️ The share of the reference primary energy that governs: in a new building a recorded project factor may tighten the statutory one, never relax it; in an existing building the recorded factor governs, as the statutory one addresses new buildings.
pub fn governing_qp_factor(doc: &Din18599Snapshot) -> f64 {
    match doc.construction_state {
        ConstructionState::NewBuilding => doc.geg_qp_factor.min(GEG_SECTION10_QP_FACTOR_DEFAULT),
        ConstructionState::ExistingBuilding => doc.geg_qp_factor,
    }
}

/// 🧮 Full derived balance for the actual building including the modelled statutory reference envelope.
pub fn derive_balance(doc: &Din18599Snapshot) -> BalanceDerived {
    let actual_zones = zone_balances(doc, &doc.elements, effective_thermal_bridge_surcharge(doc));
    let generation = pv_balance_generation(doc.renewables.pv_area_m2, doc.renewables.pv_efficiency, &doc.climate.g_h_w_m2, doc.renewables.pv_monthly.as_ref());
    let mut actual = balance_for(doc, &doc.elements, actual_zones, heating_system_efficiency(doc), &doc.heating.energy_carrier, generation, false);
    let ref_elements: Vec<EnvelopeElement> = doc.elements.iter().map(|element| energy_reference_element(doc, element)).collect();
    let reference_zones = match doc.building_category {
        BuildingCategory::Residential => residential_reference_zone_balances(doc, &ref_elements),
        BuildingCategory::NonResidential => zone_balances_with_bridges(doc, &ref_elements, |zone, elements, _| {
            annex2_reference_bridge_w_k(elements, zone.theta_i_heat_c)
        }),
    };
    let reference = balance_for(doc, &ref_elements, reference_zones, geg_anlage1_tabelle1_heating_eta::SYSTEM_PRODUCT, "natural_gas", (PvGenerationBasis::NoPv, [0.0; 12]), doc.building_category == BuildingCategory::Residential);
    actual.q_p_ref_kwh = reference.q_p_kwh;
    actual.q_p_limit_kwh = governing_qp_factor(doc) * reference.q_p_kwh;
    actual.q_h_ref_kwh = reference.q_h_nd_kwh;
    actual
}

pub(super) fn energy(v: f64) -> Quantity {
    Quantity::energy_kwh(v)
}
pub(super) fn heat_transfer(v: f64) -> Quantity {
    Quantity::new(QuantityKind::HeatTransferCoefficient, v)
}
pub(super) fn dimensionless(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, v)
}

pub(super) fn whole_building() -> SubjectRef {
    SubjectRef::whole(LocalizedCopy::new("Building", "Gebäude"))
}

pub(super) fn element_ref(e: &EnvelopeElement, path: &str) -> SubjectRef {
    SubjectRef::new(&e.id, path, LocalizedCopy::new(e.label_en.clone(), e.label_de.clone()))
}

fn worst_element<'a>(doc: &'a Din18599Snapshot) -> Option<(usize, &'a EnvelopeElement)> {
    doc.elements
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.kind, ElementKind::Wall | ElementKind::Roof | ElementKind::Floor | ElementKind::GroundSlabPerimeter | ElementKind::GroundSlabInterior) && e.adjacency != Adjacency::Heated)
        .max_by(|(_, a), (_, b)| a.u_value_w_m2k.partial_cmp(&b.u_value_w_m2k).unwrap_or(std::cmp::Ordering::Equal))
}

/// 🔎 Required U on worst element so H′T ≤ limit (analytic on that element's contribution).
pub fn required_u_for_ht_prime(doc: &Din18599Snapshot, limit: f64) -> Option<(usize, f64)> {
    let (idx, el) = worst_element(doc)?;
    let a_env = heat_transferring_envelope_area(&doc.elements);
    let h_t_max = limit * a_env;
    let f = adjacency_factor(el.adjacency);
    let others: f64 = doc
        .elements
        .iter()
        .enumerate()
        .filter(|(i, e)| *i != idx && e.adjacency != Adjacency::Heated)
        .map(|(_, e)| adjacency_factor(e.adjacency) * e.u_value_w_m2k * e.area_m2)
        .sum();
    let bridges = effective_thermal_bridge_surcharge(doc) * a_env;
    let need_ua = (h_t_max - others - bridges).max(0.0);
    let u_req = if f * el.area_m2 <= 1e-9 { 0.0 } else { need_ua / (f * el.area_m2) };
    Some((idx, u_req))
}

pub(super) fn copy(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

#[cfg(test)]
mod energy_unit_tests {
    use super::*;
    #[test]
    fn annual_kwh_is_reported_in_si_energy() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("energy-units.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let quantity = energy(row["kwh"].as_f64().unwrap());
            assert_eq!(quantity.kind, QuantityKind::Energy);
            assert_eq!(quantity.value, row["si"].as_f64().unwrap());
        }
    }
}
