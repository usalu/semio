# Lane DGR: durable-group onto the caller-loan / work-loan contract

Crate `semio-os-store-durable-group-tests` (46 tests). Start: 25 pass / 21 fail. End: 45 pass / 1 fail.

## Done

Product code
- `durable-group/🧱️map-assembly-open-and-recovery-steps`: `admit_member_store!` takes the role; a store admission rejection is a typed `Admission{role,reason}` failure again instead of a retained "receiving refusal".
- `durable-group/🛠️map-assembly-recovery-completion`: step 14 closes binding residue and decision identity inside `with_original_invocation` (new local helper `invoked`), because native retirement requires its original producer invocation.
- `engine/stage/durable-group/binding`: `retire_originals_step` closes the prepared retirement through `close_factory_ticket` (its direct `close_step` is the "requires its borrowed producer" refusal by design).
- `durable-group/🧵️planning` + `canonical-edit` (`next_encode_bulk_capable`): the planner now takes the cursor's bulk array path (up to 4096 bytes per item) when the grant leaves room. Ladder cost dropped from per-byte to chunked; quotes are unchanged.

Fixtures and tests (migrated, no shims)
- `testing/prelude` `FixtureStoreReceiving`: the `OriginalWorkAuthority` is now a field, so one issuer identity spans all turns (effects bind to their original caller loan). Another lane edited the same file concurrently (source turn identity); my edit is additive.
- `FakeJournalSink` / `FakeJournalCommit`: quote and perform birth, close, begin-close and cancel under the effect (`birth_demand`, `birth_work`, `begin_commit_retained`, `close_*`, `cancel_*`, `native_header_release`).
- Tests: `encode_turn` helper supplies a work lender (identity authority); heap observation moved inside the turn; store close uses `close_owned_unscheduled`; `receive_with_work` for store steps and the outbound-announcement test; erased-read retirement closed under an original invocation; journal birth test derives its grant thresholds from the sink quote and accepts the diagnostic receipt; deferred-reprojection grants are sized from the store's own quote.
- The 1 MiB octet test is now `durable_canonical_planning_pays_a_budget_sized_octet_field_by_chunks_not_by_bytes` (65528 octets, at most 400 turns). A 1 MiB array has 1M items and can never pass the declared `DURABLE_OWNED_GROUP_JSON_MAX_ITEMS` (65536) budget, so the old test contradicted the contract.
- `bound_three` fixture turn cap: 4096 -> 262144. Measured need is 141517 turns (the ladder still emits one JSON/pack byte per turn on the non-array paths). This is a fixture iteration cap, not a product gate, but it hides that cost: see Not done.

## Verified by

- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-os-store-durable-group-tests`: 45 passed, 1 failed (run11, after last edit; scratch deleted).
- `check --tests` of semio-os-store-engine-stage, -engine-member-group, -engine, -testing-prelude, -canonical-json (and the libs of the other direct dependents): clean. `semio-os-kernel-db-artifact` (lib test) does not compile: 66 errors in its own test fixtures (`ColdDiffAlgebra::absorb`, `store::SnapshotRetirementStep`, value/protocol and retained-clone/source items), none in a file I touched; its lib builds. Not caused by this lane, not fixed.
- No cargo ran between a `FLIGHT n started` and its `LANDED`; one cargo at a time.

## Not done

- `deferred_reprojection_tests::long_local_history_steps_replay_across_turns_and_adopt_what_an_undeferred_dispatch_adopts` still fails `receipt.fits(grant)`: one displaced-queue step reports copied 4112 against a 4096 grant and a 4096 quote (depth 8). A 16-byte quote/receipt mismatch in the displaced-retirement path (`store/🔗️read/🗑️envelope-genesis-and-displaced-snapshot-retirements`, owner quotes via `next_owner_demands` / publication `retirement_demands`); not root-caused, product value/store code left untouched.
- Per-byte JSON measure/write and pack emission outside arrays make the binding ladder take 141517 turns; chunking those paths would let the turn cap return to 4096.
- Written but not run: nothing beyond the above.
