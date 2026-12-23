# 🔎️ Adversarial review: refusal.patch (with write-archive and false-diverged-after-refusal)

Verdict: **do not land as is** (findings 1 and 2; 3–5 miss the stated intent).

Method: code reading of `/private/tmp/r10` and a scratch copy of the repo with the four patches applied. No cargo, so compile findings come from reading. TS: `refuse-unshareable` 3/3 and `hub-outbox/unshareable-edit` 5/5 pass; `command-rejection/🟦️.ts` runs 0 tests under `bun test`.

`r10` does not contain `local-edit-limit.patch` (there is no `edit_limits` / `DocumentEditLimits`), so `🚫️refuse-unshareable/🦀️.rs` cannot compile there, and the combined tree has not been compiled by that copy. All four patches apply to the current tree (my scratch copy omitted three deleted test files, so those deletion hunks were skipped there).

## Ranked

### 1. Data loss: a folder holding an old kept-back edit is frozen for good
`📁️actor-folder-persistence-and-watcher`, `keep_unshared_folder`, plus the `folder_unshared` guards in `persist_write_archive`, close drain and artifact bootstrap.

- One previously kept row sets `folder_unshared`. From then on **nothing** is written to the folder: not later small edits, not hub edits, not the hub bootstrap pair.
- The only other copy of an unacknowledged edit is the in-memory outbox. Edit offline (or close before the ack) and the edit is gone. Close drain skips the flush (`flushable = !self.folder_unshared && …`).
- The folder stays at the old state on every open, and external changes are ignored.
- Both earlier versions wrote every edit to the folder, so this is worse than `r2-backup`. The notice only speaks of the oversized image, not of "later changes are no longer saved here".
- Also: `current_archive` / `current_pack` / `current_spr` are still set from the archive that contains the kept rows, so check that no consumer applies them ("stored, not applied").

Fix direction: keep the folder writable and preserve the old rows (append history, or copy the old archive aside) instead of blocking all writes.

### 2. Compile failure: MCP tests still build `local_only: None`
`ArtifactSyncStatus::local_only` is removed, but no patch touches:
- `🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/📡️hub-relay-and-workspace-guards/🦀️.rs` lines 23, 78
- `🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🏁️child-heads-hub-commit-and-probe-pack/🦀️.rs` lines 34, 42

### 3. Valid edits blocked: the inverse is counted although it is never sent
- `mutation_envelopes_from_edit_since` builds `inverse.payload = CausalPayload::default()`, and the causal encoder answers `InversePayload => 0`.
- The store refuses on `diff + inverse`, so in a shared document you cannot delete or replace an existing item larger than 256 KiB, although the wire would carry only a few bytes. The only way out is a local copy.
- This matches the stated intent ("diff plus inverse"), but it is worse than `r2-backup`, and the store and actor (`is_shareable_operation`) measure different things. Decide this explicitly.

### 4. Child documents: the limit is only inherited on one path
- `inherit_sent_maximum` is called only in `📨️dispatch/📤️emit` (`dispatch_group`).
- The mounted typed-operation path (`mounted.pending_child_publication`, private child group) and the time-travel member path never call it. Members have no backbone, so their `sent_operation_maximum()` is `None` and an oversized child edit in a shared document is recorded.
- The patch also raises the causal encoder's field bound from the operation maximum to the batch maximum (`📤️edit/👁️.rs`), which removes the old backstop.
- The value is sticky: after a shared emit, the member keeps the limit on those other paths even after the parent stops sending (false refusal in a local copy).

Fix direction: derive the member's limit from the parent at every member admission, not by mutating the member on one path.

### 5. Media import is exempt
`admit_apply_batch_for_purpose`: `let sent_maximum = if media_app.is_some() { None } …`, and the fold check uses that `None`. An oversized original-picker import into a shared document is therefore recorded, then retracted by the actor (or not caught at all where no actor judges it). That is not "refused before anything is recorded". If image import uses this path, it is the main case of the feature.

### 6. Group dispatch can leave traces
- `emit` pre-checks only forward bytes. A refusal on the **inverse** happens inside `dispatch_wire`, after earlier members were applied and announced.
- `compensate` then `Undo`es them. That leaves revert history and redo entries, and the applies have already cleared the previous redo entries. The document is not "exactly as before".
- If compensation fails, the error becomes `CompensationFailed` and the refusal code and message are lost.
- Draft and config mutations of the same emission are dispatched before the artifact lane and stay applied.

## Minor
- `sent_operation_maximum`: a `Channel` / `Memory` backbone, or a `Port` without told limits (`plugin_attach_backbone`), keeps the shared limit even for a folder document. I found no in-repo host relying on it for folder documents, but I did not trace every host.
- `merge_persisted_pair`: `self.event_log()?` now runs before `foreign.retire_unadopted()`, so on that error the parsed envelope is dropped unretired.
- ToolRun finalize (`admit_apply_batch`) maps the refusal but never calls `take_back_refused_transaction`. This only matters if that transaction can already be open.
- `AppendTransaction` take-back restores projection and redo (refolded from the log), but a `Branch` transition made by `release_checkout` on the first part stays.

## Checked without findings
- `apply_command`, the first and later `AppendTransaction`, and the batched fold all refuse before the ledger changes.
- Commit after a taken-back stream closes cleanly on the history path (`open == false`).
- Changed signatures (`apply_command`, `append_transaction`, `replay_mutations`) have no unpatched callers. `StoreWire` and `ArtifactStoreBatchPublication` literals are complete.
- `write-archive.patch` provides the `Result<Vec<u8>, _>` that `persist_write_archive` already expects. `false-diverged-after-refusal.patch` is consistent with it.
