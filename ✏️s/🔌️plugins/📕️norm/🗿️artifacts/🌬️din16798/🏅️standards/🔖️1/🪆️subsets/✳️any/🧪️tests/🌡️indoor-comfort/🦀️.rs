//! 🌡️ DIN EN 16798-1 indoor comfort — the Rust SUBJECT adapter. Every vector `<section>/<position>` of the committed comfort vectors is evaluated by the production check kernels (`checks::part_1`); the independent role is the Python adapter beside this file, which recomputes the vector with its own implementation.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::{dig, section_row, Binding};
    use semio_repo_test_host::{parse_json, Json};
    use semio_s_artifact_norm_din16798_checks::{parse_pollution, part_1, ComfortCategory};
    use semio_s_plugin_norm_compliance::AnnexChoice;

    const VECTORS: &str = "shared://🌡️comfort-vectors/🔣️.json";

    fn category(value: f64) -> Result<ComfortCategory, String> {
        [ComfortCategory::I, ComfortCategory::II, ComfortCategory::III, ComfortCategory::IV].get((value as usize).wrapping_sub(1)).copied().ok_or_else(|| format!("category {value} outside 1 to 4"))
    }

    fn text<'a>(row: &'a Json, key: &str) -> Result<&'a str, String> {
        match row.get(key) {
            Some(Json::String(value)) => Ok(value),
            _ => Err(format!("the vector holds no text {key}")),
        }
    }

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.vector = Box::new(|context, vector, quantity| {
            let source = String::from_utf8(context.input_bytes(VECTORS)?).map_err(|error| error.to_string())?;
            let document = parse_json(&source)?;
            let row = section_row(&document, vector)?;
            let number = |key: &str| dig(row, key);
            match (vector.split('/').next().unwrap_or_default(), quantity) {
                ("pmv" | "iso7730_table_d1", "pmv") => Ok(part_1::pmv_iso7730(number("t_op")?, number("rh")?, number("v")?, number("met")?, number("clo")?)),
                ("adaptive", "centre") => Ok(part_1::adaptive_comfort_temperature_c(number("theta_rm")?)),
                ("adaptive", "boundsPresent" | "lower" | "upper") => {
                    let bounds = part_1::adaptive_operative_bounds(number("theta_rm")?, category(number("category")?)?);
                    match (quantity, bounds) {
                        ("boundsPresent", present) => Ok(if present.is_some() { 1.0 } else { 0.0 }),
                        ("lower", Some((lower, _))) => Ok(lower),
                        ("upper", Some((_, upper))) => Ok(upper),
                        _ => Err(format!("no adaptive limits for {vector}")),
                    }
                }
                ("ventilation", "persons") => Ok(number("occupants")? * part_1::outdoor_air_per_person_l_s(category(number("category")?)?) * 3.6),
                ("ventilation", "building") => Ok(number("area")? * part_1::outdoor_air_per_area_l_s_m2(category(number("category")?)?, parse_pollution(text(row, "pollution")?)) * 3.6),
                ("co2", "limit_above") => Ok(part_1::co2_above_outdoor_ppm(if text(row, "annex")? == "de" { AnnexChoice::De } else { AnnexChoice::En }, category(number("category")?)?)),
                _ => Err(format!("no DIN EN 16798-1 kernel answers {quantity} of {vector}")),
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
