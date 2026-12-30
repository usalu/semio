//! 🧱️ VDI 3805 per-product sheet checks carved from the inference root: the root namespace the checks read through `super` is rebuilt here.

#[allow(unused_imports)]
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};
#[allow(unused_imports)]
use semio_s_artifact_norm_vdi3805_checks::{clause, subject_dataset, subject_product, validate_structure, kvs_min_row, registry_limit, ANNEX, FLOW_TEMPERATURE_MAX, FLOW_TEMPERATURE_MIN, HEAT_EXPONENT_MAX, HEAT_EXPONENT_MIN, KVS_BAND, RETURN_TEMPERATURE_MIN, VALVE_DN_SERIES};
#[allow(unused_imports)]
use semio_s_artifact_norm_vdi3805_model::attributes_from_records;
#[allow(unused_imports)]
use semio_s_artifact_norm_vdi3805_model::*;
#[allow(unused_imports)]
use std::collections::{BTreeMap, BTreeSet};
#[allow(unused_imports)]
use semio_s_artifact_norm_vdi3805_inferences_check_evidence::*;

#[path = "../../🦀️.rs"]
mod sheet_checks;
pub use sheet_checks::*;
