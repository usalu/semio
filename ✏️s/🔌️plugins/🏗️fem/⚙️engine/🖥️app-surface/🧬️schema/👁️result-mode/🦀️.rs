//! 👁️ Shared analysis display vocabulary for FEM result windows.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum ResultMode {
    #[default]
    #[dsl(key = "static")]
    Static,
    #[dsl(key = "modal")]
    Modal,
    #[dsl(key = "buckling")]
    Buckling,
}

/// 🎯️ Projects a stored index onto the modes supported by the current document.
pub fn supported_mode_index(mode: ResultMode, index: u32, modal_count: usize, buckling_count: usize) -> u32 {
    let count = match mode { ResultMode::Static => return index, ResultMode::Modal => modal_count, ResultMode::Buckling => buckling_count };
    (index as usize).min(count.saturating_sub(1)) as u32
}

impl TryFrom<&str> for ResultMode {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "static" => Ok(Self::Static),
            "modal" => Ok(Self::Modal),
            "buckling" => Ok(Self::Buckling),
            _ => Err("unknown FEM result mode"),
        }
    }
}
