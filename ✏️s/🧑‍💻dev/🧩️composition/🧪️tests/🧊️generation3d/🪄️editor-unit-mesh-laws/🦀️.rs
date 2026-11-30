//! 🪄️ Editor unit mesh laws: the mesh-component, hot-path and fault, and pane-smoke law groups, carved from the editor unit target to fit its link ceiling.
#![allow(dead_code, unused_imports)]

include!("../🦀️.rs");

#[path = ".."]
mod editor_domain {
include!("../📥️editor-imports/🦀️.rs");
#[path = "🪄️editor-unit-mesh-laws/📚️editor-laws/🦀️.rs"]
pub(crate) mod editor_laws;
}

