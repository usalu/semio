# Staged Store Census Review

Reviewed `🗑️generated/store-census/candidate.patch` against the mounted publication and Store boundaries. The `with_original_effect` result is passed to `receive_original_retained_work`; paged access is O(1); and the existing cancellation claim and freshness gate still precede the census each turn. No build was run in this review.

The new census is initialized only at mount, with no reset on installing another completion. The existing mounted operation can take a completion into `mounted.publication` again (`typed-operation-unit/🦀️.rs:116–123`). If successive paged emissions occur in one mount, equal lengths reuse the prior rows and foreign flag; longer lengths skip the prefix; a shorter length can underflow `total - visited`. Reset the census at a funded new-emission handoff and cover successive equal and unequal lengths, including cancellation during the second census.

The patch removes repeated whole-input scans for paged inputs whose mutations cannot emit foreign steps, but a true `may_emit_foreign` still enters the existing synchronous loop over the entire input (`typed-operation-unit/🦀️.rs:416–423` before patch), potentially on every admission retry. Flat-only inputs also retain both existing full synchronous scans regardless of size. Do not describe the change as bounding every publication path; exercise the actual XLSX mutation and benchmark the 64-item-per-turn census under the mounted policy.

The generic helper uses the same `Mutation<P>` trait and `Emit` API already in the enclosing module, and the exposed `ArtifactMutationPages::get` is reexported on the public page type. Compilation and contract tests remain necessary to validate imports and all literal initializers, because the patch was reviewed without running a build.
