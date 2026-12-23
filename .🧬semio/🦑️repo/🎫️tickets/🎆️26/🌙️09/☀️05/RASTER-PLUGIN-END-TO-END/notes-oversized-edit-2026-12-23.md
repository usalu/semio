# Edit above the sync limit (2026-12-23)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/🏪️store/🔄️sync`, `W` = `M/🏪️store/👷️worker`.
Limit: 262,144 bytes of diff + inverse per shared operation (about 64,500 pixels). **Not raised.** No raster codec touched.

## Data loss before this change (by reading; nothing was run with two users)

| Where | Author's oversized edit after reopen |
|---|---|
| Browser, folder document | **kept**: the archive is captured from the program (`FolderArchivePersistenceV1.published`), not from the refused message |
| Browser, shared (hub) document | **lost**: refused at the port, so neither the hub nor the durable outbox had it. With `dataDir` a folder mirror also exists; whether it restores the edit was not traced |
| Native wgpu, folder or shared | **lost, and every later edit too**: the actor mailbox refused the message (`artifact_actor_message_bytes` decoded it with the sharing limit), `route_document_backbone_effects` set `sync_terminal_fault`, the shell detached the document |

Two claims of the plan's addendum were not right for native: the person could not see "it could not be read" from the
actor arm (the mailbox refused before it), and the effect was the detach above. A second silent path: `relay_one_backbone`
used `decode_envelopes(..).unwrap_or_default()`, which dropped an oversized batch without any message.

## What changed

The sharing limit now applies only to what is sent. Local paths (guest port, folder log, outbox) take the operation.

- TypeScript: `decodeLocalDocumentBackboneBatch`, `isShareableOperation`; `parseDocumentBackboneTransportMessage` uses the
  local decode. `withholdUnshareable` (`W/📮️hub-outbox`) keeps the operation, and whatever depends on it, out of the hub
  outbox, stores it in the durable outbox (`localOnly`), counts it in `status.localOnly` and hands it back to the program
  after a reload or a new canonical pair.
- Rust: `decode_envelopes` is the local codec (the hub still judges with `decode_document_backbone_envelopes_exact`);
  `withhold_unshareable` in both actors; the native actor keeps the operation in the folder log, reads it back at setup
  and puts it back after a hub bootstrap or reseed. `ArtifactSyncStatus.local_only`.
- Author: the sync tab / pill of the document says, for as long as the edit exists, "This image is too large to be shared,
  it is only saved here." / "Dieses Bild ist zu groß, um geteilt zu werden, es ist nur hier gespeichert." (React and
  wgpu). The misleading "too many changes are waiting" no longer appears for it.
- Later small edits are sent.
- Other person: an imported image is two operations (`AddLayerAsset`, `CreateLayer`). Only the first is kept back, so
  the others get a layer whose image is missing; `raster.stack.asset-missing` now says why and warns that deleting the
  layer deletes it for everyone (EN, DE).

## Tests

- `W/📮️hub-outbox/🧪️tests/🏠️local-only/🟦️.test.ts`: real port, outbox and restore code; 262,144 bytes is sent, 262,145
  is kept, a later small edit is sent, an edit depending on the large one is kept, both survive a reload. **2 pass.**
- `S/🧪️tests/🏠️local-only-operation/🦀️.rs`, same fixture: **not compiled, not run.**
- `W/♻️artifact-lifecycle/🧪️tests/📏️refused-edit`: now refuses an over-long identifier (300 KiB is taken). 1 pass.
- `W/📮️hub-outbox/🧪️tests/🟦️.ts`: 16 pass. payload-reference 4 pass, folder-archive-persistence 3 pass.
- No third-party library validates this: it is a routing decision, not a computed output.

## Unverified

- All Rust: no cargo build, check or test.
- No browser run, no two users against a hub, no TypeScript type check.
- The worker does not load in this checkout: `W/🫥️payload-transfer/🟦️.ts` (another session's work, present on g1-m01 and
  g1-m07) has not arrived. Tests ran with a Bun preload that points the one import at a scratch copy. Renderer tests
  cannot load either (`🏷️labels/🚧️turn-refusal` missing), so the React notice is only transpiled.
- `📨️document-backbone-batches` and `🎚️config-facet-fold` register no test under `bun test`.

## Still open

- **Native shared document reopened from a hub seed** (`seed_hub_document`): the folder is then not read before the seed
  is committed. By reading it diverges and keeps the folder's bytes, but the program does not show the kept edit.
- **wgpu browser** (Rust wasm document actor): no storage; the kept edit lives only as long as the page. It saves nothing
  else either.
- **Other person**: a large stroke, pixel write or mask write is one operation that is kept back whole. Nothing tells the
  others. A notice for them needs a marker operation in the shared log (hub, both actors, guest ingest); not built.
- The native count after a reload is judged from the history log; an operation large only in its inverse may not be
  counted again (it is not sent either way).
- "This image ..." is the requested wording in a framework that serves every document kind.
- Signing out and discarding unsent edits now also discards kept operations of a shared browser document; they are
  counted in the warning.
- `📤️hub-outbox` (native durable outbox) is not wired into the actor, so a native shared document without a folder keeps
  the edit only until the app closes, like any unsent edit there.
- `M/📺️renderer/…/🧾️transfer-checkin-tutorial/🟦️.ts` is newer on g1-m15 and was not edited; the notice is chosen in the
  sync tab's scheduler instead.

## Follow-up after the review (2026-12-23, evening) — in /private/tmp/r6 only

Patch: `unshareable-edits.patch` (r6-base → r6, 42 files, `patch -p1`, dry run applies). Not applied to the live checkout.

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `W` = `M/🏪️store/👷️worker`, `S` = `M/🏪️store/🔄️sync`.

### Fixed

One rule, TS `sortKept` (`W/📮️hub-outbox/🏠️kept`) and Rust `withhold_unshareable` (`S/🧭️backbone-retention-…`), one fixture
(`S/🧪️tests/🧫️fixtures/🧫️local-only-operation`):

- A transaction (so every multi-op edit) is kept or shared whole; unsent queued operations of it are pulled back.
- "Builds on" = causal dependency, same transaction, or `MutationEnvelope::target` equal/prefix (empty = whole artifact).
- Undo of kept operations removes them (memory and disk) and is neither sent nor held; redo brings them back.
- **A** Kept operations no longer go through the actor's 64-message / 128 MiB retention: after the retained tail and the
  outbox they are delivered one at a time (`session.keptBackbone`). The stopgap `localOnlyBackboneWithin` is gone. Replay
  order is outbox, then kept (kept may build on an unsent shared edit, never the reverse). Browser limit 48 MiB of kept
  payload per document; a new oversized edit beyond it is retracted and refused as `local.unshareable-storage-full` (EN, DE).
- A browser document with no durable writer and no folder refuses instead of keeping in memory. The status settles only
  after IndexedDB committed. Kept records are written in their own transaction, so a full quota does not block small edits.
- **C** Native without a data directory and the wasm actor (wgpu browser): refused the same way, never memory only.
  Native rebuild: hub pair plus kept operations go to the folder in **one** write (no crash window).
- **Native reopen loss (new finding):** `seed_hub_document` runs before `setup`; the folder was not read, the seed write
  diverged, `setup` then adopted the folder's hash, and the next edit wrote the hub pair over the folder, destroying the
  kept edit. The seed now reads the folder first and merges. Kept operations are handed to the guest after a seed and
  through the hub-space backbone after a rebootstrap.

### Open

- **D (shared marker "a change by <name> could not be transferred") is NOT built.** It needs a new shared fact that the hub
  persists and replays to newcomers: a schema, both wire twins, hub storage and ingest, and shell UI, and none of the Rust
  could be compiled here. Presence is ephemeral and its flag byte is full. What others see now: nothing of a kept edit
  (no more half-pasted layer with a missing image), and no notice.
- Checkpoints: a commit naming a kept operation is held, and so are later commits (review F4). It stays counted even after
  the edit is undone, because it still names it. Needs the store to leave unshareable operations out of commits.
- Undo/removal is by undo only: deleting the layer keeps the entries and the notice. Held dependents are not released when
  their root is undone out of order (not reachable by ordinary last-in-first-out undo).
- "Builds on" sees only the declared target: an operation that reaches a kept object through another target (for example
  putting a kept layer into a group) is sent. Plugins that declare no targets hold everything after an oversized edit.
- Native after a restart: the folder log stores no target or transaction, so everything after the first oversized edit in it
  is treated as kept (safe: shown and preserved; the count can include small edits until the hub tail names them).
  Unsent small edits authored *before* it are still overwritten by a reopening, as before; the native outbox is memory only.
  A native document without a folder still loses unsent small edits on quit.
- A folder log may keep an operation the hub refused after the first kept one only if retraction of the log failed.
- Oversized envelopes without exact wire bytes and atomic original-media edits bypass the rule, as before.
- The notice says "This image …" for any payload; the wgpu pill still ranks it above offline/pending.
- No third-party oracle: this is a routing decision.

### Tests run (bun, in r6, with a Bun preload stubbing the missing `🫥️payload-transfer/🟦️.ts`)

local-only 10 pass; hub-outbox 16; command-rejection (store, via a temporary runner) 4; all other `*.test.ts` under `W` pass
except `📏️refused-edit` (1) and `📥️original-replay` (2), which fail identically on r6-base. The ShellHelpers
command-rejection test cannot load (`🏷️labels/🚧️turn-refusal` missing). `@semio-tech/*` resolved to the live checkout's
packages (identical replication sources). No full type check.

### Rust that must run (nothing compiled)

- `semio-os-store-sync`: `local_only_operation_tests` (2), `command_rejection_tests`, and
  `an_oversized_edit_and_the_edits_after_it_survive_reopening_a_hub_document` (hub-hello laws; the native-loss regression,
  expected to fail without the fix — not proven by a run).
- Whole suites of `semio-os-store-sync` and `-native` (rebootstrap/reseed delivery now goes through `DocumentBackbone` for
  hub spaces), the wasm actor build, and the wgpu renderer (new match arm and labels).

### Changed files

Worker: `📮️hub-outbox/{🟦️.ts,🏠️kept (new),🔁️restore,🗄️durable,🧪️tests/🏠️local-only}`, `🛰️hub-relay`, `🧮️hub-ack`,
`🚀️artifact-bootstrap`, `🌉️wire-bridge`, `♻️artifact-lifecycle`, `🧾️document-state`,
`🧷️actor-reservation/{🟦️.ts,🗃️state,🧊️cold-pair-transfer,📬️document-backbone,♻️guest-retirement}`.
Rust: `S/{🦀️.rs,🧭️backbone-retention-…}`, `S/🖥️native/🎭️actor/{🦀️.rs,🔌️…,🎬️…,📁️…,🔗️…,📨️…}`, `S/🌐️wasm/🎭️actor/{🎛️…,📡️…,🚇️…}`,
tests `🏠️local-only-operation`, hub-hello laws.
Codes and labels: `🔣️command-rejection` schema, `🪢️wire-contracts`, i18n `🤝️collaboration` and `📚️I18n`, `🛣️route-and-chrome`,
`💾️saved-state`, wgpu vocab and overlay arm, both command-rejection fixtures and the TS test's code type.

## Is the live state worse than before the first change? (2026-12-23, 18:30)

"Before" = `/private/tmp/r2-backup`. There an oversized edit was refused whole (browser: port refusal, the actor port then
failed every later edit; other documents: that message was dropped; native: mailbox refusal and detach). Browser cells for
TypeScript were run where stated; every Rust cell is by reading, nothing was compiled.

| Finding | Worse than before? | Evidence | Correction |
|---|---|---|---|
| New: one batch holding a small and an oversized operation (image paste) | **Yes**: the small one was sent, others got half an edit; undo then stayed local (also review 1 F3, F4 "torn") | before, the whole message was refused. New TS test failed with `batch-small` in flight | **Fixed**: a batch with any oversized or dependent operation is kept whole (TS `withholdUnshareable`, Rust `withhold_unshareable_edit` in native and wasm; restore from the folder stays per operation) |
| New: port admission counts after a kept operation | No (the port failed before too), but the whole-batch rule would have made it worse for mixed batches | `📬️document-backbone` requires the retention counters to grow by one; a kept operation releases them | **Fixed**: not refused when the batch was kept |
| R1 F0 worker does not load | No | `👷️worker/🫥️payload-transfer/🟦️.ts` is present now | none |
| R1 F1 64 kept operations make the document unopenable | Not any more | the cold path delivers within half of the retention (`localOnlyBackboneWithin`); other paths post to the host, not to the capped actor queue | none |
| R1 F2 a–g, F5, F6, F7 loss, growth, order, notice | No: each concerns only kept edits, which did not exist before | native folder never held an oversized operation before | none |
| R1 F3 undo of one kept operation | No | others never get operation or undo | none |
| R1 F4 commits after a kept edit are held, also after a reload | **Yes, in one case**: before, the edit was gone after a reload and later checkpoints were shared; now they are held | `Commit` depends on every pending id | **Not corrected**: sending a commit that names an operation the hub does not have is not a restore; the store must leave kept operations out of commits |
| R1 F4 later edits of a kept object are sent | Possibly: others get operations on an object they never received. Not run | ordinary operations have no dependencies | not corrected: needs target-based holding (the replacement) |
| R2 1 empty target poisons; 2 inverse-only loss by seed overwrite; 3 seeded redelivery; 4 seed overwrites the log; 5 kept bytes block opening; 6, 8, 9, 10 | No: they describe the unapplied patch in r6. Live has no target rule, no seed recall, no `kept_bytes`, no `redeliver`; the live seed path is as before | diff live vs r2-backup | none |
| R2 7 references by another address are sent | Same as the R1 F4 row | | none |
| Native seed diverges, `setup` adopts the folder, next edit writes the hub pair over it | No: the same path existed before; the oversized edit was never in the folder then | `install_hub_seed`, `setup` unchanged apart from `restore_local_only` | none |
| Compile: `persist_write_archive` hashes the `Ok` of `FolderEndpoint::write_archive`, declared `Result<(), String>` | Not from this change (its lines are another session's folder work) | by reading | not touched; the native crate may not compile until its owner resolves it |

Limit of the fix: after a native restart the folder log does not say which small operations belonged to a kept batch, so a
later hub bootstrap keeps only the oversized ones in the log. Before the change none of the batch was stored.

Tests run (bun, live tree): `📮️hub-outbox/🧪️tests/🏠️local-only` 3 pass (new mixed-batch case), `📮️hub-outbox/🧪️tests` 16 pass,
`📏️refused-edit` 1 pass. Rust case `a_batch_with_one_oversized_operation_is_kept_whole` not compiled. No type check.
The edited files equalled g1-server's before editing.

## Replaced design: keep nothing back (2026-12-23, night)

This section supersedes everything above. `unshareable-edits.patch` is replaced (53 files, `patch -p1`, dry run applies
to the live checkout). Base: `/private/tmp/r6-base` with the live store sources of 18:28 copied in (whole-batch keep fix).

### Behaviour

- Shared document: a batch holding an operation above 262,144 bytes of diff + inverse, or building on a refused one
  (causal dependency or same transaction), is refused whole: nothing is persisted, queued or sent, the program gets
  `BackboneMessage::Retract`, and the outcome is `local.too-large-to-share` (EN, DE: the image is too large for a shared
  document; work in a local or folder copy, or use a smaller image). No retry. Later edits go out. The browser actor port
  and the native actor stay attached. Folder and local documents take the edit.
- The same words appear for any oversized edit (a large stroke too), because the framework cannot tell what it was.
- Removed: kept entries, redelivery, seeding, dependency holding, `status.localOnly` / `local_only`, the permanent
  notice and pill, the raster `asset-missing` wording about shared images.

### Warning before the work

Place: `applyRequestFileOpenEffect` (React shell), the one path of picker, paste and drop imports. A hub document gets a
transient warning when a chosen image has width × height × 4 ≥ 262,144 (about 256 × 256).
It cannot detect: images already in a document when it is opened (the content is opaque to the framework), imports in the
wgpu shell (only the refusal there), original-media ingress (not subject to the limit), formats the browser cannot decode
(TIFF in most browsers), and images made by editing (resize, flatten, paste inside the program): those are only refused.

### Entries already kept

- Browser outbox rows marked `localOnly`: never applied or sent, left on disk, told once per open with the same message.
  They hold back no later edit or checkpoint. Discard-unsent on sign-out removes them as before.
- Native folder log of a hub document holding an oversized operation: nothing is written over that folder again (status
  `external-divergence`, one refusal outcome). The message is emitted during setup and may precede the first subscriber;
  the status stays. An oversized-only-in-inverse entry is not recognised (the log stores no inverse).

### `write_archive`

g1-server and g1-m14 are identical to the live files: the endpoint returned `()` while the caller hashed the result, so
`semio-os-store-sync-native` could not compile. Nobody claimed it. Fixed: `FolderEndpoint::write_archive` returns the
stored bytes (event log: `append_archive_history`).

### Tests

- bun, in r6 (temporary `node_modules` pointing at r6 packages, removed): `📮️hub-outbox/🧪️tests/🚫️unshareable-edit` 5 pass;
  hub-outbox 16; command-rejection (temporary runner, validates with Ajv) 4. Other `*.test.ts` under `👷️worker`, sync and
  store tests pass except `📥️original-replay` (2) and `🗄️document-archive-authority` (2), in files this patch does not
  touch; `host-outcome` and the `document-load-effects` tests do not load (`🏷️labels/🚧️turn-refusal` missing).
  Edited TS files transpile; no type check.
- Rust: nothing compiled. To run:
  - `semio-os-store-sync`: `unshareable_edit_tests::a_batch_with_an_oversized_operation_is_refused_whole_and_everything_else_is_shared`,
    `command_rejection_tests`
  - `semio-os-store-sync-tests-1`: `an_oversized_edit_is_refused_and_the_small_edits_around_it_stay_shared`, then the whole package
  - build `semio-os-store-sync-native`, `semio-os-store-sync` for `wasm32-unknown-unknown`
  - `semio-renderer-wgpu-shell-vocab`, `-shell-sync`, `-shell-dock`, `-shell-window-actions`, `-shell-tests-docs-2`

`🚀️artifact-bootstrap/🟦️.ts` is claimed by `raster-content` ("opening must not depend on kept edits"); this patch removes
the kept-edit lines there, so coordinate before applying.

## After review 3 (2026-12-23)

Patch rewritten (56 files, `patch -p1`, dry run applies to the live checkout without any hunk message).
Not applied. `A` = `M/🏪️store/🔄️sync/🖥️native/🎭️actor`.

### Fixed

- **1** Native folder holding a kept-back edit: `persist_write_archive` refuses while `folder_unshared`,
  `handle_external_change` returns before reading (the flag is never cleared), bootstrap records no `last_written_hash`
  for the write it skipped, and closing does not retry the flush. The hub seed cannot overwrite it either: before `setup`
  an existing archive probes as `Foreign` and is not written. New law
  `a_folder_holding_a_kept_back_edit_is_never_written_or_reloaded_again` (folder bytes unchanged across two edits and
  `ExternalChanged`).
- **2** Code count 11; `local.too-large-to-share` added to the Rust runner's count, the TS `LocalCode` union and the
  ShellHelpers notice fixture (EN, DE).
- **4** Previously kept entries are refused: the browser remembers their ids and transactions before judging the other
  stored entries (an atomic group as a whole), so dependents are reported, left stored and not sent. Native remembers them
  in `keep_unshared_folder`; the folder log stores no dependencies, so there only newly authored dependents are caught.
- **6** The `write_archive` change stays: it is the compile fix (the caller hashes the returned bytes).

Image blobs fetched from the hub are still added to the folder's content-addressed blob store; nothing is overwritten.

### 3: confirmed by reading (guest not changed)

- `raster/…/✏️editor/🌱️initialization/🦀️.rs:29` installs `with_original_edit_message` on the document store.
- `M/🏪️store/⚙️engine/🧳️bundle/🦀️.rs:364` requires an outbound publication whenever a backbone is attached (any
  host-bound document, folder ones included); `:395` then takes the original commit, unless a tool transaction is open or
  the edit amends one.
- `M/🏪️store/🧵️operation-wire/📤️edit/👁️.rs:34` caps `DiffPayload` at
  `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES` and fails with `OwnershipLimit`, returned as
  `VcsError::InverseRefused` (`⚙️engine/🧳️bundle/📤️message/🦀️.rs:24`).
- `AddLayerAsset` carries the image bytes inline (`🧬️mutations/🖇️add-layer-asset/🦀️.rs`, `asset: RasterImagePayload`) and
  is not in `sync_bounded` (`🧬️mutations/🦀️.rs:55`), so no earlier typed refusal applies.
- So a large import fails inside the guest, in folder documents too, and never reaches `local.too-large-to-share`.
- Proposed fix: the sharing limit does not belong in the guest's local lane. In `👁️.rs:34` bound `DiffPayload` by the
  local message ceiling (`BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES` minus headers) and let the host judge sharing, as it
  already does. The guest's retained causal decoder and recipient apply the same 262,144 cap
  (`📡️replication/🚪️io/💾️binary/🔗️causal/🛬️retained/{🦀️.rs:82,recipient.rs:21}`); give their local ingest the local
  ceiling too, keeping the hub's `decode_document_backbone_envelopes_exact` unchanged. Law: a real raster store with a
  backbone and an image above 256×256, in a folder and in a hub document.

### Seen, not changed

`install_artifact_bootstrap` writes the folder but never updates `folder_held_hash` (and ignores the stored bytes), so by
reading the next edit's probe can answer `Foreign` and diverge the folder. It predates this patch.

### Tests

bun in r6 (temporary `node_modules`, removed): unshareable-edit 5 pass, hub-outbox 16, command-rejection 4 (temporary
runner, removed). The other worker, sync and store tests fail only as before (`📥️original-replay` 2,
`🗄️document-archive-authority` 2, `host-outcome` does not load). Rust: nothing compiled; additionally run the new law in
`semio-os-store-sync-tests-1`.

### Fixed: false divergence after an artifact bootstrap

Confirms "Seen, not changed" above by reading: with a folder bound, `install_artifact_bootstrap` wrote the archive but left
`folder_held_hash` as it was, so the next edit's `probe_folder` answered `Foreign`, raised `externalDivergence` and left the
edit unsaved. With a watcher, a watcher event arriving first would have repaired the hash; the law runs without one.
No TypeScript twin of this hash bookkeeping was found, so nothing was run. Nothing was compiled.

Hunks added to `unshareable-edits.patch` (M = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync`):

`M/🖥️native/🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs`, all in `install_artifact_bootstrap`:

1. After the folder write: `folder_held_hash` takes the hash of the bytes `write_archive` answers (they can differ from the
   bytes handed in), kept in `written`.
2. On failed event delivery: after writing `previous` back, `folder_held_hash` takes the hash of what that write answers.
3. `last_written_hash` takes `written` instead of the hash of the bytes handed in.

`M/🧪️tests/🔬️unit/🤝️hub-hello-bootstrap-and-receive-laws/🦀️.rs`:

4. New law `an_edit_after_a_bootstrap_is_saved_into_the_bound_folder`. By reading it fails before the fix (a `Conflict`
   event) and passes after it. To run: `semio-os-store-sync-tests-1`. No third-party cross-check was added.

## Refusal at the source (2026-12-23, /private/tmp/r10, base /private/tmp/r10-base = live `🧰️framework` of ~19:30)

Supersedes `unshareable-edits.patch`. Nothing was applied to the live tree. No cargo: all Rust is written and checked by reading only.

### Patches

| Patch | Content | Order |
|---|---|---|
| `refusal.patch` | source refusal, backstop (actors refuse whole and stay attached), removal of the keep-locally code | after `local-edit-limit.patch` (needs `DocumentEditLimits`/`edit_limits()` to compile) |
| `write-archive.patch` | `FolderEndpoint::write_archive` returns the stored bytes; live's persist already hashes them | independent |
| `false-diverged.patch` | bootstrap keeps `folder_held_hash`; law | on a tree **without** `refusal.patch`; needs `write-archive.patch` |
| `false-diverged-after-refusal.patch` | the same change for a tree **with** `refusal.patch` (both edit the same lines) | after `refusal.patch`, `write-archive.patch` |

`patch -p1 -E` (`-E` removes the three emptied keep-locally test files). Dry runs on the live tree: no hunk message.
`local-edit-limit.patch` (19:22 state, `🧰️framework` part), `refusal.patch`, `write-archive.patch` and
`false-diverged-after-refusal.patch` apply in that order on the base copy.

### Behaviour

- One rule, `⚙️engine/🧱️store-components/📥️lifted/🏪️store/🚫️refuse-unshareable` (Rust, TS twin, corpus): diff plus inverse of one
  operation against `edit_limits().maximum_sent_edit_bytes`; `edit_limits() == None` keeps 262,144; no backbone or `None` sends nothing.
- Called at batch admission (forward), at batch fold (forward plus inverse), in `replay_mutations` (both), in
  `supersede_inputs` (sum of replacements), in `merge_persisted_history`, and before a composite (child) gesture (forward);
  members inherit the parent's limit.
- A refused part of a tool transaction aborts the open edit and the store refuses every later part of that transaction.
- Words: framework notice `local.too-large-to-share` (EN, DE). The actors' rejection labels in both shells repeat them; a
  test holds the two equal. The pre-import warning keeps its own wording.
- `👁️.rs` bounds a payload by the batch ceiling; `for_gesture_within` replaces the small `sync_bounded` cap in the runtime.

### Gaps

- A composite gesture whose child passes forward but not with its inverse is rolled back by compensation (undo), so the
  other members keep a redo entry; the same for an inverse-only excess of the parent.
- `supersede_inputs` counts no inverse. A merged multi-operation edit whose inverse rows do not match its operations one to
  one counts the whole inverse for each.
- Member group publication turns its error into text before the parent sees it; by reading it is only used when the parent
  has no backbone.
- The guest's retained causal decoder still caps an inbound operation at 262,144, also for a folder document.
- Original media ingress is not subject to the limit (as before).
- A `sync_bounded` operation of a sending document is now refused by the store rule at 262,144 (diff plus inverse),
  with the shared words, instead of by `for_gesture_iter` with `sync.edit-too-large`.
- Signing out with discard still removes previously kept rows, as before.

### Backstop, traced by reading (holds, not run)

Hub `undeclared_batch_refusal` answers `Ack { Rejected }` -> worker `🧮️hub-ack` `applyAckCorrection` ->
`retractFromProgram` (browser actor `receiveBackbone`, or `documentBackbone` event to the shell) -> guest
`plugin_receive_document_backbone` -> `tick_backbone` -> `pump_with_reports` -> `BackboneMessage::Retract` -> `withdraw`
(lifts an open transaction first). Native: actor `deliver_retraction`. Limits: `withdraw` keeps everything when the history
would not fold without the refused edit, and then nothing retries; a retraction refused by the browser actor child reopens
from the last confirmed state.

### Tests

bun in r10 (temporary `node_modules` symlinks): `🚫️refuse-unshareable/🧪️tests/🟦️.test.ts` 3, `🚫️unshareable-edit` 5,
command-rejection 4 (temporary runner, removed), framework-notices 5 (the missing `sync.edit-too-large` fixture row is
added). Worker, sync and kernel folders: 165 pass, 4 fail; over worker, sync, kernel, ShellHelpers and host-effects the
12 failures and 3 load errors are the same as on the base copy. No TypeScript type check.

Rust to run:

- `semio-os-store-engine-core`: `diff_plus_inverse_of_one_operation_is_judged_against_the_sharing_limit`
- `semio-os-store-durable-group-tests`: `an_edit_too_large_to_share_is_refused_before_it_is_recorded`,
  `a_refused_part_takes_the_whole_tool_transaction_back`,
  `a_batch_whose_sum_passes_the_sharing_limit_is_refused_before_it_is_recorded`, then the package
- `semio-os-store-sync`: `unshareable_edit_tests`, `command_rejection_tests`
- `semio-os-store-sync-tests-1`: `an_oversized_edit_is_refused_and_the_small_edits_around_it_stay_shared`,
  `a_folder_holding_a_kept_back_edit_is_never_written_or_reloaded_again`, `an_edit_after_a_bootstrap_is_saved_into_the_bound_folder`
- check: `semio-os-store-engine-{core,live,bundle}`, `semio-os-store-engine`, `semio-os-store-sync-{native,wasm}`
  (wasm for `wasm32-unknown-unknown`), `semio-plugin-instance-{dispatch,typed-ops}`, `semio-framework-plugin` dependents,
  `semio-renderer-wgpu-shell-{vocab,sync,dock,window-actions,tests-docs-2}`

## After the adversarial review of refusal.patch (2026-12-23, night)

`refusal.patch` regenerated in `/private/tmp/r10` against a base that already holds `local-edit-limit.patch`. Nothing was
applied to the live tree. No cargo: all Rust is checked by reading only.

### Apply order

`local-edit-limit.patch`, `refusal.patch` (`patch -p1 -E`), `write-archive.patch`, `false-diverged.patch`. Dry run of the
first two on a scratch copy of the touched live files: no hunk message, result equal to `r10`. `write-archive.patch` and
`false-diverged.patch` then apply too. **`false-diverged-after-refusal.patch` is obsolete**: the bootstrap lines it was made
for are back to their base form, and its hunks fail.

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

### 1. Folder with a kept-back edit

No code reads, blocks on or reports the old rows. Removed: `folder_unshared`, `keep_unshared_folder`, their guards, and the
browser `withoutRefused` with the `localOnly` field. Consequence in the browser outbox: an old `localOnly` row cannot be told
apart without reading that field, so it is now sent like any unsent edit; the hub refuses it and the ordinary correction
removes it from the outbox (the row is then gone from disk, and the refusal is shown). The native folder log is only appended
to. Tests: `a_folder_holding_an_oversized_edit_keeps_receiving_later_edits` (Rust, not run), and in
`🚫️unshareable-edit/🟦️.test.ts` "a stored entry above the limit holds back no later edit" (run).

### 2. MCP tests

`local_only: None` removed from the two MCP test files.

### 3. The inverse is not sent

- `🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs:872` (`mutation_envelopes_from_edit_since`): empty inverse.
- `M/🏪️store/🧵️operation-wire/📤️edit/👁️.rs:32,39`: `InversePayload` has length 0.
- `M/🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:180` and
  `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🦀️.rs:493`: empty inverse.
- The hub judges only what arrives: `🌎️hub/🏗️bootstrap/🔌️document-socket/🧱️types/🦀️.rs:307-308` re-encodes the received
  envelopes into the exact decoder, which caps diff plus received inverse per operation
  (`📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:335-340`).

The store rule now counts the sent bytes only (forward). The actors keep counting both fields of the envelope they are about
to send (the TS `toWireEnvelope` of a domain envelope can carry an inverse, `👷️worker/🌉️wire-bridge/🟦️.ts:76`).
Tests: shared corpus of `🚫️refuse-unshareable` (TS run, Rust not), and
`a_batch_replacing_a_value_above_the_sharing_limit_is_recorded_and_sent` (not run).

### 4. Child publications

One function, `ChildMemberRegistry::hand_down_sent_maximum`, set from the parent at every member publication: group dispatch,
mounted private child group (every turn), time-travel member run and finalization. It is set again each time, so no old
value stays.

### 5. Media import

`admit_apply_batch_for_purpose` no longer exempts original media. Hub side, by reading: atomic persistence is off
(`🔌️document-socket/🦀️.rs:39`) and the atomic decoder caps each operation at 262,144 too.

### 6. All or nothing

One function, `ArtifactStore::admit_sent_group`, judges every operation of the group (parent and members) before any lane
records: before draft and config dispatch in `dispatch_emit_inner`, in `dispatch_emit_group`, and in the mounted path before
the config, window-config and draft lanes of an emission with child emits. A refused group takes its tool transaction back.
The mounted typed (`owned_child_emits`) path is judged inside the private group, which publishes all or nothing.

### Not covered

- No test for 4, 5 or 6 (they need a plugin instance with children; none was built without a compiler).
- A foreign step produced inside a member's dispatch is not known before the group starts; it would still be compensated.
- Typed owned child path: the refusal keeps its code in the private group's `VcsError`; whether the fault shown to the person
  still carries that code was not traced.
- The atomic decoder's cap also applies where a folder document relays an atomic edit; not changed.
- No third-party cross-check of the rule.

### Run

bun in `r10`: `🚫️refuse-unshareable` 3 pass, `🚫️unshareable-edit` 5 pass, hub-outbox 16 pass. Kernel folder: 2 failures, the
same as on the base. Rust to run: the list above under "Rust to run", with the two renamed laws.

## One quantity for store, actor and hub (2026-12-23, `refusal.patch` regenerated in `/private/tmp/r10`)

Closes point 3 of `review-refusal-2-2026-12-23.md`. Nothing applied to the live tree. No cargo.

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `R` = `🧰️framework/🔨️modules/📡️replication` (lines of `r10`).

### What each side measures (limit 262,144)

| Side | Quantity | Where |
|---|---|---|
| Actor, native and wasm | `diff.payload + inverse.payload` of one envelope, no headers | `M/🏪️store/🔄️sync/🧭️backbone-retention-bootstrap-and-command-acks/🦀️.rs:14` |
| Actor, browser | the same | `R/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts:250` |
| Hub | the same: the exact decoder caps diff, then inverse at the remainder | `🌎️hub/🏗️bootstrap/🔌️document-socket/🧱️types/🦀️.rs:307`, `R/🚪️io/💾️binary/🔗️causal/🦀️.rs:335` |
| Ordinary edit on the wire | diff = `encode_op(forward)`, inverse empty | `R/🔗️causal/🦀️.rs:859-872`, `M/🏪️store/🧵️operation-wire/📤️edit/👁️.rs` |
| History edit on the wire | diff = `encode_history_transition`, inverse empty | `R/🔗️causal/🔀️transition/🦀️.rs:481` |

Ordinary edits were already judged on the same bytes by the store. History edits were judged on the sum of the
replacements, without the transition's encoding.

### Change

`author_slotted_supersession` (`M/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs`)
judges `diff.payload.len()` of every transition it is about to author (commit, branch, supersede), before the fold, the
replay and the install. The sum check in `supersede_inputs` is removed. `merge_persisted_history` already judged the
encoded transition.

**No fixed envelope bound is used.** The envelope is known at the store, and 4,096 would not be an upper bound for a
supersede: its encoding grows per input (target id, schema, two lengths) with no limit on the number of inputs. The corpus
row with 256 inputs costs 6,916 bytes above its replacements, and a withdrawal has no replacement bytes at all. For
ordinary edits the envelope headers are measured by nobody, so there is nothing to subtract.

### Tests

- Corpus `🚫️refuse-unshareable/🧫️fixtures`: new `history` rows (limit−1, limit, limit+1, scoped, 256 inputs) and an
  ordinary limit−1 row.
- TS (run): store rule, `isShareableOperation` and the exact batch decoder agree on every row. 4 tests;
  with the 5 of `🚫️unshareable-edit`, 9 pass, 0 fail.
- Rust (**not compiled**): `a_history_edit_is_judged_by_the_encoded_transition_it_sends` (`semio-os-store-engine-core`),
  `a_history_edit_is_refused_exactly_when_its_transition_passes_the_sharing_limit` (`semio-os-store-durable-group-tests`).

Dry run on copies of the live files: `local-edit-limit`, `refusal`, `write-archive`, `false-diverged` apply in that order
without any hunk message.

### Not covered

- Counts, not bytes: the hub also refuses an envelope with more than 8,192 dependencies, and a supersede names one per
  input. The store does not check that count.
- Commit and Revert transitions authored outside a supersession are not judged by the store (they are not edits).
- A finished time-travel replay refused here is retired, like one refused by its report.
