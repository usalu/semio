# 🔎️ INTERNAL on `artifact_export` and `action_prepare` (diagnosis, read-only, 2026-12-12)

Nothing was built or edited. Sources: `🗑️generated/{c14,gwf,gwf2}-validate.txt`, `c14-framework-capability.txt`, `gwf2-framework-capability.txt`, `c20-chain.txt`, `c20-note-export-stall*.txt`, `.cache/f/runs` (the 12/11 04:00-06:06 runs have empty `output.log`, nothing to read there) and the Rust sources as they are after the 12/12 15:24 replica batch.

## What the logs say

- The INTERNAL replies in `c14-*`, `gwf*` and `gwf2-*` (12/10 14:00-14:36) are identical in every flow. They are the `plugin.document-load.failed` fault of the guest, passed through the gateway unchanged, and so is the one in `c20-chain.txt` (12/11 05:15, `post-component flow-validate`). Calls: `artifact_export` after `artifact_create` and `artifact_validate` succeeded (4 s and 7-24 s), and every `action_prepare` on the same fresh note (`framework.createAlternative`, `note...cmd.addBlock`). `capabilities_*`, `artifact_create`, `artifact_validate` never fail. Each failing call takes 70-75 s: about 30-40 s to open the instance, then the 30 s ceiling.
- Message (all 8 samples): `document archive load made no progress for ~30.0e6 us (ceiling 30000000us): its archive unit stayed starved on items and its grant never funded the quoted phase [...] archive op=N state=Running phase=HydrateParent ... demand=Ok(capacity 8240, depth 4) funded=Some(true) history[absent] hydration[phase=Fold record=0 ... progress {completed:1,total:2} active=false fold_job=completed=1 output_ready=false rejection_ready=false diagnostic=None last_wait=[]]] gate=none fuel=99.6M deadline_exceeded=false`.
  - The document is an empty note (history total 2). The load sits in `HydrateParent`, hydration `Phase::Fold`, with the fold job alive but neither output nor rejection ready.
  - `funded=Some(true)`, grant 1.0M items: the quote is funded. The words "starved on items" are a misleading label (see 1).
  - `last_wait=[]` means no quote-wait / silent-exit site wrote a reason in that build (those were the 12/10 `last_wait` hooks), so nothing is blocked on a quote.
  - Ladder trail (oldest first): in each host turn the loop `L f=99.6M i=26,24,22,...,16` runs the archive unit `24p` (non-empty progress, exactly 2 items each, fuel hardly moves), then at `i=14` every other unit is `D` (deferred) and `24S` (archive unit starved: `available_items < DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS = 16`) and the turn ends. So the load is neither deadlocked nor lacking a grant: it advances in ~7 fold steps of 2 items per turn, and the turn is item-bound.
- `c20-chain.txt` (12/11 04:26-05:15): `gateway-build`, `note-build`, `gis-build`, `stdio-text-build`, `stdio-build` all exited 1, so the 05:15 `flow-validate` INTERNAL and the 05:10 `note-export-stall` INTERNAL ran against the OLD gateway and OLD components. Nothing built in the 12/10-12/11 fixes was exercised at 05:30.
- 12/12 runs (c20/c21 in `🗑️generated`) are not INTERNAL any more: `backend-unavailable` (bun `SyntaxError: Export named 'ownedRequesterEnvironmentV1' not found in .../host-capacity/🎫️gate/📖️status/🟦️.ts`, already fixed by the 15:24 merge, see `🔎️lost-merge-2026-12-12-1524.md`) and 300 s to 1481 s `timeout` in `artifact_create`/`capabilities_describe` (host load).

## Where it maps to INTERNAL

1. Raise: `🌉️mcp` has no special code. Guest fault `plugin.document-load.failed` is built in `expire_stalled_document_archive_loads` (`🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs:664-676`) and unmapped faults become `INTERNAL` (`🌉️mcp/⚠️errors/🦀️.rs:42`). The gateway is not the cause.
2. Trigger (the only path that fires within the observed ~30 s): `poll_document_archive_load` (`🧵️instance/🔌️plugin-app-impl/🦀️.rs:~855`) calls `archive_stall.observe_poll(now, seen.completed, live)` then `expire_archive_stall`. `ArchiveStallTracker::observe_poll` (`🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs`) expires when `completed` is unchanged for 30 s (`DOCUMENT_ARCHIVE_WAIT_CEILING_US`) or 64 polls (`DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS`).
3. The `axis="items"` label in the message: `ArchiveStallTracker.axis` is set by `starve("items")` for the last ladder pass (`close-maintenance/🪜️maintenance-ladder/🦀️.rs:129`, `ArchiveGate::Starved` of the archive unit) and is reported by `expire_archive_stall` as if the grant was never funded. It is the normal end of every item-bound turn, not the cause.

## Root cause (most likely, not proven by a run)

The stall witness is `status.completed`, and during the Fold phase of an Envelope hydration it does not move while real work is done:

- `completed = settled + fold.0 + stage + members_done + decoded` (`document-archive-load/🦀️.rs:325`), `fold.0 = hydration.progress().completed = fold_job.completed() + record_index` (`💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs` `progress()`; `HydrateParent` sets `active.fold` from it in `🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:~362`).
- `fold_job.completed()` is the fold coroutine's pulse counter. For an empty history it sits at 1 until the whole fold finishes. Per `🔎️hydration-fold-handoff.md`/`🔎️hydration-fold-batching.md` an empty-history fold needs ~312 one-item receiving steps (7 with batching at 1024 items); here each turn is item-bound at ~7 steps and each host turn costs 1-several seconds under load, so the fold needs well over 30 s / 64 polls while `completed` stays 1.
- The same stall (completed frozen, turns cost a constant ~110-128 M fuel) is the `Running 118/120` plateau of 12/09-12/12 (`🔎️note-export-stale-instance.md`, `c20-note-export-stall.txt` BUDGET_EXCEEDED after ~200 s): a load that is crawling, not stuck, being failed (INTERNAL) or running out of the gateway budget (BUDGET_EXCEEDED).

So two coupled defects: (a) per-turn fold quantum is 1 retained item (a 20-30 s load budget cannot fund a ~300-turn fold), (b) the stall detector does not count fold steps as progress.

## Source state after the 15:24 replica batch (important)

- `🏪️store/.../💧️hydration/📥️fold/🦀️.rs` and `🧬️hydration-types-constructors-and-drive/🦀️.rs` (mtime 12/12 15:24:30), `🔁️fold/🏗️birth/🎟️original/🦀️.rs` (15:24:32), `🗃️document/🗄️document-archive-load/🦀️.rs` (15:24:04) and `🔌️plugin-app-impl/🦀️.rs` (15:24:04) were rewritten by the batch. The 12/10 hydration fixes are NOT in them any more: no `with_native_receiving_exact`, no `last_wait`, no `step_items`/batching (`original_step_demand(body)`, `step_original(native, body)` take no `items`), `fold_step_quote` uses `with_native_receiving_quoted` with one item, `diagnostic()` has no `last_wait`.
- Compile break: `🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:366` (mtime 12/11 04:30) still calls `active.note_hydration_work()`, which is defined nowhere in the tree now (grep over `🧰️framework`, `.cache/f/lost` and the ticket folders finds only that call). `ActiveDocumentArchiveLoad` in the batch-written `document-archive-load/🦀️.rs` lost it. The crate `semio-os-mcp-plugin-instance` (and everything above it) cannot compile until it is restored. The method was the hydration-progress witness: it must have counted fold work into `completed`/the stall witness (its exact body is lost; `lost-merge-2026-12-11.md` and the lost store hold no copy).
- Git history cannot be read (`git log -S`: `unable to read tree`).

## Minimal fixes (in order)

1. Restore the missing symbol so the tree compiles: add to `ActiveDocumentArchiveLoad` (`🗃️document/🗄️document-archive-load/🦀️.rs`) a monotone `hydration_work: u64`, `pub fn note_hydration_work(&mut self){self.hydration_work=self.hydration_work.saturating_add(1)}`, and add `hydration_work` into `document_archive_load_completed`'s `settled` (or `decoded`) argument in `status_with_decoded` and into `total` accordingly (total must stay >= completed). Update the fixture/oracle of `document_archive_load_completed` (language-agnostic case rows in `🧫️fixtures`).
2. Make the progress witness real: with (1), every fold step that spends work (the `item` branch at `🦠️envelope/.../🦀️.rs:362-368`, already guarded by `spent == empty && work_before == work_after && phase == phase`) bumps `completed`, so a crawling fold restarts the 30 s / 64-poll wait and only a really frozen load faults. This is the minimal fix; it also stops `starve("items")` from naming a healthy load.
3. Raise the fold quantum so the load needs turns in the single digits: re-apply the 12/10 batching (`🔁️fold/🏗️birth/🎟️original/🦀️.rs`: `step_original(native, body, items)`, `original_step_demand(body, items)`, `original_batched_step_work`, `batched_step_grant`, `📦️batch/batch.json`; hydration `fold_step_quote` with `quoted_items`, `with_native_receiving_exact` and `last_wait`). The tests/notes for this exist (`🔎️hydration-fold-batching.md`: 0 edits 312 -> 7 turns). Verify the current tree against that note; the batch removed it.
4. Diagnostics: make `expire_archive_stall` ignore `archive_stall.axis` when `document_archive_maintenance_is_runnable(grant)` is true (axis only for a never-funded grant), otherwise the next log again blames "items".

## Verify (when `repo` works)

1. `repo cargo -- check -p semio-os-mcp-plugin-instance` (compile of `note_hydration_work`).
2. Rebuild the note component, then `🧪️flow-validate.jsonl` and `🧪️flow-framework-capability.jsonl`: expected `artifact_export` and `action_prepare` ok, no `document archive load made no progress`; if it still faults the message now carries `last_wait=[...]` naming the axis (needs 3).
3. Note the 12/11 05:15 INTERNAL was produced by old binaries because all five builds failed (`c20-chain.txt`); do not treat it as evidence about the source fixes.
