//! 🧩️ Shared vectors for weather capture and central-air authoring.

use super::Vector;

macro_rules! vector {
    ($id:literal, $kind:literal, $folder:literal) => {
        Vector {
            id: $id,
            kind: $kind,
            before: include_str!(concat!("../../🧫️fixtures/🧬️mutations/", $folder, "/📸️snapshot/⬅️before/🔣️.json")),
            mutation: include_str!(concat!("../../🧫️fixtures/🧬️mutations/", $folder, "/🦠️mutation/🔣️.json")),
            after: include_str!(concat!("../../🧫️fixtures/🧬️mutations/", $folder, "/📸️snapshot/➡️after/🔣️.json")),
            diff: include_str!(concat!("../../🧫️fixtures/🧬️mutations/", $folder, "/🔺️diff/🔣️.json")),
            outcome: include_str!(concat!("../../🧫️fixtures/🧬️mutations/", $folder, "/🎯️outcome/🔣️.json")),
        }
    };
}

pub(super) const COMPOSITE_VECTORS: &[Vector] = &[
    vector!("configure-air-system-installs-design", "configure-air-system", "🎛️air-system-design/🛠️configure/✅️installs"),
    vector!("configure-air-system-refuses-absent-loop", "configure-air-system", "🎛️air-system-design/🛠️configure/⛔️refuses"),
    vector!("set-portable-weather-captures", "set-portable-weather", "🔋️model/🌧️set-portable-weather/✅️captures"),
    vector!("set-portable-weather-refuses", "set-portable-weather", "🔋️model/🌧️set-portable-weather/⛔️refuses"),
];
