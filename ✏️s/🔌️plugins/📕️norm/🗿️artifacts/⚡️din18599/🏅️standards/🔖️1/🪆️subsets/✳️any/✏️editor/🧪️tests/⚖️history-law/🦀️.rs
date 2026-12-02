//! ⚖️ The history-edit acceptance law of the norm app.

pub use semio_s_artifact_norm_din18599_editor::*;

semio_plugin::history_edit_acceptance_law!("norm", Din18599PlayApp, || semio_plugin::App { definition: create_din18599_app(), examples: Vec::new() }, "../../..");
