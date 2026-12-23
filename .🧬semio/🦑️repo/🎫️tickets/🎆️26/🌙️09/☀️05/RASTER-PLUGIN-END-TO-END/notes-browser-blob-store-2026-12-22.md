# Browser blob store (slice S3b)

`W` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker`, `V` = `…/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🫧️blob-vite-plugin`.

## Files

- `W/🧱️blob-cache/🧬️schema/🟦️.ts`, `🔣️.json` (new): records, progress, fault codes with EN and DE text.
- `W/🧱️blob-cache/🗄️store/🟦️.ts` (new): `browserBlobStore` over IndexedDB stores `pinned` and `cache`; `requestPersistentStorage`.
- `W/🧱️blob-cache/🟦️.ts` (rewritten): `getCachedBlob` and `putCachedBlob` use the store. Still no caller.
- `W/🧱️blob-cache/🧪️tests/` (new): test, fixture, `🗄️indexeddb-double`.
- `V/🟦️.ts`: a `hash` query that does not match the body is refused (422, `{"code":"blob.hash-mismatch"}`); a full disk answers 507 `storage.full` instead of 500. No new import, so the vite config graph fixtures are unchanged.
- `V/🧪️tests/🟦️.ts` (new).
- `blob-store-browser-check.ts` (this folder): the same fixture in headless Chromium.

## The design compared with the source

- `blob-cache`: 512 MiB LRU without a caller, as described. "The existing LRU" was not reusable: the running total grew on every cache hit (each touch added the size again), was per tab, eviction resolved before its transaction committed, and no address was verified. Replaced. The database had never been created (nothing called it), so it stays version 1.
- The dev route has a second client the design does not name: `🏪️store/📦️blob/📄️pages/http.ts`. It already sent `?hash=`, which the route ignored.
- `fake-indexeddb` is not installed. The double covers only what the store uses.
- Section 12 assumption "the browser outbox survives a reload" is false: `ArtifactState.outbox` is an array in worker memory (`📮️hub-outbox`). Pinned blobs survive a reload; the unacknowledged edit does not.
- Deflated tiles are addressed by their raw bytes. The dev route addresses the body it receives, so a sender must upload raw bytes to it.
- `🔲️pixels/🧱️tiles/🟦️.ts` uses constructor parameter properties, which the root `tsconfig.json` (`erasableSyntaxOnly`) rejects (7 errors). The store imports `unwrapBlob` from it. Not changed (S2's file).

## Contract

- `pin(holder, blobs)`: verifies, then writes all of them in one strict transaction, or nothing. Name the blobs in a log only after it resolved.
- `hold(holder, hashes)`: pins stored blobs again (cache or pinned); returns the missing hashes and then holds none. A producer that skips bytes it believes are stored must call this.
- `acknowledge(holder)`: moves blobs without other holders to `cache`, in slices of 32. If the quota blocks a move the blobs stay pinned and are counted as `retained`; call again.
- `cache`, `get`, `holders`. A damaged cache entry is dropped on read; a damaged pinned one is kept and reported.
- Quota: cache entries are given up first, pinned ones never, then `storage.full`. The store is domain neutral; raster shows it as `raster.storage.full` with the same text.
- Holder ids must be unique per edit and writer and derivable after a reload.

## Hooks the worker and page need (not added)

1. Page (not the worker): call `requestPersistentStorage()` once. Browsers expose `persist()` to pages only; from the worker the store can only report an existing grant.
2. Hub relay: `pin("<documentId>/<mutationId>", closure)` before queueing the envelope; `acknowledge` with the same id on a committed `Ack` in `🧮️hub-ack`, and on a permanent refusal.
3. Folder binding: the same, acknowledged when the folder has stored blobs and archive. Upload raw bytes to the dev route with `?hash=` before staging the archive.
4. At start: compare `holders()` with the persisted log and outbox and `acknowledge` the ones nothing names (a crash between blob and log leaves such holders). Another tab may have pinned but not yet logged, so this needs a per-document lock or an age rule.
5. A persisted browser outbox, without which pinned blobs do not save an unacknowledged edit across a reload.
6. Show `BlobStoreFault.text` and refuse the edit on `storage.full`.

## Verification

Run:
- `bun test` on the two new test files: 19 pass.
- `bun blob-store-browser-check.ts`: the six scenarios without a quota step pass in headless Chromium, and a DevTools quota of 3 MiB gives `storage.full` after two 1 MiB pins, both still pinned and readable.
- `tsc` over the blob files and the plugin: no error in them (the tiles errors above remain).
- `bun build` of the worker module for the browser succeeds.

Not verified:
- The worker's `getCachedBlob`/`putCachedBlob` and the route's success and 507 paths were not executed.
- Firefox and Safari; two real tabs (the two-tab test is two store instances on the double).
- A real process crash during a commit.
- The acknowledge-under-quota `retained` path has no test.
- `🔁️acyclic-import-graph` fails on a cycle among other worker modules (`📮️hub-outbox`, `🔐️hub-session`, …); no blob file is in it.

## Limits

- Eviction scans the recency index (keys only) once per write, linear in cached blobs.
- A `pin` is one transaction, so a very large batch delays other tabs' writes; callers may split it per tree level, tiles first.

## Durable browser outbox (later, 2026-12-22)

Before this, an unacknowledged edit was lost on reload, tiles or not.

### Files

- `W/📮️hub-outbox/🗄️durable/🟦️.ts`, `🧬️schema/🔣️.json` (new): IndexedDB `semio-outbox`, keyed by user, document and operation id, strict durability, one Web Lock per open document.
- `W/📮️hub-outbox/🔁️restore/🟦️.ts` (new): binds a document and puts dead writers' entries back in front of the outbox.
- `W/📮️hub-outbox/📄️page/🟦️.ts` (new): persistence request at the first pending edit; discard at sign-out.
- `W/📮️hub-outbox/🟦️.ts`: `queueOutbox` writes, `releaseDocumentBackboneOwnership` removes (accepted, refused and withdrawn, settled, folder written), a restored envelope is sent alone.
- Small edits elsewhere: `📡️hub-frames` (restore at `Welcome`), `🚪️artifact-open` (folder restore), `📁️folder/✍️write` (an `edit-not-stored` notice does not stop later folder writes), shell `💾️saved-state` (code `edit-not-stored`, EN and DE), `📬️document-event-messages`, `🔑️sign-in-agent-and-delegation`.
- `🔲️pixels/🧱️tiles/🟦️.ts`: the 7 `erasableSyntaxOnly` errors are fixed (its 14 tests pass).
- Tests: `W/📮️hub-outbox/🧪️tests/`; `durable-outbox-browser-check.ts` here. The IndexedDB double gained generated keys.

### Does the hub recognise a repeat (read, not run)

Yes, by operation id. `db` engine `submit` (`🚦️engine-submit-pipeline`) answers a committed id with the same diff, inverse and dependencies as accepted and applies nothing; the map is rebuilt from the WAL on open. The socket replay guard is per connection, so a reloaded tab passes it. Two gaps in the hub:

1. `submit` returns the cached receipt when only the batch's **last** id is committed, so a batch `[new, committed]` is acknowledged and the new one dropped. The client avoids it by sending restored envelopes alone. Fix in the hub: take that path only when every id is applied.
2. An operation whose command is no longer in the WAL (compaction) would not be recognised. Whether the hub compacts document WALs was not traced.

### Behaviour and limits

- Order on disk: blobs pinned, then the entry; entry removed, then blobs released. No edit names a blob yet, so the restore module passes none.
- An edit is handed to the socket without waiting for its disk commit (under 2 ms for 5 KB, about 10 ms for 200 KB). A crash inside that window loses it only if the hub did not receive it.
- Restore needs the signed-in user (`/auth/sessions/me`). If that fails the document is marked `edit-not-stored`.
- Quota or storage failure: the edit stays in the outbox, is still sent, is retried with backoff, and the saved state shows the notice.
- **Sign-out discards unacknowledged edits without asking**, as requested. A confirmation that names the count would be better; `discardUnacknowledgedEdits` returns it.
- Not persisted: grouped atomic edits (original media, `📦️atomic-hub-group`).
- The wgpu shell's Rust vocabulary has no `saveFailure.edit-not-stored`; it shows the generic text.
- Without Web Locks (insecure origin) every other writer counts as dead; the hub's id check then does the deduplication.

### Verification

Run:
- `bun test` on the outbox and blob tests: 32 pass.
- `durable-outbox-browser-check.ts`, headless Chromium: reload, crashed renderer (`Page.crash`), two tabs, quota override all pass.
- Added time per edit there, median of 100: blocking 0.1 ms or less; time to strict commit +0.5 ms at 5 KB, +2 ms at 200 KB.
- Blob store browser check still passes.
- Vitest os suite: 801 pass, 10 fail, in `app-channel-client` and `actor-transport`; all worker law suites pass. Those 10 were not compared with a run without this change.
- `tsc`: no error in the touched files.

Not verified:
- No real hub, plugin guest or running app. In particular that the guest store drops a replayed operation it already has from the pair, and that a folder shell applies the restored `documentBackbone` event.
- The worker bundle as a whole (`bun build` of `W/🟦️.ts` stops on test imports of the replication package).
- Firefox, Safari; the page's persistence request and the sign-out discard in a browser.

## Follow-up pass (later, 2026-12-22)

This section supersedes "Sign-out discards without asking", "grouped atomic edits are not persisted" and the 10 vitest failures above.

### 1. The 10 failures in `app-channel-client` and `actor-transport`

None came from the outbox or from the channel change 25 to 26. Whole os suite now: 38 files, 811 tests pass (two identical runs; one earlier run lost a worker process and did not repeat).

| Failures | Judgment | Fix |
|---|---|---|
| archive merge vectors | stale test: decoders now answer byte views | test builds views from the JSON vectors |
| `readDocumentArchive` closure | real: `read()` still answered `number[]` | `🧳️archive-transfer` answers `Uint8Array` |
| composer surface | stale list (`previewCommand`, `readDecodedState`, `readStoreState`) | list updated |
| response metadata | stale fixture: `PendingEntry.activationGeneration` | two fixtures, one byte total |
| disposal after a moved route | test defect: counted its own `owner.dispose()` post | counts the revoked lease's posts |
| `wakeTurn` (3 tests) | half published: schema and tests existed, client and worker did not | added to client, messages, worker; u64 bound in the schema; inbox fixture |
| cancel reply (2 tests) | half published: the reply carried no result | `ShardJobCancel` through retained turn, component bridge, worker, client |

Open: `runBesideCommandIngressV1` has no caller outside tests, so no shell path calls `wakeTurn` yet. The component bridge change is not exercised against a real guest.

### 2. Sign-out asks first

`🔗️HubConnection/🚪️sign-out-guard` on the framework modal, EN and DE: the number of unacknowledged edits, "Stay signed in and sync" (focused first, also Escape) or "Discard changes and sign out". The number is the durable outbox of the user, or what the open documents report where that is higher (edits the disk refused). With nothing pending it signs out at once. Edits of closed documents are sent only when the document is opened again; the dialog says so.

### 3. Grouped atomic edits

A sealed group is one IndexedDB record, written before anything of it is acknowledged, so it survives whole or not at all. A group cut off before its last part is not stored. On restore it queues behind the edits made before it (live imports now wait for them too), its parts reach the local document at pair install, and accepted or refused it is removed. Folder documents store the group with its rows and replay the same frames (no test for that path). The hub treats an identical committed group as a repeat (`🚦️engine-submit-pipeline`, read, not run); whether that answer carries the `Persisted` stage the client needs was not traced. An original import is bounded by the existing limits (1 MiB retained, 256 KiB per row).

### 4. Sending before the disk commit

Safe, nothing changed: if the hub received the edit it holds it and answers a repeat by id, and if it did not, the disk write finishes no sooner for having delayed the send, so sending early can only save an edit, never lose or repeat one. An acknowledgement that beats the commit is handled by the writer, which removes after adding.

### 5. Browser tests

`sign-out-browser-check.ts` (18 checks, headless Chromium, real `HubWorkspace`, fetch port with a faked request): persistence is not requested at load or with nothing pending and once at the first pending edit (`navigator.storage.persist` replaced by a recorder); dialog name, count, focus, Tab containment, Escape, Enter, discard, EN and DE. `durable-outbox-browser-check.ts` gained the import scenarios (cut off halfway, crash, resend after the earlier edit).

### Open

- The hub batch defect noted above: `submit` now takes the cached receipt only when every id is applied; restored edits still travel alone until the hub owner's note says otherwise.
- The wgpu shell shows generic text for `edit-not-stored` and has no sign-out question of its own.
- No real hub, plugin guest or running app.
