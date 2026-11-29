# semio-plugin-tests-10 final (2026-11-28)

Paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`. Plain cargo `-j 2`, target `/Users/ueli/t/src-pt10` (deleted), `RUST_MIN_STACK=128M`, one test per process (`pt10-build.sh`, `pt16-build.sh`, `pti-build.sh`, `pt-err.py` in the ticket folder).

## Counts (before -> after)
| scope | before | after |
|---|---|---|
| tests-10 (part-2, 30 tests) | 28 pass / 2 fail | 29 pass / 1 fail |
| interaction package `semio-plugin-interaction` unit tests (32) | did not compile | compiles, 15 pass / 17 fail |
| part-3 (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3`, hosted in tests-16) | did not compile (51 errors) | still does not compile (about 65 errors after the first layer); only the shared dependency `semio-plugin-tests-05-4` was added to tests-16 |

## 1. Shared helper
`🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs`: `dispatch_original_fixture_command` now admits through the typed ingress `VcsArtifactApp::drive_typed` (fresh initiating event, renewed fixture turns, cancellation issuer, command cloned through its exact `OpBinary` wire, maintenance between turns, paid close of the admission source) and answers the admission `InvocationResult`. Same name and signature, no wrapper; the dead action-route projector `original_fixture_command_arguments` and its test were removed. Callers (275 sites in 70 files, plugins and framework) did not need edits because the signature is unchanged; they compile against it, none was run except through tests-10. Not verified at runtime: the other callers' crates.

## 2. The two part-2 tests
- `typed_ladder_never_hands_a_guest_interaction_verb_to_the_host_on_any_turn`: PASSES. Causes: (a) test used a private 1-MiB identity and a tiny mounted policy (now `fixture_mounted_policy()` and a fresh `fixture_identity()` per call); (b) a fault page was dropped unclosed (the test now closes it before returning). REAL PRODUCT FIX: the typed operation's authoring identity was capped at the tool contract's `max_output_bytes` (4096), which refused the folded interaction verb's one-item store write ("native encoding ownership exceeds caller limit"), so the pick was silently dropped and the Ui scope never widened. The ceiling is now `max_output_bytes + ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES` (same allowance undo/redo already get). File: `🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`.
- `retained_child_group_publishes_one_acknowledged_parent_child_gesture_and_retires`: STILL FAILS. Findings: the "cancellation alias" fault was a symptom: the latest-wins admission unit failed with "latest-wins original receipt awaits its caller handback" because `PendingLatestWinsCommand.receipt` was never handed back by anyone; the failed unit cancelled the lease and the retirement of the in-flight scope then hit the shared alias. REAL PRODUCT FIX: `ToolOperations::take_typed_operation_preparation_receipt` also takes the pending latest-wins receipts (`🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs`). With it the operation runs to publication and then stalls: the publication ladder stops after the tool settlement and the actor capture (stage `settlement`, capture finished) with no further state change and no wait note, reported as `interactive-job.publication-stalled` after 4096 units (child-emit preparation / `prepare_child_original` or the store-publication begin is the next step; a peer had a `[DEBUG] child p...` trace on the same line in HEAD). Not resolved.
- Test-side edits in `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-2/🦀️.rs`: fixture policy, fixture identity per call, preparation loan from the app policy.

## Product changes (all reach sourcing wasm unless noted)
1. `⌨️typed-command/🦀️.rs` identity ceiling (above): behaviour change for every typed command that folds an interaction verb.
2. `🧱️components/🦀️.rs` `take_typed_operation_preparation_receipt` also drains latest-wins pending receipts: behaviour change for every keyed (latest-wins) typed command.
3. Interaction package `♻️retirement/🦀️.rs` (done by the sub-agent): closing a non-final shared alias now retires its `SharedOriginalStorage` instead of dropping it (fixes the drop assertion "shared original alias must retire or transfer"): reaches wasm.
Earlier (previous run, unchanged): `retire_one` last_work, cleanup probes seams.
All temporary `[DEBUG]` prints of this run were removed (two remaining `[DEBUG]` lines in `🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs` are not mine).

## Interaction query tests
Test files converted to the effect-based API: `📃️query/🧪️tests/📃️query`, `📃️query/🧪️tests/🧰️original-owners` (new helpers `original_close_turn`, `admit_shared_root`), `📡️live`, `📖️capture`, `♻️retirement`, `🧬️mutations/🔁️set-state`, `🧪️tests/🕹️interaction-selection-laws` (plugin dir), Cargo dev-deps (`testkit`, `protocol-laws`). The 17 failing tests fail on product accounting, not on the tests: the encoder's boxed iterators allocate (e.g. 744 bytes) without a reported retained capacity and releases differ from receipts (13 query/live/capture tests, `🏪️store/🧵️canonical-edit`); the reader quotes no copy demand for the root retirement so the copy-1 law `originalCopyOneAdmitsMetadataClose:false` fails; the BTreeMap leaf and shared allocations free silently (retirement); the set-state test needs `bun` (not installed on this host).

## Open
- retained-child-group test (publication ladder stall after settlement, see above).
- part-3: stale API on many fronts (`last_fault` fields, private `ContractComposedApp` tuple fields, `ErasedSnapshotRetirement`/`SnapshotRetirementFactory` signatures, `handle_action` arity, `RetainedWorkPoll`, removed `absorb_created_children`/`contains`/`envelope_pack_bytes`, undefined `native_pages`/`issued`/`operations`); the `receive_native_result_pages` fixture of part-2 can be shared but was not.
- interaction accounting gaps (design decision on how released bytes are quoted).

## Follow-up round (coordinator items 1-4)
Final counts unchanged: tests-10 29/30 pass; interaction 15/32; part-3 not compiling. Peers restructured tests-05 into tests-05-5 during this round, so tests-10, tests-16 and caller crates could not be rebuilt after my last product edit; the edited product crate `semio-plugin-instance-typed-ops` passes `cargo check`.
- (2) Stall located, not fixed. After tool settlement and actor capture the operation sits in the child receiving unit (`👶️child-operation-unit`): `native_reserved=true`, child receiver held, no batch, child index 0, and every call returns without spending fuel or retained items. The root cause inside the receiver advance (unfunded or Pending without progress; work quote of `receiver.advance` against `CHILD_RECEIVING_TURN_WORK`, or an unadmitted receiving scope) remains open. PRODUCT FIX (reaches sourcing wasm): no unit parks silently any more. The pump (`🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`) clears the operation's wait note before each unit and records "ran no funded step and named no cause" for any non-staged unit that spent nothing; the child unit (`👶️child-operation-unit/🦀️.rs`) records its state and names every unfunded demand; `clear_publication_wait` added in `🧵️retained-command/🔄️full-operation/🦀️.rs`. The stalled operation still ends in the terminal `publication-stalled` fault, which now names the wait: "child receiving unit ran no funded step (reserved, receiver held, child index) [1,1,0]".
- (1) 17 interaction failures: not fixed (needs a design decision on quoting released bytes); the `bun` test was not run.
- (3) part-3 / tests-16: not done (about 65 errors).
- (4) helper callers: not run (builds blocked by the tests-05-5 restructure); only tests-10 exercises the new helper (29/30).
Reaching sourcing wasm in total: typed-command identity ceiling, latest-wins receipt hand-back, shared-alias retirement in `semio-plugin-interaction`, publication-unit wait recording (pump, child unit, `clear_publication_wait`).
