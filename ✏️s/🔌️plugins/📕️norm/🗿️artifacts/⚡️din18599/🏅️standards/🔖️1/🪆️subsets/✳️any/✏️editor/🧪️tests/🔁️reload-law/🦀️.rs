//! 🔁️ The composed reload law of the norm app.

#![recursion_limit = "256"]

pub use semio_s_artifact_norm_din18599_editor::*;

semio_plugin::composed_reload_law!("norm", Din18599PlayApp, || semio_plugin::App { definition: create_din18599_app(), examples: Vec::new() }, "../../..");
