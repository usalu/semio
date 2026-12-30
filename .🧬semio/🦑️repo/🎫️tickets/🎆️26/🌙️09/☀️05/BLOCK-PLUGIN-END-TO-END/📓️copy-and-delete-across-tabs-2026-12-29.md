# Copies and deletion across tabs (review points 4 and 6), 2026-12-29

TypeScript only, in live and the release copy `F`.

## 4. Copies shared one identity

Confirmed by reading: `duplicate` copies the stored bytes, so the copy has the same document id; the worker named the peer channel and the durable outbox by the runtime key, which is the document id. Browser folder documents replay the outbox, so unstored edits of the original could reach the copy.

Fix: `documentSharingKey` (`👷️worker/🧩️actor-wire-helpers`) adds the library entry to the key where the binding has one; hub documents keep the runtime key. Used for the channel (`🚪️artifact-open`) and the outbox (`📮️hub-outbox/🔁️restore`). Records stored under the old key are not replayed (greenfield).

Test `📮️hub-outbox/🧪️tests/🪪️library-entry`: two entries with one document id over one outbox. Fails on the old outbox key, passes. The other outbox law passes 16/16; two tests in `🏠️local-only` fail the same way in `F` without this change.

Still keyed by document id: kept window settings and kept views (a copy shares the original's pan and zoom, nothing of its content), and the "edits not replayed" notice.

Whether two new documents or two loads of one example get the same `parent_document_id` was not established.

## 6. Deleting from another tab

Confirmed by reading: the library protected only its own tab's document. Now delete and final removal ask `documentsHeldElsewhereV1` (Web Locks) first; a held document shows "Open in another tab" and is refused with the reason, in English and German. So the open tab is never deleted under, and the purge-then-keep case cannot arise from the library.

Limits: a tab that only views holds no lock (it saves nothing); a browser without `navigator.locks.query` is unprotected.

Test in `📚️DocumentLibrary/🧪️tests/🧩️component`: tab A claims the writer lock on the shared store, tab B's library tries to delete. Fails on the old code; 15/15 pass in live, 14/14 in `F` (which lacks an unrelated import test).

## Follow-up 2026-12-29

**A regression of point 4, fixed.** `🧱️storage-limit` drops unsaved steps it cannot store by matching outbox rows that end with the given document name. With the entry suffix a document id no longer matched, so the step would have been replayed again after a reload. The two places that name the document (`UNREPLAYED` notice in `📮️hub-outbox/🔁️restore`, `storable` in `🔸️open-document`) now pass the same key the rows are filed under. The key moved to `👷️worker/🪪️sharing-key` (`documentSharingKeyV1`, type imports only) so the renderer can use it; the library-entry test asserts that the outbox row carries it.

**The two failing laws were outdated set-ups, failing in live too.** `🏠️local-only`: the payload transport is now bound by the worker at start (`👷️worker/🟦️.ts`), the law did not bind one; it binds a blob-route double and additionally asserts that blobs were stored and no batch refused. `🤝️peer-edits`: `releaseStoredPeerEdits` now takes a callback instead of returning the covered edits. No assertion removed. Production behaviour was not affected: nothing a user sees.

**Document ids.** A new program instance mints a time-ordered id (`🚪️ingress`, `create_document_envelope(..., time_ordered_id())`), and a command's whole-document load (example switch, JSON edit) is stamped with the current store's id (`stamp_load_document_identity`), whatever the example pack carries. So two new documents, or two documents loading the same example, have different ids. The same id arises from duplicating, or importing the same file twice.

| Place | Separated between copies by |
| --- | --- |
| Peer channel, outbox, its cleanup | entry key (this work) |
| Undo history, checkpoints, stored head | the entry's own bytes and store key |
| Images and byte files (meshes) | content hash, held per entry |
| Writer claim and browser archive lane | entry key |
| Presence | hub only, shared by intent |
| Window settings, kept views | document id (shared, accepted) |
| Shell session map in one tab (`runtimeKey`) | document id: one tab shows one of the copies at a time; two windows of one tab showing both copies were not examined |
