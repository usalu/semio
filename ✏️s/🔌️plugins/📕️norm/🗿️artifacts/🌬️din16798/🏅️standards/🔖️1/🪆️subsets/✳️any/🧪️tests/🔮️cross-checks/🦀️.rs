//! 🌬️ DIN EN 16798-1 cross-checks — the Rust SUBJECT adapter. Every vector `<section>/<position>` of the committed third-party cross-check vectors is evaluated by the production comfort and ventilation kernels (`checks::part_1`); the independent role is the Python adapter beside this file, which projects the blessed quantity.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::{dig, section_row, Binding};
    use semio_repo_test_host::parse_json;
    use semio_s_artifact_norm_din16798_checks::{part_1, ComfortCategory, PollutionClass, VentMethod};
    use semio_s_plugin_norm_compliance::{AnnexChoice, OccupancyType};

    const VECTORS: &str = "shared://🔮️cross-checks/🔣️.json";
    const LIMITS: [f64; 4] = [0.2, 0.5, 0.7, 1.0];

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.vector = Box::new(|context, vector, quantity| {
            let text = String::from_utf8(context.input_bytes(VECTORS)?).map_err(|error| error.to_string())?;
            let document = parse_json(&text)?;
            let row = section_row(&document, vector)?;
            let number = |key: &str| dig(row, key);
            match (vector.split('/').next().unwrap_or_default(), quantity) {
                ("pmv", "pmvIso7730Vapour") => Ok(part_1::pmv_iso7730(number("t_op")?, number("rh")?, number("v")?, number("met")?, number("clo")?)),
                ("inversion", "referenceC") => {
                    let limit = LIMITS.get(number("category")? as usize - 1).copied().ok_or("category outside 1 to 4")?;
                    let cool = matches!(row.get("side"), Some(semio_repo_test_host::Json::String(side)) if side == "upper");
                    part_1::invert_t_op_for_pmv(number("rh")?, number("v")?, number("met")?, number("clo")?, limit, cool).ok_or_else(|| format!("no root for {vector}"))
                }
                ("co2", "flowM3H") => part_1::required_outdoor_air_for_method(AnnexChoice::En, VentMethod::Method2LimitConcentration, number("occupants")? as u32, number("volumeM3")?, ComfortCategory::II, OccupancyType::Office, PollutionClass::Low, number("closedFormPpm")?).map_err(|gap| format!("{gap:?}")),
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
