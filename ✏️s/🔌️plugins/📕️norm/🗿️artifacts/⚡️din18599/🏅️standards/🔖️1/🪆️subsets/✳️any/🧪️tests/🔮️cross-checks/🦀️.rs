//! ⚡️ DIN V 18599 cross-checks — the Rust SUBJECT adapter. Every vector of the committed third-party cross-check vectors is evaluated by the production monthly balance (`checks`) on a document built from the fixture's reference zone; the independent role is the Python adapter beside this file, which projects the blessed quantity.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::{dig, section_row, Binding};
    use semio_repo_test_host::{parse_json, Json};
    use semio_s_artifact_norm_din18599_checks as checks;
    use semio_s_artifact_norm_din18599_model as model;

    const VECTORS: &str = "shared://🔮️cross-checks/🔣️.json";

    fn text<'a>(row: &'a Json, key: &str) -> Result<&'a str, String> {
        match row.get(key) {
            Some(Json::String(value)) => Ok(value),
            _ => Err(format!("the vector holds no text {key}")),
        }
    }

    fn twelve(row: &Json, key: &str) -> Result<[f64; 12], String> {
        let mut out = [0.0; 12];
        for (index, slot) in out.iter_mut().enumerate() {
            *slot = dig(row, &format!("{key}.{index}"))?;
        }
        Ok(out)
    }

    fn document(root: &Json, mass: &str, zero_gain: bool) -> Result<model::Din18599Snapshot, String> {
        let zone_row = root.get("zone").ok_or("the vectors hold no zone")?;
        let vent = root.get("ventilation").ok_or("the vectors hold no ventilation")?;
        let climate = root.get("climate").ok_or("the vectors hold no climate")?;
        let mut doc = model::Din18599Snapshot::default();
        doc.building_category = model::BuildingCategory::NonResidential;
        doc.delta_u_wb_w_m2k = dig(root, "deltaUWbWM2k")?;
        doc.heated_volume_m3 = dig(vent, "heatedVolumeM3")?;
        doc.ventilation.airflow_m3_h = dig(vent, "airflowM3H")?;
        doc.ventilation.heat_recovery_eta = dig(vent, "heatRecoveryEta")?;
        doc.climate = model::MonthlyClimate { theta_e_c: twelve(climate, "thetaEC")?, g_h_w_m2: twelve(climate, "gHWM2")? };
        let mut zone = doc.zones.first().cloned().ok_or("the default document holds no zone")?;
        zone.id = text(zone_row, "id")?.to_string();
        zone.usage_profile = model::UsageProfile::WFH;
        zone.area_m2 = dig(zone_row, "areaM2")?;
        zone.volume_m3 = dig(zone_row, "volumeM3")?;
        zone.theta_i_heat_c = dig(zone_row, "thetaIHeatC")?;
        zone.theta_i_cool_c = dig(zone_row, "thetaICoolC")?;
        zone.internal_gains_w_m2 = if zero_gain { 0.0 } else { dig(zone_row, "internalGainsWM2")? };
        zone.thermal_mass_class = match mass {
            "Heavy" => model::ThermalMassClass::Heavy,
            "Custom" => model::ThermalMassClass::Custom,
            _ => model::ThermalMassClass::Medium,
        };
        zone.c_wirk_wh_m2k = if mass == "Custom" { 60.0 } else { dig(zone_row, "cWirkWhM2k")? };
        let zone_id = zone.id.clone();
        doc.zones = vec![zone];
        let Some(Json::Array(rows)) = root.get("elements") else { return Err("the vectors hold no elements".into()) };
        doc.elements = rows
            .iter()
            .map(|row| {
                let g_value = if zero_gain { 0.0 } else { dig(row, "g")? };
                let id = text(row, "id")?;
                let kind = if g_value > 0.0 || id.starts_with("win") { model::ElementKind::Window } else if id.starts_with("roof") { model::ElementKind::Roof } else if id.starts_with("floor") { model::ElementKind::Floor } else { model::ElementKind::Wall };
                let adjacency = if dig(row, "adjacency")? < 0.9 { model::Adjacency::Ground } else { model::Adjacency::Outdoor };
                Ok(model::EnvelopeElement { id: id.to_string(), label_en: String::new(), label_de: String::new(), kind, zone_id: zone_id.clone(), area_m2: dig(row, "areaM2")?, u_value_w_m2k: dig(row, "u")?, orientation_deg: dig(row, "az")?, tilt_deg: dig(row, "tilt")?, g_value, fc: dig(row, "fc")?, transparent_area_ratio: None, adjacency })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(doc)
    }

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.vector = Box::new(|context, vector, quantity| {
            let source = String::from_utf8(context.input_bytes(VECTORS)?).map_err(|error| error.to_string())?;
            let root = parse_json(&source)?;
            let row = section_row(&root, vector)?;
            let number = |key: &str| dig(row, key);
            let section = vector.split('/').next().unwrap_or_default();
            match (section, quantity) {
                ("utilisationFactor", "etaHeating") => Ok(checks::heating_utilization(number("gamma")?, number("a")?)),
                ("utilisationFactor", "etaCooling") => Ok(checks::cooling_utilization(number("gamma")?, number("a")?)),
                ("heatCapacity", "capacityWhK") => {
                    let mut doc = document(&root, "Medium", false)?;
                    let mut zone = doc.zones.remove(0);
                    zone.thermal_mass_class = match text(row, "thermalMassClass")? {
                        "Light" => model::ThermalMassClass::Light,
                        "Medium" => model::ThermalMassClass::Medium,
                        "Heavy" => model::ThermalMassClass::Heavy,
                        _ => model::ThermalMassClass::Custom,
                    };
                    zone.area_m2 = number("areaM2")?;
                    zone.c_wirk_wh_m2k = number("cWirkWhM2k")?;
                    Ok(checks::zone_heat_capacity_wh_k(&zone))
                }
                ("monthsStandard", "qT" | "qV" | "qI") => {
                    let doc = document(&root, "Medium", false)?;
                    let months = checks::zone_balances(&doc, &doc.elements, doc.delta_u_wb_w_m2k).remove(0).months;
                    let month = months.get(number("month")? as usize - 1).ok_or("month outside 1 to 12")?;
                    Ok(match quantity { "qT" => month.q_t_kwh, "qV" => month.q_v_kwh, _ => month.q_i_kwh })
                }
                ("standardMeta" | "heavyMeta" | "customMeta", _) => {
                    let mass = match section { "heavyMeta" => "Heavy", "customMeta" => "Custom", _ => "Medium" };
                    let doc = document(&root, mass, false)?;
                    let balance = checks::zone_balances(&doc, &doc.elements, doc.delta_u_wb_w_m2k).remove(0);
                    let loss = balance.h_t + balance.h_v;
                    match quantity {
                        "hT" => Ok(balance.h_t),
                        "hV" => Ok(balance.h_v),
                        "tauH" => Ok(checks::zone_heat_capacity_wh_k(&doc.zones[0]) / loss),
                        "a" => Ok(checks::utilization_parameter(&doc.zones[0], loss)),
                        _ => Err(format!("no DIN V 18599 kernel answers {quantity} of {vector}")),
                    }
                }
                ("zeroGain", _) if quantity.starts_with("qH.") => {
                    let doc = document(&root, "Medium", true)?;
                    let months = checks::zone_balances(&doc, &doc.elements, doc.delta_u_wb_w_m2k).remove(0).months;
                    let index = quantity.strip_prefix("qH.").and_then(|tail| tail.parse::<usize>().ok()).ok_or("zeroGain needs qH.<month>")?;
                    months.get(index).map(|month| month.q_h_kwh).ok_or_else(|| "month outside 0 to 11".to_string())
                }
                _ => Err(format!("no DIN V 18599 kernel answers {quantity} of {vector}")),
            }
        });
        bound
    }
}

/// 🧭️ Registration is by scenario family; the oracle role is the Python adapter beside this file.
pub fn adapter() -> Adapter {
    #[allow(unused_mut)]
    let mut built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        built = steps::norm_adapter(subject::binding());
    }
    built
}
