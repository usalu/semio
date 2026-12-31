//! 🚪️ Energy model export: the epJSON, JSON, TXT and ZIP serializers.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_s_plugin_energy_engine_air_exchange as air_exchange;
extern crate semio_s_plugin_energy_engine_geometry as thermal_geometry;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_precompute as precompute;
extern crate semio_s_plugin_energy_engine_schedule as schedule;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
#[cfg(test)]
extern crate semio_s_plugin_energy_engine_bestest as bestest;

#[path = "🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs"]
pub mod epjson;
#[path = "🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod json;
#[path = "🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
pub mod txt;
#[path = "🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
pub mod zip;

#[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🦀️.rs"]
pub mod semio;

#[path = "⚡️idf/🦀️.rs"]
pub mod idf;

#[path = "📋️results-tables/🦀️.rs"]
pub mod results_tables;
#[path = "🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_results;
#[path = "🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
pub mod xlsx_results;
#[path = "🧵️serializers/🗿️artifacts/⚡️idf/🔖️25.2/✳️any/🦀️.rs"]
pub mod idf_leaf;
#[path = "📣️report/🦀️.rs"]
pub mod report;
