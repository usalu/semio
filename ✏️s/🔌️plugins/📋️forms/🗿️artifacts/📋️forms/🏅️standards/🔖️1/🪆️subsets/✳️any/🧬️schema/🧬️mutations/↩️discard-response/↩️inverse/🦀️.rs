//! ↩️ Restoring a response retains its original values, labels and order.
use super::mutation::DiscardResponse;
use crate::FormsSnapshot;

pub fn inverse<Op: From<crate::schema::mutations::commit_response::mutation::CommitResponse>>(payload: &DiscardResponse, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    base.responses.iter().enumerate().find(|(_, response)| response.id == payload.id).map(|(index, response)| vec![Op::from(crate::schema::mutations::commit_response::mutation::CommitResponse { response: response.clone(), index: Some(index), restore: Some(true) })]).unwrap_or_default()

    })())
}
