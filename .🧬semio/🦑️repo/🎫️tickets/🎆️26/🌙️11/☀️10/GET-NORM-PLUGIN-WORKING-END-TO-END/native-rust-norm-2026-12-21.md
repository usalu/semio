# Native Rust norm sweep, 2026-12-21 (in progress)

Method: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --workspace --all-targets --keep-going` from the norm workspace, serial (one cargo slot). Raw output in `🗑️generated/rustB-*`.

## Verdicts so far

| Workspace | Check | Test | Run id |
|---|---|---|---|
| norm main (`✏️s/🔌️plugins/📕️norm`) run 1 | FAIL: 5 crates (live-editor lib, panels-inspection tests, live-core tests, design-case tests) | not run | 20261221T185614938Z-84421-edcwtg |
| norm main run 2 | lock refused (manifest/lock mismatch after concurrent revert of dep) | not run | 20261221T204139600Z-17186-rfre6y |
| norm main run 3 | FAIL: 1 crate (live-editor-tests, framework re-export move) | not run | 20261221T210645684Z-14275-vwxfcz |
| norm main run 4 | PASS (exit 0, `check --workspace --all-targets --keep-going`) | queued, not started (`test --workspace --no-fail-fast`, waiting on capacity >1700 s, needs 6136 MB) | 20261221T220008458Z-76688-7w4tw5 |
| en1990..en1999, din18599, din16798, din4108, iso16757, vdi3805, hub composition | not run yet | not run | |

## Root causes fixed
1. `live-editor` crate used `dsl::__dsl_record_derive::DslRecord` (derive expands to `::semio_framework_dsl_record`), but the crate did not depend on it: added `semio-framework-dsl-record` to `[dependencies]` in `📇️registry/🧬️contract/🖥️app-surface/🎛️live-editor/📦️packages/🦀️rust/Cargo.toml`.
2. `panels-inspection` properties unit test used private `InspectorContext`, `render_node`, `entries_section`: `use super::{...}` in `🪟️visual-windows/🧾️properties/🧪️tests/🔬️unit/🦀️.rs`.
3. `live-core` command-args test called removed `position_arg` (dropped, parse asserts already cover it) and needed `DslValue` annotation: `⌨️command-args-and-dispatch/🧪️tests/🔬️unit/🦀️.rs`.
4. `design-case` spec-trace test missed `TraceCounts.out_of_scope`: `⚖️compliance/🧭️spec-trace/🧪️tests/🔬️unit/🦀️.rs`.
5. `SnapshotReadRegistryHandle` now exported at `os_store::` root, not `os_store::snapshot_read`: `🧵️retained-commands/📸️evaluation-read/🧪️tests/🦀️.rs`.
6. Command-work funding classification (B6): `retained-command-job` compared a demand with `original_total_retained_grant` (limited by this turn's issued ceiling, so a narrow turn looked like a permanent Source misfit). Both decode and work checks now use `original_source_total_grant` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs`). Not yet run natively.
7. Rust twin of the protobuf renderer now applies schema-owned `x-semio-protobuf-field-numbers` / `x-semio-protobuf-enum-numbers` (messages, enums, aggregate oneofs; bad maps refused) in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🛰️protobuf/🦀️.rs`, with a replay of the shared `🛰️field-numbers` vectors in `🧪️tests/🦀️.rs`. Not yet compiled.

## Observations
- EN 1997 SQLite writer, reader and admission already carry the three precaution columns (Rust side complete by inspection); test pending.

## Not done (capacity starved)
- Test run of the main workspace is still queued (output `🗑️generated/rustB-main-test.txt`, wants 6136 MB; waited over 30 minutes behind Play release and graph services). Nothing from it is known.
- The excluded artifact workspaces (en1990..en1999, din18599, din16798, din4108, iso16757, vdi3805) and the Hub composition were not checked or tested. Items for them still open: DIN 4108 empty-zone/cancellation/command-work-funding native laws (fix 6 above is untested), DIN 18599 occupancy tests, six oracle kinds, EN 1997 precaution fields (SQLite Rust writer/reader/admission already carry the three columns by inspection), En1997FootingsPatch field order (`load_cases` after `settlement_limit`), en1998 tank tables, Rust protobuf twin (fix 7 uncompiled).
- Cargo.lock of the norm workspace carries a `semio-framework-dsl-record` edge for live-editor; keep the manifest line from fix 1 (it was reverted once by a concurrent writer).

## Scope change (2026-12-22)
Each norm now has its own session that owns `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/`. This agent made **no edits inside any per-norm folder** and built no per-norm workspace; there is no unfinished edit there. Open for those sessions: everything about the per-norm workspaces listed under "Not done" (DIN 4108 empty-zone/cancellation/receiving laws, DIN 18599 occupancy/wind/lighting selectors, new oracle-kind adapters, en1998, EN 1997 precaution tests and `load_cases` order). Shared changes that reach them: fixes 6 and 7 above.

Kept scope here: norm main workspace tests, Hub composition, framework crates.

## Hub composition blocked
At 2026-12-22 ~02:06 the Hub sources (`🌎️hub`, 2464 tracked files including `Cargo.toml`, `Cargo.lock` and `🧩️compositions/📕️norm`) disappeared from the shared worktree (` D` in git status; not done by this agent). The root Cargo workspace still lists `🌎️hub` members. Reported as blocker `g1-m08-521`. Hub composition check/test is not possible until they return.

Main test rerun: `run-rustB-batches.sh` (six scoped `-p` batches), outputs `🗑️generated/rustB-test-<batch>.txt`. The earlier single `test --workspace` run 20261222T000841342Z-21806-gqp9k8 ended with exit 130 (restart) without compiling anything.

## Replica revert review (`norm-replica-reverts-2026-12-22.md`, six shared files)
Compared by content against the kept copies under `.cache/f/lost`. Nothing restored.

| File | Decision | Reason |
|---|---|---|
| command-args unit test | keep live | live has one more test (`evaluation_arguments_preserve_explicit_selection`); the only missing line is the `position_arg` call I removed, a helper that exists in no source |
| evaluation-read source | keep live | live dropped the operation/generation comparison on purpose: the live test and `store-read.json` use a business operation different from the caller operation and require a foreign caller to be refused |
| evaluation-read test | keep live | newer assertions (foreign caller, fixture ids); the changed import is mine (`os_store::SnapshotReadRegistryHandle`) |
| selection-mirror | keep live | live only adds `selected_revision` |
| properties unit test | keep live | the missing test `optional_integer_uses_a_blank_capable_zero_precision_control` needs `FieldKind::OptionalInt`, which exists in no live, HEAD or kept source; restoring it would not compile. If optional integers are wanted, it is a feature to add |
| browser-routes `overview.ts` | keep live | live is a superset (adds the DIN 4108 hosted command test) |

## B7 review (paused observed step cannot resume)
The DIN session's finding holds by source reading. `NativeDecodeControl::receive_original_effect*` returns `Pending` when work or allocation funding is refused or settlement must be retried; `poll_local_retained_observed` sets `completed_in_invocation` only when the frame was unstarted before this call, and `OriginalObservedReceivingPoll::reconcile_equal` requires it. A second poll of a paused frame can therefore never reconcile. It is latent: the JSON step producers complete in one call, so no law is known to fail from it.

Not implemented. The change sits in `semio-framework-job` and the native receiving protocol, which every norm session compiles, and no compiler lane has been available, so an unverified edit risks breaking all of them. It also needs a DIN-side driver change (`✏️editor/🎯️evaluation-work`, owned by the DIN session). Design to build when a lane is free:
1. `NativeReceivingObservedPoll` reports resumability (entered, not transfer-ready, frame custody retained) with its semantic witness identity.
2. `StepContext::with_native_receiving_resumed_observed` reissues a permit with the same invocation identity, requires the same `semantic_identity`, and adds staged progress and work with `checked_add` plus a strictly increasing ordinal.
3. `reconcile_equal` accepts the summed Source observation when the last poll completed and every ordinal from 1 is present.
4. Laws: the existing `direct-frontier-cases.json` (two paid entries reconcile; replayed, reordered and missing receipts refused) replayed against the Rust accumulator.

## Status at hand-back (2026-12-22)
- `run-rustB-batches.sh` is still queued (one cargo run at a time, `--parallelism=1`): the first batch has waited about 30 minutes for a compiler lane (`host volume has no room for an image of its own`), no unit compiled, **no test verdict for any shared crate**. Blockers `g1-m08-521` (Hub sources gone), `g1-m08-531` (lane wait).
- Untested shared changes: command-work funding (compiled by check run 4, no test run), protobuf twin renderer (never compiled; the root workspace cannot load while `🌎️hub` members are listed but absent).
- Update at hand-back: `🌎️hub` is partly back (`Cargo.lock`, `🧩️compositions` present again), `🌎️hub/Cargo.toml` still shows ` D`.

## B7: prepared as a patch, not applied

Patch: `b7-observed-resume.patch` (apply from the repository root with `patch -p1`). `patch --dry-run` accepts it on the live tree of 2026-12-22 03:2x. It has not been compiled. The new JSON vectors were checked against an SQLite query in Python (8 of 8 agree). The Bun test in the patch was not run (`bun` is not on `PATH` here).

Shared change:

- Protocol crate, `NativeReceivingObservedPoll`: new `completed()` (this poll left the child complete, also after an earlier pause) and `resumable()` (paused, custody resident, no refusal). `completed_in_invocation()` keeps its meaning, so the law `observed_pending_then_resume_is_not_single_invocation_completion` still holds.
- Job crate, `StepContext::with_native_receiving_resumed_observed`: new. Same signature as the exact observed call; `out` must hold a paused observation. It sums progress, Source Work and poll Work with checked arithmetic into the same resident outcome and refuses a changed semantic action.
- Job crate, `OriginalObservedReceivingPoll`: `reconcile_equal` keeps its signature and covers the sum. New `reconcile_cancelled` consumes the partial receipt of a paused child whose rest was recovered without a Source poll.
- No ordinal was added. The receipts are summed in place, once per single-use permit, so a replayed or reordered receipt cannot be expressed. A missing one makes the sum differ from the authenticated effect Work and is refused.

Tests in the patch: `observed_pending_then_resume_...` extended (pause, resume), `observed_pending_then_cancel_recovers_without_another_poll` (cancel while paused), `resumed_observation_sums_and_covers_the_original_child` with `resume.json`, its schema and an SQLite oracle (reconcile on the second and third poll, cancellation, refusals). There is no job-level law that drives a real `StepContext` through two polls; the job crate has no receiving bank. DIN's direct laws would be the first real end-to-end proof.

Callers: the change is additive. `OriginalObservedReceivingPoll` and `NativeReceivingObservedPoll` are only constructed inside their own modules. The only users of the observed path outside the framework are DIN 4108 (`evaluation-work`, `zones-none*`), so no other norm is affected.

### For the DIN 4108 session (your files, to change together with the patch)

1. `✏️editor/🎯️evaluation-work/🦀️.rs`, stage `evaluation-local`, while `observed` holds an outcome: if `observed_receiving_receipt()` has `poll().resumable()`, call `cx.with_native_receiving_resumed_observed(self.observed.original_slot_mut()?, (grant, units), ..)` with the same closure that called `advance_armed_observed` (same grant and units from `decoder_recovery_request`, same arm Post). Do this before `drive_live_handoff`.
2. `observed_child_ready()` must also require `!poll.resumable()`. Today a paused poll with a witness counts as ready.
3. `🛑️cancellation.rs`: when the receipt is resumable at cancellation, recover the receiver frame (`recover_original_retained`) and then call `reconcile_cancelled` where `reconcile_equal` is called now.

### When to apply

Only when the new `repo` is installed and the two crates (`semio-framework-value-native-receiver-protocol` and the job crate) can be compiled at once. Run their tests first; undo with `patch -R -p1` if they do not compile.

### Status after the DIN 4108 review (2026-12-22, relayed by the coordinator)

**Do not apply `b7-observed-resume.patch`.** It is kept as it is. This replaces "When to apply" above.

- The summing is sound.
- No DIN 4108 step can pause today, and `NativeLocalProducer::recover` always answers "pending".
- Missing: cancelling before the child starts, a refused resume, and a job-level test over two polls.
- The more likely cause of the failing laws is that a step refused because the deadline passed or the turn was cancelled just before it starts records no failure. DIN 4108 is preparing that change as a patch in this folder; the receiving protocol part is mine to review.
- Also found by that review (section "B7: review, driver patch and law plan" in `norm-din4108-2026-12-22.md`): `NativeLocalProducer::recover` always answers "pending", so a real paused step could not finish. My pause test used its own producer (`PausedCounter`) and does not show this. A refused resume drops the partial receipt, and `resume.schema.json` does not require `completed` although the Rust test reads it. `b7-din4108-driver.patch` depends on the shared patch and is not applied either.
- 03:13: the refused-before-start patch from DIN 4108 is not in this folder yet, so it is not reviewed.

## Review of `settled-never-started.patch` (by reading, 2026-12-22)

**Verdict: the fault and the fix hold. I corrected the patch in one place (the file in this folder is updated). Not applied, not compiled.** It passes `patch -p1 --dry-run` on the live tree, the DIN law patch still does too, and the two changed Rust files I regenerated parse with `rustfmt`.

The fault, confirmed in the frame: a declined work quote (deadline, cancellation or too little Work) or a short grant cancels the construction action, settles the frame and marks it ready without a child. `poll_local_retained_inner` answers `Pending` for any ready frame from then on, and there is no finished Work proof for the recovery slot.

### Correction

The patch emptied the frame only in `poll_local_retained_observed`. It now does so in `poll_local_retained_inner`, which `poll_local_retained` and `poll_local_retained_proven` share:

- A declined child returns `Complete` (the refusal of the frame, or an empty progress step), no longer `Pending`. A request that was not armed forgets its frozen quote, as the error path already does.
- The observed poll gets the flag from the inner function. A refusal therefore reports `pending == false`; before the correction it reported `pending == true` together with a failure.
- `retained-outcome.rs` has one more declined poll, through `poll_local_retained_proven`.

### 1. Callers

The table in `norm-din4108-2026-12-22.md` is right: the observed poll has one product user, `NativeJsonInput::advance_armed_observed`, and only DIN 4108 calls that. Nothing outside the norm plugin and the framework tests uses it (`🌎️hub` has no hit). The new field is set in the only constructor. `crate::testkit` in the receiving crate is mounted under the same `cfg` as the hook.

### 2. Grants and receipts

They add up. The declined turn cancels the construction action with empty progress and cancels the Work action if one was issued, so neither wallet is charged. `take` resets the frame and reports Work 0. The child keeps the frozen demand, grant, quote and request for an armed request, so the retry under the same arm Post passes the equality checks. The Source observes zero progress and zero Work, and DIN retires that receipt as unentered.

### 3. Waiting for ever in the unobserved polls

The mechanism was there for both. No product code reaches it today: `poll_local_retained_proven` is used by `NativeJsonInput::advance_armed`, whose only callers are DIN's verdict/receiver path and one compliance-report law, and DIN's funded evaluation uses the observed poll. `poll_local` users are not affected: it takes the outcome itself. The correction closes it for all three.

### Left open (not changed)

- A Work quote that is larger than every turn's fuel, or a time slice that always ends before the quote, now retries each turn without bound. It stays visible and cancellable. The retained command job faults a demand above the Source remainder, which covers the first case only if DIN's work demand reports the frozen quote.

### For DIN 4108

- Use the updated `settled-never-started.patch`. To see your laws fail first, remove the `declined_before_start` branch in `poll_local_retained_inner` instead of the change in the observed poll.
- Apply only when the new `repo` is installed and the crates can be compiled at once; run `retained-outcome.rs` first.

## Review: DIN 4108 cancellation law (B5), faults 4 and 5, delivery patch

All by reading. Nothing applied to the live tree, nothing compiled, no test run.

### Fault 4: option A holds, but the one-line gate change is not enough

Why the rule exists (inferred from the code; no comment or law states it): while anything is pending, a retirement turn is `recovering_pending` (`📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs`, `quote_mode`). Its body is funded only from the return-scope stock set aside for receipts still to come, and `accept_receipt` checks each receipt against that stock (`held`). A new admission would draw on it, so a later pending receipt could be refused.

An accepted Post is already charged. Under A:

- Charged twice: no. Only `accept_receipt` charges, once per action (`AcceptStarted` guard; `recover_accept` calls the recipient again only if it was never entered).
- Lost: no. `begin` refuses an occupied slot, every action has its own serial identity, and the outstanding count is unchanged.
- Reordered: the issuer imposes no order between actions, so there is none to break.
- Work side: `resident_receiving_proof` is one slot per work scope, but `record_resident_receiving` only marks an action when it is the only one in its scope, so a second action does not overwrite it. A does not change the work side.

What DIN's proposal misses: the gate and the funding mode both key on `has_pending_receiving`. Opening only the gate would fund the new construction from the held stock alone, whose capacity and release are never topped up. The patch therefore uses the narrower reading for both: `has_unresolved_receiving` (a work quote without committed proof, or a construction without recorded receipt). A retirement with only accepted Posts is then funded like an ordinary turn, as non-retirement receives with held Posts already are.

Existing laws: none asserts the refusal, and none covers admission beside a held Post. The budget law (`🛬️receiving/🪙️budget`) checks only the grant arithmetic with admission open. The scope-quote laws pass `pending_actions` directly and are unchanged.

Patch: `b5-unresolved-receiving.patch`. New law `retirement_admits_beside_an_accepted_post_but_not_beside_an_unresolved_receipt` in the receiving custody tests, with vector `unresolved-receiving.json`, its schema and a SQLite oracle test.

Risks: the construction issuer grows by one counter and each action by one flag, so any hard-coded size quote would move. Whether the normal turn then funds DIN's local recovery (see B6 capacity) is unknown.

### Fault 5: holds

"Pending" does not come from the shared driver itself. For a refused grant it settles the frame and answers `Ready` with no child; a Post-preserving caller then waits for a Post that can never exist. Patch `b5-refused-construction.patch`: the Post-preserving drivers return the stored refusal (`refused_construction()`), stable on every later drive. Drivers that hand the whole outcome to the caller are unchanged. Law `refused_construction_ends_a_post_preserving_drive_with_its_refusal` in `retained-outcome.rs`, vector, schema and SQLite oracle test.

Not covered: a declined work quote or a short grant leaves no `quote_refusal`. That is the case for DIN's "8 declined fresh turns" rule.

Note for DIN 4108: after this patch `drive_admission` can return `Err` with a settled frame still in the owner. Its retirement must take or finish that frame.

### `b5-cancellation-delivery.patch`: holds

- The close calls now lend the turn's items and check the receipt against that loan, which matches the pump. The argument that reads `cx.retained_grant()` while `cx` is reborrowed is a two-phase borrow and should compile.
- `with_observed_cancellation` has no guard: if the callback panics, the turn keeps reading cancelled. Harmless only if nothing reuses the context after an unwind.
- It returns an error for a turn with an owned cancel token or no bound clock. I did not verify that every pumped context has both. If one does not, a cancelled command fails there instead of cancelling.
- Under a cancelled reading a normal receive is refused before it starts. That is the path `settled-never-started.patch` repairs, so it must go in first.

### Apply order

1. `settled-never-started.patch`
2. `settled-never-started-din4108-law.patch`
3. `b5-cancellation-delivery.patch`
4. `b5-refused-construction.patch`
5. `b5-unresolved-receiving.patch`

Checked on copies of the touched files: all five apply in this order without failure, offset or fuzz, the changed Rust files parse with rustfmt, and each also applies alone to the live tree. Patches 4 and 5 were written on top of 1 to 3.

`b7-observed-resume.patch` does not fit: after patch 1, all 3 hunks in the receiver protocol `🦀️.rs` fail. It stays unchanged under "Do not apply"; `b7-din4108-driver.patch` depends on it. I did not examine `replica-kept-conflict-rust.patch` or `capacity-second-build-rust.patch`.

## Last review for DIN 4108: panic guard and patches 6 to 8

By reading. Nothing applied, nothing compiled, no test run. I changed none of DIN's patches.

**Apply order.** All eight patches, in the order of `norm-din4108-2026-12-22.md`, apply to a copy of the live files with no failure, offset or fuzz. The 30 changed Rust files parse with `rustfmt` (checked again by me).

| Patch | Verdict | Charging and receipts | On panic |
| --- | --- | --- | --- |
| panic guard in `b5-cancellation-delivery.patch` | holds; this closes my earlier remark | none | the drop guard restores the reading |
| `work-limit-exact-quote.patch` | holds | refuses before any charge or admission; `exact_work_need` matches what `quote_mode` asks (claim: quote + 2 x control + 2; top-up: quote + control + 1) | pure, saturating |
| `declined-turns.patch` | holds, one limit below | adds no charge and drops no receipt | a panicking step leaves the count unchanged; the schema numbers are read at compile time |
| `refused-post-release.patch` | holds | a refused construction has no receipt; the dropped refusal was already returned by its drive; custody is checked after the take | the test hook restores on drop |

**Other callers.**

- Work limit: every exact, non-retirement quote of every crate now gets `WorkLimit` above the Source's total where it waited before. `total_stock` is by its own definition the most the Source can ever issue, so no waiting case that could succeed is lost.
- `declined_start`: the only wrapper of another work is the `Box` impl, which forwards it. Both constructors of the job struct set the new field.
- Post-preserving drivers (`b5-refused-construction.patch`), which I had not listed before: besides DIN, the store's `paged-one-item/…/commit-post.rs` and the xlsx `worksheet-edit/capture-metadata.rs` use them. In `commit-post.rs` a refused grant used to end one step later as "tracked commit lost its settled Post"; it now ends with the real refusal. Neither owner releases a refused frame the way DIN now does. **Open for those two owners**; not a new failure, but their close may repeat the refusal instead of finishing.

**Open limit of the 8-turn rule.** "Fresh" means at least half of the tool's `max_step_micros` is left (tool maximum 8,000 µs). Where the host grants less than half of that per turn (a lane or tool-run slice of 4,000 µs or less, after any time already used), no turn counts and the step is retried as before. It errs on the safe side: no false fault. DIN's 7,999 µs turns are not affected. If the rule must hold on every lane, measure freshness against the widest slice the job has actually been offered; that changes the vectors, so I did not do it.

Smaller remarks, no change needed: a `Complete` step whose work also reported `declined_start()` could be discarded at the eighth decline (DIN cannot report it then); the TypeScript law of the request-work vector imports `ajv` directly instead of the schema validator the other laws use.

## Test batches

Stopped on the coordinator's order (ordinary interrupt of my own run; the compliance batch ended with exit code 130, run `20261222T032828204Z-18183-mwolt4`, while waiting for memory). No unit was compiled. They restart when the new `repo` is reported installed, before the norm checks: `run-rustB-batches.sh` in this folder.

## The two other Post-preserving callers: `b5-refused-owners.patch`

Status: not applied, not compiled. Apply as the ninth patch, after `refused-post-release.patch` (both append to `retained-outcome.rs`). All nine apply to a fresh copy without failure, fuzz or offset; the two `.rs` files of the new patch parse with rustfmt.

- Store `commit-post.rs`: no code change. A refused frame is `transfer_ready()`, so the next turn selects `Step::Transfer`, moves the refusal out with `transfer_into`, returns it through `keep_failure`, drops `commit_post`, and the closing path then calls `begin_close()`. The refusal is returned twice: once by the refused drive, once by the transfer turn.
- xlsx `capture-metadata.rs`, main drive: no code change. Stage `Failure` already transfers the frame with `transfer_failure`.
- xlsx refusal handoff and actor failure drives: real defect. Nothing took their refused frame, so their stage stayed `Failure`, every turn answered `Refused`, and the close could not end. They now release the refused frame (`finish_receiving`) in the same turn that returns the refusal. The producer has not run, so the next turn asks for a fresh grant, or `cancel_unstarted_transfer`/`cancel_unstarted_release` can end the drive.
- Laws (in `retained-outcome.rs`, vector `refused-redrive.json`, oracle `bun:sqlite`): release then redrive runs the producer exactly once; the next funded transfer turn returns the refusal and leaves no custody (the step `commit-post.rs` relies on).
- Limit: both laws are at frame level. There is no law at store or xlsx level, because the store fixture cannot refuse one chosen grant and the xlsx harness does not reach the rejection drive.
- Still open in xlsx, older than B5: if the producer of the refusal handoff or actor drive itself fails after an accepted grant, that drive also stays in `Failure` with no transfer route.

## Shared item 1: the JSON decoder takes what it is granted: `json-decode-granted-units.patch`

Status: not applied, not compiled; applies cleanly to the current files (no earlier patch touches them), tenth in the order.

- Cause: `native-input/🦀️.rs` passed a fixed `1` unit and a child grant of `maximum_items: 1` at both parse sites. Now both use `JsonGrammarCursor::granted_units(work, grant) = max(1, min(work, maximum_items))`; the ordinary receiver uses the same function.
- Turn deadline: the decode observer refuses checkpoints after the deadline. With more than one unit per turn that refusal would have faulted the parser, and the ordinary receiver (already multi-unit) had exactly this fault. `step_source` now ends a turn that already did work at a refused checkpoint and returns that work; the next turn's first checkpoint reports the refusal, as before.
- Receipts: per unit unchanged and summed per turn; the per-turn header bytes occur once per turn, so fewer turns mean fewer header copies.
- Law: `granted-units.json` (text of 12 spaces and `true`: 16 steps; grant 1 gives 16 turns, 4 and 5 give 4, 16 and more give 1; three accepted checkpoints give turns of 14 and 2). Oracles: `JSON.parse`, `serde_json`.
- The vector counts were derived by reading the grammar, not by running it.
- The speed-up needs `maximum_items > 1`. DIN 4108 arms its local request with 1 item and must raise that in its own job. The norm inspector passes its job grant through unchanged.

Callers of the changed decoder path:

- `JsonNativeInputCursor` (units now follow the grant): norm inspector `inspector-forms/paid/static-source.rs`; DIN 4108 `zones-none.rs` and `zones-none-receiver.rs`; re-export in the framework crate; tests in `arg-schema/🛬️receiving`.
- `step_source` / `step` (only the clean end at a refused checkpoint changes, for callers passing more than one unit): JSON ordinary and unique receivers and the borrowed source cursor; MCP workspace `probe-document`; spr history origin JSON; infinite board schema cursor; neural topology; presence snapshot; flow hosts and extensions (evaluation source, paint, wasm request, brep tessellate, draw text); plugin reactor, inference gateway and emission job; mesh-engine glb (passes 1); plugins stdio patch codec and ifc command wire, din16798 hourly source reader, sequence import, wfc bitmap route, puzzle JSON parse, draw clipboard.

## Shared item 2: fewer pages and smaller asks (`idle-turn-pages.patch`)

Read and generated only. Nothing compiled, no Rust test run.

**Pages** (`retained-command-job`). The job remembers the last delivered preview and checkpoint and books no page when the next one is the same. The checkpoint's step counter (bytes 24..32, `work_progress`) alone does not count as a change. Without that rule DIN would save only the preview: almost every DIN step reports `Progress`, which raises the counter.

- Expected effect, by reading: a DIN parser step with the same stage and resume state books none of the two 16 KiB pages (32,768 of 33,065 bytes).
- Behaviour change for every retained command: a host sees no new checkpoint while only the counter moves. A restore then starts from an older counter. The shown progress no longer depends on those pages (see the progress signal below).
- The capture of the checkpoint still runs each time; only the publication is skipped.

**Asks** (`sliced_receiving_quote`). The quote is now half of the smaller of the turn quantum and the Source's remaining total, on copy, capacity and release. It is still never below the next action and never above the turn quantum. The arithmetic is the new `sliced_receiving_grant` in the context ledger. While the Source holds more than a turn quantum, quotes are unchanged.

- Callers: DIN 4108 `drive_rule`, plugin `peer` (`with_native_receiving_slice`), plugin job receiving of packs.
- Not covered: the automatic (not sliced) quotes of `with_native_receiving_work` and `..._work_value` still take half a turn.
- A quote already armed is frozen. If other bookings then take more than half of what was left, the step is still refused with the old figure.

**Laws.** `published-pages.*` (JSON, schema, Rust, SQLite oracle in TypeScript) and `sliced-quote.*` (JSON, schema, Rust, Python SQLite oracle). Both cover the two decisions only, not a running job. Run so far: the Python oracle, and the page rule's SQL through Python `sqlite3`.

## Correction: apply order

`work-limit-exact-quote.patch` and `b5-unresolved-receiving.patch` change neighbouring lines of `⏱️context/🛬️owned/🦀️.rs`. In the order I reported before, the second hunk of `work-limit-exact-quote` fails when no fuzz is allowed. My earlier statement that all patches applied cleanly was wrong for this pair. I regenerated my `b5-unresolved-receiving.patch` to go **after** `work-limit-exact-quote`. Its content is the same.

Order, checked on copies of the live files with `patch -p1 -F0`, all eleven without failure:

1. `settled-never-started`
2. `settled-never-started-din4108-law`
3. `b5-cancellation-delivery`
4. `b5-refused-construction`
5. `work-limit-exact-quote`
6. `b5-unresolved-receiving`
7. `declined-turns`
8. `refused-post-release`
9. `b5-refused-owners`
10. `json-decode-granted-units`
11. `idle-turn-pages`

## Shared item 3: framework decoding test job (not written)

There is no patch yet. No framework test drives the decoder's Post chain (arm, admission, transfer, take, reset): `rg arm_local_request` finds only the cursor itself. Every moment in DIN's table needs that chain, so the job has to be a transplant of DIN's handover (`zones-none.rs`, `zones-none-receiver.rs`, `zones-none-admission.rs`, the drive and close parts of `evaluation-work`, about 3,000 lines), a test artifact app and the law files. Writing that without one compile would hand DIN 4108 a base that very likely does not build.

It does not block anyone yet: DIN's order is unpatched check, patch verdicts, then the move, and the first two need the new `repo`. I propose to write it as soon as cargo is allowed, compiling step by step. Until then `zones-none-direct-row.patch` must stay unapplied, because it deletes the laws.

## Who relies on `applied_progress` moving (`idle-turn-pages.patch`)

By reading and search only.

**One consumer needs it: the progress bar of a typed operation.** `retained-command/🔄️full-operation` takes `applied_progress` from each `CheckpointReady` into `operation.progress` and sets `progress_pending`. `⏳️operation-progress` shows that number as the completed units of the bar and its caption. With the patch as written, the number stands still while a command only counts steps. For DIN that is most of the run. This breaks the project rule that long operations show progress.

The signal below is now part of `idle-turn-pages.patch`, so the patch cannot be used without it.

Not affected:

| Consumer | Why |
| --- | --- |
| Single step of a tool run (`applied_progress > step_start`) | tool-run jobs are not retained command jobs; I found no `ToolRunJobHandle` built from one |
| Media export status in TypeScript (`status.applied_progress`, monotonic check) | the media job publishes it itself |
| Actor progress overlay store and replay log | record what arrives; fewer entries only |
| Stall detection and timeouts | shard liveness counts worker messages; the spawned-job driver counts steps and reads their status |
| Preview dedupe | the full operation ignores `PreviewReady` |
| Tests and fixtures | one law does count it: the cadence law in `retained-progress-turn-bound` (checkpoints with `applied_progress > 0`); see below. The operation-progress fixture feeds its numbers directly |

### Progress signal (written, part of `idle-turn-pages.patch`; not compiled)

Route, confirmed by reading: the full operation owns the worker session, `session.checked_out_job()` gives the `ErasedToolJob` after each pump, and that wraps the retained command job directly. One forwarding method was needed.

1. `InteractiveJob::applied_progress()` (default `None`).
2. `ErasedToolJob` forwards it.
3. The retained command job returns `work_progress` when the work reports progress and has counted at least one unit.
4. The full operation raises `operation.progress` with it after each pump, and with the checkpoint figure as before, through one function, `raise_completed_units`: it never lowers the number.
5. Restore: if the saved work state is empty, the counter restarts at 0. Before, it kept the saved count while the work started again, so the number would have passed the real total.

**What "total" means.** No total is shown anywhere in the UI, only completed units. I did not clamp to `extent()`: DIN's extent is 1 while it counts thousands of steps. The law bounds the number by the units the work has really done.

**Existing behaviour that stays.** A checkpoint reports the larger of the work counter and the input pages read, so a command read from the wire shows 1 before its first unit. The law allows exactly that.

**Law** (`part-3/counted-progress`: JSON, schema, Rust, SQLite oracle in TypeScript). A real command job runs twice per case, interrupted at 7 of 12 units, cancelled, then resumed from its last checkpoint. It checks: no page from the second counted unit on when the work saves nothing; the number never falls and never passes the units done; a resume restarts exactly at the saved count (7, or from 0 when nothing was saved); cancellation counts nothing further. It does not drive the full operation itself, only the job method and `raise_completed_units`.

**Cadence law.** `retained-progress-turn-bound` includes `cadence.json`, which is not in the repository (not in any commit I found), so the crate `semio-plugin-tests-14-2` cannot compile today. The patch adds the file with its schema and SQLite oracle. It also gives the law's work changing previews and a changing saved state; with identical pages the new rule would publish only one. The expected figures (2, 128, 18) are derived by reading, not from a run.

## Test batches, unpatched and patched

`run-rustB-batches.sh unpatched`, then, with the eleven patches applied, `run-rustB-batches.sh patched`. Outputs: `🗑️generated/rustB-<label>-<batch>.txt`, exit codes in `rustB-<label>-batches.txt`. I do not apply the patches.

The six norm batches compile none of the new framework laws and, by my count, have the same number of tests before and after. I therefore added seven batches for the shared crates that the patches change.

| Batch | Workspace | Unpatched | Patched |
| --- | --- | --- | --- |
| compliance | norm | 147 | 147 |
| tables | norm | 0 | 0 |
| scene | norm | 274 | 274 |
| surface-a | norm | 157 | 157 |
| surface-b | norm | 183 | 183 |
| surface-c | norm | 216 | 216 |
| shared-value | framework | 211 | 217 |
| shared-job | framework | 296 (1 ignored) | 301 (1 ignored) |
| shared-json | framework | 48 | 49 |
| shared-command | repository root | 23 | 25 |
| shared-plugin-cadence | repository root | does not compile (41 counted) | 41 |
| shared-plugin-progress | repository root | 57 | 58 |
| shared-xlsx | xlsx | 0 (compile only) | 0 |

One file of new effect laws is mounted by two crates, so its three tests count twice.

My earlier counts missed `async_test`; these are corrected. The numbers are a static count of test attributes along each crate's module tree (`count-rustB-tests.py`; add an overlay folder to count a patched copy). Tests behind a feature or target switch are included, and a macro that generates tests counts once. So a run may report a different total: compare unpatched with patched, per crate. The live tree changes under other sessions, so rerun the count on the day.

Not in these batches: the DIN 4108 editor and inference crates, which the patches also change. The DIN 4108 session runs those.

## Compliance batch, unpatched: 140 passed, 2 failed (2026-12-22)

Both are real code faults. Neither is an outdated fixture, and patches 12 to 15 do not fix them. No expected value changes. Fix: `compliance-verdicts.patch` (not applied, not compiled; `patch -F0` dry run on the live files passes).

1. `check_report_value_round_trip_matches_fixture`: the only difference is `"evidenceOnly": false` on all four checks. `CheckResult.evidence_only` has the serde rule "omit when false" but no `#[value(...)]` rule, so the framework's own JSON encoder writes it and serde does not. The shared contract says it is omitted when false. Fix: the same rule for the value derive.
2. `detached_jobs_share_the_revision_owner_without_cloning_the_document`: the document was cloned 3 times, once per revision. The session already owns it in an `Arc`, but `shared_value_tree` copies it to key its cache. Fix: `owned_value_tree(&Arc<D>)` keeps that owner; other readers are unchanged. This needs `Sync` on `UnitSource::Document` and `NormFamily::Document` (a background job already requires it).

## Reported utilisation (`reported-utilisation.patch`, NOT applied)

Shared patch: `CheckResult::rated_utilisation`, `reported_utilisation` (Rust, TS, Python), vectors `🚦️verdict-order/🧫️fixtures/📶️reported-utilisation`, `UtilisationBinding.ratio` optional (Rust, TS, GraphQL, proto), shared viewport/description/live-region consumers. Checked: applies with `-F0`, rustfmt parses, Python twin passes the vectors. Not compiled, TS test not run.

Per-norm follow-ups, one patch each, to go live in the same step as the shared one: `reported-utilisation-{en1990,en1991,en1992,en1993,en1994,en1995,en1996,en1997,en1998,en1999,din4108,din16798,vdi3805}.patch` (all apply with `-F0` to the tree of 2026-12-22 ~09:45, rustfmt parses, none compiled). They remove the five local filters: en1990 (`carries_utilisation`, outline filter), en1994 and en1995 (case diagrams filter by `rated_utilisation()`), din4108 and din16798 (`check_line` prints the rated ratio, so a ratio of 0 is now shown). en1990 changes its oracle `worst_first` in the scene tests accordingly. din18599, iso16757 need no edit as far as search shows; the compiler decides at go-live.

## Tooling proposal (filed as blocker g1-m08-641)

A cargo run waiting for memory already holds one of the four lanes (EN 1993 check, pid 3928, >35 min queued, lane p93ecc claimed, no child process; a fifth lane is refused "host-free"). Claim the lane only once capacity is granted.

## Go-live 2026-12-22

- 10:45:04 all 14 utilisation patches applied (57 files, `-F0`); 10:50 coordinator fixed `viewport3d/📷️camera` (`total_cmp` on the optional ratio); case added in the viewport3d unit tests.
- 10:59:17 norm part of `compliance-twins-and-string-lengths.patch` applied (9 files; saved as `compliance-twins-and-string-lengths-norm-part.patch`); the five repo twin-projection files stay with the tooling slot. EN 1998 TypeScript twin shows generator drift until then.
- Further f64 uses fixed: live-acceptance slider law, accessibility test helper.
- New test: `🖥️app-surface/🧾️evidence-draft/🧪️tests/🔬️unit` (both languages, empty record, saved path and argument; `serde_json` oracle).
- `🚦️verdict-order` bun test 14 pass, Python twin 4 pass (before the twins patch).
- Removed the unreached wrapper `🖼️visual-chrome/🧪️tests/🖐️handcrafted-workspace/🦀️.rs` (its tests run as unit tests).
- Compliance after the go-live (run by twinJ, log `.cache/f/runs/20261222T102548131Z-77937-2acqo2/output.log`): exit 0, 146 passed, 0 failed, 0 ignored; 151 static tests of which 5 are macro templates, so none is missing; the reported-utilisation vector law ran.

## Shared verdicts from the frozen run (22 Dec 21:55: 634 passed, 25 failed) and fixes, unverified

18 of the 25 are the missing `.venv` of the frozen tree. The 7 real ones:

| Test | Outdated | Evidence | Change |
|---|---|---|---|
| `evaluation_read_preserves_the_original_store_lease` | test | `try_release_aliased` (f2585a4f, 09-22) frees the slot on return when the root is held outside the registry, which the test does; no lease leaks | accept a freed slot; require an empty registry and one `Arc` owner |
| `omitted_inspection_evidence_...both_locales` | test | one `TreeWindows` is one panel body; the test rendered two bodies on one ledger. No user-visible duplicate | one ledger per render |
| `catalogue_design_case_rows_...` | test | stale offset clamps to `total - rows` (b4bf1a54, 10-13); 8 rows of 4 entries cannot start at 2 | request 2 rows |
| `trace_case_action_matches_browser_payload_...` | test | a catalogue row is a closed windowed item (0aa75758, 12-11) and builds children only when open | open the row; fresh ledger for the preview |
| `a_secondary_click_on_an_outliner_row_...` | test | focus addresses a check by id since 4061a9d1 (12-06) | expect `id: c4` |
| `entity_positions_follow_the_json_integer_contract` | **code** | paste `at: -1` became 0; the editor bridge did the same for `at` and for `moveEntity.to` | shared `position_arg`; both refuse |
| `hourly_comfort_draft_...` | test | the draft is a `text-editor@1` scene; its labels and arguments sit in the document bytes | assert on the document |

## Framework value/job tests

- shared-value (tests): calls and cursor impls lacked the `body` argument; one declaration order (E0597).
- shared-job (tests): clock laws vs one refused backward reading then rebase (5176def1, 11-28); effect deadline vs strided clock (same); decoder admission 5 -> 7 paid steps, source birth split into prepare/backing/publish (8fdb3e10, 11-10); narrowed retirement quote paged to the grant (50ff1ecf, 11-08); close loops read the identity of a retired context (loops 11-06 after `identity=None` 10-14).
- shared-job open: receiving grant refusal, deadline resume, contiguous bytes, actor wire receipt and treasury figures.

## Framework job/actor batch of 22/23 Dec (283 passed, 17 failed, 1 ignored) and the edits after it

Nothing below is verified by a run yet. A law counts as TEST only with the commit that changed the behaviour on purpose.

| Law | Verdict | Evidence | State |
| --- | --- | --- | --- |
| shared-value: missing `body` argument, cursor signatures | test | 50ff1ecf (11-08) added `body` to `close_into` | edited |
| decoder admission 5 steps | test | 8fdb3e10 (11-10) split the source birth | verified (passes) |
| clock laws, effect deadline | test | 5176def1 (11-28) strided clock refuses one backward reading | verified (pass) |
| actor epoch law ready at epoch 4 | test | 8fdb3e10: root, payload, prepare, backing, publish, ready = 6; the fixture epochs 7 and 9 already assume it | edited |
| actor source birth keeps cancel/payload until backing | test | 8fdb3e10: prepare moves both parents, backing is its own stage | edited |
| actor admission phases report no copied bytes | test | 8fdb3e10: the three source stages copy; each phase now expects its stage's quoted copy bytes | edited |
| narrowed-turn close must not fit | test | 50ff1ecf (11-08) pages `selected_demand` to the body; the law now quotes with the wide body and runs on the narrowed turn | edited |
| contiguous appends under an items=1 grant | test | d9a463a0 (12-21) added the law; a settled construction needs more than one item, so it never passed | edited |
| contiguous birth/take after a settled admission | code | d9a463a0 quoted the leftover binding before the backing; `take_into` called `reset_step`, which cannot clear a binding, forever | fixed |
| refusal "renewed work" allocates | code | 95907161 (12-17) added a formatted debug message to a refusal | fixed |
| receiving retirement-after-cancel: demand 2048 > share 2000 | open | the law now quotes its demand as floor (508f457f, 11-22, `covering_receiving_quote`), but who spends the 96 B before the call is not known; a trace runs with the job rerun | open |
| actor wire receipt | open | see below | open |
| 4 actor decoder laws, deadline resume | open | | open |

### Actor wire receipt: proposed contract

The law asks for a turn whose physical copies exceed the turn grant and whose receipt is still accepted. `OriginalActorCall::receipt()` is `input.return_original(receipt_spent)`, which refuses any `receipt_spent` above the grant, and `receipt_spent` is the physical total. Both cannot hold, so the law never passed.

A caller needs a receipt, not a refusal: the call has already run, and the redeemed bytes were debited in the turn that preissued the return. Proposal: `receipt_spent` is the fresh debit (physical minus the reserved redemption of this call), and a separate field on `OriginalActorCall` carries the redemption for observers. The law then asserts `receipt_spent + redeemed > grant` and an accepted receipt, as its SQLite oracle already computes (`fresh = physical - reserved`).

Callers that forward `receipt_spent` and need no change: the wake root (`plugin/host/wake/root`), the reactor call bridge and its WIT exports, the wgpu kernel pool actor source and native caller, the bootstrap receipt. Not implemented; the law stays.

## Fallback if the live tree breaks again: the 18 shared packages on the frozen framework (prepared, read only)

- Live versus `~/norm-frozen` in the 18 packages (409 source, manifest and JSON files): exactly 8 files differ, all of them the 7 fixes. Under `📇️registry/🧬️contract/🖥️app-surface`: `⌨️command-args-and-dispatch/{🦀️.rs,🧪️tests/🔬️unit/🦀️.rs}`, `🏭️command-and-tool-job-macros/🦀️.rs`, `🗂️design-case-surface/✏️case-edits/🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`, `🧰️entity-editing/🧪️tests/🦀️.rs`, `🧵️retained-commands/📸️evaluation-read/🧪️tests/🦀️.rs`, `🪟️visual-windows/🧾️properties/🧪️tests/🔬️unit/🦀️.rs`.
- The fixes should compile there (by reading, not by a build): the framework items they use (`TreeWindows::unhosted`/`for_body` with the same signatures, `TreeWindowRequest`, `TREE_WINDOW_PATH_SEPARATOR`, `Fault`, `FaultCode`) exist in the frozen framework.
- Overlaying them means writing 8 files somewhere. Writing into `~/norm-frozen` invalidates cached units for all norms; a second copy of the tree is a new lane and disk has 13 GB. Coordinator's decision needed before either.

### Overlay script (waits for the coordinator's go)

`norm-frozen-apply-rustB.py` (`--check` verifies only). It refuses while any process uses `~/norm-frozen`, requires that the 18 packages differ in exactly the 8 files, saves the old ones to `~/norm-frozen-backup-rustB/` (restore = copy back), copies with new time stamps, checks that nothing differs afterwards and prints the test command.

Compiled again: only two of the 8 files are library sources, `command-args-and-dispatch` (package `app-surface-live-core`) and `command-and-tool-job-macros` (package `app-surface-live-editor`); the other six are tests. The changed macro `norm_command_from_action!` is expanded only by the 15 editor crates, none of them among the 18, so a mistake in it shows only when an editor compiles: the script prints a library check, a check of the EN 1995 editor and then the batch, and `--restore` takes the overlay back. Both libraries sit below `app-surface`, which has 76 direct and 881 transitive dependents of the 1,100 norm packages, in all 15 norms (per norm 19 to 184; 577 of them mutation crates, then scene 46, diff 35, mutations 31, checks 29, editor, inferences and io 25 each).

## State on 23 Dec 03:00

- Frozen tree: the overlay is applied (old files in `~/norm-frozen-backup-rustB`). The EN 1995 editor build finished every norm library, including `app-surface-live-core`, `app-surface-live-editor` and `app-surface`, and stopped in `en1995-schema-timber` (2x E0618, not from the overlay). The changed macro is therefore still unproven; EN 1996 test-large proves it.
- Batches waiting for a slot, both with `--features semio-framework-value/testkit`: `run-rustB-frozen-shared.sh` (18 shared packages), then `run-rustB-job.sh` (job and actor).
- Not done: the receiving law (who spends the 96 B), the 4 decoder laws and the construction resume all need a run with traces to diagnose (two temporary probes are in place: job context `🛬️owned`, job receiving `🎟️native-turn`). The approved wire receipt contract is not implemented: it changes 47 struct literals in 4 files (actor context, reactor call and receipt, wgpu native caller), and the reservation-side check needs a held-reservation figure that the return stock does not expose yet; both belong in a slot where the change can be compiled.

## Run scripts of my two batches, 23 December (not run)

- Shared norm packages (`run-rustB-frozen-shared.sh`): frozen tree, `--store=shared --configuration=prototype`, `semio-framework-value/testkit`, lock fitted as in `norm-frozen-build.sh`. It stays on the `📕️norm` workspace manifest (the packages are members only there). No setting pins a lane was found; the broker picks it, so the first lines of the output have to name `p871e8`.
- Count by lock closure and by package names in the `p871e8` log: 18 own packages (libraries and test targets); 13 other names not seen there, all platform-conditional crates that macOS does not build. So 18, if feature unification of the `📕️norm` workspace matches the per-norm workspace (not verifiable without a build).
- Job and actor (`run-rustB-job.sh`): has to stay on the live tree, because it tests framework edits the frozen tree does not have, and writing them there would invalidate the warm units of every norm. Feature already `testkit`. Upper bound: 247 packages (166 workspace crates, 81 registry crates of which 48 names are not in `p871e8`).

## Shared norm batch result, 23 December 05:19

`run-rustB-frozen-shared.sh`, lane `p871e8`, about 8 minutes: 28 test targets, 658 passed, 1 failed, 0 ignored, no arena registration error. Output `🗑️generated/rustB-frozen-shared-norm.txt`.

The failure, `entity_positions_follow_the_json_integer_contract`, was real: `move_arg` still accepted `to: 1.5` and truncated it. Fixed in the live `⌨️command-args-and-dispatch/🦀️.rs` through `position_arg` and `move_target`. Not compiled; the frozen tree does not have it yet.

## Strict index and position contract, shared batch (2026-12-23, 05:33-05:38)

- `run-rustB-frozen-live-core.sh` (frozen tree, lane p871e8, 18 packages, testkit): 28 targets, 661 passed, 0 failed, 0 ignored, exit 0. Raw output `🗑️generated/rustB-frozen-live-core.txt`.
- Green includes `entity_positions_follow_the_json_integer_contract`, `entity_indexes_follow_the_json_integer_contract_and_default_to_the_first_row`, `a_move_step_is_one_row_up_or_down_and_nothing_else`.
- Not proven by this run: the current `norm.editor.invalid-position` bridges in the command and tool job macro, which only editor builds expand.
- A first attempt with only `-p …live-core` was stopped: it changes feature unification and rebuilds the framework. Rule in the run script headers: never narrow the `-p` list, only the test filter.

## Read-only compile audit of the norm crates (2026-12-23)

- `node rustB-audit.mjs <norm>…` (about 30 s for three norms, no build): module files, paths and imports, undeclared crates, trait members, arity, struct fields. Not types or borrows. Memory limits one call to about five norms. `RUSTB_SHARED=live`, `RUSTB_OVERLAY=<patched copy>` select the shared sources.
- Calibrated on the compiled EN 1995 and EN 1996.
- Fixed live: din4108 (receiving testkit import and dev-dependency, lock), iso16757 (3), en1991 (oracle_driver self import), en1992 (check_entity_cases passes d), en1993 (ladder_of report argument), din16798 (NormEdit, ToValue imports), checks-window tests settle first (din4108, en1990, en1991, en1994, en1997, vdi3805).
- Open, ISO 16757: `uses_claimed_completion`/`step_with_completion` are no members of `ArtifactCommandWork`; `StepSessionDelivery` is in an unmounted stdio module.
- All 15 norms against live shared code: no finding left beyond the two above (iso16757 outside this list's resolver reach is listed there). With group B applied in a scratch copy: one new fault, EN 1999 `🧱️members/🦀️.rs` does not import `WeldDirection`, which the weld patch makes `connection-checks` use (the patch adds the import to `checks/🦀️.rs`, its earlier home).

## Read-only audits of 23 December (repo binary and wasm32 components)

- Repo binary, group A copy `~/typecheck-a` (460 crates): two compile faults (resident-client `use` of a renamed dependency; half-landed `scheduler::prepare` call in the cargo session) and one missing test module. All three fixed by a78 in the copy and `live-compile-fixes.patch`; rechecked 07:07, no hit.
- Five norm components for `wasm32-wasip2`, live plus group B (`rustB-audit.mjs` with `RUSTB_TARGET`, 1,692 crates in the closure, cfg attributes, target dependencies and features resolved), compared with the same run for the host target: 50 wasm-only reports, all method-name reports; the ones naming project code are in the wasm export bridge and match their definitions. No hit.
- Not judged: types, borrows, trait bounds, macro expansions (the wasm export bridge is only compiled for `wasm32`, so type errors there stay possible), and four files the parser cannot read: replication `🎮️mutation/🧳️retained`, plugin `📬️publication/🏃️mounted-run-and-pump`, plugin `🔄️reprojection-turns-and-base-watch`, 3d brep `📥️original-obj`. `wasm32-unknown-unknown` release jobs were not audited.

## Inverses and value bounds (23 December, by reading)

Rule: the inverse of an accepted edit must be accepted, also when it restores an invalid old value.

- **Undo, redo, history edits and transaction abort in the app do not run any bounds check on an inverse.** `undo_lane_position` commits a `Revert` transition and the state is taken from the prefix snapshot or a re-fold of the remaining forward operations (`adopt_tail_step`, `abort_open_transaction`, group undo through `ArtifactStore`). No code applies `edit.inverse` or an envelope's inverse to a document. Repairing an old invalid value can be undone today, also with EN 1996's patch.
- **The inverse as a mutation is refused:** `inverse(base)` returns the same kind with the old value, and `diff` checks it like any edit. That reaches the law report (`store/📑️mutation-report`) and tests, not the user.
- **The shared code decides no bounds** (only each mutation's `diff` does), so there is no shared fix. Kinds that already refuse a bounded value in live, before EN 1996's patch: DIN 18599 21, EN 1997 10, VDI 3805 3, DIN 4108 3, EN 1992 2, ISO 16757 1, EN 1994 1, EN 1995 1, EN 1999 1 (pattern search, lower bound). EN 1996's patch adds 65 change and 12 insert kinds.
- **To make the inverse object itself acceptable in all norms** the bounds have to move from `diff` to where an edit is authored (command or tool input), with `diff` accepting every finite value and the check reporting the input error. That changes mutation behaviour in ten norms and contradicts EN 1996's "the edit should refuse it"; a coordinator decision.

## Run scripts prepared (not run)

- `run-rustB-job.sh`: job and actor packages; then the receiving law, the actor decoder laws and construction resume again from the same binaries with `SEMIO_RUNTIME_DIAGNOSTICS=1`, output `🗑️generated/rustB-job-trace.txt`. No probes in the live tree.
- `run-rustB-wasm-check.sh`: after group B; `check` for the five norm components (`wasm32-wasip2`) and the four crates of the `wasm32-unknown-unknown` release jobs.

## 2026-12-23: read-only audit, loop bounds, design cases, status words

Group B patches, none compiled here (all are steps of `build-pause.ts`): `stack-fallback-keys`, `arena-built-pages`, `clamp-guards`, `loop-bounds` (on top of `clamp-guards`), `design-case-out-of-range` (on top of the design-case cut), `status-words`.

`rustB-audit.mjs`: books its own capacity, one run at a time, keeps live results in `🗑️generated/rustB-audit-results/`; new rules for trait scope, names behind glob imports, test-only crate roots written as `#![cfg(test)]`; hints for `clamp` order and untyped closures. `rustB-audit-watch.mjs` refreshes the live results (stopped for the end-state audit; start with `node`, stop with a file `stop` in the results folder).

End-state audit (all 96 steps) of the 15 norms: no real finding; shared norm-plugin crates: no real finding.

Rule for design cases: an input outside its declared range is not calculated; no existing row changes. Inputs without a declared range are unprotected; `rustB-driving-inputs.mjs` lists those that drive loops (not run to completion yet).

## 2026-12-23, after the build pause tree

- Audit of a78-final/tree: EN 1994, EN 1997, EN 1998 0 findings; shared crates no real finding. Not judged: the two EN 1998 `model-range` test files (parser errors).
- `rustB-audit.mjs`: a failed re-export is no longer "unknown"; a path that cannot be followed and whose last name is declared nowhere is a finding; every norm line counts what was not judged; three seeded controls run first and no count is printed if one fails. Noise of the new rule on real norms is not measured yet.
- Rule 6 list: `design-case-driving-inputs-2026-12-23.md`.

## EN 1990 receiving closes and compile-slip check (2026-12-23, by reading only)

- `native_receiving_tests` (bridge SLS closes after 3 and 64 steps): `OriginalWorkFixture::retire_receiver` closed the receiver under the caller's Work, so the matcher's resident acknowledgement, bound to the decoder's Work, was refused. The sourced branch of `retire_through` (plugin testing caller `👷️work`) now calls `retired_native`, as production does. Live and frozen; not compiled or run.
- Reader `rustB-slips.mjs` (missing crate dependency, missing struct field, missing re-export, changed arity), planted faults all found. Macro-generated methods are not judged; 16 files are not parsed whole; `extern crate self as X` is not followed (its `value-paged` findings are false).
- Frozen: only `En1998Diff` test literals lack `stated_zeros` (already right in live), and one unbuilt replication test has a stale `preflight_demand` impl.
- Live, during an ongoing split (files changed up to 16:08): 47 `mod` declarations without a file, 7 dependencies without a manifest (brep, step, mesh engine and others), plus unverified name and arity findings in neural engine, store history, command and plugin instance. A copy of live taken then would not build.
- Live, certain: ISO 16757 `delivery.rs` still passes `StepWriteSource.solid` (now `solids`); `semio-os-channel-archive` used `semio_framework_replication_ids` without the dependency (added to its `Cargo.toml` and `Cargo.lock`).

## Methods removed or re-signed by groups b and c1 (2026-12-23, by reading)

`rustB-methods.mjs <tree> <undo>…` pairs each patched file's before and after, lists methods of `impl` and `trait` blocks that did not come back, per norm, and searches the calls. Proof: with `DROP=Case::gamma_m` it lists the EN 1996 calls of that method.
Norms not compiled yet: no certain find. Changed methods with calls looked at: EN 1997 `Case::{gamma_w,factors,upl,series}` (now `Result`; every call uses `?` or `expect`) and `Case::count` (every call has the new two arguments), DIN 4108 `VentilatedRoof::evaluate` (the hits are the free function `inferences::evaluate`).
Not covered: free functions, fields, methods made by macros, patches outside the two undo folders.

## Mutation leaves against the derive rules (2026-12-23, by reading)

`rustB-leaves.py <tree> [framework-tree]` repeats the compile-time checks of `MutationLeaf` and `Mutations`: source and descriptor owner, descriptor fields and enums, payload schema and its referenced documents, inverse rows, leaf under its aggregate's mutation root, variant, semantic kind and verb, unique kind, owner, opcode and binary tag, order list, `retire_cold`. 2863 leaves, 394 aggregates. The six tank shell leaves get their `SEMANTICS` from a macro and were read by hand (kinds and verbs right).
- `~/norm-frozen` (before the fix): 6 EN 1998 descriptors with a doubled folder name in `owner` (`change-assessment-retrofit-{source,ult-rad,yield-rad}`, `change-building-{analysis-method,structural-model}`, `change-tie-beam-displacement-limit-source`) and `binaryTag` 385 twice in `En1998Mutation` (`ChangeTieBeamDisplacementLimitSource`, `ChangeStatedZero`).
- Live, and live norms against the frozen framework: no finding in any of the 15 norms.
Not covered: the compiled input declarations (they record refusals, they do not fail the build) and hot values hidden behind type aliases of other crates.

## rustB: overflow of cast and count arithmetic (2026-12-23)

Search: scanner over live and `~/norm-frozen` for casts to integers followed by `+ - *`, such variables, integer document fields, and `with_capacity` / `vec![..; n]`. Proof: it finds EN 1998 `🎬️scene/🏢️buildings/🦀️.rs:46` in the frozen copy. Every candidate was read against the guards of its norm. EN 1998 excluded (fixed by its session).

Fixed in live (shared, to be copied): `📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧊️viewport3d/🧮️mesh/🦀️.rs` `scan_segments`, i64 `+ 1` and `first + 400` now saturate. Not compiled.

Sent to the norm sessions:
- EN 1995: `🎬️scene/🧱️entities/🗂️rows/🧩️special/🦀️.rs:167` and `🧩️cases/🦀️.rs:366`, unbounded case length, `as usize + 1`.
- EN 1992: `🎬️scene/🏛️members/🦀️.rs:352` (`as u32 + 1`); `✏️editor/.../🖐️signature/🦀️.rs:76` (`count + 1`); `🎬️scene/🧱️foundation/🧱️reinforcement/🦀️.rs:75` (allocation by bar count); `🎬️scene/🕳️punching/🦀️.rs:182` (one entity per stud).

No hit (bounded or guarded): EN 1993 (`model_range::*_holds`), EN 1994 (width/spacing ratio and grids clamped), EN 1996 (`widest > limit`, saturating), EN 1997 (`MAX_CELLS`), EN 1999 (`group_is_covered`), DIN 18599 (hours come from a static table), DIN 4108, DIN 16798, EN 1991, VDI 3805, ISO 16757.

Not of this kind, noted: EN 1990 rail dynamics loops over unbounded `coaches` and `duration / dt` steps (long run, no overflow).

## rustB: shortened counts and raw editor arithmetic (2026-12-23)

Note on the overflow section: of the four EN 1992 finds only the signature window was real; the other three are behind `drawable`, which removes refused rows before drawing. I had not looked for it.

Read, not run. Silent or misstated caps, sent to the norm sessions:

| Norm | Finds | What |
| --- | --- | --- |
| EN 1992 | 1 | crack-pattern diagram, 40 lines |
| EN 1993 | 2 | 12 restraints, 8 anchors |
| EN 1994 | 3 | 40 hogging bars, transverse spacing shown raised, 2000 studs |
| EN 1995 | 4 | 60 deck laminations, 120 persons, 40 deck bars, 8 spacer levels |
| EN 1997 | 1 | 8 layer lines |
| EN 1998 | 1 | 120 hoops |
| EN 1999 | 1 | 12 restraints |

No find: EN 1990, EN 1991, EN 1996, DIN 4108, DIN 16798, DIN 18599, VDI 3805, ISO 16757.

Not counted: schematic glyphs or sampling that claim no count (glulam lamellae, sheeting ribs, tick marks, slip arrows, trace down-sampling, tower mode shapes, shell waves with a stated window).

Editor windows and gestures: no new find. Gestures exist in EN 1992, EN 1993 (both use `checked_add` now) and EN 1994 (no count arithmetic).

## rustB: cut lists in handwritten windows (2026-12-23)

Read, not run. EN 1998 excluded (fixed by its session). Sent to the norm sessions:

| Norm | Finds | Cut (limit) | Own example exceeds it |
| --- | --- | --- | --- |
| DIN 16798 | 2 | verifications per room (4), room groups (12) | yes, verifications (11 checks) |
| DIN 18599 | 1 | checks per zone (3) | yes |
| DIN 4108 | 4 | windows (8), bridge edit rows (12), layers in two windows (8) | no |
| EN 1990 | 3 | action lists (14/9/14/8), members (4), spectrum bins (6) | no |
| EN 1997 | 5 | layers (12), footings (4), walls (3), checks per footing (6) and wall (8) | no (read from the fixtures) |
| EN 1996 | 1 | first load case only | no |

No find: EN 1991 (every cut uses its `shown` helper), EN 1992, EN 1993, EN 1994, EN 1995, EN 1999, VDI 3805, ISO 16757 (says how many are not listed).

Shared, proposed to the coordinator, not edited:
1. Move EN 1991 `shown(cx, title, cap, total)` (`🖐️handcrafted/🦀️.rs:31`) into `📇️registry/🧬️contract/🖥️app-surface/🧾️panels/🖐️handcrafted-signature/🦀️.rs`, EN and DE, so every norm words the note the same. `render_signature_window` puts group rows into the panel tree without a window, so removing cuts there is not automatic.
2. `🧊️viewport3d/🏷️overlays/🦀️.rs:156` and `🫧️lane-overlays/🦀️.rs:144` truncate 3D annotations at `WORLD3D_ANNOTATIONS_MAX` (512) without a note; keep one place for "Shows 511 of N annotations."

## Refusal texts without German text or without a named input (2026-12-23)

Full list with file, line and drafted German: `rustB-refusal-texts-2026-12-23.md`. Method: static read of every literal raised directly by `Err`, `ok_or`, `gate`, `Refusal::*`, looked up with a Python copy of the 181 rules. Nothing was compiled or run in Rust, so counts are distinct literals, not observed rows; texts built away from those sites can be missed.

| Norm | No rule (English in German UI) | of these both languages in one string | German but no input named |
|---|---|---|---|
| EN 1993 | 103 | 3 | 0 |
| EN 1996 | 6 | 0 | 3 |
| EN 1998 | 54 | 16 | 0 |
| EN 1990 | 12 | 0 | 14 |
| EN 1991 | 23 | 0 | 27 |
| EN 1992 | 8 | 1 | 20 (all its rows target the case, never an input) |
| EN 1995 | 4 | 0 | 6 (only `missing input` names a field) |
| EN 1997 | 3 | 0 | 44 (remedy always targets the case) |

No string refusals: EN 1999, DIN 4108, DIN 16798, DIN 18599, VDI 3805 (typed or bilingual already). EN 1994 not rechecked (fixed by its session). ISO 16757 does not use the table, but puts English or Rust-debug error text into German rows at `⚖️checks/📈️part1/🎯️selection-and-bim-checks:327`, `📐️part2:153,357`, `🔄️part5:41 ({error:?}),392,433,698`.

Reachability: `unknown ...` texts guard choice inputs and need a document holding a value outside the choices; `no tightness limit` is an internal invariant. EN 1993 `thermal-plate` errors are replaced by a bilingual text and are not counted.

### Shared way

- A. EN 1994's law as a shared helper over `CaseCatalogue` (about 40 lines, one call per catalogue norm), then about 180 new table rules. Cheap to start. It only reaches refusals that changing one input of a seed case can trigger, and a rule without a `{}` hole can never name a field unless the key is written into the user text.
- B. Typed refusal in the compliance crate: `Refusal { code, fields, en, de }`, `Result<_, Refusal>`, shared constructors for the common cases (missing, positive, not negative, unknown choice); delete `RULES`, `capture`, `german_params`, `explain_reason`. Missing German or field becomes a compile error at every site. Cost: about 620 error sites and up to 320 signature lines in 8 norms, one norm at a time, after live builds again and the frozen framework is lifted.
- Recommendation: B. Keep the law test as well, to check the named fields are declared rows.

## Typed refusals, prepared (2026-12-23)

Not applied, not compiled. `rustB-refusal-1-shared.patch`, `-2-en1996.patch`, `-3-remove-table.patch`, `rustB-refusal-apply.py`, guide and estimate in `refusal-type-guide-2026-12-23.md`. Built against `~/norm-frozen`. The hold message went to the nine norm sessions.

## Sentence fixes and whole-number inputs (23 Dec)

- In live: the refusal sentence cuts the list note from labels and fills placeholders in one pass; typed text goes through `{value}` (`Refusal::with_value`). Patch 2 (EN 1996) was regenerated to match. 10 module tests pass with rustc against stubs.
- Not in live: `rustB-whole-numbers.patch`, sha256 `e13575c5c04df479cd6319ad9c2a1c8c264b134d2142964a822bc9d0f5c60574` (30 files, made by `rustB-whole.py`, dry run on live is clean). `InputSpec.whole`, schema and twins, 60 count and class rows, fraction refused in the design case and in `coerce_like`, remedy counts rounded only towards their limit. Not compiled; the oracle and the rustfmt parse were run.
- afda items that are not an `InputSpec`: EN 1993 bolt diameter already looks up standard sizes without rounding; EN 1998 `bridges[].importanceClass` is a document field typed as number; ISO 16757 has no input vocabulary.
- Open: the EN 1998 vocabulary has a number row without `unit`, so the design-case oracle fails on it (before and after the patch). Whether the UI number control rounds a typed fraction before `coerce_like` sees it was not checked.

## Fields that do not exist (23 Dec, 17:42)

`rustB-fields.py <norm> ...` reads the sources without compiling: it types receivers where it can and reports undeclared fields in accesses and struct literals. Proof: with line 1276 of EN 1996's scene test set back to `.detail` it reports `.detail is no field of SceneEntity`. Run on DIN 18599, EN 1999, 1991, 1997, 1992, 1993, DIN 16798, VDI 3805, ISO 16757 and EN 1995; the finds on the shared types and the doubtful ones on local types were read by hand, the rest (same-named structs, enum variants) judged by type name. Two certain slips, fixed in live: EN 1992 `input-bounds` `g.f_p01k` to `g.f_p0_1k`; EN 1993 `special-wiring` `a.n` to `a.action.n`. No slip found on shared types. It cannot type every receiver (closures, generics, macros), so a wrong field that another struct declares can still slip through.

## Constructors, both annexes, multipleOf, yes/no (23 Dec, 17:50)

- In live: `Refusal::missing_all`, `not_finite`, `row_form` (11 module tests pass with rustc against stubs); the shared refusal law runs under both annexes.
- In live: `multipleOf` in the norm wire readers (`NormWireBounds`), in `norm-ts-twins.ts` and in the three EN 1998 importance-class readers; new `📇️registry/🧬️contract/🧪️tests/🔬️unit/🟦️.ts` passes under `node --test`.
- Not in live: `rustB-yes-no.patch`, sha256 `40a1496992bfe6e9c7252104646cf61393282eac6a54c5d53266478242b7b804` (made by `rustB-yesno.py`). `InputSpec.yes_no`, 62 rows of six norms, anything but 0 and 1 refused in both languages. Dry run on live is clean, the oracle accepts all vocabularies except EN 1998 (known `unit` gap). Not compiled.

## design-case compile fix (23 Dec)

DIN 18599 run 5: my whole-number and yes/no arms used `crate::Refusal`, which lives above the design-case crate. The words (`WHOLE_NUMBER`, `YES_NO`, `inline_label`) now live in `design_case` and `Refusal` takes them from there. Changed in live and `~/norm-frozen`.

## Marked inputs audit (23 Dec, 18:05)

Uses of every whole and yes/no key were read for EN 1994, 1996, 1998, 1990, 1995, 1997, 1991; no further key that names a measured quantity was found (EN 1992 `m` was fixed by its session). `rei` (unit min) lost its mark, the EN 1996 own check still refuses a fraction. Lasting check: `assert_marked_inputs_are_counts_or_answers` in the shared law (called by the refusal law) and `check_marks` in the design-case oracle (unit one, scope where a key is shared, demo values). Example and demo values pass the oracle. Live and `~/norm-frozen`. Not compiled.

## Removal of the old reason table (23 Dec)

`rustB-refusal-3-remove-table.patch` applies cleanly to live. Callers left: EN 1993 `📇️catalogue/🦀️.rs:129` (`refused::<En1993Cases>`) and the EN 1991 test `🗣️german-reasons/🦀️.rs` (`explain_reason`). Apply after both are gone.

## Ids of new rows (23 Dec)

Read all sites that number a new row or item. Safe (they skip ids in use): default-row (`seeded_row`), insert tool, DIN 18599 scene, EN 1999 (web stiffener, weld run), ISO 16757 and VDI 3805 edit rules, EN 1992 and EN 1994 signature windows, EN 1995 `free_id`. One fault: EN 1998 accelerogram remedy `<building>-record-<n>` used the count; fixed in live and `~/norm-frozen`.

Proposed shared helper, in the compliance crate (below schema, app and norm crates), replacing those ten copies:

```rust
/// 🆔️ The first of `<prefix><n>`, from `count + 1` on, that `taken` does not hold.
pub fn first_free_id<'i>(prefix: &str, count: usize, taken: impl IntoIterator<Item = &'i str>) -> String
```

## Patches between the small and the large runs

- `annotation-cap.patch`: a full 3D annotation layer says in EN and DE how many are left out; live grips and the basis note stay. New test in the lane-overlays unit tests.
- `viewer-scene-selection.patch`: `view_picked_scene` (macro argument `picked_scene`) gives the viewer model the selection; EN 1996 (load case, `chosen_load_case` moved to the scene crate) and EN 1990 (combination of the selected check). New EN 1996 viewer test.

Both dry-run clean on live and parse with rustfmt; neither is compiled.

## Removal of the old reason table and of stale files (23 Dec)

`rustB-refusal-3-remove-table.patch` applied to live; the two emptied files deleted. The gate-reason check left the i18n-sinks twin (no literal gate reasons remain; twin passes). `norm-shared-sync.py` removes shared files live no longer has (`--dry` lists only); dry run named exactly the two reason files.

## Flags and counts without a mark (23 Dec)

Read: evaluator comparisons with 0 / 0.5 / 1, casts and rounding, count labels. Comparisons of physical quantities with 0 ("0 = none") are not flags. EN 1997 `v_known` is a value, not a flag.
Marked: EN 1995 `o1`..`o9` yes/no (layer orientation, labels say "(1) ... (0)"); EN 1997 `row` whole, `cells` whole in the JSON (the Rust table already had it). EN 1990, 1991, 1992, 1993, 1994, 1996, 1998: none (EN 1991 `deck_type`, `lane`, `zone` are refused by `whole()`).

## Static name check (rustB-names.py)

Reading only, no cargo: every crate of the norm plugin, `#[path]` mounts and `include!` followed, each crate its own case, `lib` and `[[test]]` targets. Run: `repo capacity run --memory=900 --cpu=1 -- /usr/bin/python3 -I <ticket>/rustB-names.py [path parts]`.

Calibration (with `--before FILE OLD NEW`): import removed from the EN 1999 lengths test gives exactly the two `Annotation` uses; `super::` paths restored in lane-overlays give exactly `super::overlays::fit` and `super::pose::v3`, only in app-surface-panels; EN 1994 and DIN 18599 show 0.

Fixed in live (sessions told): EN 1991 inference test (`AnnexChoice` import), EN 1997 mutation test (`change_load_case_precautions` import), ISO 16757 editor (`export_ifc_catalogue` import), EN 1996 editor unit test (`store::` does not exist in the integration test crate; now `semio_os_kernel::`).

Open: EN 1997 `🌐️geo-entities/🦀️.rs:284` uses `ground_derivation`, not mounted in the geotechnics crate (session told).

Limits: names only, no types, signatures or visibility; macro-generated names are accepted generously.

## Lists about source text (converted norms not run yet)

| Norm | Test that reads source | Differences |
|---|---|---|
| EN 1990 | no check holds a number of the coded tables (18 functions), replayed by rustB-source-lists.py | 0 |
| EN 1991 | limits read from the registry (20 functions), replayed | 0 |
| EN 1992 | registry limit read, never a literal (62 rows), replayed | 0 |
| EN 1995 | design-case oracle, run | 0 |
| EN 1996 | scan of mutation labels only, no committed list | none to compare |
| EN 1997 | none | 0 |
| EN 1998 | input-schema.py, run with .venv (3 tests OK) | 0 |

Not replayed: EN 1992 `no_document_choice_falls_into_a_default_arm` (no committed list of source text).

## EN 1995 caretaking (session silent since 18:18)

Python oracle checks after `o1..o9` entered `YES_NO_INPUTS`, all pass: outcome table 252 rows over 50 documents (rustB-en1995-rows.py), compliance oracle (64 vectors), third-party `--check`, check-outcome `--self-check` (42 examples), design-case (370 rows). No change needed. Its small run is to be evaluated around 20:30.

Import check re-run over the whole plugin: 0 hits. rustB-names-watch.sh repeats it at each queued run start.

## Open rows rated 0.00 (live 19:01; frozen gets it by the shared sync at the next run start)

- Cause: `CheckBuilder::informative` kept the limit of an earlier `.utilization(..)`. It now clears limit (to the value of a fresh builder, so no golden changes its limit kind), degenerate flag and stations.
- The one caller that relied on the limit (DIN 18599 `beside`) uses the new `CheckBuilder::beside(value, comparison)`: the comparison is shown only while the row stays information.
- Wider fault, by construction for all norms: `rated_utilisation()` is `None` only for the 0.00 of an `UnverifiedBasis` row with computed 0 and no stations; a utilisation above 0 is always shown (narrowed after DIN 16798: a recorded 0 under a required minimum stays shown).
- Law: `⚖️compliance/🧪️tests/🫥️open-rows/{🔣️.json,🐍️.py}` and `open_rows_never_read_zero_without_a_computed_value` in the compliance unit tests. Python twin passes (7 cases); Rust not compiled.
- Goldens: no serialized CheckResult changes. Scene goldens can change where an open row with computed 0 was drawn or listed with 0,00 (not determinable without a build).

## Static name check, macro paths (ISO 16757 finding)

Two faults hid wrong paths: identifiers in macro arguments were recorded as declared items (so `handcrafted` shadowed the real re-export), and `#[cfg(test)]` modules counted for other crates. Fixed; also read: `$crate::` paths of norm macro bodies (resolved in the defining crate), and `crate::`, `super::`, `Name::` of bodies as each invoking module sees them (not inside `mod` blocks of a body). Proc-macro crates count as open.

Calibration: ISO 16757 before the patch and a made-up module give 1 hit each, now 0; EN 1999 and lane-overlays states as before; a wrong name planted in the selection-law body and in a `$crate::` path gives 1 hit each. Whole plugin: 0 hits.

## Static shape check (rustB-shapes.py, uses the module tree of rustB-names.py)

Checks against the one norm definition a use resolves to: argument counts of free and inherent functions, method calls only for a name with one arity and no namesake in the framework, struct literals and patterns (unknown field, missing field without `..`), enum variants (unknown, tuple count, field names). Ambiguity (two glob candidates, function-local `use`, cfg variants) is skipped.

Calibration: planted wrong argument count, unknown field, missing field, unknown variant and wrong tuple count are each found; the whole plugin, every lib and test target, gives 0 hits (91162 calls, 26383 shapes, 10938 method calls judged). Not judged: types of arguments, visibility, trait bounds, borrowing, definitions made by macros, calls inside macro_rules bodies.

## Static visibility check (rustB-visibility.py)

Every import, qualified path, unqualified struct or call name and named field of a struct literal or pattern: private, `pub(self)`, `pub(super)`, `pub(crate)` across crates, private modules, `pub use` of a narrower item, per mounting crate. Planted cases of private item, `pub(self)`, `pub(crate)` across crates, narrower re-export, private module and private field are each found. Whole plugin: 0 hits (237874 paths, 57157 imports, 53317 fields).

Not judged: field reads `value.field`, method calls, trait items, names that resolve ambiguously (two glob candidates, function-local `use`), macro-made items.

## rustB 2026-12-23 20:40: committed documents, refusal placeholders, EN 1995 bearing, size text

Document check (`rustB-documents.py [norm]... [--calibrate]`, all 15 norms, assets, fixtures, mutations, diffs, hub component texts, judged against the Rust snapshot types and the JSON schemas; calibration: every renamed required key reported):

- EN 1998, fixed: 5 example texts lacked `tank-shell-assessments`, 3 had `category=trafficRoadSevere` (word is `traffic-road-severe`). Packs need the golden run.
- EN 1992, fixed: fixture `combination-patterns-fail` had `"support": "Simple"` (2 members), now `SimplySupported`; Python check-outcome test exit 0.
- DIN 18599: clean; `thermalBridgeCorrection` and `airTreatmentEvidence` are `Option` fields, absent in a text is accepted by the DSL.
- ISO 16757 and all other assets and fixtures: clean.
- `🌎️hub/🧩️compositions/📕️norm/🧩️component/🔣️.json` (generated) holds stale texts: DIN 16798 3 (`mechanicalCooling`), ISO 16757 2 (`function_id`), VDI 3805 23 (`index=`). Needs regeneration.

Refusal placeholders (EN 1998, 1990, 1992, 1995, 1997, 1993, 1991): no test or production code reads a raw text that holds a placeholder without filling it.

EN 1995 load spread: compression perpendicular uses min(30 mm, a, l, l1/2) per side (correct). Deck wheel spread a + 2h is not limited by the deck width but its row is open (never passes). Panels have no strength check under concentrated loads. No stored position exists that an end distance could contradict. Fixed: inputs `a_left`/`a_right` of T-13 were labelled "support length" although they are the member length beyond the contact area (a support width entered at a flush end would have added up to 30 mm per side).

Size text of design cases: patch `rustB-size-text.patch` (not installed; `git apply` checks clean, not compiled): entered values with every digit entered, computed ones with three significant digits, German decimal comma, also for the load value. Golden scenes of EN 1990, 1991, 1995, 1996, 1997 contain these texts and need regeneration with it.

## rustB 2026-12-23 21:00 — shared installation 2 and the edge angle factor

`shared-install-2.sh --check | --go | --back` (logic in `shared-install-2.py`). Five patches in order: `lane-overlays-resting` (twinJ), `temperature-kinds` (a78), `en1995-assumed-sizes`, `rustB-size-text`, `rustB-edge-angle`. --check applies them to a copy of the norm plugin, runs rustB-names, -shapes and -visibility against live and patched, and every Python and TS test of the plugin on the patched copy (failures also run unpatched). --go needs a green check of the same patch hashes, refuses while a run copies live or the queue limit is not 0, keeps before/after under `~/build-pause/shared-install-2`. --back refuses files edited since.

Size text: entered numbers keep their digits, computed ones at least three significant digits, German decimal comma; table and Python twin under `🧊️forms/🏷️size-text/🧪️tests`. The patch applies only after `en1995-assumed-sizes`.

Edge breakout in shear: ψ_α,V divided sin α_V by 2.5 (ETAG 001 Annex C form, as remembered), which gives 2.5 at 90° instead of 2.0 (EN 1992-4 7.2.2.5, as remembered). Neither is read in print and no source in the repository states it; the registry has no row and the spec-trace only names the factor. The patch uses 0.5 sin α_V. Only EN 1992 calls `edge_breakout` (FA-09 and `edge_resistance_n`, the latter at 0°). No stored document, fixture or oracle row has a nonzero `alpha_v_deg`, so no stored outcome changes. Cases at 45° and 90° added with the Python mechanics oracle (values agree).

Not judged by --check: tests that already fail in the copy without the patches. The Rust tests of the patches are compiled and run only by twinJ's clone (shared crates) and the queued runs.

## rustB 2026-12-23 21:36 — German decimal comma in shared utilisation texts

`utilisation_words`, `ratio_words` and the document-check label write "0,99" in German (`📶️utilisation/🦀️.rs`, `🔦️highlight/🦀️.rs` and its test). Scene goldens with these texts change. Gauge pillar against its reference mark (EN 1990 proposal): left out, the gauge grip uses the same scale and the meaning of "no reference" is not decided. By search, about 1142 German format strings of the norms still print a fixed number of decimals without `german_number` (EN 1993 253, EN 1998 162, EN 1991 135, EN 1994 93, EN 1997 89, EN 1996 83, EN 1990 63, EN 1999 58, DIN 16798 45, DIN 4108 44, EN 1992 36, DIN 18599 30, EN 1995 29, VDI 3805 17, ISO 16757 5).

## rustB 2026-12-23 21:39 — German decimal comma in norm texts: tool and EN 1995

Tool: `german-decimals.py <norm> [--apply]`, run from the repository root. It converts decimal holes of German `format!` strings to `semio_s_plugin_norm_compliance::german_number(format_args!(..))`. It reads the side from the pair position, `*_de` names, `Locale::De` arms or German words. Not reached by it: a text built once and used for both languages (change the place that duplicates it: `loc(&t, &german_number(&t))`), `{}` of a float without precision, `write!`, fixtures and goldens.

EN 1995 (live, not compiled): 68 calls converted in 13 files, one Rust expectation changed, four duplicating places localised (diagram `marker`, `same` of the cases, `note` of the drawings, the three typed labels of `rows/special`). Open: the calculation texts of the checks in `🧬️schema/⚖️timber/🏗️structure-and-members` and the kernel catalogue are one string for both languages and keep the point; scene golden (regenerated by the golden run); two expectations in `🧬️schema/🧪️tests/⚖️compliance` (lines 2953, 3095) quote refusal values and stay.

```
would convert 68 calls in 13 files
  file 🎬️scene/🧱️entities/🏷️typed/🦀️.rs
  file 🎬️scene/🧱️entities/🗂️rows/🦀️.rs
  file 🎬️scene/🧱️entities/🗂️rows/🧩️special/🦀️.rs
  file 🎬️scene/🧱️entities/🧩️cases/🦀️.rs
  file 🎬️scene/🪵️members/🦀️.rs
  file 🎬️scene/🔩️connections/🦀️.rs
  file 🎬️scene/📈️diagrams/🦀️.rs
  file 🎬️scene/📈️diagrams/🧩️failure-modes/🦀️.rs
  file 🎬️scene/📈️diagrams/🧩️response-curves/🦀️.rs
  file 🧬️schema/⚖️timber/🧱️entities/🦀️.rs
  file 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs
  file 🧬️schema/⚖️timber/🌉️bridge-and-connections/🦀️.rs
  file 🖐️handcrafted/📐️drawings/🦀️.rs
left alone: 50
  left 🎬️scene/🧱️entities/🗂️rows/🦀️.rs:523 no language seen: {} fasteners ⌀{:.1} mm, a₁ {:.0} mm, a₂ {:.0} mm, a₃ {:.0} mm, a₄ {:.0} mm
  left 🎬️scene/🧱️entities/🗂️rows/🧩️special/🦀️.rs:270 no language seen: γ₁ = {:.2}, γ₃ = {:.2}, (EI)_ef/(EI) = {:.2}
  left 🎬️scene/🧱️entities/🗂️rows/🧩️special/🦀️.rs:309 no language seen: block {k}: Δσ {ds:.1} N/mm², D = {d:.3}
  left 🎬️scene/🧱️entities/🗂️rows/🧩️special/🦀️.rs:355 no language seen: d_char {:.1} mm after {minutes:.0} min
  left 🎬️scene/🧱️entities/🧩️cases/🦀️.rs:144 no language seen: {:.1} mm
  left 🎬️scene/🧱️entities/🧩️cases/🦀️.rs:172 no language seen: d_char {:.1} mm after {minutes:.0} min
  left 🎬️scene/🧱️entities/🧩️cases/🦀️.rs:187 no language seen: d_char {:.1} mm after {minutes:.0} min (t_ch {:.1} min, t_f {:.1} min)
  left 🎬️scene/🧱️entities/🧩️cases/🦀️.rs:310 no language seen: γ₁ = {:.2}, γ₃ = {:.2}, (EI)_ef/(EI) = {:.2}
  left 🎬️scene/🧱️entities/🧩️cases/🦀️.rs:448 no language seen: block {k}: Δσ {ds:.1} N/mm², D = {damage:.3}
  left 🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:13 no language seen: {ratio:.3}
  left 🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:57 no language seen: x = {l:.0} mm, σ_m,α,d / (k_m,α f_m,d) = {:.3}
  left 🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:60 no language seen: x = {:.0} mm, h = {:.0} mm, σ_m,α,d / (k_m,α f_m,d) = {u_max:.3}
  left 🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:94 no language seen: r_in = {:.0} mm, k_l = {:.3}, k_r = {:.3}
  left 🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:106 no language seen: r_in = {:.0} mm, k_p = {:.3}
  left 🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:134 no language seen: a = {depth0:.0} mm, k_v = {:.3}
  left 🎬️scene/📈️diagrams/🧩️response-curves/🦀️.rs:21 no language seen: l_ef,{name} = {:.0} mm, λ_rel,{name} = {:.2}, k_c,{name} = {:.3}
  left 🎬️scene/📈️diagrams/🧩️response-curves/🦀️.rs:35 no language seen: l_ef = {:.0} mm, λ_rel,m = {rel:.2}, k_crit = {kcrit:.3}
  left 🎬️scene/📈️diagrams/🧩️response-curves/🦀️.rs:47 no language seen: k_def = {:.2}, w_fin = {now:.1} mm
  left 🎬️scene/📈️diagrams/🧩️response-curves/🦀️.rs:57 no language seen: α = {:.0}°, f_h,α,k = {now:.1} N/mm²
  left 🎬️scene/📈️diagrams/🧩️response-curves/🦀️.rs:70 no language seen: {:.0} min: d_char = {now:.1} mm
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:50 no language seen: K = {k:.0} N/mm, efficiency {:.2}
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:69 no language seen: l₁ = {l1:.0} mm, λ_ef = {:.1}
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:83 no language seen: {t_req:.0} min: k_mod,fi = {:.2}
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:107 no language seen: {t_req:.0} min: d_char = {now:.1} mm
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:124 no language seen: block {k}: Δσ {ds:.1} N/mm², {:.2e} cycles, D = {damage:.3}
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:158 no language seen: {}: {:.3} N/mm²
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:179 no language seen: {density:.2} persons/m²: a = {:.2} m/s²
  left 🎬️scene/📈️diagrams/🧩️special/🦀️.rs:212 no language seen: u = {:.3} mm, F = {:.0} N at the support
  left 🎬️scene/📈️diagrams/🧩️components/🦀️.rs:23 no language seen: α = {at:.1}°, k_m,α = {:.3}
  left 🎬️scene/📈️diagrams/🧩️components/🦀️.rs:42 no language seen: h_ef/h = {alpha:.2}, k_v = {:.3}
  left 🎬️scene/📈️diagrams/🧩️components/🦀️.rs:76 no language seen: l = {l:.0} mm, q_v,Ed = {:.2} N/mm
  left 🎬️scene/📈️diagrams/🧩️components/🦀️.rs:90 no language seen: l = {l:.2} m, q_d = {:.1} N/m
  left 🎬️scene/📈️diagrams/🧩️components/🦀️.rs:107 no language seen: k_br = {k:.1} N/mm, δ = {:.2} mm, k_req = {required:.1} N/mm
  left 🎬️scene/📈️diagrams/🧩️components/🦀️.rs:123 no language seen: h = {h:.0} mm, b_ef = {:.0} mm, σ = {:.2} N/mm²
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:381 no language seen: σ_m,d={:.3} MPa vs k_crit·f_m,d={:.3} MPa (k_h={kh_b:.3}, k_crit={kcrit:.3})
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:395 no language seen: τ_d={:.3} MPa vs k_v·f_v,d={:.3} MPa (k_cr={kcr:.3}, k_v={kv:.3}, h_ef={:.0} mm)
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:407 no language seen: σ_t/f_t,0,d + σ_m/f_m,d = {:.3}/{:.3} + {:.3}/{:.3} (6.17)
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:420 no language seen: σ_c,0,d={:.3} MPa vs k_c·f_c,0,d={:.3} MPa (k_c,y={kc_y:.3}, k_c,z={kc_z:.3})
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:431 no language seen: combined compression and bending (6.23/6.24/6.35, k_c,y={kc_y:.3}, k_c,z={kc_z:.3}, k_crit
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:448 no language seen: σ_c,90,d={:.3} MPa vs k_c,90·f_c,90,d={:.3} MPa (l_ef={lef:.0} mm, k_c,90={kc90:.2})
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:484 no language seen: w_inst,Q={:.1} mm {vs} L/{inst_divisor:.0}={:.1} mm [{}].
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:491 no language seen: w_fin=w_inst+k_def·w(G+Σψ₂Q)={:.1} mm (k_def={kdef:.2}) {vs} L/{fin_divisor:.0}={:.1} mm [
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:498 no language seen: {head} (ψ₁): w_freq={:.1} mm [{}]; {reason}.
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:528 no language seen: (EI)_ℓ={ei_l:.0} N·m²/m from strip {strip:.2} m, (EI)_b={ei_b:.0} N·m²/m for an assumed 22
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:605 no language seen: lateral buckling of the residual section is not verified, k_crit = {kcrit_fi:.2} would app
  left 🧬️schema/⚖️timber/🏗️structure-and-members/🦀️.rs:638 no language seen: b_fi×h_fi={:.0}×{:.0} mm, k_c,y={kc_y:.3}, k_c,z={kc_z:.3}: {u:.3}
  left 🧬️schema/⚖️kernel/📇️catalogue/🦀️.rs:485 no language seen: {x:.4e}
  left 🧬️schema/⚖️kernel/📇️catalogue/🦀️.rs:485 no language seen: {x:.4}
  left 🖐️handcrafted/🦀️.rs:280 no language seen: {} {}: {} {} Ø {:.1} mm, a₁ = {a1:.0} mm, a₃,t = {a3:.0} mm, a₄,t = {a4:.0} mm.{}
  left 🖐️handcrafted/📐️drawings/🦀️.rs:157 no language seen: d_char = {:.1} mm
test and fixture texts with a German point: 22
  test 🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:64 import{Database}from'bun:sqlite';import{Buffer}from'node:buffer';const db=Database.deserialize(new U
  test 🎬️scene/🧪️tests/🔬️unit/🦀️.rs:1619 200 Personen, 1.00 Personen/m²
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 GL28h Brettschichtholz, 200 × 400 mm, Stützweite 5.00 m, Nutzungsklasse 1, Ausnutzung 0.29
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Auflagerlänge 150 mm, Pressungsfläche 300 cm², Ausnutzung 0.20
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Auflagerlänge 150 mm, Pressungsfläche 300 cm², Ausnutzung 0.20
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 GL28h 462 × 144 × 200 mm, Ausnutzung 0.80
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 GL28h 462 × 144 × 200 mm, Ausnutzung 0.80
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 2 × 4 bolt ⌀12.0 mm, a₁ 90 mm, a₂ 48 mm, maßgebende Johansen-Versagensform f mit 8.64 kN je Verbindu
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Verbindungsmittelfeld, a₁ 90 mm, Ausnutzung 0.67
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Hirnholzabstand 96 mm, Ausnutzung 0.88
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Randabstand 48 mm, Ausnutzung 0.75
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Randabstand 48 mm, Ausnutzung 0.75
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Ebene in Faserrichtung durch die Reihenachse, h_e = 72 mm von h = 144 mm, F_90,Rk = 0.00 kN, Ausnutz
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Block 366 × 48 × 400 mm, Scherfläche 0.293 m², Zugfläche 0.019 m², Ausnutzung 0.80
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 bolt-Verbindung, 1 Scherfuge(n), maßgebende Johansen-Versagensform f mit 8.64 kN je Verbindungsmitte
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Bemessungsfall T-83: 0.40 x 0.20 x 0.04 m, Ausnutzung 0.00
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Laschenblech von Bemessungsfall case-kser, Ausnutzung 0.00
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Verbindungsmittel von Bemessungsfall case-kser, Ausnutzung 0.00
  test 🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json:1 Verbindungsmittelkopf von Bemessungsfall case-kser, Ausnutzung 0.00
  test 🧬️schema/🧪️tests/⚖️compliance/🦀️.rs:2953 E — Lagerflächen; der eingegebene Wert 0.3 wird nicht verwendet
  test 🧬️schema/🧪️tests/⚖️compliance/🦀️.rs:3095 muss zwischen 0 und 1 liegen, aber dampingXi = 1.5
  test 👁️viewer/🧪️tests/🖐️handcrafted/🔣️.json:85 Verbindungsmittel und Abstände (8.1, 8.3)
```

## 21:50 German texts: tool corrections, catalogue numbers, one-text places

- `german-decimals.py`: a pair is English and German only for calls with known `en`/`de` parameters or bindings; `*_en` is never converted; certain f64 plain holes are converted, doubtful ones and number lists are listed; `--audit` lists converted calls that are not known to be German.
- EN 1995 before its run: one English half restored (`w(1 kN)`), two plain holes converted, audit clean.
- Shared, live: `CatalogueCell::Number` shows the decimal comma in German, with test (parses, not compiled).
- `step-languages.py <norm>` lists calculation steps and pairs where one text serves both languages; lists in `🗑️generated/rustB-steps-<norm>.txt`, audits in `rustB-audit-<norm>.txt`; sent to the norm sessions.
- Open: the shared law test (no `digits.digits` and no English words in German texts) and the bilingual steps themselves.

## 22:00 Shared German texts rule (patch, not applied)

`rustB-german-law.patch`: module `german_texts` (`Rule::faults(text, names)`, `Rule::report_faults(report, names)`) in the companion test crate `semio-s-plugin-norm-compliance-tests`, shared table `🔣️.json`, Python twin (10 texts agree), Rust test (not compiled). Touches only that crate; nothing depends on it, so applying it rebuilds nothing else. A norm that adopts it adds one dev-dependency (and lock line).

Rule: a decimal point is a fault unless the number is a clause (after `§`, `Gl.`, `Tabelle`, a standard name, a grade word, enclosed in parentheses, or listed after such a number) or part of a passed name; two decimal commas separated by `, ` are a fault; listed English words are a fault outside ids and names.

What the norm tests check today, and what the shared rule covers:

| Norm test | Checks | Covered |
|---|---|---|
| EN 1990 `german-reasons`, `compliance-report` | `german_check_leaks`; decimal point before a unit or after `= ≥ ≤` in stored outcomes; refusals bilingual | point and English: yes; refusals stay in `refusal::law` |
| EN 1997 `german-reasons` | `german_check_leaks`; refusal pointers | English: yes; pointers stay |
| EN 1991 `german-reasons` | `german_check_leaks` over wrong values; remedy on open rows | English: yes; remedy stays |
| EN 1993 `decimal-signs` | point in German and comma in English, measured numbers only (units, relation signs) | German yes; English comma: no |
| EN 1994 `unit` | `german_leaks`, own words (`supported`, `span`, `vs`, ...), point outside references | yes |
| EN 1996 `catalogue`, `decimal-comma` | steps not copied from English, `looks_english`, both decimal signs | German yes; copied text and English comma: no |
| EN 1999 `decimal-marks`, scene `unit` | both decimal signs, English words and wire values, names from schema | German point and words yes; wire values, English comma, schema names: no |
| DIN 4108 `input-gaps`, `offered-choices` | point in German sentences | yes |
| ISO 16757 `german-reports` | English words, decimal point outside clauses, paths, names; same text in both languages | yes except the same-text law |

Missing before one rule replaces them: decimal comma in English texts, German copied from English, norm-specific wire values (pass as extra words).

## 22:01 Compliance dependency of mounted files, names and shapes over all norms

`rustB-mounted-deps.py` follows the mounted modules of every norm crate and lists files naming the compliance crate where its `Cargo.toml` lacks the dependency. One real fault besides the EN 1993 one already fixed: `en1991-scene-fields` (travel, 3 calls), converted on the spot, no new dependency. The other 12 lines are test code in crates with the dev-dependency. EN 1995 clean. Names (1176 crates) and shapes (95,927 calls, 26,655 shapes): 0 hits.

## 23:09 Errors dropped in drawing code (reading only)

`rustB-dropped-errors.py <norm>`; raw list `🗑️generated/rustB-dropped.txt`. Question: does a drawing call an evaluator without a mandatory input and vanish without a word? Counts are call sites in drawing code (certain / legitimate and explained / legitimate but silent).

| Norm | certain | explained | silent | Note |
|---|---|---|---|---|
| EN 1993 | 0 | 10 | 0 | frame solver `FrameFault` over the whole document, each stated by a report row |
| EN 1991, 1994, 1999, DIN 4108, DIN 18599 | 0 | 0 | 0 | no dropped evaluator error in drawing code |
| EN 1998 | 0 | 0 | 0 | the tool's 45 lines are inside evaluators, not drawing code |
| EN 1992 | 0 | 10 | 1 | all `evaluate_outcomes` calls pass the mandatory inputs (B-01, B-02, T-02, T-04, DT-14, PR-05, M-02, M-08, A-16); `punching` `effective_wedges(..).unwrap_or_default()` draws no wedge without a word |
| EN 1995 | 0 found beyond the session's own (taper, notch) | 12 | 0 | probes read the user's design case, whose report row states a refusal |
| EN 1996 | 0 | 2 | 0 | user case values |
| EN 1997 | 0 | 0 | 5 | `FlowNet::solve` `else continue` (4) and the bearing sweep's `.ok()` |
| EN 1990 | 0 | 12 | 0 | document fields, stated by the analysis rows (row by row not verified) |
| DIN 16798 | 0 | 2 | 0 | editor draft validation |
| VDI 3805 | 0 | 0 | 1 | `live::scene(..).unwrap_or_else(project)` hides the projection fault |
| ISO 16757 | 0 | 2 | 3 | silent: same scene fallback, `placed_primitives(..).ok()` (shape not drawn), `set-field` `selection_draft::resolve(..).unwrap_or_default()` (empty value instead of the reason) |

Limit of the search: a mandatory value modelled as `Option` and dropped with `?` raises no error and is not found. "Explained" rests on the report evaluating the same inputs, not on a run.

## 00:30 Third shared installation (shared-install-3, green, not installed, not compiled)

Run `sh shared-install-3.sh --check | --go | --back`. `--check` GREEN at 00:28: all three patches apply, names/shapes/visibility 0 new hits, 146 twins of which 0 fail only with the patches (36 fail in the scratch copy with and without them and are therefore not judged, among them the EN 1997 and EN 1998 scene oracles). No patched file differs from the frozen tree already; `--go` adds the shared ones to `norm-shared-sync.only`, and the queue's sync copies Rust with `--rs`.

Parts:

1. `rustB-drag-step.patch`: `scene-drag-step.patch` amended. A check is skipped only for an entity equal to the fragment-vouched one or to the previous scene's entity of the same id; equality covers evaluation, finish, visibility and moved children. Checks across entities still run over the whole scene. The amendment keeps the previous-scene shortcut for entities that `finish` changes.
2. and 3. `rustB-refusal-note.patch`: shared `🎬️structural-scene/🎯️projection/🚨️refusal`, used by all 15 norms' `live_scene_of` fallback (13 one-line edits, VDI 3805 thin wrapper, ISO 16757 notes + unit test + fixture); its note label is drawn at every density.
4. `rustB-german-law.patch`: as described at 22:00; testing crate only.

Left out: the gauge pillar without a reference. It changes golden scenes, the grip mapping and both test twins of the shared design case, so it is neither small nor clear.

## 01:45 Unmounted sources and unused symbols (reading only)

`python3 -I rustB-unmounted.py` (live tree). Rust: 12531 files under the norm plugin, 89 reached by no crate target.

- 83 are `🧪️tests/<case>/🦀️.rs` subject adapters with a `🥒️.feature` beside them: the repo test host runs them, not Cargo. Nothing to do.
- Dead: `🏛️en1992/…/⚖️checks/📋️member-evaluation/🧷️entity-cases/📍️reach/🦀️.rs` (209 lines, older copy of `📋️members/🧷️entity-cases/📍️reach`): delete. `⚖️compliance/⚡️incremental-evaluation/🧪️tests/🦀️.rs` (17 lines; the companion crate mounts the tests below it directly): delete.
- Arriving (IO, ignore): `📇️iso16757/…/✏️editor/📤️step-output/🦀️.rs`; `🌬️din16798/…/✏️editor/hourly-source-{issuer,reader,work}.rs` (belong beside `hourly-source-destination` in `✏️editor/🦀️.rs`; materializer and mutation are mounted only under `cfg(test)`).
- 14 `mod` paths name no file, all in export/import (`📇️registry/🧬️contract/🔀️exchange`, `export_mesh` of ISO 16757 and VDI 3805): IO rework.

Scripts: 473 are imported and named by nothing; 454 follow a convention (schema twins 142, IO 136, harness oracles 86, examples 38, package scripts 35, surface markers 17). Of the other 19:

- Python or TS tests that no runner names, so they never run: `🫨️en1998` six (`frp-end-lap-oracle`, `input-schema`, `assessment-oracle`, tank `events-oracle`, `limits-oracle`, `oracle`), `🔩️en1993` `thermal-plate-oracle.py`, `📇️iso16757` `📐️symbolic-draft/🧪️.ts`.
- TS twins of mounted Rust modules that nothing imports: registry `🎯️grip-focus`, `⌨️keyboard`, `🔢️typed-entry`.
- The rest are compliance oracles and schema-sync fixtures, referenced by name from tests or run by hand; not judged.

Unused private symbols from tonight's `*-test-small-*.txt` that still exist (delete or wire): EN 1990 `build` (report-helpers); EN 1992 `anchor_path`; EN 1993 `CRIPPLING_CATEGORY`, field `other_chi`; EN 1994 `lc`, `BRIDGE_NDPS`, field `whole`, `OWNED_ROWS`/`OwnedRows`; EN 1995 `selected_ids`, `case_subject`; VDI 3805 three `SHEET_NUMERIC_BOUNDS_*`. Public functions without a caller are not reported by rustc across crates; seen by name only: `required_a_s_m2` (EN 1992, no caller), `required_u_for_ht_prime` (DIN 18599, test only). The ISO 16757 `check_part_2/4/5` warnings are gone from live.

## 01:45 Remedies that offer a value no try confirmed

EN 1993: protection thickness returns 80 mm when 80 mm fails, and the check passes any thickness from 80 mm; the μ0 loop offers its last value; e1/p1 are clamped at α = 1. EN 1997: `find_required_width` returns an untested width; seismic base width falls back to a ratio. EN 1994: insulation 200 mm. DIN 4108: ψ ≤ 0 offered, the loop never runs. EN 1998: n160 = 60 offered when 60 fails; G_k clamped to 0 (weaker). Nothing found in the other norms or in shared code.

## 03:05 Live scene test gaps (ISO 16757 pattern, reading only)

`live_scene_of` returns the plain pass plus `note:refused` when the validator refuses, and that result validates. So only an assertion on the note (or live == validated plain) sees a refusal.

- Covered: DIN 16798 (live == plain on its fixtures), DIN 18599 (same on 4 subjects), VDI 3805 (note asserted on 6 synthetic fixtures). Incremental tests validate the live pass for their `start()` document and its random edits.
- Not covered: the ownership test of every norm draws the live scene but does not look for the note (EN 1990, 1991, 1992, 1993, 1994, 1995, 1996, 1997, 1998, 1999, DIN 4108).
- Never drawn live by a test: 26 VDI 3805 examples; the new document of EN 1991 and EN 1996 (`full_showcase`); examples of EN 1993 and EN 1994 not shown equal to a constructor.
- Vacuous: EN 1999 `🔬️live` :220 always returns early (no stiffener in `compliant_roof_purlin`); EN 1997 `🔬️unit` :1005 may return early; EN 1992 `🔬️unit` :1035/:1056/:1081 `validate()` on a live scene cannot see a refusal.
- No negated assertion on a misspelled word found (static check of literals and id suffixes; dynamically built ids cannot be proven this way).
- Seen in EN 1996 run 2 (their file): `steps_de()` in the masonry catalogue skips `german_formula`.

Findings sent to the 13 sessions concerned.

## 04:20 Undeclared reads and the blind read-audit law

Cause: `perturbed` appends `~` to every string, so a choice becomes invalid, `from_value` fails and the leaf is skipped; numbers only get +1, so a bound refusal is never provoked.

By reading (document-wide fields against every unit's read set; row choices read across collections were not searched, the new law covers them):
- EN 1992 global unit: `designWorkingLifeYears`, `deltaCDev`, `title` undeclared (`🧮️units/🦀️.rs` `GLOBAL_READS`; read at `🧾️input-bounds` :78, :223).
- ISO 16757 `dictionary-structure`: `catalogue.descriptiveObjects` undeclared (`📚️part4/🦀️.rs` :37, read at :207).
- EN 1990, 1991, 1993, 1994, 1995, 1997, 1998, 1999, DIN 4108, DIN 16798, DIN 18599, VDI 3805: none found. EN 1996: found by its own session.

Shared fix, not in live: `rustB-read-audit.patch` (3 files of `⚖️compliance/⚡️incremental-evaluation`), installed with `sh shared-install-4.sh --check | --go | --back`; `--go` adds the three files to `norm-shared-sync.only`. Type check of the patched crate and its tests: 0 errors, 3 targets, peak 236 MB. No test was run.

What may go red at the next runs: the law also fails on a leaf no document and no schema value can change (for example an optional no document fills), and document numbers are now tried with 0 and -1, also in existing `audit_reads` tests. The retained-session law (`leaf_edit`) still does not edit choices.

## 04:33 Read-audit law refined, proven on the compliance crate

`rustB-read-audit.patch` (three files under `⚖️compliance/⚡️incremental-evaluation`), checked by `shared-install-4.sh --check` (green, type check 0 errors, 3 targets) and run by `rustB-read-audit-tests.py` (rustc, no cargo): 41 + 20 (compliance) and 54 (companion crate, which mounts the incremental-evaluation unit tests, the four planted ones included) passed, 0 failed. Not in live.

- Fails: an undeclared read; a flag or choice that stays unchanged although the schema offers another value.
- Printed once per norm as a counted list: optionals no document fills, texts and ids, numbers whose every tried value is refused.
- Numbers: listed choices, then times 1.1, plus 1, and for document numbers 0 and -1. Empty optionals: schema default, value of another document, model default.
- Random edits of the edit and session laws use real choice values.
- `with_every_collection` fills lists at every depth (depth 8, at most 128 lists).
- The fold law evaluates units and full twice and compares.

By reading: the two known undeclared reads (EN 1992 global unit, ISO 16757 dictionary-structure) are declared in live now. All schema choice lists match Rust variant names, so no choice is expected to stay blind. Nested rows and the second evaluation can reveal faults that reading does not show (unordered sets appear mostly in ISO 16757).

## Lent memory could never be booked back (repo tool; patch `rustB-lent-return.patch`, taken out of live, not compiled)

Cause: in a lane wait the run's grant is lent. The return booking starts a growth worker that borrows from that same grant (`growth::serve` -> `with_growth_parent` -> `BorrowedAdmission::open`), and `stable_reservation` refuses a lent row: `Admission(Ledger(Kind(InvalidData)))`, exit 2, repeated without end. The wait marker and the missing `.stats` file play no part (read only, not reproduced).

Fix: a lent parent is not borrowed, the booking stands for itself under the same label (`🚪️selection/growth.rs`, `LedgerTransaction::has_lent`). `reclaim` in the cargo session ends the declaration after three identical worker exits, says so in English and German and goes on, so the reservation counts again (`WORKER_EXITED` in the growth client).

Tests written, never run: `a_lent_grant_is_known_as_lent_and_refused_as_a_parent` (selection), `a_return_that_fails_the_same_way_three_times_ends_the_declaration_and_goes_on` (cargo session). Neither drives a whole growth worker. Files only checked to parse; no held foreign changes on them.

Taken out of live at 04:50: no type check was run, because the only compiler lane is `p871e8` and the disk has 24 GiB free. The patch is step `lent-return` (group `c2`) of `build-pause.ts`, so `install-b.sh --go` applies and builds it. Its two Rust tests are in the patch and are not run by `install-b.sh`.

## 05:20 Reads from other collections and longer-lived caches (by reading, three parallel readers, nothing run)

Each gap was sent to its session (all delivered). Not read in full: most check bodies (searched for document accesses), editor window code outside the evaluation path, the session beyond its read hashing.

| Norm | Result |
| --- | --- |
| EN 1990 | gap: global unit reads numbers of members, reliabilityAnalyses, testSeries, declares only ids |
| EN 1991 | gap: part/traffic reads bridgeLanes.*.lm1Lane; minor: global remedy options read windFaces.*.zone |
| EN 1992 | none found |
| EN 1994 | none for unique ids (model_limits picks beams by id) |
| EN 1995, EN 1996 | none found |
| EN 1997 | gap: anchors unit reads layers (gammaPrime) without declaring it |
| EN 1999 | gap: global unit reads fireInsulations.*.id |
| DIN 4108 | gap: drying-reserve case reads elements.*.id |
| DIN 16798 | gap (duplicate ids): vent system unit reads other systems' id and type |
| DIN 18599, ISO 16757, VDI 3805 | none found |

Caches: no missing key part found in any of these norms.

Law: the audit changed numbers by 10 % and 1, so a derived class such as the EN 1998 ground type could stay the same and hide the read. The patch now also halves, doubles and sets the schema's minimum and maximum, for every number; a planted test covers it. It would see the EN 1998 case only with a document under the EN annex whose soil values cross a class limit that way; not run against EN 1998.

05:28: with the limit-crossing edits, `shared-install-4.sh --check` is green (type check 0 errors, 4 targets); rustc test run: 41 + 20 + 55 passed, 0 failed. `--go` not run.

## 05:45 `rustB-read-audit.patch` closed and ready

`shared-install-4.sh --check` green (type check 0 errors, 4 targets). rustc tests: compliance 41 + 20, companion 57 passed, 0 failed. `--go` not run.

Added since 05:28:
- Audit also runs on a copy of each document with distinct rows: numbers of the k-th row times 1 + k/10 within the schema's minimum and maximum, first two rows of each list swapped.
- Ids, references and choices also take texts the document already holds: first row of a path up to 3 others of the path, and for keys ending in Id, Ids or Ref up to 8 ids of the collections; last row 1; other rows none.
- Time: the law prints documents, seconds and leaves left out. After 60 s only one leaf of each path per document is tried, so the total can exceed 60 s by that pass. Not measured on any norm.
- Test fixture `Mock` now declares `members.*.id`: its member unit looks its row up by id.

## Read audit over the norms, without installing (rustB, 2026-12-24)

Driver: `sh T/norm-read-audit.sh <norm>` (60 s bound like the law), `sh T/norm-read-audit.sh <norm> full` (every leaf, no bound). It overlays `rustB-read-audit.patch` on the scratch copy of the norm's incremental unit tests; live is not changed. Findings go to `🗑️generated/rustB-read-audit-<norm>.txt`.

Two artefacts of the law, both corrected in the patch:

1. A row added to an empty list was a finding although the unit declares a field of the rows: a change that the declared reads hash differently re-runs the unit and is no finding.
2. A row's own `id` was set to another row's id: inserts refuse duplicate ids and no mutation renames a row. References (`…Id`, `…Ids`, `…Ref`) still get existing ids.

Hard limit of the shared test: 60 s in total per norm, shared over the documents; no leaf starts after a document's share; left-out leaves are counted and printed; order is round robin over the top-level collections, first rows before further rows, choices, flags and references before texts and numbers; document k starts 7k places further. Outside the limit: preparation, unit derivation and the leaf that is running.

Final patch sha256 `d1952161a34fd5a1b35cbb3abd4211560b219dfde968df19b4d72d4c9a0ffe28`: rustc tests 41 + 20 + 58 passed, `shared-install-4.sh --check` GREEN.

| Norm | Result | Audit time |
| --- | --- | --- |
| EN 1990 | clean after correction 1 | 1 s |
| EN 1993 | partial (stopped, over 15 minutes unbounded); only correction 2 findings | over 900 s |
| EN 1994 | clean | 593 s unbounded |
| DIN 4108 | clean | 9 documents, 2.3 s |
| DIN 16798 | clean; 7 optional sections no document fills (never audited) | 5 documents, 0.3 s |
| DIN 18599 | clean; 7 optional sections no document fills (never audited) | 10 documents, 2.4 s |

Open (2026-12-24 07:48): VDI 3805 and ISO 16757 wait for 20 GB free disk (until 08:15, web builds come first); EN 1993, 1995, 1996, 1997, 1998, 1999, 1992, 1991 not run or not finished, on the coordinator's word. The optional sections of DIN 16798 and DIN 18599 are gaps in the audited documents: an example that fills them would let the law audit them.

## 2026-12-24 10:00-10:30, one shared patch before the public web cores (rustB)

`shared-product.patch` (31 files, installed into `~/norm-frozen`; previous files in `~/build-pause/shared-product/before`):

- Design cases are named by their own title or their catalogue entry's title, never by id.
- Singular count texts (plural diff of fix-display); yes/no grips and German comma in size labels; DIN 16798 hourly paste removed, its browser test too.
- Diagram ink, 3D fit lane, building areas in m² and diagram legend (diffs of fix-display). `site-display-faults-series.patch` came after the list closed: in live only.

Proof: `cargo check` of the DIN 16798, EN 1993 and DIN 18599 editors passed; `norm-native.sh din16798 test-small` built and ran, one red test (`the_golden_scene_matches_the_committed_bytes`: fixture of 12-22 against the scene code of today), all others passed. The other seven editors were not checked.

## 2026-12-24 11:55-12:36, diagram windows over the retained limit, single selection (rustB)

Cause: one retained node costs about 87 KiB, so about 97 nodes pass 8 MiB. Fix (shared `diagrams2d/window`): drawings are budgeted by their real nodes (48 for the diagrams window, 32 for cards beside other rows), failing ones first, the rest are a titled row with a bilingual note; marker sections of gallery cards start closed. Selection of one row shows that row's section first (`selected_entity`, any depth, by id, path or check).

Census of the opened example (nodes, bytes; limit 8,388,608): EN 1990 56 / 5,098,464; EN 1992 78 / 5,213,592; EN 1995 at most 4,792,284; EN 1996 at most 4,274,244; EN 1998 57 / 5,009,940; DIN 16798 (four examples, every focus) at most 4,459,176. Single selection: EN 1990 (8 rows) and DIN 18599 (11 rows) show the fields of every row.

The probes were temporary integration tests in `~/norm-frozen` (removed again). The new unit tests in `diagrams2d` and `properties` did not run: the contract crate is no workspace member there. Not done: `VolumeFlow` quantity kind (flows still print 1/h), the census over all norms, modes and windows.

## rustB 2026-12-24 afternoon: properties limits, blank rows, reactor

Check parameters: the section pushed every national parameter of a governing check (up to 101) into a list of 32, so `ui.fixed-capacity` failed the window (EN 1993 and EN 1999 fire-1, EN 1997 pile, wall, slope and uplift cases). The section is now closed and windowed. Laws: panels-inspection 80 of 81 green; the red one is `checks_window` `groups_parts_and_the_overall_bar_show_a_percentage_only_when_something_was_compared`, in code not changed here, not yet analysed by a run.

Blank Document rows: all windows of a norm share one `UiValue` arena of 640 collections. Measured for EN 1997, one generation per window (collections / items): catalogue 102/198, outliner 42/70, checks 38/38, artifact 26/51, viewport 24/31, properties 9/11 (22 of 22 document rows), diagrams 0, inspection 0. With the add-case list of the case browser closed by default the catalogue holds 9/12, so one generation is 148 collections and three are 444.

Not proven: the run with three generations per surface and ten selections (scratchpad `load.py`) did not finish for lack of disk. EN 1998 and EN 1993 are unmeasured.

Reactor (framework, live tree only, not compiled): a surface cut for want of arena room was retried only when all missing rows fitted, was forgotten after a retry without progress, and did not keep the turn asking for work. It is now re-dirtied at the first free row, waits for more room after a retry without progress, and counts as the more-work source `arena_starved`. Four laws in `dirty-poll-surfaces/🧪️tests/🏟️arena-starved`. Run `semio-plugin-reactor-turn` and `semio-plugin-reactor-turn-limits` tests.

## Shared base of the new state (24 December, night)

- Delivered state of `~/norm-frozen` is archived as `~/norm-proof/frozen-delivered.aar`; `next-state.sh [--check] shared | norm <key>` moves the frozen tree forward, `shared-base-tests.py` builds and runs the base.
- `semio-plugin-reactor-turn`: `spawned_jobs::tests::a_long_job_leaves_half_of_each_turn_to_the_commands_between_its_slices` and `spawned_jobs::tests::neutral_queues_settle_one_job_at_a_time_in_arrival_order` fail. Known from the delivered state (coordinator), left as they are.
- `✏️s/Cargo.lock` cannot be resolved offline with this Cargo home (`plist` 1.11.0 and the typeset tree are missing). No build of the norms uses it; the web cores use `🌎️hub`, whose lock needed one edge (`hub-lock-edges.patch`).
