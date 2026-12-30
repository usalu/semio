//! 🩺️ DIN V 18599 document evaluation: duplicate ids and the clause-by-clause evaluation of a snapshot.

use super::*;

#[path = "💨️wind-check/🦀️.rs"]
mod wind_check;
use wind_check::check_wind_production;

#[path = "📏️geometry-and-climate-checks/🦀️.rs"]
mod geometry_and_climate_checks;
use geometry_and_climate_checks::{check_heated_volume, check_climate_table, check_net_floor_area, check_element_zone_linkage};

#[path = "🧾️input-bounds/🦀️.rs"]
mod input_bounds;
use input_bounds::check_input_bounds;
pub use input_bounds::{input_bounds, InputBound};

#[path = "🕳️zero-entries/🦀️.rs"]
mod zero_entries;
use zero_entries::{check_stated_zeros, check_zero_entries, lossless_elements, open_zeros, quoting_stated, zero_entry_estimate};

#[path = "🧩️envelope-gaps/🦀️.rs"]
mod envelope_gaps;
use envelope_gaps::{dropped_by_setpoint, slab_without_edge, withheld_group_pass, withheld_pass, zone_names};
pub use envelope_gaps::{least_enclosing_area_m2, least_slab_edge_m2};

#[path = "🏠️envelope-and-heating-checks/🦀️.rs"]
mod envelope_and_heating_checks;
use envelope_and_heating_checks::{unproven_bridge_relief, check_transmission_loss, check_monthly_heating_demand, check_residential_internal_gains, check_ventilation_heat_recovery};

#[path = "💡️lighting-water-cooling-checks/🦀️.rs"]
mod lighting_hot_water_and_cooling_checks;
use lighting_hot_water_and_cooling_checks::{check_zone_occupancy_profiles, check_lighting, check_heating_system_efficiency, check_hot_water, check_cooling_temperature, check_cooling_demand};

#[path = "🤖️automation-and-energy-checks/🦀️.rs"]
mod automation_and_energy_checks;
use automation_and_energy_checks::{check_automation, check_primary_energy, check_tabular_method};

//#region 🔖️Checks

/// 🧭️ A value beside this model's own comparison value: information without a utilisation, never a verdict.
fn beside(check: CheckBuilder, value: Quantity, comparison: Quantity) -> CheckBuilder {
    check.beside(value, comparison)
}

fn missing_transparent_area_basis(doc: &Din18599Snapshot) -> bool {
    doc.elements.iter().any(|e| e.kind.transmits_solar_radiation() && e.area_m2 > 0.0 && e.verified_transparent_area_ratio().is_none())
}

/// 🕳️ The missing or invalid inputs the balance replaces by a value of its own, each named with that value.
pub(crate) fn substituted_inputs(doc: &Din18599Snapshot) -> Vec<LocalizedCopy> {
    let mut found = Vec::new();
    let mut note = |missing: bool, en: &str, de: &str| if missing { found.push(copy(en, de)) };
    note(doc.zones.is_empty(), "no thermal zone (demand counts as zero)", "keine thermische Zone (Bedarf zählt als null)");
    note(doc.climate.theta_e_c.iter().chain(&doc.climate.g_h_w_m2).any(|value| !value.is_finite()) || doc.climate.g_h_w_m2.iter().any(|value| *value < 0.0), "invalid monthly climate", "ungültiges Monatsklima");
    note(crate::balance_model::heat_recovery_efficiency(doc.ventilation.heat_recovery_eta).is_none(), "heat recovery outside 0 to 1 (counts as 0)", "Wärmerückgewinnung außerhalb 0 bis 1 (zählt als 0)");
    let heating = doc.heating.generation_efficiency * doc.heating.distribution_efficiency * doc.heating.storage_efficiency * doc.heating.transfer_efficiency;
    note(!(heating >= DIN_V_18599_5_ETA_SYS_FLOOR), "heating efficiency below 0.05 (counts as 0.05)", "Heizungswirkungsgrad unter 0,05 (zählt als 0,05)");
    note(doc.heating.generation_efficiency > highest_generation_efficiency(&doc.heating.energy_carrier), "heat generation efficiency above its highest value (counts as 1, for electricity as 10)", "Nutzungsgrad der Wärmeerzeugung über dem Höchstwert (zählt als 1, bei Strom als 10)");
    note([doc.heating.distribution_efficiency, doc.heating.storage_efficiency, doc.heating.transfer_efficiency].into_iter().any(|value| value > 1.0), "efficiency of heat distribution, storage or transfer above 1 (counts as 1)", "Nutzungsgrad der Wärmeverteilung, -speicherung oder -übergabe über 1 (zählt als 1)");
    for (value, en, de) in [
        (doc.dhw.specific_demand_kwh_person_a, "hot-water demand", "Trinkwarmwasserbedarf"),
        (doc.dhw.storage_loss_kwh_a, "hot-water storage loss", "Speicherverlust Trinkwarmwasser"),
        (doc.dhw.distribution_loss_kwh_a, "hot-water distribution loss", "Verteilverlust Trinkwarmwasser"),
        (doc.ventilation.airflow_m3_h, "ventilation airflow", "Luftvolumenstrom der Lüftung"),
        (doc.ventilation.fan_power_w, "fan power", "Ventilatorleistung"),
        (doc.lighting.control_factor, "lighting control factor", "Regelfaktor der Beleuchtung"),
    ] {
        note(!(value >= 0.0), &format!("{en} below 0 (counts as 0)"), &format!("{de} unter 0 (zählt als 0)"));
    }
    note(doc.cooling.is_installed() && !(doc.cooling.eer() >= COOLING_EER_FLOOR), "cooling EER below 0.5 (counts as 0.5)", "Kälte-Leistungszahl unter 0,5 (zählt als 0,5)");
    for element in doc.elements.iter().filter(|e| !has_usable_envelope_inputs(e)) {
        note(true, &format!("area or U-value of {} (counts as entered)", element.label_en), &format!("Fläche oder U-Wert von {} (zählt wie eingegeben)", element.label_de));
    }
    note(!(doc.delta_u_wb_w_m2k >= 0.0), "thermal-bridge surcharge below 0 (counts as entered)", "Wärmebrückenzuschlag unter 0 (zählt wie eingegeben)");
    for zone in doc.zones.iter().filter(|zone| zone.thermal_mass_class == ThermalMassClass::Custom && !(zone.c_wirk_wh_m2k > 0.0)) {
        note(true, &format!("heat capacity of {} (counts as medium)", zone.label_en), &format!("Wärmespeicherfähigkeit von {} (zählt als mittel)", zone.label_de));
    }
    for element in doc.elements.iter().filter(|e| e.kind.transmits_solar_radiation() && e.area_m2 > 0.0 && potsdam_irradiance_w_m2(0, e.orientation_deg, e.tilt_deg).is_none()) {
        note(true, &format!("orientation or tilt of {} (no solar gain)", element.label_en), &format!("Orientierung oder Neigung von {} (kein solarer Gewinn)", element.label_de));
    }
    found
}

/// 📏️ The area and the U-value of an element can enter a transmission sum: finite and not negative.
fn has_usable_envelope_inputs(element: &EnvelopeElement) -> bool {
    [element.area_m2, element.u_value_w_m2k].into_iter().all(|value| value.is_finite() && value >= 0.0)
}

fn has_substituted_inputs(doc: &Din18599Snapshot) -> bool {
    !substituted_inputs(doc).is_empty()
}

fn substituted_estimate(symbol: &str, value_kwh: f64, comparison_kwh: f64) -> LocalizedCopy {
    copy(
        &format!("Indicative {symbol} = {value_kwh:.0} kWh/a; comparison = {comparison_kwh:.0} kWh/a. The balance replaces missing or invalid inputs, see the balance input basis."),
        &format!("Überschlägiger {symbol} = {value_kwh:.0} kWh/a; Vergleichswert = {comparison_kwh:.0} kWh/a. Die Bilanz ersetzt fehlende oder ungültige Eingaben, siehe Eingabegrundlage der Bilanz."),
    )
}

/// 🕳️ Discloses every input the balance had to replace.
fn check_balance_input_basis(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let found = substituted_inputs(doc);
    if found.is_empty() {
        return;
    }
    let list = |pick: fn(&LocalizedCopy) -> &str| found.iter().map(pick).collect::<Vec<_>>().join("; ");
    report.push(CheckResult::assess(
        "din18599.2.balance-input-basis", "DIN V 18599-2:2018-09",
        ClauseId::new("DIN V 18599-2:2018-09", "2", "5"),
        whole_building(), copy("Input basis of the balance", "Eingabegrundlage der Bilanz"),
    ).annex(annex).status(CheckStatus::UnverifiedBasis).explanation(copy(
        &format!("The balance uses a substitute for: {}. Correct these inputs to assess heating, cooling and primary energy.", list(|c| c.en.as_str())),
        &format!("Die Bilanz verwendet einen Ersatzwert für: {}. Diese Eingaben berichtigen, um Heizung, Kühlung und Primärenergie zu bewerten.", list(|c| c.de.as_str())),
    )).build());
}

/// ⚡️ Reports documented annual cogeneration without adding it to the building balance.
fn check_cogeneration(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let Some(e) = &doc.renewables.heat_led_cogeneration else { return };
    let check = CheckResult::assess("din18599.9.cogeneration.annual", "DIN V 18599-9:2018-09", ClauseId::new("DIN V 18599-9:2018-09", "9", "annual plant balance"), SubjectRef::new("", "renewables.heatLedCogeneration", copy("Cogeneration evidence", "KWK-Nachweis")), copy("Annual cogeneration", "Jährliche Kraft-Wärme-Kopplung")).annex(annex);
    let check = match documented_annual_cogeneration(e) {
        Some(v) => check.status(CheckStatus::Info).explanation(copy(
            &format!("Cogeneration heat {:.2} kWh; peak heat {:.2} kWh; electricity {:.2} kWh; cogeneration fuel {:.2} kWh; peak fuel {:.2} kWh. Source: {}. These results are not added to building totals.", v.cogeneration_heat_kwh, v.peak_heat_kwh, v.net_electricity_kwh, v.cogeneration_fuel_kwh, v.peak_fuel_kwh, e.reference),
            &format!("KWK-Wärme {} kWh; Spitzenlastwärme {} kWh; Strom {} kWh; KWK-Brennstoff {} kWh; Spitzenlastbrennstoff {} kWh. Quelle: {}. Diese Ergebnisse werden nicht zur Gebäudebilanz addiert.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v.cogeneration_heat_kwh)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v.peak_heat_kwh)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v.net_electricity_kwh)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v.cogeneration_fuel_kwh)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v.peak_fuel_kwh)), e.reference),
        )),
        None => check.status(CheckStatus::UnverifiedBasis).explanation(copy("Document valid heat-led operation, annual heat, efficiencies and a source.", "Wärmegeführten Betrieb, Jahreswärme, gültige Nutzungsgrade und einen Nachweis erfassen.")),
    };
    report.push(check.build());
}

/// 🌉️ Discloses the selected 2018 correction and the basis used by the balance.
fn check_thermal_bridge_correction(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let Some(evidence) = &doc.thermal_bridge_correction else { return };
    let check = CheckResult::assess(
        "din18599.2.6.2.5.thermal_bridge_correction", "DIN V 18599-2:2018-09",
        ClauseId::new("DIN V 18599-2:2018-09", "2", "6.2.5"),
        SubjectRef::new("", "thermalBridgeCorrection", copy("Thermal-bridge evidence", "Wärmebrückennachweis")),
        copy("Extended thermal-bridge correction", "Erweiterte Wärmebrückenkorrektur"),
    ).annex(annex);
    let check = match documented_bridge_surcharge(doc) {
        Some(value) if bridge_surcharge_below_category(doc).is_some() => check.informative(heat_transfer(value)).explanation(copy(
            &format!("The recorded Ψ values of {} bridges would give a ΔU below the {value:.2} W/(m²K) of category {:?}. The balance uses the category value. A lower one needs a detailed calculation of all thermal bridges.", evidence.bridges.len(), evidence.category),
            &format!("Die erfassten Ψ-Werte von {} Wärmebrücken ergäben einen ΔU-Wert unter den {} W/(m²K) der Kategorie {:?}. Die Bilanz verwendet den Wert der Kategorie. Ein kleinerer Wert erfordert eine detaillierte Berechnung aller Wärmebrücken.", evidence.bridges.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}")), evidence.category),
        )),
        Some(value) => check.informative(heat_transfer(value)).explanation(copy(
            &format!("Category {:?} with {} documented bridge corrections gives ΔU = {value:.6} W/(m²K), used in the actual-building balance. Equivalence and source applicability remain the assessor's responsibility.", evidence.category, evidence.bridges.len()),
            &format!("Kategorie {:?} mit {} dokumentierten Wärmebrückenkorrekturen ergibt ΔU = {} W/(m²K) für die Bilanz des tatsächlichen Gebäudes. Die Gleichwertigkeit und die Anwendbarkeit der Quellen bleiben Aufgabe der nachweisführenden Person.", evidence.category, evidence.bridges.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{value:.6}"))),
        )),
        None => check.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Confirm coverage, provide unique bridge identities and sources, valid values and a positive heat-transferring area. The entered ΔU remains in use until the evidence is complete.",
            "Vollständigkeit bestätigen und eindeutige Anschlusskennungen und Quellen, gültige Werte und eine positive wärmeübertragende Fläche angeben. Bis zum vollständigen Nachweis wird der eingegebene ΔU-Wert verwendet.",
        )),
    };
    report.push(check.build());
}

/// 🌬️ Reports one separately documented Part 3 process and period without adding it to the building balance.
fn check_air_treatment_evidence(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    if doc.air_treatment_evidence.is_none() && doc.building_category != BuildingCategory::NonResidential { return; }
    let check = CheckResult::assess("din18599.3.7.5.documented-air-treatment", "DIN V 18599-3:2018-09", ClauseId::new("DIN V 18599-3:2018-09", "3", "7.5"), SubjectRef::new("", "airTreatmentEvidence", copy("Air-treatment indicator evidence", "Nachweis des Luftaufbereitungskennwerts")), copy("Documented air-treatment energy", "Dokumentierter Energiebedarf der Luftaufbereitung")).annex(annex);
    let energy = doc.air_treatment_evidence.as_ref().and_then(|e| (doc.building_category == BuildingCategory::NonResidential).then(|| documented_air_treatment_kwh(e.indicator_kwh_per_m3_h, e.airflow_m3_h, &e.indicator_reference, &e.airflow_reference)).flatten().map(|value| (e, value)));
    let check = match energy {
        Some((e, value)) => {
            use semio_s_artifact_norm_din18599_model::{AirTreatmentPeriod, AirTreatmentProcess};
            let period_de = if e.period == AirTreatmentPeriod::Annual { "jährlich" } else { e.period.wire() };
            let process_de = match e.process { AirTreatmentProcess::Heating => "Heizen", AirTreatmentProcess::Cooling => "Kühlen", AirTreatmentProcess::Humidification => "Befeuchten", AirTreatmentProcess::Dehumidification => "Entfeuchten" };
            check.status(CheckStatus::Info).explanation(copy(&format!("{} / {}: {:.3} kWh/(m³/h) × {:.2} m³/h = {value:.2} kWh. Indicator source: {}; airflow source: {}. Upstream selection and corrections are not verified; this result is not added to building totals.", e.period.wire(), e.process.wire(), e.indicator_kwh_per_m3_h, e.airflow_m3_h, e.indicator_reference, e.airflow_reference), &format!("{period_de} / {process_de}: {} kWh/(m³/h) × {} m³/h = {} kWh. Kennwertquelle: {}; Volumenstromquelle: {}. Vorausgehende Auswahl und Korrekturen sind nicht geprüft; das Ergebnis wird nicht zur Gebäudebilanz addiert.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", e.indicator_kwh_per_m3_h)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", e.airflow_m3_h)), semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}")), e.indicator_reference, e.airflow_reference)))
        },
        None => check.status(CheckStatus::UnverifiedBasis).explanation(copy("Document non-residential mechanical outdoor-air scope, one valid period and process, nonnegative finite indicator and airflow, and their separate sources.", "Nichtwohngebäude mit mechanischer Außenluftanlage, gültigen Zeitraum und Prozess, nichtnegative endliche Kennwerte und Volumenströme sowie deren getrennte Quellen dokumentieren.")),
    };
    report.push(check.build());
}

/// ☀️ Discloses the missing transparent-area basis of the indicative solar balance.
fn check_transparent_area_basis(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    if !missing_transparent_area_basis(doc) {
        return;
    }
    report.push(CheckResult::assess(
        "din18599.2.transparent-area-basis", "DIN V 18599-2:2018-09",
        ClauseId::new("DIN V 18599-2:2018-09", "2", "6.4.1"),
        whole_building(), copy("Transparent-area basis for solar gains", "Transparente Fläche für solare Wärmegewinne"),
    ).annex(annex).status(CheckStatus::UnverifiedBasis).explanation(copy(
        "The indicative solar balance uses the gross element area wherever a valid transparent area ratio is missing. Record the ratio from project geometry or product data to assess the heating, cooling and primary energy figures on the 2018 basis.",
        "Die überschlägige Solarbilanz verwendet die gesamte Bauteilfläche, wenn ein gültiger transparenter Flächenanteil fehlt. Den Anteil aus der Projektgeometrie oder den Produktdaten erfassen, um die Heiz-, Kühl- und Primärenergiewerte auf Grundlage der Ausgabe 2018 zu bewerten.",
    )).build());
}

/// 🌬️ Reports the physical SFP without asserting a project-specific efficiency limit.
fn check_specific_fan_power(doc:&Din18599Snapshot,report:&mut CheckReport,annex:AnnexChoice){
    let fan=doc.ventilation.fan_power_w;let flow=doc.ventilation.airflow_m3_h;
    let check=CheckResult::assess("din18599.3.specific-fan-power","DIN V 18599-3",ClauseId::new("dena guide","","8.7, Eq. 1"),SubjectRef::new("","ventilation.fanPowerW",copy("Fan power and airflow","Ventilatorleistung und Luftvolumenstrom")),copy("Specific fan power","Spezifische Ventilatorleistung")).annex(annex);
    let check=match specific_fan_power(fan,flow){
        Some(value)=>check.informative(Quantity::new(QuantityKind::FanPower,value)).explanation(copy(&format!("{fan:.2} W ÷ ({flow:.2} m³/h ÷ 3600) = {value:.2} W/(m³/s). Compare with the applicable project requirement.") ,&format!("{} W ÷ ({} m³/h ÷ 3600) = {} W/(m³/s). Mit der jeweils geltenden Projektanforderung vergleichen.", semio_s_plugin_norm_compliance::german_number(format_args!("{fan:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{flow:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}"))))),
        None=>check.status(CheckStatus::UnverifiedBasis).explanation(copy("Specific fan power needs finite nonnegative electrical power, a finite positive airflow and a representable result.","Für die spezifische Ventilatorleistung sind eine endliche nichtnegative elektrische Leistung, ein endlicher positiver Luftvolumenstrom und ein darstellbares Ergebnis erforderlich.")),
    };
    report.push(check.build());
}

/// 🗓️ Reports the source and applicability of the named fan schedule in each zone.
fn check_zone_fan_schedules(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    for zone in &doc.zones {
        if zone.fan_schedule.is_none() {
            continue;
        }
        let row = CheckResult::assess(
            format!("din18599.10.fan-schedule.{}", zone.id), "DIN V 18599-10",
            ClauseId::new("DIN V 18599-10:2018-09", "10", "Nutzungsrandbedingungen"),
            SubjectRef::new(&zone.id, format!("zones[id={}].fanSchedule", zone.id), copy(&zone.label_en, &zone.label_de)),
            copy("Zone ventilation operating schedule", "Lüftungsbetriebszeit der Zone"),
        ).annex(annex);
        let row = if let Some((hours, days)) = zone_fan_schedule(zone) {
            let annual = u32::from(hours) * u32::from(days);
            row.status(CheckStatus::Info).explanation(copy(
                &format!("The selected 2018 usage schedule gives {hours} h/day × {days} days/year = {annual} h/year for this zone in the indicative fan balance."),
                &format!("Das gewählte Nutzungsprofil von 2018 ergibt {hours} h/Tag × {days} Tage/Jahr = {annual} h/Jahr für diese Zone in der überschlägigen Ventilatorbilanz."),
            ))
        } else {
            row.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "The selected schedule does not match the zone usage. The indicative fan balance uses the generic zone estimate.",
                "Die gewählte Betriebszeit passt nicht zur Zonennutzung. Die überschlägige Ventilatorbilanz verwendet den allgemeinen Zonenansatz.",
            ))
        };
        report.push(row.build());
    }
}


/// ☀️ Reports the PV evidence that is missing, or the monthly production from the documented module-plane data.
fn check_photovoltaic_yield(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let assess = |id: String, title: LocalizedCopy| CheckResult::assess(
        id, "DIN V 18599-9", ClauseId::new("DIN V 18599", "9", "7.2.1, Eq. 64"),
        SubjectRef::new("", "renewables.pvMonthly", copy("Photovoltaic evidence", "Photovoltaiknachweis")), title,
    ).annex(annex);
    let Some(evidence) = &doc.renewables.pv_monthly else {
        let check = assess("din18599.9.photovoltaic-yield.evidence".into(), copy("PV production evidence", "Nachweis der PV-Stromerzeugung"));
        report.push(if !(doc.renewables.pv_area_m2 >= 0.0) {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "The PV area must not be negative. The balance credits no PV electricity until it is corrected.",
                "Die PV-Fläche darf nicht negativ sein. Bis zur Berichtigung rechnet die Bilanz keinen PV-Strom an.",
            ))
        } else if doc.renewables.pv_area_m2 > 0.0 {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "The PV area is recorded without monthly module-plane evidence. The indicative balance estimates production from horizontal irradiation.",
                "Die PV-Fläche ist ohne monatlichen Nachweis in Modulebene erfasst. Die überschlägige Bilanz schätzt den Ertrag aus der horizontalen Einstrahlung.",
            ))
        } else {
            check.not_applicable(copy("No PV system is recorded.", "Es ist keine PV-Anlage erfasst."))
        }.build());
        return;
    };
    for month in 0..12 {
        let check = assess(
            format!("din18599.9.photovoltaic-yield.{}", month + 1),
            copy(&format!("PV net production, month {}", month + 1), &format!("PV-Nettostromerzeugung, Monat {}", month + 1)),
        );
        report.push(match monthly_photovoltaic_yield_kwh(evidence.plane_irradiation_kwh_m2[month], evidence.mean_peak_power_kw, evidence.performance_factor) {
            Some(value) => check.informative(energy(value)).explanation(copy(
                &format!("Module-plane irradiation {:.2} kWh/m² × mean peak power {:.2} kW × performance factor {:.3} ÷ 1 kW/m² = {value:.2} kWh. Electricity allocation is assessed separately.", evidence.plane_irradiation_kwh_m2[month], evidence.mean_peak_power_kw, evidence.performance_factor),
                &format!("Bestrahlung in Modulebene {} kWh/m² × mittlere Peakleistung {} kW × Leistungsfaktor {} ÷ 1 kW/m² = {} kWh. Die Stromzuordnung wird gesondert bewertet.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", evidence.plane_irradiation_kwh_m2[month])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", evidence.mean_peak_power_kw)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", evidence.performance_factor)), semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}"))),
            )),
            None => check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "Enter finite nonnegative irradiation, mean peak power and performance factor with a representable result.",
                "Endliche nichtnegative Bestrahlung, mittlere Peakleistung und Leistungsfaktor mit darstellbarem Ergebnis eingeben.",
            )),
        }.build());
    }
}

/// ⚡️ Reports the annual export of a plant declared to feed its whole production into the grid.
fn check_full_pv_export(doc: &Din18599Snapshot, balance: &BalanceDerived, report: &mut CheckReport, annex: AnnexChoice) {
    use semio_s_artifact_norm_din18599_model::PvOperatingMode;
    if !doc.renewables.pv_monthly.as_ref().is_some_and(|evidence| evidence.operating_mode == PvOperatingMode::FullGridExport) {
        return;
    }
    let check = CheckResult::assess(
        "din18599.9.photovoltaic.full-grid-export", "DIN V 18599-9:2018-09",
        ClauseId::new("DIN V 18599-9:2018-09", "9", "7.5"),
        SubjectRef::new("", "renewables.pvMonthly", copy("Photovoltaic evidence", "Photovoltaiknachweis")),
        copy("Annual PV export to the grid", "Jährliche PV-Einspeisung in das Stromnetz"),
    ).annex(annex);
    let output = energy(balance.renewable_electricity_months.iter().map(|month| month.generation_kwh).sum::<f64>());
    let check = if balance.pv_generation_basis == PvGenerationBasis::ModulePlane && output.value.is_finite() {
        check.informative(output).explanation(copy(
            "The declared grid-only system exports all documented net monthly production. The building's statutory electricity assessment is separate.",
            "Die erfasste Anlage mit Volleinspeisung speist die gesamte monatliche Nettostromerzeugung ein. Die gesetzliche Stromanrechnung des Gebäudes wird separat bewertet.",
        ))
    } else {
        check.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Record valid module-plane production inputs for all twelve months before calculating annual export.",
            "Vor Berechnung der jährlichen Einspeisung gültige Erzeugungsdaten in Modulebene für alle zwölf Monate erfassen.",
        ))
    };
    report.push(check.build());
}

/// 🆔 Fail when zone or envelope element ids are not unique (CORRECTION 14:42).
fn push_duplicate_ids(report: &mut CheckReport, table: &str, ids: &[String], path_for: &dyn Fn(&str) -> String, annex: AnnexChoice) {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = SubjectRef::new(id.clone(), &path, copy(&format!("Duplicate {table} id"), &format!("Doppelte {table}-Id")));
        let options: Vec<String> = ids.iter().filter(|x| x.as_str() != id).cloned().collect();
        let free = if options.is_empty() { vec![format!("{id}-unique")] } else { options };
        let builder = CheckResult::assess(
            format!("din18599.integrity.duplicate.{table}.{id}"),
            "DIN V 18599 integrity",
            ClauseId::new("DIN V 18599", "1", "id"),
            subject.clone(),
            copy(&format!("Unique {table} id"), &format!("Eindeutige {table}-Id")),
        )
        .annex(annex)
        .explanation(copy(
            &format!("Duplicate {table} id '{id}' appears {count} times; each entity id must be unique."),
            &format!("Doppelte {table}-Id '{id}' kommt {count}-mal vor; jede Entitäts-Id muss eindeutig sein."),
        ))
        .status(CheckStatus::Fail)
        .remedy(Remedy::one_of(
            subject,
            free,
            copy(
                &format!("Rename the duplicated '{id}' entry to a free id."),
                &format!("Den doppelten '{id}'-Eintrag auf eine freie Id umbenennen."),
            ),
        ));
        report.push(builder.build());
    }
}

/// ⚖️ Evaluate DIN V 18599 / GEG compliance for the building subject.
pub fn evaluate_document(doc: &Din18599Snapshot) -> CheckReport {
    evaluate_scoped(doc, Scope::All)
}

/// ⚖️ The part of the evaluation `scope` selects, in the exact order of the full one: the integrity part, the volume, climate and area part, the element-zone rows, the envelope part, the occupancy rows, the lighting rows, the systems part, the cooling-setpoint rows, the cooling-demand part and the energy part. The balance is derived only when a selected part reads it.
pub fn evaluate_scoped(doc: &Din18599Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    let annex = AnnexChoice::De;
    let derived = std::cell::LazyCell::new(|| derive_balance(doc));
    if scope.part("integrity") {
        push_duplicate_ids(&mut report, "zones", &doc.zones.iter().map(|z| z.id.clone()).collect::<Vec<_>>(), &|id| format!("zones[id={id}].id"), annex);
        push_duplicate_ids(&mut report, "elements", &doc.elements.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), &|id| format!("elements[id={id}].id"), annex);
    }
    if scope.part("volume-climate-area") {
        check_input_bounds(doc, &mut report, annex);
        check_heated_volume(doc, &mut report, annex, &derived);
        check_climate_table(doc, &mut report, annex);
        check_net_floor_area(doc, &mut report, annex);
    }
    check_element_zone_linkage(doc, &mut report, annex, scope);
    if scope.part("envelope") {
        check_thermal_bridge_correction(doc, &mut report, annex);
        check_air_treatment_evidence(doc, &mut report, annex);
        check_transmission_loss(doc, &mut report, annex);
        check_transparent_area_basis(doc, &mut report, annex);
        check_balance_input_basis(doc, &mut report, annex);
        check_stated_zeros(doc, &mut report, annex);
        check_zero_entries(doc, &mut report, annex);
        check_residential_internal_gains(doc, &mut report, annex);
        check_monthly_heating_demand(doc, &mut report, annex, &derived);
        check_ventilation_heat_recovery(doc, &mut report, annex, &derived);
        check_specific_fan_power(doc, &mut report, annex);
        check_zone_fan_schedules(doc, &mut report, annex);
    }
    check_zone_occupancy_profiles(doc, &mut report, annex, scope);
    check_lighting(doc, &mut report, annex, scope);
    if scope.part("systems") {
        check_heating_system_efficiency(doc, &mut report, annex, &derived);
        check_hot_water(doc, &mut report, annex, &derived);
    }
    if scope.globals() || matches!(scope, Scope::Row("cooling-need", _)) {
        check_cooling_temperature(doc, &mut report, annex, &derived, scope);
    }
    if scope.part("cooling") {
        check_cooling_demand(doc, &mut report, annex, &derived);
    }
    if scope.part("energy") {
        check_photovoltaic_yield(doc, &mut report, annex);
        check_full_pv_export(doc, &derived, &mut report, annex);
        check_wind_production(doc, &mut report, annex);
        check_cogeneration(doc, &mut report, annex);
        check_automation(doc, &mut report, annex);
        check_primary_energy(doc, &mut report, annex, &derived);
        check_tabular_method(doc, &mut report, annex);
    }
    report
}
//#endregion 🔖️Checks
