//! 🚚️ Owned in-place application of one mutation: the snapshot moves through the central applier instead of being cloned per step.

use protocol::{ColdMutation, Mutation, MutationApplyError, MutationDiff, MutationMessage};

/// 🚚️ Like the cloning `apply_mutation` of the vcs diff-and-mutation module, for a caller that hands the snapshot over: the diff is applied to `snapshot` itself, so a replay or an edit loop moves one snapshot through its steps instead of cloning the whole snapshot per step.
/// A rejected apply retires `snapshot` through its diff's `retire_projection` and answers the structured error.
pub fn apply_mutation_owned<P, M>(mut snapshot: P, operation: &M) -> Result<(P, Vec<MutationMessage>), MutationApplyError>
where
    M: Mutation<P> + ColdMutation<P>,
{
    let (diff, messages) = ColdMutation::diff(operation, &snapshot).into_parts();
    let applied = protocol::apply_diff_cold_into(&diff, &mut snapshot);
    MutationDiff::retire_cold(diff);
    match applied {
        Ok(()) => Ok((snapshot, messages)),
        Err(error) => {
            <<M as ColdMutation<P>>::ReferenceDiff as MutationDiff<P>>::retire_projection(snapshot);
            Err(error)
        }
    }
}
