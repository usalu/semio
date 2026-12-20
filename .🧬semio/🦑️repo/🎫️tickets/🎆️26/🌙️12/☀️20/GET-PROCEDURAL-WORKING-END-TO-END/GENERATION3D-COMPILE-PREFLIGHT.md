# Generation3D compile-risk preflight

Read-only review of the recent editor and viewer contribution work and preview run cancellation lifecycle against the live framework APIs. No compiler was started and no product source was changed.

- Both contribution routes use the matching concrete owner type and application generic. with_original_mut returns Result<Option<R>, OriginalTurnFailure>; each with_session returns Result<R, Fault>; StepContext::with_original_effect returns Result<Option<(R, u128)>, ValueError>. Their nested propagation and pending branches match these signatures; consume_work accepts u128 and consume_retained accepts RetainedCloneProgress. The invalidate functions both return the Option<(bool, RetainedCloneProgress)> expected by their consumers.
- Preview cancellation uses the actual close_original_retained_effect_step result InteractiveJobCloseStep, whose progress method returns RetainedCloneProgress. Its source crate has the direct job-publication, job and value dependencies; editor and viewer manifests include their directly referenced job, value, flow and plugin crates.
- Close demand tracks cancellation before publication, and terminal emptiness requires the cancellation drain witness. Owner-busy is retryable and non-busy owner faults are propagated as canceled.
- No definite new compile mismatch found in these focused paths. This is static review, not a compiler or runtime verdict. It introduces no changes affecting the already frozen component cut.
