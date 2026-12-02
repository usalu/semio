# Views: zoom, fit and search leave the rendered page unchanged (`[DEBUG lifecycle-stall]`)

Status: ROOT CAUSE FOUND AND FIXED (native verification pending, see Result). No wasm rebuild started.

## Who emits `[DEBUG lifecycle-stall]`
Not a fault: a TEMPORARY sampled probe `trace_idle` (every 512th call, max 24 lines, one global counter) in `🧰️framework/…/🏪️store/🔁️replay/🎮️operation/🧬️native/🦀️.rs`, added by the GET-BIM-PLUGIN ticket (`lifecycle-stall-fix.md`, never written). It prints through `eprintln!`, which the browser console reports as `error:`, so it also pollutes the console-error verdict. Sites: `advance.blocked`, `advance.probe-none`, `edit.idle`, `effect.blocked` (native) and `task.deadline`, `task.unfunded` (`🌱️derived/🦀️.rs`); a fifth, `mutation-apply.idle`, was added meanwhile in `📬️paged-one-item/🧬️mutation-apply/🦀️.rs`.
All 24 samples in `🗑️generated/a-sVhmZy/views/console-*.log` are `edit.idle stage=Edit demand={copy 114, capacity 0, depth 2}` with a 1 MiB grant: the Edit stage of `NativeSemanticPreparation::advance_edit` answers `Progress(default)` thousands of times in a row (zero progress, never blocked, no deadline), so the typed operation never settles and the page never re-renders.

## Why view actions hit it
`zoom-in`, `fit-*`, `go-to-page`, `set-query`, `next/previous-hit` run `ViewCommandWork` (`✏️editor/🫧️transient/🧵️work/🦀️.rs`) which emits `CompleteWithEphemeral { transient: [SetView], presence }`. `SetView` is declared with `protocol::retained_set_record!` (`🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs`): the whole authored record (two Strings, three u32, bool, Option) is cloned under grants by `RetainedSetFieldLeaf` (`🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🎛️set-field/🦀️.rs`) inside the transient publication (`🔌️plugin/🫧️transient/🧵️publication/🧬️native`), driven through `ArtifactDerivedOperation::step_task` -> `NativeSemanticPreparation::advance_edit` -> `ClonedSemanticEdit::advance`. The set-field leaf returns `Progress(default)` without error at several guards (work quote `selected == 0 || selected > maximum_work_units` at `decide_reply`/`inverse`, `retained_mutation_demand_fits`, `check_paid` -> `None`). Which guard fires in the browser is the open question; the same family is the BIM `setView`/`engagementInput` "publication-stalled" (coordination plan 11-29 13:40), also unresolved. Leading hypothesis: the work quote of the record clone (Strings) exceeds the ceiling the probe opens (`probe_ceiling` from `available_work_hint`), and the step is retried forever with the same ceiling.

## Native coverage
- Crate `semio-s-artifact-stdio-pdf-viewer-view-modes` is the read-only "Pages" overview window (`DocumentWindowKit`); it has nothing to do with zoom, fit or search and never touches the transient lane.
- Existing view tests: `view_intents_reduce_to_the_fixture_script` (pure reducer) and `view_and_presence_tools_declare_the_transient_and_presence_lanes` (contract only). Nothing drove a view action through the registered typed operation, which is why native was green while the browser stalls.
- New regression test (not yet run): `window_view_actions_settle_through_the_registered_typed_operation_and_leave_the_document` in `✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🦀️.rs` (package `semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests`). It dispatches all ten view actions with `dispatch_fixture_action`, settles each with `settle_registered_typed_operation` and asserts the document is unchanged. A stall shows as a settle refusal (`publication-stalled`).

## Diagnostics removed
All `trace_idle` calls and the function (6 sites in `replay/🎮️operation`, 1 in `paged-one-item/🧬️mutation-apply`) are gone; no `[DEBUG` eprintln remains in `🧰️framework` on this path. Not compiled yet. When the root cause is found the stall guard should name the idle step in its typed fault instead of a trace.

## Running one suite against the staged product
Harness agent's route: `repo tools exec --light bun -- T/run-suite.ts sweep-views-history.ts view-en view-de` (capacity grant, output `🗑️generated/run-suite/<suite>/journey.json`). My own runner was deleted in favour of it.

## Blocked
Every `repo cargo` run (log `🗑️generated/views-stall/native-1..3.log`, 16 min lost) dies in source admission: "`~/.l/3f08/s/repo-N/.storybook` kept changing (it vanished)" — the replica mirror churns while it is read, not the real `.storybook`. `retry-views-native.sh` (background) reruns the test up to 12 times when quiet; read `native-3.log`.

## Next
1. Get the native test to run; with the probes removed, add temporary asserts or a typed `StallReason` return to find which guard answers idle (expect the work-quote guard in set-field `decide_reply`).
2. Fix at the quote/ceiling, keep the test, then include in the coordinator's single combined wasm rebuild (needs rebuild; not started).

Files: this md; `retry-views-native.sh`; registered-edit tests `🦀️.rs`; `…/🔁️replay/🎮️operation/🧬️native/🦀️.rs`, `…/🌱️derived/🦀️.rs`, `…/📬️paged-one-item/🧬️mutation-apply/🦀️.rs` (probe removal).


## Result (measured 11-30, native-14..17 with `--nocapture`)
Targeted probes (all removed again) narrowed the idle step down exactly:
- The silent zero is NOT in the set-field leaf, the custody post reads, `ClonedSemanticEdit`, nor the early guards of `MutationApplyEdit::advance_impl`: none of those probes fired.
- `NativeSemanticPreparation::advance_edit` returned `Progress(zero)` 4096 times; inside it `MutationApplyEdit::advance_impl` was at `Stage::Decide`, with the receiving frame `Empty`, `last_work = 0` and the same quote every turn: `d = {copy 193, depth 1}`, `q = 1`, grant `maximum_items 1`.
- Cause: `RetainedMutationOwner::decision_work_demand` quoted the two binding steps (bind the mutation, bind the original) as a hard-coded `Ok(1)`, but `RetainedCloneSource::bind` costs `lease.duplicate_work_demand()` = `SealedShared::DUPLICATE_WORK` = 3. The edit funded exactly the quote (1), so `bind` hit its guard `effect.remaining_work_units() < binding_work_demand` and returned `Ok(Some(Default::default()))`: zero progress, no error, no state change, forever (same for `inverse_work_demand`'s diff binding). The publication then spun to the 4096-unit stall ceiling. Every mutation whose source needs a lease binding is affected (SetView, and the BIM `setView`/`engagementInput` stalls).

## Fix
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs`: `decision_work_demand` and `inverse_work_demand` quote the binding steps with `binding_work_demand` of the exact source being bound (mutation, original, diff) instead of `1`.
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs`: `RetainedCloneSource::bind` refuses with a typed `InvariantViolated` ("granted less original work than its quote") when the work grant is below its quote; the item/copy/depth grant axes keep their soft retry (their callers pre-check the demand and a law test pins it).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`: `advance_impl` refuses typed (`InvariantViolated`) a funded stage turn that neither advanced, spent work, nor left a frame in flight, so no quote mismatch can idle silently again; the publication stall fault now carries that cause.
- Framework test: `sealed_clone_source_binding_below_its_work_quote_is_a_typed_refusal` in `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️tests/🔐️custody/🦀️.rs` (package `semio-framework-value-clone-source`).
- Run helper: `views-run.sh` (retry wrapper). Build note: any framework edit rebuilds ~290 units, 25 to 60 minutes with other agents compiling.

## Native fix — handoff (12-01)
Files changed (all kept, no migration code):
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs`: `decision_work_demand` / `inverse_work_demand` quote the binding steps with `binding_work_demand` of the exact source (was hard-coded 1; a lease alias costs `DUPLICATE_WORK` = 3).
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs`: `bind` refuses typed (`InvariantViolated`) when granted work is below its quote.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`: `advance_impl` refuses typed a funded stage turn with no progress, no work and no frame in flight.
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🎛️set-field/🦀️.rs`: `check_paid` accepts an unbound binding (`Some(self.x.is_some())`, was always `Some(true)`, which made the first decision turn fail), returns typed `unfunded()` instead of silent zero; `decide_reply`/`inverse_reply` guards likewise.
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🧪️tests/🦀️.rs`: existing calls pass work `4096` instead of `1`; new test `retained_mutation_quotes_each_source_binding_at_its_alias_cost`. NOTE: crates `semio-framework-replication-retained` and `semio-framework-value-clone-source` already exceed the 262144-byte source boundary in test mode (271917 / 272626), so their tests cannot run until carved; the test is unverified.

Runs (`🗑️generated/views-stall/native-N.log`): 7 to 17 pinpointed the cause with probes (Decide stage, frame Empty, work 0, q=1 vs bind cost 3). Run 18 (fix 1): stall gone, finished in 0.13 s, new failure `SetPresence` close. Runs 20 to 26: same failure, `InvariantViolated "retained set-field leaf lost its source or phase"` at registered-edit `🦀️.rs:1113`.
Finding for run 24 to 26: the SetPresence preparation (leaf phase 3, decision flight pending) is closed while still preparing: `publish_mounted_typed_operation_unit` enters `advance_closing_publication` because the pending publication `is_closing`; `PendingArtifactStorePublication::begin_close(cause)`, `fault_typed_operation_publication_with` and `cancel_stale_publication` were NOT the callers (probes silent). The leaf `close_reply` then fails `!self.flight.idle()` (set-field leaf cannot close mid-flight), and that close failure replaces the first cause as the reported primary.

Temporary diagnostics still in the tree (mine, remove): `[PROBE pending.begin_close ...]` in `🔌️plugin/🧩️composition/📬️publication/🦀️.rs`; `[PROBE ephemeral.begin_close ...]` in `🏪️store/🫧️ephemeral/📤️ephemeral-one-item-publication/🦀️.rs`; `[PROBE transient.stale ...]` in `🫧️ephemeral/🌫️transient-and-interaction-stores/🦀️.rs`. Others' probes were swept by someone at 01:18.
Next step: run 27 (queued, `--nocapture`) names who starts the close (ephemeral begin_close backtrace / stale generation). Then fix that cause, and make the leaf close settle a pending decision flight instead of `invalid()`. Then remove the probes.

### Update (end of my run)
- All my `[PROBE ...]` diagnostics are removed (verified by grep over `🧰️framework`).
- Run 27 backtrace: the SetPresence publication close is started by `PresenceStore::advance_publish_one` (`👥️presence/👥️presence-store-and-peers-publication/🦀️.rs` ~line 291), called from the typed-operation publication unit while the preparation is still at leaf phase 3. Its three closers are: `self.close_started` (store closed), `publication.cancel_requested`, and `self.generation != publication.expected_generation` (stale: the presence store generation moved while the preparation was running, most likely because the same view action publishes presence twice or another presence publication committed first). The next run should print which one fires (run 28/29/31 were blocked by a concurrent compile error in `semio-plugin-runtime-instances` and by machine-wide cargo queueing; no result).
- Then: (1) fix the cause of that close (probably the expected generation captured at preparation start vs a commit by a sibling presence publication), (2) make the set-field leaf `close_reply` settle a pending decision flight instead of `invalid()`, (3) rerun `window_view_actions_settle`, (4) run the retained-crate test after carving the crate below the 262144-byte boundary.
