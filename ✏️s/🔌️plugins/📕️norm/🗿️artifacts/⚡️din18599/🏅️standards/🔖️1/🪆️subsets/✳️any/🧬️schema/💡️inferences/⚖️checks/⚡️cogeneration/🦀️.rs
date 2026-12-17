//! ⚡ Annual plant-boundary accounting for documented heat-led cogeneration.

/// 📋 Project inputs at a common annual boundary, with efficiencies on a gross calorific basis.
pub struct HeatLedCogenerationEvidence<'a> {
    pub heat_led: bool,
    pub annual_delivered_heat_kwh: f64,
    pub network_efficiency: f64,
    pub cogeneration_heat_share: f64,
    pub electricity_to_heat_ratio: f64,
    pub cogeneration_total_efficiency: f64,
    pub peak_heat_efficiency: f64,
    pub reference: &'a str,
}

/// 🏭 Useful heat at the plant, net generated electricity and gross fuel input by generator.
pub struct AnnualCogenerationEnergy {
    pub cogeneration_heat_kwh: f64,
    pub peak_heat_kwh: f64,
    pub net_electricity_kwh: f64,
    pub cogeneration_fuel_kwh: f64,
    pub peak_fuel_kwh: f64,
}

/// 🔌 Calculates the documented annual plant balance described in dena section 7.4.1 and figure 23.
/// [Guide](https://www.dena.de/fileadmin/dena/Publikationen/PDFs/2023/LEITFADEN_ENERGETISCHE_GEBAEUDEBILANZIERUNG_NACH_DIN_V_18599.pdf#page=93)
pub fn annual_energy(evidence: HeatLedCogenerationEvidence<'_>) -> Option<AnnualCogenerationEnergy> {
    let HeatLedCogenerationEvidence {
        heat_led,
        annual_delivered_heat_kwh,
        network_efficiency,
        cogeneration_heat_share,
        electricity_to_heat_ratio,
        cogeneration_total_efficiency,
        peak_heat_efficiency,
        reference,
    } = evidence;
    let valid_efficiency = |value: f64| value > 0.0 && value <= 1.0;
    let valid_magnitude = |value: f64| value.is_finite() && value >= 0.0;
    if !heat_led
        || reference.trim().is_empty()
        || !valid_magnitude(annual_delivered_heat_kwh)
        || !valid_magnitude(electricity_to_heat_ratio)
        || !(0.0..=1.0).contains(&cogeneration_heat_share)
        || ![network_efficiency, cogeneration_total_efficiency, peak_heat_efficiency].into_iter().all(valid_efficiency)
    {
        return None;
    }

    let plant_heat_kwh = annual_delivered_heat_kwh / network_efficiency;
    let cogeneration_heat_kwh = plant_heat_kwh * cogeneration_heat_share;
    let peak_heat_kwh = plant_heat_kwh * (1.0 - cogeneration_heat_share);
    let net_electricity_kwh = cogeneration_heat_kwh * electricity_to_heat_ratio;
    let cogeneration_fuel_kwh = (cogeneration_heat_kwh + net_electricity_kwh) / cogeneration_total_efficiency;
    let peak_fuel_kwh = peak_heat_kwh / peak_heat_efficiency;
    [cogeneration_heat_kwh, peak_heat_kwh, net_electricity_kwh, cogeneration_fuel_kwh, peak_fuel_kwh]
        .into_iter()
        .all(|energy_kwh| (energy_kwh * 3_600_000.0).is_finite())
        .then_some(AnnualCogenerationEnergy {
            cogeneration_heat_kwh,
            peak_heat_kwh,
            net_electricity_kwh,
            cogeneration_fuel_kwh,
            peak_fuel_kwh,
        })
}

#[cfg(test)]
#[path = "annual.tests.rs"]
mod tests;
