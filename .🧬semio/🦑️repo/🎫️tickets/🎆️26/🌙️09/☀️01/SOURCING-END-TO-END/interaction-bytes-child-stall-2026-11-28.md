# Interaction byte accounting and the child receiving stall (2026-11-28)

Plain cargo `-j 2`, target `/Users/ueli/t/src-pt12` (deleted), `RUST_MIN_STACK=128M`, `bun` on PATH from `~/Library/Caches/semio/runtimes/bun/*/bun`. Helpers (inputs, kept): `pt12-build.sh` (interaction), `pt12-store.sh` (canonical-json), `pt12-quote.sh` (return-budget), `pt12-t10.sh` (tests-10). Paths relative to `🧰️framework/` unless absolute.

## 1. Interaction package: 15/32 -> 32/32

### The rule (one law, three places)
Documented in the docstring of `unshare` in `🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/♻️retirement/🦀️.rs` and in the encoder, reader and test docstrings:

1. **Receipt = physical.** A step's receipt carries exactly the heap bytes that step requested (`retained_capacity_bytes`) and released (`released_bytes`), once, in the turn that dropped the owner (whichever nested value allocated or dropped it).
2. **A release is indivisible**: quoted in full (`RetirementDemand.release_bytes`) by the step that performs it, charged against the grant that funds that step. Grants slice copies, never a backing. A one-byte copy grant cannot run a metadata move (the scaffold is copied whole), which is the law `originalCopyOneAdmitsMetadataClose: false`.
3. **A quote is the upper bound of its receipt** (copy, capacity, release, depth); a refused turn moves nothing and has physical `(0,0)`.
4. **Std map node backing is the framework's one documented unpriced allocation** (`OrderedMap`, work-budget `heap_matches`): physical may exceed the receipt there, never undercut it. The test helper `assert_receipt_covers` encodes exactly that (requests equal, releases `>=`).
5. A shared allocation is released by whichever step retires its final owner: quote the allocation as upper bound, report 0 for an alias.

### Product changes (all reach sourcing wasm)
- `🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🧵️borrowed/🦀️.rs` (encoder): the boxed iterators and indexed cursors report their own allocation and release through a thread-local ledger (`note_boxed`, `Drop` for `ArtifactCanonicalJsonArray/Object`, `CursorBox`); every chunk and close turn settles the delta into its receipt (also on the error path via `with_retained_progress`); `live_bytes` bounds the close quote. Replaces the former `frame_release_bytes` guess (top frame only, nested values missed).
- `🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/📖️reader/🦀️.rs` (reader): the root hand-over quote carries the copy of the shared alias (`size_of::<SharedOriginalStorage<T>>()`) and the receipt reports it.
- `🕹️interaction/📖️capture/🦀️.rs` (capture root retirement): quotes and reports the shared allocation it releases; an alias that is not the last owner now retires instead of being dropped.
- `🕹️interaction/♻️retirement/🦀️.rs`: `unshare`/`unshare_demand`; `Unshare` quotes and reports the allocation release.
- `🕹️interaction/📡️live/🦀️.rs`: `take_reply_admitted` admits a borrowed `LocalInteractionQueryReplyRef` first; the page bytes are copied only after admission (refusal: physical `(0,0)`).
- Wire: `LocalInteractionQueryReplyRef` plus `local_interaction_query_reply_ref_encoded_len`, `encode_local_interaction_query_reply_ref_into` (`🔨️modules/📡️replication/📡️wire/🏠️local-interaction/📡️transport/🦀️.rs`, re-exported in `🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs`), `encode_local_interaction_query_frame_ref_into` (`🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🗜️codec/🎞️frame-codec/🦀️.rs`, re-exported in `📡️spr/🧵️channel/🦀️.rs` and `📡️spr/🦀️.rs`); the old functions delegate. Caller: `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🕹️ephemeral-interaction/🦀️.rs` encodes the frame straight from the borrowed page.

### Test-side edits (laws changed with the rule)
`♻️retirement` tests (copy grant never below the scaffold, release unsliced, expected released = fixture payload + id vector backings, shared final owner + allocation, reserved allocations released in full), `🧰️original-owners` (`original_close_turn` runs inside an original invocation, `assert_receipt_covers`), cold Store close loops in query/live/capture use `assert_receipt_covers`, live partial error (`retired == prefix`, close receipts cover the named payload), `🧬️mutations/🔁️set-state` (binary wire is the pack encoding, not JSON; the third-party immer check via bun is unchanged and passes).
Verification: `cargo test -p semio-plugin-interaction --lib`: 32 passed; `semio-os-store-canonical-json`: 12 passed.

## 2. `retained_child_group_publishes_one_acknowledged_parent_child_gesture_and_retires`: stall fixed, test not yet green

### Root cause
The child receiving unit quoted the receiver (`with_native_receiving_quoted`, work = `nested_work_ceiling`, 262,145 units). A scope credit held across turns is smaller than the quote after the first step; `OriginalReturnScopePlan::quote` then served the held credit with its work **clamped** to what was left (1 unit, the documented "clamp to stock on hand"), and the nested receiver's next action quotes 5+1 units, so `with_allocated_effect` was refused forever ("work refused observed=0 additional=6 fuel=1"), the receiver returned `Progress(default)`, spent nothing, and the unit parked silently (`committed=0`, no fault) until the 4096-unit publication stall guard. This is not the `CHILD_RECEIVING_TURN_WORK` ceiling (the fuel was 1,999,999) and not parity: it is the clamp serving a grant nobody can run, against the documented law of `quote` ("a scope claims exactly its quoted need ... or claims nothing").

### Fix (reaches sourcing wasm)
- `🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs`: `quote_with(.., exact)`; `quote` delegates with `exact=false` (unchanged behaviour). With `exact`, a held credit serves the quote only when it covers items, copy, capacity, release and work; otherwise the plan tops up from fresh stock or waits.
- `🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`: `original_receiving_outcome_exact`; `🔨️modules/🧵️job/⏱️context/🦀️.rs`: new `StepContext::with_native_receiving_exact`.
- `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/👶️child-operation-unit/🦀️.rs`: the receiver advance uses `with_native_receiving_exact`. No other caller changes behaviour.
- Focused tests (pass, `cargo test -p semio-framework-job-return-budget --test scope-quote`, 6 passed): `an_exact_quote_tops_up_a_held_scope_whose_work_cannot_cover_it_instead_of_serving_a_shrunken_grant` (the clamped plan serves 1 unit, the exact plan keeps 5,000 and bills the top-up) and `an_exact_quote_a_held_scope_covers_runs_whole_without_a_top_up`.
- Fixture gap closed: `KeyedTestApp` lacked `owned_mutation_batch_birth_bytes`/`admit_owned_mutation_batch` (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🗝️keyed-dispatch-fixtures/🦀️.rs`). The foundation (`🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs`) now includes the composite child ladder file its owner already used (build was broken by a peer's restructure).

### Evidence and what remains
With the fix the child unit runs the whole receive ladder (no refusal, 145 stepped actions, then the group owner), and the test now fails deterministically and fast at a different, known fixture layer: `existing child edit requires its retained original command authority` (`🧩️composition/📬️publication/🤝️group/📦️owner`): `KeyedTestApp`'s `CompositeEdit` job still emits an unqualified encoded edit; only the `TestApp` command owner has the stepped qualify/take-authority ladder (`CompositeEditLadder`). Open: route `KeyedTestApp::CompositeEdit` through that ladder (same as the three composite tests of tests-14-2).

## Product changes reaching sourcing wasm (complete list)
Store canonical encoder + reader (`🏪️store/🧵️canonical-edit`), interaction capture/retirement/live, local-interaction wire (`LocalInteractionQueryReplyRef` and the `*_ref_*` functions), spr frame codec + re-exports, ephemeral-interaction caller, return-budget `quote_with`, job `with_native_receiving_exact`/`original_receiving_outcome_exact`, typed-operations child-operation unit.
All `[DEBUG]` prints of this run are removed (the pre-existing peer `[DEBUG] member-batch zero progress` print in `🏪️store/🧩️composition/📨️emission/🧳️receiving` is untouched); logs and target dir deleted.
