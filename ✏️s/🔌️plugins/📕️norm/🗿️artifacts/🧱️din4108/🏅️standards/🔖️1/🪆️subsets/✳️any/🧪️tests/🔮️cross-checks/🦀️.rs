//! 🧮️ DIN 4108 cross-checks — the Rust SUBJECT adapter. Every vector `<section>/<id>` of the committed third-party cross-check vectors is evaluated by the production DIN 4108 kernels (`checks`); the independent role is the Python adapter beside this file, which projects the blessed quantity.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::{dig, section_row, Binding};
    use semio_repo_test_host::{parse_json, Json};
    use semio_s_artifact_norm_din4108_checks as checks;
    use semio_s_artifact_norm_din4108_model as model;

    const VECTORS: &str = "shared://🔮️cross-checks/🔣️.json";

    fn number(row: &Json, key: &str) -> Result<f64, String> {
        dig(row, key)
    }

    fn layer(row: &Json, with_segments: bool) -> Result<model::LayerDocument, String> {
        let segments = match (with_segments, row.get("segments")) {
            (true, Some(Json::Array(list))) => list
                .iter()
                .map(|segment| Ok(model::LayerSegment { id: "s".into(), material_id: String::new(), fraction: number(segment, "fraction")?, lambda: number(segment, "lambda")?, mu: 1.0, density: 0.0 }))
                .collect::<Result<Vec<_>, String>>()?,
            _ => Vec::new(),
        };
        let mu = number(row, "mu").unwrap_or(1.0);
        Ok(model::LayerDocument { id: "l".into(), material_id: String::new(), thickness_m: number(row, "thicknessM")?, lambda: number(row, "lambda")?, mu, density: 0.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments })
    }

    fn stack(row: &Json) -> Result<Vec<model::LayerDocument>, String> {
        row.array("layers").iter().map(|item| layer(item, true)).collect()
    }

    fn period(row: &Json, key: &str) -> Result<checks::part_3::GlaserPeriod, String> {
        let node = row.get(key).ok_or_else(|| format!("the vector holds no period {key}"))?;
        Ok(checks::part_3::GlaserPeriod { t_int_c: number(node, "tIntC")?, rh_int: number(node, "rhInt")?, t_ext_c: number(node, "tExtC")?, rh_ext: number(node, "rhExt")?, hours: number(node, "hours")? })
    }

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.vector = Box::new(|context, vector, quantity| {
            let text = String::from_utf8(context.input_bytes(VECTORS)?).map_err(|error| error.to_string())?;
            let document = parse_json(&text)?;
            let row = section_row(&document, vector)?;
            let section = vector.split('/').next().unwrap_or_default();
            match (section, quantity) {
                ("uValues", "rTotal") => Ok(checks::total_resistance(&stack(row)?, number(row, "rSi")?, number(row, "rSe")?)),
                ("uValues", "combinedMethodApplicable") => {
                    let ratio = checks::combined_method_ratio(&stack(row)?, number(row, "rSi")?, number(row, "rSe")?);
                    Ok(if ratio.is_none_or(|value| value <= checks::COMBINED_METHOD_MAX_RATIO) { 1.0 } else { 0.0 })
                }
                ("fRsi", "fRsi" | "passes") => {
                    let single = Json::Object(vec![("thicknessM".into(), Json::Number(1.0)), ("lambda".into(), Json::Number(1.0 / number(row, "rLayers")?))]);
                    let element = model::EnvelopeElement { id: "wall".into(), kind: "wall".into(), zone_id: String::new(), orientation_deg: 0.0, inclination_deg: 90.0, adjacent: "exterior".into(), area_m2: 10.0, delta_u_g: 0.0, delta_u_f: 0.0, delta_u_r: 0.0, layers: vec![layer(&single, false)?] };
                    let result = checks::part_2::check_f_rsi(&element, checks::MOULD_T_INT_C, checks::MOULD_RH_INT);
                    Ok(if quantity == "fRsi" { result.computed.value } else if format!("{:?}", result.status) == "Pass" { 1.0 } else { 0.0 })
                }
                ("fRsiMinimum", "fRsiMinimum") => Ok(checks::f_rsi_minimum(number(row, "tIntC")?, number(row, "rhInt")?)),
                ("glaser", "reference.condensedKgM2" | "reference.evaporatedKgM2") => {
                    let layers = stack(row)?;
                    let (winter, summer) = (period(row, "winter")?, period(row, "summer")?);
                    let (r_si, r_se) = (number(row, "rSi")?, number(row, "rSe")?);
                    Ok(if quantity.ends_with("condensedKgM2") { checks::part_3::glaser_condensed_mass_kg_m2(&layers, r_si, r_se, winter) } else { checks::part_3::glaser_evaporated_mass_kg_m2(&layers, r_si, r_se, winter, summer) })
                }
                _ => Err(format!("no DIN 4108 kernel answers {quantity} of {vector}")),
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
