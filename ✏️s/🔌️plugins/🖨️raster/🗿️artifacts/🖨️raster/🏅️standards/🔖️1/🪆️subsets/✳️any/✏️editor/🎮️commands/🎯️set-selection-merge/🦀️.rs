//! 🎯️ The Composite window selection merge intent.
use crate::{RasterConfig,RasterConfigMutation,RasterSnapshot,RasterMutation};
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};

#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="selection-merge")]
pub struct SetSelectionMerge { pub value:String }

/// ✅️ Accepts only the selection merge methods supported by the raster selection command.
pub fn valid(value:&str)->bool { matches!(value,"replace"|"add"|"subtract"|"intersect") }

/// 🪟️ Publication is performed by the exact-window retained reducer.
pub fn handle(payload:&SetSelectionMerge,_doc:&ArtifactView<'_,RasterSnapshot>,_cfg:&ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {
    if !valid(&payload.value) { return Err(Fault::from("raster.selection-merge-invalid")); }
    Err(Fault::from("raster-selection-merge-requires-retained-work"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn accepts_the_schema_merge_methods() {
        let fixture: serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
        for value in fixture["valid"].as_array().unwrap() { assert!(super::valid(value.as_str().unwrap())); }
        for value in fixture["invalid"].as_array().unwrap() { assert!(!super::valid(value.as_str().unwrap())); }
    }
}
