//! 📇️ ISO 16757 cross-checks — the Rust SUBJECT adapter. Every geometry of the committed third-party cross-check volumes (the derived `🧫️fixtures/🔮️cross-checks/🦀️.rs`) is evaluated by the production solid volume of the geometry model; the independent role is the Python adapter beside this file, which projects the blessed quantity.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::Binding;
    use semio_s_artifact_norm_iso16757_model::part_2::solid::solid_volume;
    use semio_s_artifact_norm_iso16757_model::part_2::{BooleanOperator, GeometryCatalogue, GeometryNode};
    use semio_s_artifact_norm_iso16757_model::IdMap;

    include!("../🧫️fixtures/🔮️cross-checks/🦀️.rs");

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.vector = Box::new(|_, vector, quantity| {
            let id = vector.strip_prefix("volumes/").ok_or_else(|| format!("vector {vector} is not volumes/<id>"))?;
            if quantity != "solidVolumeM3" && quantity != "convexHullVolumeM3" {
                return Err(format!("no ISO 16757-2 kernel answers {quantity} of {vector}"));
            }
            let (_, node, _) = volume_cases().into_iter().find(|case| case.0 == id).ok_or_else(|| format!("no geometry {id}"))?;
            solid_volume(&node, &GeometryCatalogue::default()).map(|volume| volume.volume_m3).map_err(|error| format!("{error:?}"))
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
