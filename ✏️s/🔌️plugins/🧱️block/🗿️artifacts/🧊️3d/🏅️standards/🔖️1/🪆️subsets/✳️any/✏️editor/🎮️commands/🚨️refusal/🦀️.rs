//! 🚨️ Why a command was refused: one code per reason, worded by the editor's fault notices in English and German.

use semio_plugin::{Fault, FaultCode, FaultOrigin};

pub const SELECTION_EMPTY: &str = "block3d.selection.empty";
pub const VORTEX_NO_KIND: &str = "block3d.vortex.no-kind";
pub const VALUE_INVALID: &str = "block3d.value.invalid";
pub const METADATA_INVALID: &str = "block3d.metadata.invalid";

pub fn refusal(code: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), code.to_string())
}
