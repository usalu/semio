# Typed interaction publication: bounded owner review

The experimental typed-pump post-persistence confirmation was removed after review, so current publication again uses the existing owner path and the original success-on-loss issue remains open. The retained neutral fixture covers full domain value comparison as an isolated prerequisite. The removed confirmation compared domain values in the actual interaction store and faulted on mismatch. This is a value check, not a generation-bound or mutation-specific acceptance receipt: a same-value intervening write or ABA cannot be distinguished by this comparison alone. The Store dispatch returns a generation and edit IDs, but this review has not proven that those identify this selection write or establish the required concurrency custody. No race has been reproduced.

An unchanged requested selection can be accepted without minting an edit when the complete persisted interaction state equals the previous snapshot; the written-domain readback must still match. The neutral fixture exercises this comparison only. A mounted owner test of the no-op, declined/lost, stale and cancelled paths remains outstanding.

A fault is not a rollback. Validation can prune requested selections and persist the resulting subset before confirmation fails. The error suppresses the successful typed publication, but does not restore the earlier interaction store or undo other earlier effects; the leftover overlay can still hold requested state. Consumers must not infer atomic all-or-nothing interaction persistence from this guard.

The independent SQLite/JSON Schema oracle passed nine neutral confirmation cases. The local Rust AST-only parse passed four edited files with an unpinned nightly compiler; neither constitutes a Rust type check or an owner integration test.

The expected value is formed after the selection transition. Therefore, a target discarded by that transition itself is not distinguished from an intended result by the later comparison. A complete owner outcome needs to distinguish an accepted same-selection no-op from a rejected target under the declared selection policy.

The restoration of the previous owner path parsed with local nightly Rust AST-only in run `20261229T180340792Z-25503-fbu7wa`; this is not type checking. Store `dispatch` pumps before issuing a command, gathers a report or appended edit IDs, flushes outbound, and reports the final generation. That broad receipt alone has not been proven to bind the requested selection mutation.

The isolated prerequisite is named `interaction_selection_domains_match_v1`; it makes no publication claim. Its exact production body passed all nine neutral fixture cases under local rustc with minimal substitute protocol structs in run `20261229T180426591Z-32226-674c3y` (before the symbol-only rename). This exercises the comparison, not framework integration.

The underlying replay owner mints the edit ID internally and returns `Result<()>`; its apply path inserts history and replaces the current snapshot before later announcement and reprojection steps that can still fail. A reliable owner outcome requires a store-owned atomic publication/receipt contract that binds the particular mutation, including an explicit no-op outcome, and cannot be inferred merely from the final generation or value.
