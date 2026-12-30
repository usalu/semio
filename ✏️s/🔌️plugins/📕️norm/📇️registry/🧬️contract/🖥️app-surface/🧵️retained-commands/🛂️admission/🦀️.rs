//! 🛂️ Admission before the store: a command result whose mutations the store would refuse is refused here, so nothing of it is committed. See [`super`].

use super::*;

/// 🛂️ Judges the artifact mutations of `emit` in authored order, each against the document its predecessors leave; an Error or Fatal outcome refuses the whole result with `norm.editor.value-refused` and the mutation's own text.
pub fn admit_before_store<S, M>(document: &S, emit: Emit<M, NoConfigMutation, semio_plugin::NoDraftMutation>) -> NormRetainedCommandResult<M>
where
    S: Clone,
    M: protocol::ColdMutation<S>,
{
    let mut working: Option<S> = None;
    for (index, mutation) in emit.artifact_mutations.iter().enumerate() {
        let base = working.as_ref().unwrap_or(document);
        let (diff, refusal) = match mutation.diff(base).admit() {
            protocol::MutationAdmission::Admitted(outcome) => (outcome.into_parts().0, None),
            protocol::MutationAdmission::Refused(outcome) => {
                let (diff, messages) = outcome.into_parts();
                (diff, Some(messages.iter().map(|message| message.message.as_str()).collect::<Vec<_>>().join(" ")))
            }
        };
        let next = match refusal {
            Some(detail) => Err(detail),
            None if index + 1 < emit.artifact_mutations.len() => protocol::apply_diff_cold(&diff, base).map(Some).map_err(|error| format!("{error:?}")),
            None => Ok(None),
        };
        protocol::MutationDiff::retire_cold(diff);
        match next {
            Ok(next) => {
                if let Some(displaced) = next.and_then(|next| working.replace(next)) {
                    <M::ReferenceDiff as protocol::MutationDiff<S>>::retire_projection(displaced);
                }
            }
            Err(detail) => {
                if let Some(displaced) = working {
                    <M::ReferenceDiff as protocol::MutationDiff<S>>::retire_projection(displaced);
                }
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("norm.editor.value-refused"), detail));
            }
        }
    }
    if let Some(displaced) = working {
        <M::ReferenceDiff as protocol::MutationDiff<S>>::retire_projection(displaced);
    }
    Ok(emit)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
