# 🚫️ Review 3: refusal of unshareable edits (2026-12-23)

Reviewed: `/private/tmp/r6-base` → `/private/tmp/r6` (`unshareable-edits.patch`). No source edits, no cargo, no git. Rust findings come from reading only.

**Verdict: do not apply yet.** Findings 1 and 2 block. Finding 3 must be settled before the behaviour is claimed for raster.

`patch -p1 --dry-run` on the live tree reported no failed hunk.

## 1. BLOCKER: native hub + folder document with a kept-back edit is still overwritten or resurrected

`folder_unshared` is checked only in `install_artifact_bootstrap`. Every other folder path relies on `folder_diverged`, which other code clears. Files are under `🏪️store/🔄️sync/🖥️native/🎭️actor/`.

**a. The kept-back edit is overwritten.**
1. `keep_unshared_folder` sets `folder_diverged = true`.
2. The person makes any edit. `persist_operations` builds on `current_archive`, which bootstrap replaced with the hub pair (without the large edit). The write is refused and the archive is held in `unsaved`.
3. Any watcher event reaches `handle_external_change`. With `unsaved.is_some()` the probe answers `Held`, so `folder_diverged` is taken (cleared) and a retry is scheduled.
4. `persist_write_archive` checks only `folder_unread || folder_diverged`, so `unsaved` is written over the folder. It lacks the large edit, so `append_archive_history` writes a full record. With the `Pack` endpoint the file is simply replaced.

**b. The folder is read back over the hub state.**
1. `install_artifact_bootstrap` skips the write but still sets `last_written_hash` to the hub pair's hash (`🔗️actor-hub-link-and-bootstrap`, `if self.folder.is_some()`).
2. At the next watcher event with nothing unsaved, the unchanged folder therefore counts as an external change.
3. If the hub has operations the folder lacks, `externalHistoryReplaced` reloads the document from the stale folder, so this user diverges and the refused edit reappears. Otherwise `deliver_remote_operations` hands the refused edit to the program.

The event log is one file for all documents of a folder, so watcher events from other documents or blob writes are enough.

Fix:
- Refuse in `persist_write_archive` while `folder_unshared`.
- Return early from `handle_external_change` while it is set.
- Do not set `last_written_hash` in bootstrap when the write was skipped.
- Add a law: open such a folder, edit, fire `ExternalChanged`, and assert the folder bytes are unchanged.

Related, by design but worth deciding: the folder stays frozen for every later session, every later edit is missing from it, and the status reads `external-divergence` ("the folder changed"), which is not what happened. There is no way out in the UI.

## 2. BLOCKER (small): a Rust test now fails

`🔄️sync/🧪️tests/🧪️command-rejection/🦀️.rs`, `the_code_set_is_the_schema_code_set`: `assert_eq!(codes.len(), 10, …)`. The schema now has 11 codes. The patch does not update it.

Also missing, not failing: `ShellHelpers/🧪️tests/🧫️fixtures/🧫️command-rejection/🔣️.json` has no notice row for `local.too-large-to-share`. The `LocalCode` union in `🧪️command-rejection/🟦️.ts` does not list it either.

## 3. HIGH (verify; predates this patch): the raster guest probably refuses the edit before the new code sees it

- The raster document store installs `with_original_edit_message` (`✏️editor/🌱️initialization/🦀️.rs:29`).
- With a backbone attached, the publication encodes its message inside the guest (`⚙️engine/🧳️bundle/📤️message/🦀️.rs`).
- That encoder caps `DiffPayload` at `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES` (`🧵️operation-wire/📤️edit/👁️.rs:34`) and fails with `OwnershipLimit`.
- `AddLayerAsset` is not `sync_bounded`, so no earlier, typed refusal catches it.

If this reading is right, a large import in raster (and in every app with original edit messages):
- fails as an internal publication fault, not with the EN/DE `local.too-large-to-share` reason;
- fails in folder documents too, against "folder/local documents accept it".

Nothing is lost or sent. The laws of this patch feed envelopes straight into the port or actor, so none of them would notice. Before applying, run one guest-level law: a real raster store with a backbone attached and an image above 256×256.

## 4. MEDIUM: entries an earlier browser build kept back

`📮️hub-outbox/🔁️restore/🟦️.ts`:
- The entries stay in IndexedDB and are reported on every open. They are no longer shown in the program, and nothing lets the person view or export them. An edit that used to read "saved here" now vanishes with "Change not applied".
- Their ids are not added to `refusedEdits`, so anything queued that depends on one is sent. The real hub refuses unknown dependencies; only the mock in the law accepts `a-checkpoint`.

## 5. MEDIUM: wording claims more than is true

- The notice says "the image is too large" for every oversized operation, whatever it is (paint stroke, text, CAD or other import, replacement input).
- The import warning is generic for every program and says the image "will not be accepted". Programs that store images as blob references may well accept it. It also judges decoded RGBA size, not the operation actually produced.
- Above the 64 MiB port ceiling (raster allows 16,777,216 pixels, which is exactly 64 MiB of RGBA before overhead) the path is still `backbone-capacity` or `malformed` with no retraction. This predates the patch.

## 6. LOW

- The patch also changes `FolderEndpoint::write_archive` from `storage.write_archive` to `append_archive_history`. This is a folder-format behaviour change outside the stated scope. Bootstrap discards the returned stored bytes and records the hash of its input, so its own write can later look external. Confirm it is intended.
- A small edit made before the retraction arrives is refused only if it declares a dependency or shares the transaction. Domain dependencies are usually empty, so for example a rename of the refused layer is shared. All replicas converge, with a replay message.

## Checked and found sound

- One edit stays one unit: multi-operation commits get an edit-group transaction, `document_backbone_batches` never splits a transaction, and open tool transactions are announced only at close.
- Retraction reaches the program on all paths read: browser actor port, Shell-local instance, wasm actor, native actor with wgpu and MCP relays. `withdraw` returns a report, so views re-project.
- Native refusal returns before persist, retention or relay, and does not stop the actor.
- No compile error found by reading (imports, removed fields, `CommandRejectionCode` matches).
- TypeScript: the new law passes (5/5). Store worker, sync, host-effects and backbone-batch tests give 175 pass, 8 fail and 5 errors on `r6`, against 173, 8 and 5 on `r6-base`; the failures shown have the same names. They were run on a scratch copy with `node_modules` linked.
