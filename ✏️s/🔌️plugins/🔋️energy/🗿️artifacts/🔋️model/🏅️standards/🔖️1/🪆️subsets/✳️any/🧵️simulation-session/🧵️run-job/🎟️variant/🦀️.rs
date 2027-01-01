//! 🎟️ A bounded variant selection issued by a requested queue entry.
use crate::run_queue::{RunQueue, VariantTag};
use crate::variation::{Parameter, Setting, MAXIMUM_AXES};
use semio_framework_tool_run::ToolRunIdentity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariantTicketRefusal { NotRequested, RevisionChanged, TooManyAxes, InvalidSetting }

/// 🎟️ The queue tag and exact bounded settings; the run identity is carried into the job unchanged.
#[derive(Debug, PartialEq)]
pub struct VariantTicket {
    pub(super) identity: ToolRunIdentity,
    pub(super) tag: VariantTag,
    pub(super) settings: [Option<Setting>; MAXIMUM_AXES],
}

impl VariantTicket {
    pub fn from_queue<O: Clone>(queue: &RunQueue<O>, identity: ToolRunIdentity) -> Result<Self, VariantTicketRefusal> {
        if queue.base_revision() != identity.base_revision { return Err(VariantTicketRefusal::RevisionChanged); }
        let (tag, values) = queue.ticket().ok_or(VariantTicketRefusal::NotRequested)?;
        if queue.requested() != Some(tag.entry as usize) { return Err(VariantTicketRefusal::NotRequested); }
        if values.len() > MAXIMUM_AXES { return Err(VariantTicketRefusal::TooManyAxes); }
        for (index, setting) in values.iter().enumerate() {
            if !setting.parameter.admits(setting.value) || setting.parameter == Parameter::NorthAxis && setting.target.is_some() || matches!(setting.parameter, Parameter::MaterialThickness | Parameter::MaterialConductivity) && setting.target.is_none() || values[..index].iter().any(|prior| prior.parameter == setting.parameter && (prior.target == setting.target || prior.target.is_none() || setting.target.is_none())) { return Err(VariantTicketRefusal::InvalidSetting); }
        }
        let mut settings = [None; MAXIMUM_AXES];
        for (slot, value) in settings.iter_mut().zip(values) { *slot = Some(*value); }
        Ok(Self { identity, tag, settings })
    }

    pub fn identity(&self) -> ToolRunIdentity { self.identity }
    pub fn tag(&self) -> VariantTag { self.tag }
    pub fn settings(&self) -> &[Option<Setting>; MAXIMUM_AXES] { &self.settings }
}
