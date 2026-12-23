//! 🚪️ Artifact representation codecs.

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::editor::wfc3d::config::mutations::*;
use crate::editor::wfc3d::config::Wfc3dConfig;
use crate::editor::wfc3d::config::mutations::ReplaceConfig;
use crate::editor::wfc3d::config::mutations::ChangeCamera;
use crate::editor::wfc3d::config::mutations::ChangeActiveTile;
use crate::editor::wfc3d::config::mutations::ChangeOrbit;
use crate::editor::wfc3d::config::mutations::ChangeView;

impl protocol::OpText for Wfc3dConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown operation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(key, _)| key == &keyword).map(|(_, spec)| *spec).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}
}

#[allow(unused_imports)]
mod mutations_wire_codec {
use super::*;
use crate::editor::wfc3d::config::mutations::*;
use crate::editor::wfc3d::config::Wfc3dConfig;
use crate::editor::wfc3d::config::mutations::ReplaceConfig;
use crate::editor::wfc3d::config::mutations::ChangeCamera;
use crate::editor::wfc3d::config::mutations::ChangeActiveTile;
use crate::editor::wfc3d::config::mutations::ChangeOrbit;
use crate::editor::wfc3d::config::mutations::ChangeView;

/// 🌉️ The committed-vector report of this state lane for the language-neutral case adapter, which links only this
/// crate: production dispatch (`protocol::apply_diff`) and the mutation's own inverse over `Wfc3dConfig`.
///
/// @see semio_os_store_mutation_report::mutation_report_json
pub fn wfc3d_config_mutation_report_json(base_json: &str, mutation_json: &str, after_json: &str) -> Result<String, String> {
    semio_os_store_mutation_report::mutation_report_json::<Wfc3dConfig, Wfc3dConfigMutation>(base_json, mutation_json, after_json)
}
}
pub use mutations_wire_codec::*;
