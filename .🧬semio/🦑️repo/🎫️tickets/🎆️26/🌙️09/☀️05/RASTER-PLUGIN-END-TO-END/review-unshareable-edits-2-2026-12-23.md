# Review 2 of `unshareable-edits.patch` (2026-12-23)

Read-only review of `/private/tmp/r6` against `/private/tmp/r6-base`. The patched files in the live tree were identical to the base at review time. Rust was not compiled; every Rust statement below comes from reading the code.

## Verdict

**Not safe to apply as a whole.** The TypeScript half behaves and passes its tests. The native Rust half can stop a document from sending anything after a reopen, can overwrite folder data, and does not show kept edits on the seeded open path. Blocking: 1, 2, 3, 4, 5.

Paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/`. `actor/` means `🖥️native/🎭️actor/`.

## Blocking

### 1. Native: after reopening a hub document with one kept edit, no later edit is ever sent
- The `.spr` log has no `target` field (`history_edit_from_envelope`), and `envelopes_from_history_edit` returns `target: Vec::new()` and `transaction: None` (`🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs`).
- `restore_local_only` runs `withhold_unshareable` over these restored events. The new rule treats an empty target as "the whole artifact": `overlaps(&[], x)` is true.
- So every operation logged after the first oversized one is classified as kept, including edits by other users and edits the hub already acknowledged.
- Every new edit then overlaps a kept item with an empty target, so it is kept too. Nothing is sent again and the two users diverge.
- `history_events` also returns all edits first and all transitions last, so "after undo" edits are still classified against the undone edit.
- This is a regression: the old rule used only `dependencies`.
- The new Rust law (`an_oversized_edit_and_the_edits_after_it_survive_reopening_a_hub_document`) asserts only that ids are on disk, so it passes with this bug. Its "after" and "later" edits have targets distinct from "large" and are meant to be independent.

Fix direction: persist the kept set and its classification explicitly, or persist `target`, `transaction` and `inverse`. Do not reclassify from a log that lacks them.

### 2. Native: an edit that is oversized only with its inverse is not recognised after restart, and can be erased
- `history_edit_from_envelope` writes `inverse: Vec::new()`. The restored envelope is therefore `diff` only.
- If `diff <= 262144 < diff + inverse` (typical for overwrite or delete of a large region), it is not restored into `local_only`.
- It is then never sent, has no notice and is not redelivered.
- If any other edit is kept, `recall_local_only` sets `folder_held_hash`, and `install_hub_seed` overwrites the folder with "pair + local_only". The inverse-oversized edit is gone. The old code left the folder untouched (diverged).

### 3. Native seeded open: kept edits are redelivered to nobody
- `spawn_actor` calls `seed_hub_document` before `open()` has inserted the document, so no subscriber can exist yet (`actor/🏠️native-artifact-host/🦀️.rs:63-80`). `broadcast` receivers created later do not see earlier events.
- The new `self.redeliver(self.local_only.clone())` in `seed_hub_document` is therefore lost. `setup()` does not read the folder afterwards because `current_pack` is already set.
- The wgpu shell uses this path (`set_document_seed`). After a reopen the author does not see the kept edit, although the status says it is saved here.
- The old code did not show it either, but the change claims this and no test observes the events.

### 4. Native: seeding now overwrites a folder log that holds other unsent edits
- Old: a fresh session with `folder_held_hash == None` saw the folder as `Foreign`, diverged and left every byte on disk.
- New: when `recall_local_only` finds a kept edit, it adopts the folder hash, and the commit replaces the log with "pair + local_only".
- Edits that were in the old log, never acknowledged and not classified as kept are destroyed. Examples are edits queued offline before the close, or edits made before the large one. The outbox is not restored from the folder, so nothing else holds them.
- Bug 1 masks part of this today (almost everything after the large edit counts as kept). Fixing 1 alone widens this loss.

### 5. Native: kept edits are unbounded, but the archive is capped at 80 MiB
- Native uses budget `usize::MAX`; `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` is 64 + 16 MiB and `encode_document_archive_bytes` refuses more.
- Past that, `refuse_folder_archive` holds edits in memory only. They are lost on restart while the notice says they are saved here. The new edit is not refused.
- If "pair + kept" exceeds the cap, `install_artifact_bootstrap` now returns `Err` (the `kept_bytes` encode), leading to `fail_artifact_bootstrap` and retry: **the document never opens**. `install_hub_seed` likewise fails to seed. The old code could not fail to open because of kept edits.
- Native needs a budget below the archive cap that also counts the pair, and seeding must never fail because of kept bytes.

## Major, not strictly blocking

6. **Empty-target poisoning in a live session (TS and Rust).** Once anything is kept, one operation with an empty `target` is held, and because it is then a kept item with an empty target, every later edit is held. Many mutation leaves can return an empty target. "Later independent edits are still sent" does not hold after such an operation. The same wider rule also holds commit and checkpoint transitions, and later ones that depend on them.
7. **Dependents by reference are still shared.** The rule compares address prefixes and `dependencies` only. An operation at a different address that refers to a kept node or asset (create a layer naming a kept asset, move a node into a kept group) is sent, and the other user receives a dangling reference. Not worse than before.
8. **TS: a real quota failure does not refuse.** The 48 MiB budget is checked, but if IndexedDB rejects the `localOnly` write, the edit stays in memory with `edit-not-stored` and is lost on reload. The intent asks for a refusal.
9. **Partial transaction on refusal or late growth.**
   - TS: queued operations that `sortKept` refuses are filtered out of `refused`, stay in `state.outbox` (only `held` is removed) and are still sent, while their retention bytes and pending entries are dropped.
   - Native: `refuse_unkept` withdraws the queued ones too, so the two hosts differ.
   - Operations already sent or in `pending_batches` cannot be pulled back in either, so others can see half a transaction.
10. **Native event lag.** `redeliver` now sends one `DocumentBackbone` event per envelope on a `broadcast::channel(256)`, for the whole outbox as well as kept edits, where the reseed path previously sent one `RemoteMutations`. The wgpu shell does `Lagged => continue`, so a large outbox or kept set is silently thinned in the author's view.

## Minor

- `install_artifact_bootstrap` sets `last_written_hash` and `folder_held_hash` from the input bytes. `append_archive_history` can return different stored bytes, which would later read as `Foreign`.
- `recall_local_only` swallows read and decode errors, and the bootstrap path then writes over the folder without the kept edits.
- Undone kept edits (`local_undone`) are in memory only, so redo after a restart cannot bring one back.
- The permanent notice says "This image ..." for any oversized edit.
- The wasm actor now refuses every oversized edit (it has nowhere to keep it). This is consistent with the intent, but it is a visible behaviour change for wgpu in the browser.

## Compile check (by reading)

- I found no new signature, match-arm, import or struct-literal error in the changed Rust. The one exhaustive match on `CommandRejectionCode` (wgpu overlay) has the new arm, the removed `local_only` and `refuse_oversized_batch` have no remaining users in wasm, and `KEPT_MAXIMUM_PAYLOAD_BYTES` is re-exported.
- **Already broken in base and live, not caused by the patch:** `FolderEndpoint::write_archive` returns `Result<(), String>` (`actor/🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs:146`), while `persist_write_archive` hashes its `Ok` value (`actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:37-40`). The native crate should not compile until that is resolved, so the new native laws cannot have run.

## TypeScript runs

Run on clones of `r6` and `r6-base` in the session scratch directory, with the live `node_modules` and a `--preload` stub for the payload transfer module (its `👷️worker/🫥️payload-transfer/🟦️.ts` is missing).

- `📮️hub-outbox/🧪️tests/🏠️local-only`: 10 pass, 0 fail.
- All `*.test.ts` under `👷️worker` and `🔄️sync/🧪️tests`, one process per file: the same two files fail in base and patched (`📏️refused-edit`, `📥️original-replay`). No new failure.
- These tests do not cover the native findings.

## If a partial apply is wanted

The TypeScript worker changes with the shared fixtures, schema and i18n could land without the native actor changes, after checking 8 and 9. The Rust `withhold_unshareable` signature change and the native call sites must not land until 1 to 5 are fixed. The shared fixture and schema are read by both implementations, so a TS-only apply leaves the Rust twin and its law behind.
