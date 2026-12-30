//! ⚖️ DIN EN 16798 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckBuilder, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, OccupancyType, Quantity, QuantityKind, Remedy, RemedyBound, SubjectRef, record_ndp_reads};
use semio_s_artifact_norm_din16798_model::{VentSystemDocument, ZoneDocument};

//#region 🔖️ComplianceHelpers

#[path = "🌬️envelope-airflow/🦀️.rs"]
mod envelope_airflow;
#[path = "🌬️envelope-airflow/report.rs"]
mod airflow_report;
pub use airflow_report::{documented_envelope_leakage, documented_site_wind};
#[path = "🌀️single-zone-pressure/🦀️.rs"]
mod single_zone_pressure;
#[path = "🌀️single-zone-pressure/report.rs"]
mod steady_pressure_report;

#[path = "🎛️comfort-models-and-parsers/🦀️.rs"]
mod comfort_models_and_parsers;
pub use comfort_models_and_parsers::*;

#[path = "📜️annex-parameters-and-parts/🦀️.rs"]
mod annex_parameters_and_parts;
pub use annex_parameters_and_parts::*;

#[path = "🗣️choice-words/🦀️.rs"]
mod choice_words;
pub use choice_words::*;

#[path = "🔎️environment-check-entry/🦀️.rs"]
mod environment_check_entry;
pub use environment_check_entry::*;

#[path = "🏠️zone-evaluation/🦀️.rs"]
mod zone_evaluation;
use zone_evaluation::*;

#[path = "🕳️missing-inputs/🦀️.rs"]
mod missing_inputs;

#[cfg(test)]
#[path = "🔓️open-limits/🧪️tests/🔬️unit/🦀️.rs"]
mod open_limits;

#[path = "🔀️comfort-choice/🦀️.rs"]
mod comfort_choice;

#[path = "🌡️local-comfort/🦀️.rs"]
mod local_comfort;
pub use local_comfort::{LocalComfortDesign, german_local_comfort_design};
#[path = "🌡️local-comfort/🧾️report/🦀️.rs"]
mod local_comfort_report;
#[path = "🌡️local-comfort/📐️scope/🦀️.rs"]
mod german_comfort_scope;
use german_comfort_scope::german_category_ii_room;

#[path = "⏱️hourly-comfort/🦀️.rs"]
mod hourly_comfort;
pub use hourly_comfort::german_hourly_comfort_temperature_c;
#[path = "⏱️hourly-comfort/🧾️report/🦀️.rs"]
mod hourly_comfort_report;

#[path = "🌙️unoccupied-ventilation/🦀️.rs"]
mod unoccupied_ventilation;
#[path = "🌙️unoccupied-ventilation/🧾️report/🦀️.rs"]
mod unoccupied_ventilation_report;

#[path = "🌀️vent-and-envelope-evaluation/🦀️.rs"]
mod vent_and_envelope_evaluation;
use vent_and_envelope_evaluation::*;

#[path = "🧮️units/🦀️.rs"]
mod units;
pub use units::Din16798Units;

//#endregion 🔖️ComplianceHelpers

#[cfg(test)]
#[path = "🧪️tests/🔬️comfort-vectors/🦀️.rs"]
mod comfort_vectors;

#[cfg(test)]
#[path = "🧪️tests/🔖️registry-reads/🦀️.rs"]
mod registry_reads;
