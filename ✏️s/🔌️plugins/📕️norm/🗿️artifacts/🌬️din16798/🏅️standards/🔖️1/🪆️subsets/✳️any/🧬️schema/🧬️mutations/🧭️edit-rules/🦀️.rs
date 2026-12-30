//! 🧭️ The `setField` / `insertItem` / `removeItem` / `applyRemedy` vocabulary of the DIN EN 16798 editor: which value-tree path raises which concrete kind.

use semio_s_plugin_norm_app_surface_live_core::{InsertItemRule, NormEdit, NormEditRules, SelectorKey, SetFieldRule};
use semio_s_artifact_norm_din16798_mut_ventilation::remove_vent_system::RemoveVentSystem;
use semio_s_artifact_norm_din16798_mut_zones::remove_zone::RemoveZone;
use crate::Din16798Mutation;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

/// 📚 Every path an DIN EN 16798 editor edit resolves, one rule per kind that sets, inserts or removes through it.
pub const EDIT_RULES: NormEditRules = NormEditRules {
    set_field_arguments: &[],
    move_item: &[],
    set_field: &[
        SetFieldRule { path: "envelopePressureTest", kind: "change-envelope-pressure-test", selectors: &[], value: "value" },
        SetFieldRule { path: "siteWind", kind: "change-site-wind", selectors: &[], value: "value" },
        SetFieldRule { path: "steadyPressure", kind: "change-steady-pressure", selectors: &[], value: "value" },
        SetFieldRule { path: "zones[].tOpSummerC", kind: "change-zone-t-op-summer", selectors: &[SelectorKey::Id("zoneId")], value: "newTOpSummerC" },
        SetFieldRule { path: "ventSystems[].heatRecoveryEta", kind: "change-vent-heat-recovery", selectors: &[SelectorKey::Id("ventId")], value: "newHeatRecoveryEta" },
        SetFieldRule { path: "ventSystems[].systemType", kind: "change-vent-system-type", selectors: &[SelectorKey::Id("ventId")], value: "newSystemType" },
        SetFieldRule { path: "zones[].tOpWinterC", kind: "change-zone-t-op-winter", selectors: &[SelectorKey::Id("zoneId")], value: "newTOpWinterC" },
        SetFieldRule { path: "cellarVentilationM3H", kind: "change-cellar-ventilation", selectors: &[], value: "newCellarVentilationM3H" },
        SetFieldRule { path: "ventSystems[].sfpWM3S", kind: "change-vent-sfp", selectors: &[SelectorKey::Id("ventId")], value: "newSfpWM3S" },
        SetFieldRule { path: "annex", kind: "change-annex", selectors: &[], value: "newAnnex" },
        SetFieldRule { path: "nightSetbackK", kind: "change-night-setback", selectors: &[], value: "newNightSetbackK" },
        SetFieldRule { path: "outdoorCo2Ppm", kind: "change-outdoor-co2", selectors: &[], value: "newOutdoorCo2Ppm" },
        SetFieldRule { path: "ventSystems[].designAirflowM3H", kind: "change-vent-design-airflow", selectors: &[SelectorKey::Id("ventId")], value: "newDesignAirflowM3H" },
        SetFieldRule { path: "ventSystems[].sfpRequiredClass", kind: "change-vent-sfp-class", selectors: &[SelectorKey::Id("ventId")], value: "newSfpRequiredClass" },
        SetFieldRule { path: "zones[].metabolicRateMet", kind: "change-zone-metabolic-rate", selectors: &[SelectorKey::Id("zoneId")], value: "newMetabolicRateMet" },
        SetFieldRule { path: "cellarAreaM2", kind: "change-cellar-area", selectors: &[], value: "newCellarAreaM2" },
        SetFieldRule { path: "ventSystems[].odaClass", kind: "change-vent-oda-class", selectors: &[SelectorKey::Id("ventId")], value: "newOdaClass" },
        SetFieldRule { path: "envelopeN50HInv", kind: "change-envelope-n50", selectors: &[], value: "newEnvelopeN50HInv" },
        SetFieldRule { path: "zones[].usageType", kind: "change-zone-usage-type", selectors: &[SelectorKey::Id("zoneId")], value: "newUsageType" },
        SetFieldRule { path: "zones[].pollutionClass", kind: "change-zone-pollution-class", selectors: &[SelectorKey::Id("zoneId")], value: "newPollutionClass" },
        SetFieldRule { path: "zones[].clothingClo", kind: "change-zone-clothing", selectors: &[SelectorKey::Id("zoneId")], value: "newClothingClo" },
        SetFieldRule { path: "zones[].occupants", kind: "change-zone-occupants", selectors: &[SelectorKey::Id("zoneId")], value: "newOccupants" },
        SetFieldRule { path: "zones[].illuminanceLx", kind: "change-zone-illuminance", selectors: &[SelectorKey::Id("zoneId")], value: "newIlluminanceLx" },
        SetFieldRule { path: "zones[].rhPercent", kind: "change-zone-rh", selectors: &[SelectorKey::Id("zoneId")], value: "newRhPercent" },
        SetFieldRule { path: "zones[].airSpeedMS", kind: "change-zone-air-speed", selectors: &[SelectorKey::Id("zoneId")], value: "newAirSpeedMS" },
        SetFieldRule { path: "zones[].turbulenceIntensityPercent", kind: "change-zone-turbulence", selectors: &[SelectorKey::Id("zoneId")], value: "newTurbulenceIntensityPercent" },
        SetFieldRule { path: "zones[].outdoorAirSuppliedM3H", kind: "change-zone-outdoor-air", selectors: &[SelectorKey::Id("zoneId")], value: "newOutdoorAirSuppliedM3H" },
        SetFieldRule { path: "ventSystems[].yearsSinceInspection", kind: "change-vent-inspection", selectors: &[SelectorKey::Id("ventId")], value: "newYearsSinceInspection" },
        SetFieldRule { path: "zones[].floorAreaM2", kind: "change-zone-floor-area", selectors: &[SelectorKey::Id("zoneId")], value: "newFloorAreaM2" },
        SetFieldRule { path: "zones[].ventMethod", kind: "change-zone-vent-method", selectors: &[SelectorKey::Id("zoneId")], value: "newVentMethod" },
        SetFieldRule { path: "envelopeVolumeM3", kind: "change-envelope-volume", selectors: &[], value: "newEnvelopeVolumeM3" },
        SetFieldRule { path: "thetaRmC", kind: "change-theta-rm", selectors: &[], value: "newThetaRmC" },
        SetFieldRule { path: "zones[].noiseDb", kind: "change-zone-noise", selectors: &[SelectorKey::Id("zoneId")], value: "newNoiseDb" },
        SetFieldRule { path: "zones[].ventSystemId", kind: "change-zone-vent-system-id", selectors: &[SelectorKey::Id("zoneId")], value: "newVentSystemId" },
        SetFieldRule { path: "ventSystems[].ductLeakageM3SM2", kind: "change-vent-duct-leakage", selectors: &[SelectorKey::Id("ventId")], value: "newDuctLeakageM3SM2" },
        SetFieldRule { path: "zones[].comfortCategory", kind: "change-zone-comfort-category", selectors: &[SelectorKey::Id("zoneId")], value: "newComfortCategory" },
        SetFieldRule { path: "zones[].comfortModel", kind: "change-zone-comfort-model", selectors: &[SelectorKey::Id("zoneId")], value: "newComfortModel" },
        SetFieldRule { path: "zones[].mechanicalCooling", kind: "change-zone-mechanical-cooling", selectors: &[SelectorKey::Id("zoneId")], value: "newMechanicalCooling" },
        SetFieldRule { path: "ventSystems[].ductClass", kind: "change-vent-duct-class", selectors: &[SelectorKey::Id("ventId")], value: "newDuctClass" },
        SetFieldRule { path: "ventSystems[].filterSupClass", kind: "change-vent-filter-sup", selectors: &[SelectorKey::Id("ventId")], value: "newFilterSupClass" },
        SetFieldRule { path: "zones[].co2Ppm", kind: "change-zone-co2", selectors: &[SelectorKey::Id("zoneId")], value: "newCo2Ppm" },
        SetFieldRule { path: "zones[].name", kind: "change-zone-name", selectors: &[SelectorKey::Id("zoneId")], value: "newName" },
        SetFieldRule { path: "zones[].id", kind: "change-zone-id", selectors: &[SelectorKey::Id("zoneId")], value: "newId" },
        SetFieldRule { path: "ventSystems[].name", kind: "change-vent-name", selectors: &[SelectorKey::Id("ventId")], value: "newName" },
        SetFieldRule { path: "ventSystems[].id", kind: "change-vent-id", selectors: &[SelectorKey::Id("ventId")], value: "newId" },
        SetFieldRule { path: "ventSystems[].fanQVM3S", kind: "change-vent-fan-flow", selectors: &[SelectorKey::Id("ventId")], value: "newFanQVM3S" },
        SetFieldRule { path: "ventSystems[].fanTRunH", kind: "change-vent-fan-run-hours", selectors: &[SelectorKey::Id("ventId")], value: "newFanTRunH" },
        SetFieldRule { path: "ventSystems[].ductTestPressurePa", kind: "change-vent-duct-test-pressure", selectors: &[SelectorKey::Id("ventId")], value: "newDuctTestPressurePa" },
        SetFieldRule { path: "ventSystems[].humidificationRequiredKgH", kind: "change-vent-humidification-required", selectors: &[SelectorKey::Id("ventId")], value: "newHumidificationRequiredKgH" },
        SetFieldRule { path: "ventSystems[].humidificationProvidedKgH", kind: "change-vent-humidification-provided", selectors: &[SelectorKey::Id("ventId")], value: "newHumidificationProvidedKgH" },
        SetFieldRule { path: "ventSystems[].monthlyFanEvidence", kind: "change-vent-monthly-fan-evidence", selectors: &[SelectorKey::Id("ventId")], value: "newMonthlyFanEvidence" },
        SetFieldRule { path: "ventSystems[].monthlyFanEvidence", kind: "clear-vent-monthly-fan-evidence", selectors: &[SelectorKey::Id("ventId")], value: "" },
        SetFieldRule { path: "ventSystems[].inspectionEvidence", kind: "change-vent-inspection-evidence", selectors: &[SelectorKey::Id("ventId")], value: "newInspectionEvidence" },
        SetFieldRule { path: "ventSystems[].inspectionEvidence", kind: "clear-vent-inspection-evidence", selectors: &[SelectorKey::Id("ventId")], value: "" },
        SetFieldRule { path: "zones[].localThermalComfort", kind: "change-zone-local-thermal-comfort", selectors: &[SelectorKey::Id("zoneId")], value: "newLocalThermalComfort" },
        SetFieldRule { path: "zones[].localThermalComfort", kind: "clear-zone-local-thermal-comfort", selectors: &[SelectorKey::Id("zoneId")], value: "" },
        SetFieldRule { path: "zones[].hourlyComfort", kind: "change-zone-hourly-comfort", selectors: &[SelectorKey::Id("zoneId")], value: "newHourlyComfort" },
        SetFieldRule { path: "zones[].hourlyComfort", kind: "clear-zone-hourly-comfort", selectors: &[SelectorKey::Id("zoneId")], value: "" },
        SetFieldRule { path: "zones[].unoccupiedVentilation", kind: "change-zone-unoccupied-ventilation", selectors: &[SelectorKey::Id("zoneId")], value: "newUnoccupiedVentilation" },
        SetFieldRule { path: "zones[].unoccupiedVentilation", kind: "clear-zone-unoccupied-ventilation", selectors: &[SelectorKey::Id("zoneId")], value: "" },
        SetFieldRule { path: "zones[].ventilationEffectiveness", kind: "change-zone-ventilation-effectiveness", selectors: &[SelectorKey::Id("zoneId")], value: "newVentilationEffectiveness" },
        SetFieldRule { path: "zones[].ventilationEffectiveness", kind: "clear-zone-ventilation-effectiveness", selectors: &[SelectorKey::Id("zoneId")], value: "" },
        SetFieldRule { path: "zones[].ventilationEffectivenessReference", kind: "change-zone-ventilation-effectiveness-reference", selectors: &[SelectorKey::Id("zoneId")], value: "newVentilationEffectivenessReference" },
        SetFieldRule { path: "zones[].ventilationEffectivenessReference", kind: "clear-zone-ventilation-effectiveness-reference", selectors: &[SelectorKey::Id("zoneId")], value: "" },
        SetFieldRule { path: "zones[].localAirTemperatureC", kind: "change-zone-local-air-temperature-c", selectors: &[SelectorKey::Id("zoneId")], value: "newLocalAirTemperatureC" },
        SetFieldRule { path: "zones[].localAirTemperatureC", kind: "clear-zone-local-air-temperature-c", selectors: &[SelectorKey::Id("zoneId")], value: "" },
    ],
    insert_item: &[
        InsertItemRule { path: "zones", kind: "insert-zone", selectors: &[], index: "index", item: "zone" },
        InsertItemRule { path: "ventSystems", kind: "insert-vent-system", selectors: &[], index: "index", item: "vent" },
    ],
    remove_item: &[

    ],
};

fn row_position(path: &str, collection: &str, index: usize, ids: &[&str]) -> Result<Option<String>, String> {
    let Some(selector) = path.strip_prefix(collection) else { return Ok(None) };
    let position = match selector.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
        None if selector.is_empty() => index,
        Some(inner) => match inner.strip_prefix("id=") {
            Some(id) => ids.iter().position(|existing| *existing == id).ok_or_else(|| format!("no row with id '{id}' in {collection}"))?,
            None => inner.parse().map_err(|_| format!("'{inner}' is not a row position in {path}"))?,
        },
        None => return Ok(None),
    };
    ids.get(position).map(|id| Some((*id).to_string())).ok_or_else(|| format!("{collection} has no row at {position}"))
}

/// 🧽 The picker entry that takes an optional inspection choice back to "not given".
const NOT_GIVEN: &str = "none";

/// 🔽️ Reads one optional inspection choice: [`NOT_GIVEN`] and `null` clear it, a wire spelling sets it, anything else is refused.
fn optional_choice<T>(value: &semio_framework_value::DslValue, parse: fn(&str) -> Option<T>, refusal: &str) -> Result<Option<T>, String> {
    match value {
        semio_framework_value::DslValue::Null => Ok(None),
        semio_framework_value::DslValue::String(text) if text == NOT_GIVEN => Ok(None),
        semio_framework_value::DslValue::String(text) => parse(text).map(Some).ok_or_else(|| refusal.to_string()),
        _ => Err("inspection evidence field requires text or null".to_string()),
    }
}

/// 🧭️ Resolves one value-tree edit into concrete kinds: the vocabulary of [`EDIT_RULES`], plus removal of a zone or vent system, which addresses its row by id — a spelling a rule's index selector cannot express.
pub fn resolve_edit(document: &Din16798Snapshot, edit: &NormEdit) -> Result<Vec<Din16798Mutation>, String> {
    if let NormEdit::SetField { path, value } = edit {
        if let Some((row_path, field)) = path.split_once(".monthlyFanEvidence.") {
            let vents: Vec<&str> = document.vent_systems.iter().map(|vent| vent.id.as_str()).collect();
            if let Some(vent_id) = row_position(row_path, "ventSystems", 0, &vents)? {
                let mut evidence = document.vent_systems.iter().find(|vent| vent.id == vent_id).and_then(|vent| vent.monthly_fan_evidence.clone()).ok_or("monthly fan evidence has not been added")?;
                let text = || match value { semio_framework_value::DslValue::String(text) => Ok(text.clone()), _ => Err("monthly fan evidence field requires text".to_string()) };
                let number = || match value { semio_framework_value::DslValue::Null => Ok(None), semio_framework_value::DslValue::Number(n) if n.as_f64().is_finite() => Ok(Some(n.as_f64())), _ => Err("monthly fan evidence field requires a finite number or null".to_string()) };
                match field {
                    "scope" => evidence.scope = text()?,
                    "reference" => evidence.reference = text()?,
                    "year" => { let n = number()?.ok_or("year is required")?; if n.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&n) { return Err("year must be an unsigned 32-bit integer".into()); } evidence.year = n as u32; },
                    "m01Hours" => evidence.m01_hours = number()?,
                    "m02Hours" => evidence.m02_hours = number()?,
                    "m03Hours" => evidence.m03_hours = number()?,
                    "m04Hours" => evidence.m04_hours = number()?,
                    "m05Hours" => evidence.m05_hours = number()?,
                    "m06Hours" => evidence.m06_hours = number()?,
                    "m07Hours" => evidence.m07_hours = number()?,
                    "m08Hours" => evidence.m08_hours = number()?,
                    "m09Hours" => evidence.m09_hours = number()?,
                    "m10Hours" => evidence.m10_hours = number()?,
                    "m11Hours" => evidence.m11_hours = number()?,
                    "m12Hours" => evidence.m12_hours = number()?,
                    "supplyPowerKw" => evidence.supply_power_kw = number()?,
                    "extractPowerKw" => evidence.extract_power_kw = number()?,
                    "controlFactor" => evidence.control_factor = number()?,
                    _ => return Err(format!("unknown monthly fan evidence field: {field}")),
                }
                return Ok(vec![Din16798Mutation::ChangeVentMonthlyFanEvidence(crate::change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence { vent_id, new_monthly_fan_evidence: evidence })]);
            }
        }
        if let Some((row_path, field)) = path.split_once(".inspectionEvidence.") {
            let vents: Vec<&str> = document.vent_systems.iter().map(|vent| vent.id.as_str()).collect();
            if let Some(vent_id) = row_position(row_path, "ventSystems", 0, &vents)? {
                let mut evidence = document.vent_systems.iter().find(|vent| vent.id == vent_id).and_then(|vent| vent.inspection_evidence.clone()).ok_or("inspection evidence has not been added")?;
                let text = || match value { semio_framework_value::DslValue::String(text) => Ok(text.clone()), _ => Err("inspection evidence field requires text".to_string()) };
                let optional_text = || match value { semio_framework_value::DslValue::Null => Ok(None), semio_framework_value::DslValue::String(text) => Ok(Some(text.clone())), _ => Err("inspection evidence field requires text or null".to_string()) };
                let number = || match value { semio_framework_value::DslValue::Null => Ok(None), semio_framework_value::DslValue::Number(n) if n.as_f64().is_finite() => Ok(Some(n.as_f64())), _ => Err("inspection evidence field requires a finite number or null".to_string()) };
                match field {
                    "originalDocuments" => evidence.original_documents = semio_s_artifact_norm_din16798_model::OriginalDocumentsState::parse(&text()?).ok_or("unknown original documents state")?,
                    "subsequentAlterations" => evidence.subsequent_alterations = semio_s_artifact_norm_din16798_model::SubsequentAlterationsState::parse(&text()?).ok_or("unknown subsequent alterations state")?,
                    "originalDocumentsBasis" => evidence.original_documents_basis = text()?,
                    "subsequentAlterationsBasis" => evidence.subsequent_alterations_basis = text()?,
                    "designDocumentation" => evidence.design_documentation = text()?,
                    "systemCharacteristics" => evidence.system_characteristics = text()?,
                    "operationsAndMaintenance" => evidence.operations_and_maintenance = text()?,
                    "visualSurvey" => evidence.visual_survey = text()?,
                    "inspectionReport" => evidence.inspection_report = text()?,
                    "recommendations" => evidence.recommendations = text()?,
                    "supplyAirflowReference" => evidence.supply_airflow_reference = text()?,
                    "extractAirflowReference" => evidence.extract_airflow_reference = text()?,
                    "buildingUsePeriods" => evidence.building_use_periods = text()?,
                    "controlOperatingPeriods" => evidence.control_operating_periods = text()?,
                    "operatingPeriodComparison" => evidence.operating_period_comparison = text()?,
                    "fanPowerReference" => evidence.fan_power_reference = optional_text()?,
                    "filterFindings" => evidence.filter_findings = optional_text()?,
                    "fanPerformanceTestReference" => evidence.fan_performance_test_reference = optional_text()?,
                    "onSiteInspectedScope" => evidence.on_site_inspected_scope = optional_text()?,
                    "onSiteMeasurementCount" => { evidence.on_site_measurement_count = match number()? {None=>None,Some(n) if n.fract()==0.0 && (0.0..=f64::from(u32::MAX)).contains(&n)=>Some(n as u32),_=>return Err("measurement count must be an unsigned 32-bit integer or null".into())}; },
                    "onSiteSamplingReference" => evidence.on_site_sampling_reference = optional_text()?,
                    "ahuPressureBeforePa" => evidence.ahu_pressure_before_pa = number()?,
                    "ahuPressureAfterPa" => evidence.ahu_pressure_after_pa = number()?,
                    "filterPressureBeforePa" => evidence.filter_pressure_before_pa = number()?,
                    "filterPressureAfterPa" => evidence.filter_pressure_after_pa = number()?,
                    "method1PressureTestReference" => evidence.method1_pressure_test_reference = optional_text()?,
                    "heatExchangerState" => evidence.heat_exchanger_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid heat exchanger state")?,
                    "heatExchangerScope" => evidence.heat_exchanger_scope = optional_text()?,
                    "heatExchangerCondition" => evidence.heat_exchanger_condition = optional_text()?,
                    "heatExchangerCleanliness" => evidence.heat_exchanger_cleanliness = optional_text()?,
                    "heatExchangerReference" => evidence.heat_exchanger_reference = optional_text()?,
                    "filterServiceFrequency" => evidence.filter_service_frequency = optional_text()?,
                    "filterTimeSinceService" => evidence.filter_time_since_service = optional_text()?,
                    "filterRecordComparison" => evidence.filter_record_comparison = optional_text()?,
                    "filterServiceReference" => evidence.filter_service_reference = optional_text()?,
                    "airTerminalScope" => evidence.air_terminal_scope = optional_text()?,
                    "airTerminalCleanliness" => evidence.air_terminal_cleanliness = optional_text()?,
                    "airTerminalFunction" => evidence.air_terminal_function = optional_text()?,
                    "airTerminalAdequacy" => evidence.air_terminal_adequacy = optional_text()?,
                    "airDeliveryOccupantConcerns" => evidence.air_delivery_occupant_concerns = optional_text()?,
                    "airTerminalReference" => evidence.air_terminal_reference = optional_text()?,
                    "inspectionMethod" => evidence.inspection_method = optional_choice(value, semio_s_artifact_norm_din16798_model::InspectionMethod::parse, "invalid inspection method")?,
                    "filterGaugeStatus" => evidence.filter_gauge_status = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid filter monitoring status")?,
                    "filterGaugeFindings" => evidence.filter_gauge_findings = optional_text()?,
                    "filterWarningStatus" => evidence.filter_warning_status = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid filter monitoring status")?,
                    "filterWarningFindings" => evidence.filter_warning_findings = optional_text()?,
                    "filterMonitoringReference" => evidence.filter_monitoring_reference = optional_text()?,
                    "gasMitigationState" => evidence.gas_mitigation_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid gas mitigation choice")?,
                    "gasMitigationOperation" => evidence.gas_mitigation_operation = optional_choice(value, semio_s_artifact_norm_din16798_model::GasMitigationOperation::parse, "invalid gas mitigation choice")?,
                    "gasMitigationScope" => evidence.gas_mitigation_scope = optional_text()?,
                    "gasMitigationReference" => evidence.gas_mitigation_reference = optional_text()?,
                    "documentationDeficiencies" => evidence.documentation_deficiencies = optional_text()?,
                    "documentationSitePriorities" => evidence.documentation_site_priorities = optional_text()?,
                    "documentationAsBuiltComparison" => evidence.documentation_as_built_comparison = optional_text()?,
                    "documentationReviewReference" => evidence.documentation_review_reference = optional_text()?,
                    "ductworkState" => evidence.ductwork_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid ductwork state")?,
                    "ductworkScope" => evidence.ductwork_scope = optional_text()?,
                    "ductworkCondition" => evidence.ductwork_condition = optional_text()?,
                    "ductworkIntegrity" => evidence.ductwork_integrity = optional_text()?,
                    "ductworkCleanliness" => evidence.ductwork_cleanliness = optional_text()?,
                    "ductworkReference" => evidence.ductwork_reference = optional_text()?,
                    "noiseObservationState" => evidence.noise_observation_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid noise observation state")?,
                    "noiseObservationScope" => evidence.noise_observation_scope = optional_text()?,
                    "noiseProbableCause" => evidence.noise_probable_cause = optional_text()?,
                    "noiseObservationReference" => evidence.noise_observation_reference = optional_text()?,
                    "accessLimitationsState" => evidence.access_limitations_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid access limitations state")?,
                    "accessLimitationsScope" => evidence.access_limitations_scope = optional_text()?,
                    "accessLimitationsReason" => evidence.access_limitations_reason = optional_text()?,
                    "accessLimitationsReference" => evidence.access_limitations_reference = optional_text()?,
                    "maintenanceScopeState" => evidence.maintenance_scope_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid maintenance scope state")?,
                    "maintenanceScopeAspects" => evidence.maintenance_scope_aspects = optional_text()?,
                    "maintenanceScopeEvidence" => evidence.maintenance_scope_evidence = optional_text()?,
                    "maintenanceScopeReference" => evidence.maintenance_scope_reference = optional_text()?,
                    "terminalMeasurementState" => evidence.terminal_measurement_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid terminal measurement state")?,
                    "terminalMeasurementScope" => evidence.terminal_measurement_scope = optional_text()?,
                    "terminalSelectionGuidance" => evidence.terminal_selection_guidance = optional_text()?,
                    "terminalSelectionReference" => evidence.terminal_selection_reference = optional_text()?,
                    "method2Level1Agreement" => evidence.method2_level1_agreement = optional_choice(value, semio_s_artifact_norm_din16798_model::Level1Agreement::parse, "invalid level 1 agreement")?,
                    "method2OnSiteVisit" => evidence.method2_on_site_visit = optional_choice(value, semio_s_artifact_norm_din16798_model::OnSiteVisitState::parse, "invalid level 1 visit")?,
                    "method2SystemParameters" => evidence.method2_system_parameters = optional_text()?,
                    "method2EfficiencyValues" => evidence.method2_efficiency_values = optional_text()?,
                    "method2Level1Reference" => evidence.method2_level1_reference = optional_text()?,
                    "ahuObservationState" => evidence.ahu_observation_state = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid AHU observation state")?,
                    "ahuObservationScope" => evidence.ahu_observation_scope = optional_text()?,
                    "ahuObservationCondition" => evidence.ahu_observation_condition = optional_text()?,
                    "ahuCasingTightness" => evidence.ahu_casing_tightness = optional_text()?,
                    "ahuCleanliness" => evidence.ahu_cleanliness = optional_text()?,
                    "ahuObservationReference" => evidence.ahu_observation_reference = optional_text()?,
                    "coolingSpecificLoadWm2" => { let value=number()?; if value.is_some_and(|v| v < 0.0) { return Err("specific cooling evidence cannot be negative".into()); } evidence.cooling_specific_load_wm2=value; },
                    "coolingSpecificCapacityWm2" => { let value=number()?; if value.is_some_and(|v| v < 0.0) { return Err("specific cooling evidence cannot be negative".into()); } evidence.cooling_specific_capacity_wm2=value; },
                    "coolingSpecificAreaBasis" => evidence.cooling_specific_area_basis = optional_text()?,
                    "coolingLoadReference" => evidence.cooling_load_reference = optional_text()?,
                    "coolingCapacityReference" => evidence.cooling_capacity_reference = optional_text()?,
                    "meterPresence" => evidence.meter_presence = optional_choice(value, semio_s_artifact_norm_din16798_model::ObservationState::parse, "invalid meter evidence state")?,
                    "meterRecords" => evidence.meter_records = optional_choice(value, semio_s_artifact_norm_din16798_model::MeterRecordsState::parse, "invalid meter evidence state")?,
                    "meterUseConsistency" => evidence.meter_use_consistency = optional_choice(value, semio_s_artifact_norm_din16798_model::MeterUseConsistency::parse, "invalid meter evidence state")?,
                    "meterEvidenceReference" => evidence.meter_evidence_reference = optional_text()?,
                    "meterRecordingRecommendation" => evidence.meter_recording_recommendation = optional_text()?,
                    "meterReductionRecommendation" => evidence.meter_reduction_recommendation = optional_text()?,
                    "refrigerationParameterAssessment" => evidence.refrigeration_parameter_assessment = optional_choice(value, semio_s_artifact_norm_din16798_model::RefrigerationAssessment::parse, "invalid refrigeration parameter assessment")?,
                    "refrigerationParameters" => evidence.refrigeration_parameters = optional_text()?,
                    "refrigerationParameterReference" => evidence.refrigeration_parameter_reference = optional_text()?,
                    "coolingSizingApplicability" => evidence.cooling_sizing_applicability = optional_choice(value, semio_s_artifact_norm_din16798_model::CoolingSizingApplicability::parse, "invalid cooling sizing applicability")?,
                    "coolingSizingScope" => evidence.cooling_sizing_scope = optional_text()?,
                    "coolingSizingMethod" => evidence.cooling_sizing_method = optional_text()?,
                    "coolingSizingFactors" => evidence.cooling_sizing_factors = optional_text()?,
                    "coolingSizingConclusion" => evidence.cooling_sizing_conclusion = optional_text()?,
                    "coolingSizingUncertainty" => evidence.cooling_sizing_uncertainty = optional_text()?,
                    "coolingSizingInspector" => evidence.cooling_sizing_inspector = optional_text()?,
                    "coolingSizingReference" => evidence.cooling_sizing_reference = optional_text()?,
                    "supplyAirflowM3H" => evidence.supply_airflow_m3_h = number()?,
                    "extractAirflowM3H" => evidence.extract_airflow_m3_h = number()?,
                    "fanPowerKw" => evidence.fan_power_kw = number()?,
                    _ => return Err(format!("unknown inspection evidence field: {field}")),
                }
                return Ok(vec![Din16798Mutation::ChangeVentInspectionEvidence(crate::change_vent_inspection_evidence::ChangeVentInspectionEvidence { vent_id, new_inspection_evidence: evidence })]);
            }
        }
    }
    if let NormEdit::RemoveItem { path, index } = edit {
        let zones: Vec<&str> = document.zones.iter().map(|zone| zone.id.as_str()).collect();
        if let Some(zone_id) = row_position(path, "zones", *index, &zones)? {
            return Ok(vec![Din16798Mutation::RemoveZone(RemoveZone { zone_id })]);
        }
        let vents: Vec<&str> = document.vent_systems.iter().map(|vent| vent.id.as_str()).collect();
        if let Some(vent_id) = row_position(path, "ventSystems", *index, &vents)? {
            return Ok(vec![Din16798Mutation::RemoveVentSystem(RemoveVentSystem { vent_id })]);
        }
    }
    EDIT_RULES.resolve(document, edit)
}
