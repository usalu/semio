//! 🗜️ Coverage of refrigeration: compressors and condenser are computed; cases exchange no heat with a zone.

use super::*;

pub const ROW: CollectionCoverage = row(
    "refrigeration_systems",
    Approximated,
    &[
        "design_load_w",
        "load_schedule_id",
        "defrost_schedule_id",
        "evaporating_temperature_c",
        "compressor_count",
        "capacity_coefficients",
        "power_coefficients",
        "condenser_rated_rejection_w",
        "condenser_rated_temperature_difference_k",
        "condenser_fan_power_w",
        "minimum_condensing_temperature_c",
        "maximum_condensing_temperature_c",
        "defrost_power_w",
    ],
    &[],
    &[],
);

pub const CASE_HEAT_CODE: &str = "refrigeration-case-heat";

pub const CASE_HEAT_TEXT: (&str, &str, &str) = (
    CASE_HEAT_CODE,
    "Refrigerated cases take no heat from any zone and the compressor ratings are used without superheat or subcooling correction.",
    "Kühlstellen entziehen keiner Zone Wärme, und die Verdichterkennwerte gelten ohne Überhitzungs- oder Unterkühlungskorrektur.",
);
