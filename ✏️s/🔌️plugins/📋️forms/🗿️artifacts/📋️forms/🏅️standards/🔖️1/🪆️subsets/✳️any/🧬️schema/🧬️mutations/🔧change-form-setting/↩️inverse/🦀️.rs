//! ↩️ Undo restores the value the field holds in the base state.
use super::mutation::ChangeFormSetting;
use crate::FormsSnapshot;

pub fn inverse<Op: From<ChangeFormSetting>>(payload: &ChangeFormSetting, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(vec![Op::from(ChangeFormSetting { change: payload.change.read(&base.definition), expected: Some(payload.change.clone()) })])
}
