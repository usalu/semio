//! 🏭️ VDI 3805 cross-checks — the Rust SUBJECT adapter. Every vector `<section>/<position>` of the committed third-party cross-check vectors is evaluated by the production radiator and valve laws of the scene diagrams; the independent role is the Python adapter beside this file, which projects the blessed quantity.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::{dig, section_row, Binding};
    use semio_repo_test_host::parse_json;
    use semio_s_artifact_norm_vdi3805_scene::diagrams;

    const VECTORS: &str = "shared://🔮️cross-checks/🔣️.json";

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.vector = Box::new(|context, vector, quantity| {
            let text = String::from_utf8(context.input_bytes(VECTORS)?).map_err(|error| error.to_string())?;
            let document = parse_json(&text)?;
            let row = section_row(&document, vector)?;
            let number = |key: &str| dig(row, key);
            match (vector.split('/').next().unwrap_or_default(), quantity) {
                ("radiators", "outputW") => Ok(diagrams::radiator_output_w(number("standardOutputW")?, number("n")?, number("deltaTLogK")?)),
                ("valves", "dropBar") => Ok(diagrams::valve_pressure_drop_bar(number("kvsM3H")?, number("flowM3H")?, number("waterC")?)),
                _ => Err(format!("no VDI 3805 kernel answers {quantity} of {vector}")),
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
