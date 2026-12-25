//! 🩺️ DIN V 18599 document evaluation: duplicate ids and the clause-by-clause evaluation of a snapshot.

use super::*;

#[path = "💨️wind-check/🦀️.rs"]
mod wind_check;
use wind_check::check_wind_production;

#[path = "📏️geometry-and-climate-checks/🦀️.rs"]
mod geometry_and_climate_checks;
use geometry_and_climate_checks::{check_heated_volume, check_climate_table, check_net_floor_area, check_element_zone_linkage};

#[path = "🏠️envelope-and-heating-checks/🦀️.rs"]
mod envelope_and_heating_checks;
use envelope_and_heating_checks::{check_transmission_loss, check_monthly_heating_demand, check_residential_internal_gains, check_ventilation_heat_recovery};

#[path = "💡️lighting-water-cooling-checks/🦀️.rs"]
mod lighting_hot_water_and_cooling_checks;
use lighting_hot_water_and_cooling_checks::{check_lighting, check_heating_system_efficiency, check_hot_water, check_cooling_temperature, check_cooling_demand};

#[path = "🤖️automation-and-energy-checks/🦀️.rs"]
mod automation_and_energy_checks;
use automation_and_energy_checks::{check_automation, check_primary_energy, check_tabular_method};

//#region 🔖️Checks

fn missing_transparent_area_basis(doc: &Din18599Snapshot) -> bool {
    doc.elements.iter().any(|e| e.kind.transmits_solar_radiation() && e.area_m2 > 0.0 && e.verified_transparent_area_ratio().is_none())
}

/// ⚡️ Reports documented annual cogeneration without adding it to the building balance.
fn check_cogeneration(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let Some(e) = &doc.renewables.heat_led_cogeneration else { return };
    let check = CheckResult::assess("din18599.9.cogeneration.annual", "DIN V 18599-9:2018-09", ClauseId::new("DIN V 18599-9:2018-09", "9", "annual plant balance"), SubjectRef::new("", "renewables.heatLedCogeneration", copy("Cogeneration evidence", "KWK-Nachweis")), copy("Annual cogeneration", "Jährliche Kraft-Wärme-Kopplung")).annex(annex);
    let check = match documented_annual_cogeneration(e) {
        Some(v) => check.status(CheckStatus::Info).explanation(copy(
            &format!("Cogeneration heat {:.2} kWh; peak heat {:.2} kWh; electricity {:.2} kWh; cogeneration fuel {:.2} kWh; peak fuel {:.2} kWh. Source: {}. These results are not added to building totals.", v.cogeneration_heat_kwh, v.peak_heat_kwh, v.net_electricity_kwh, v.cogeneration_fuel_kwh, v.peak_fuel_kwh, e.reference),
            &format!("KWK-Wärme {:.2} kWh; Spitzenlastwärme {:.2} kWh; Strom {:.2} kWh; KWK-Brennstoff {:.2} kWh; Spitzenlastbrennstoff {:.2} kWh. Quelle: {}. Diese Ergebnisse werden nicht zur Gebäudebilanz addiert.", v.cogeneration_heat_kwh, v.peak_heat_kwh, v.net_electricity_kwh, v.cogeneration_fuel_kwh, v.peak_fuel_kwh, e.reference),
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
        Some(value) => check.informative(heat_transfer(value)).explanation(copy(
            &format!("Category {:?} with {} documented bridge corrections gives ΔU = {value:.6} W/(m²K), used in the actual-building balance. Equivalence and source applicability remain the assessor's responsibility.", evidence.category, evidence.bridges.len()),
            &format!("Kategorie {:?} mit {} dokumentierten Wärmebrückenkorrekturen ergibt ΔU = {value:.6} W/(m²K) für die Bilanz des tatsächlichen Gebäudes. Die Gleichwertigkeit und die Anwendbarkeit der Quellen bleiben Aufgabe der nachweisführenden Person.", evidence.category, evidence.bridges.len()),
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
    let energy = doc.air_treatment_evidence.as_ref().and_then(|e| (doc.building_category == BuildingCategory::NonResidential && e.scope == "nonResidentialMechanicalOutsideAir").then(|| documented_air_treatment_kwh(&e.period, &e.process, e.indicator_kwh_per_m3_h, e.airflow_m3_h, &e.indicator_reference, &e.airflow_reference)).flatten().map(|value| (e, value)));
    let check = match energy {
        Some((e, value)) => {
            let period_de = if e.period == "annual" { "jährlich" } else { &e.period };
            let process_de = match e.process.as_str() { "heating" => "Heizen", "cooling" => "Kühlen", "humidification" => "Befeuchten", "dehumidification" => "Entfeuchten", _ => unreachable!() };
            check.status(CheckStatus::Info).explanation(copy(&format!("{} / {}: {:.3} kWh/(m³/h) × {:.2} m³/h = {value:.2} kWh. Indicator source: {}; airflow source: {}. Upstream selection and corrections are not verified; this result is not added to building totals.", e.period, e.process, e.indicator_kwh_per_m3_h, e.airflow_m3_h, e.indicator_reference, e.airflow_reference), &format!("{period_de} / {process_de}: {:.3} kWh/(m³/h) × {:.2} m³/h = {value:.2} kWh. Kennwertquelle: {}; Volumenstromquelle: {}. Vorausgehende Auswahl und Korrekturen sind nicht geprüft; das Ergebnis wird nicht zur Gebäudebilanz addiert.", e.indicator_kwh_per_m3_h, e.airflow_m3_h, e.indicator_reference, e.airflow_reference)))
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
        Some(value)=>check.informative(Quantity::new(QuantityKind::Pressure,value)).explanation(copy(&format!("{fan:.2} W ÷ ({flow:.2} m³/h ÷ 3600) = {value:.2} W/(m³/s). Compare with the applicable project requirement.") ,&format!("{fan:.2} W ÷ ({flow:.2} m³/h ÷ 3600) = {value:.2} W/(m³/s). Mit der jeweils geltenden Projektanforderung vergleichen."))),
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


/// ☀️ Reports monthly PV production from explicitly supplied plane irradiation and system data.
fn check_photovoltaic_yield(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    for month in 0..12 {
        let check = CheckResult::assess(
            format!("din18599.9.photovoltaic-yield.{}", month + 1), "DIN V 18599-9",
            ClauseId::new("DIN V 18599", "9", "7.2.1, Eq. 64"),
            SubjectRef::new("", "renewables.pvMonthly", copy("Photovoltaic evidence", "Photovoltaiknachweis")),
            copy(&format!("PV net production, month {}", month + 1), &format!("PV-Nettostromerzeugung, Monat {}", month + 1)),
        ).annex(annex);
        let check = match &doc.renewables.pv_monthly {
            None => check.not_applicable(copy("No monthly PV evidence was supplied.", "Es wurde kein monatlicher PV-Nachweis angegeben.")),
            Some(evidence) => match monthly_photovoltaic_yield_kwh(evidence.plane_irradiation_kwh_m2[month], evidence.mean_peak_power_kw, evidence.performance_factor) {
                Some(value) => check.informative(energy(value)).explanation(copy(
                    &format!("Module-plane irradiation {:.2} kWh/m² × mean peak power {:.2} kW × performance factor {:.3} ÷ 1 kW/m² = {value:.2} kWh. Electricity allocation is assessed separately.", evidence.plane_irradiation_kwh_m2[month], evidence.mean_peak_power_kw, evidence.performance_factor),
                    &format!("Bestrahlung in Modulebene {:.2} kWh/m² × mittlere Peakleistung {:.2} kW × Leistungsfaktor {:.3} ÷ 1 kW/m² = {value:.2} kWh. Die Stromzuordnung wird gesondert bewertet.", evidence.plane_irradiation_kwh_m2[month], evidence.mean_peak_power_kw, evidence.performance_factor),
                )),
                None => check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Enter finite nonnegative irradiation, mean peak power and performance factor with a representable result.",
                    "Endliche nichtnegative Bestrahlung, mittlere Peakleistung und Leistungsfaktor mit darstellbarem Ergebnis eingeben.",
                )),
            },
        };
        report.push(check.build());
    }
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

/// 🔌 Reports the physical annual export of a PV system whose net production all enters the grid.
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
    let output = Quantity::energy_kwh(balance.renewable_electricity_months.iter().map(|month| month.generation_kwh).sum::<f64>());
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

/// ⚖️ The part of the evaluation `scope` selects, in the exact order of the full one: the integrity part, the volume, climate and area part, the element-zone rows, the envelope part, the lighting rows, the systems part, the cooling-setpoint rows, the cooling-demand part and the energy part. The balance is derived only when a selected part reads it.
pub fn evaluate_scoped(doc: &Din18599Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    let annex = AnnexChoice::De;
    let derived = std::cell::LazyCell::new(|| derive_balance(doc));
    if scope.part("integrity") {
        push_duplicate_ids(&mut report, "zones", &doc.zones.iter().map(|z| z.id.clone()).collect::<Vec<_>>(), &|id| format!("zones[id={id}].id"), annex);
        push_duplicate_ids(&mut report, "elements", &doc.elements.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), &|id| format!("elements[id={id}].id"), annex);
    }
    if scope.part("volume-climate-area") {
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
        check_residential_internal_gains(doc, &mut report, annex);
        check_monthly_heating_demand(doc, &mut report, annex, &derived);
        check_ventilation_heat_recovery(doc, &mut report, annex, &derived);
        check_specific_fan_power(doc, &mut report, annex);
        check_zone_fan_schedules(doc, &mut report, annex);
    }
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
