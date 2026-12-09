//! ↩️ Only a newly admitted submission has a retraction inverse.
use super::mutation::CommitResponse;
use crate::FormsSnapshot;

pub fn inverse<Op: From<crate::schema::mutations::discard_response::mutation::DiscardResponse>>(payload: &CommitResponse, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    if base.responses.iter().any(|response| response.id == payload.response.id) { return Vec::new(); }
    vec![Op::from(crate::schema::mutations::discard_response::mutation::DiscardResponse { id: payload.response.id.clone() })]

    })())
}
