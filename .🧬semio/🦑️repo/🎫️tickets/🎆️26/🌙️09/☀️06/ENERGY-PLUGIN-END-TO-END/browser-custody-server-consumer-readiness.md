# Captured server custody consumers

Read-only peer receipts: latest server consumer `20261230T023613200Z-67745-iu66jt`, m06 `20261230T023613200Z-67746-kqjl1s`; server root/custody bundle `20261230T023155277Z-16159-yxh8mg`, and readable dependency `20261230T023841051Z-98401-7tustx`. These are point-in-time file reads, not proof of an atomic snapshot.

| Owner | Server SHA prefix | Local at comparison |
| --- | --- | --- |
| Browser root | `3c917cb37b39d805` | byte-identical per coordinator |
| Schema | `4ebba3c4a8c4` | `a4f35013003c` |
| Library | `33bf8512c2e8` | identical |
| Images | `22d03e8e3468` | `949240d995b7` |
| Renderer shell | `6bf0eee5b1d2` | `4f39c6cb8388` |
| DocumentLibrary UI | `b4d70c653adb` | `41ea116d3040` |

The later server schema contains `ThumbnailView`, `ContainerLength`, `BackupImageReads` and custody sweep limits absent from the local schema at comparison. Server library and UI consume `{revision,bytes}` consistently. Server shell has `commitBrowserArchiveV1`, with active/writer lock scope, generation-held images and explicit transient file holders; the old local shell and image owner still use legacy holder and signatures. Earlier reports of missing server logic are superseded; reconcile complete owner closures and preserve other shared changes. Server library uses `open(file, signal?)`; m06 library still has a mandatory guest contract, so its guest pre-publication behavior is a distinct unresolved design choice and should not be mixed into server callers unintentionally.

`browser-custody-server-scenario.ts` uses a Bun runtime module overlay sourced directly from the captured receipts, plus the local schema validator, without modifying product files. Run `20261230T024019819Z-15685-9azzmq` passed captured server `create`, guarded initial write, saved head thumbnail, duplicate, self-contained file open, blob-backed purge, refusal without custody and with an expired permit, and stale-head thumbnail refusal. Ajv independently validates the thumbnail schema and rejects a zero revision and out-of-range byte. The lock manager, record store and blob pins are in-memory test doubles; this is not IndexedDB, a real browser, cross-tab arbitration, crash recovery, full TypeScript compilation, or proof of renderer behavior. It also does not test the live mismatched consumer set.

Use the actual integrated owners for a managed targeted closure check after coordinated merge, then test real IndexedDB page ordering, quota/abort, generation recovery, concurrent tabs, image pin/hold failures and saved-picture races before publishing.

## Follow-through at 02:42

Fresh server read `20261230T024214505Z-31302-kru2vu` finds local images `22d03e8e3468`, renderer shell `6bf0eee5b1d2`, and opening `7da7b0b25e9d` now byte-identical to server, superseding the earlier table for those owners. Local root `3c917cb37b39`, library `33bf8512c2e8`, schema `a4f35013003c` and UI `41ea116d3040` differ from server root `e6cc9ce26fcf`, library `491865f905bb`, schema `4ebba3c4a8c4` and UI `086bf7950428`. They are not an atomic fleet capture.

The schema remains a direct live integration blocker: it lacks `ThumbnailView`, `ContainerLength`, `BackupImageReads` and sweep limits. At `20261230T024301872Z-36959-weqt7l`, local `🔒️custody/🟦️.ts` and `🔒️custody/🧹️recovery/🟦️.ts` were also missing while current consumers import them. Verify live files again at capture time because concurrent reconciliation is ongoing. The local shell already uses `commitBrowserArchiveV1` to bind pinning and writes to custody, and the opening owner delegates saving; older findings of unguarded shell calls have been superseded.

The latest server UI forwards a cancellation signal to `duplicate`; its matching library accepts and propagates it to blob hold and root duplicate, and server root adds final permit checks and refusal for outdated reads. The live UI/library still share their prior two-argument duplicate contract, so integrating only the new UI would create a TypeScript mismatch and lack actual cancellation. Reconcile all affected owners as a batch, preserving local work.

The local `browser-store/🧪️tests/📚️library.test.ts` still wraps removed `createArchived`, calls removed `store.create`/`store.purge`, and assumes custody generation 1 for pins. Its atomic-create hooks therefore no longer instrument `openReserved` or `copyVersion`, and some assertions cannot compile against the current root. The captured server test `027f0e78bbda` switches those wrappers to the real methods and resolves active generations under a lock; preserve its race, cancellation, quota and no-partial-publication assertions, checking for intervening local edits before integration. Images test `d20da531aa54` already matches server.

The detached receipt-overlay scenario was updated to the 02:42 server root, library and schema and passed `20261230T024254295Z-35770-65fmux`; it uses in-memory fakes and the same limitations described above. No live build, browser or product mutation occurred in this audit.
