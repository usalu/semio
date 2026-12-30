//! 📨️ A repeated identical response is a no-op; conflicting identities are rejected.
use super::mutation::CommitResponse;
use crate::schema::diff::{FormsResponsesDelta};
use crate::{FormsDiff, FormsSnapshot};

pub fn diff(payload: &CommitResponse, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    if let Err(message) = payload.response.validate() { return protocol::MutationOutcome::fatal("mutation.invariant", message, [payload.response.id.clone()]); }
    if let Some(existing) = base.responses.iter().find(|response| response.id == payload.response.id) {
        if existing == &payload.response { return protocol::MutationOutcome::empty(); }
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", "A different response has this id.", [payload.response.id.clone()]);
    }
    if !payload.restore.unwrap_or(false) {
        let settings = base.definition.settings.as_ref();
        if settings.and_then(|settings| settings.closed).unwrap_or(false) {
            return protocol::MutationOutcome::fatal("mutation.closed", "The form is closed and takes no more responses.", [payload.response.id.clone()]);
        }
        if settings.and_then(|settings| settings.response_limit).is_some_and(|limit| base.responses.len() >= limit as usize) {
            return protocol::MutationOutcome::fatal("mutation.limit", "The form has reached its response limit.", [payload.response.id.clone()]);
        }
        match crate::schema::definition::schedule(settings, payload.response.submitted_at) {
            crate::schema::definition::FormsSchedule::Upcoming => return protocol::MutationOutcome::fatal("mutation.not-yet-open", "The form is not open yet.", [payload.response.id.clone()]),
            crate::schema::definition::FormsSchedule::Ended => return protocol::MutationOutcome::fatal("mutation.ended", "The time to answer the form is over.", [payload.response.id.clone()]),
            crate::schema::definition::FormsSchedule::Open => {}
        }
    }
    let at = payload.index.map_or(base.responses.len(), |index| index.min(base.responses.len()));
    protocol::MutationOutcome::new(FormsDiff { responses: Some(FormsResponsesDelta::insertion(at, payload.response.clone())), ..Default::default() })
}
