# Mutation Apply Lifetime Separation

The native Terrain build at source snapshot `df9bc40e60e2` failed in `MutationApplyEdit::drive` because `Action` combined ordinary semantic requests with original-close variants carrying an invariant source-loan lifetime. The `receive_original_effect` callback supplies its own control lifetime, so the captured ordinary action could not satisfy the shared lifetime.

`Action` now contains only ordinary semantic and non-original close requests. `CallAction` wraps an ordinary action or either typed original-close request. The ordinary action is wrapped inside the receiving callback; the two original-close requests continue to be constructed inside their own original-close callbacks. The authority and original loan types remain unchanged.

The source was reviewed after editing. No compilation or runtime test has been run for this change in this task; the coordinating native build must verify it against the current shared tree.
