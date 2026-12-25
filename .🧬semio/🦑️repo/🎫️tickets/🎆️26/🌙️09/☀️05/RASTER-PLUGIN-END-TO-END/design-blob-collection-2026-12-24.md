# Collecting guest blob pins: design (not implemented)

Paths are in l3. `M/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`, `H/` = `M/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/`.

**Nothing deletes a guest pin, on purpose.** The host cannot tell which blobs a document and its history still need.

## Why deletion is unsafe today
- A pin carries the holder `guest:<plugin>` only (`H/🧩️module-loader/🟦️.ts:434`): no document, no tab.
- Envelopes name their blobs (`MutationEnvelope::references`, `🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs:74`, from `MutationKind::references`, `…/🎮️mutation/🦀️.rs:79`), but the page has no view of the whole history of a document that is not open. Snapshot and checkpoint references never pass the guest blob door.
- The static site's log lives in `semio-static-store`, written by site tooling outside l3. Folder and local documents keep theirs elsewhere.
- Some blobs are named by nothing durable: surface tiles of the load job (raster `✏️editor/🫙️image-tiles/⚙️job/🦀️.rs:145`), and import blobs written before their asset row exists (`✏️editor/🪄️image-store/🦀️.rs:126`).
- A missed reference is permanent data loss on a device that holds the only copy.

## Contract needed
1. **Retained references of a document.** The Rust store answers, in pages, the canonical lines (`StoredReference::lines`) over snapshot, checkpoint, every retained envelope forward and inverse, every alternative line, and the undo and redo stacks. It also states whether the answer is complete. A law in Rust must show that replaying any retained history needs no blob outside this set (retouch and filter mutations in particular: check whether replay needs tiles their `references()` omit).
2. **Ledger.** IndexedDB store `ledger` in `semio-blob-cache`, keyed by document: `{ roots, revision, complete }`. It is written before the edit that adds a root is durable, and removed only when the person deletes the document. It must cover every document of the origin, open or closed.
3. **Derived blobs.** `BlobOrder::Write` gets a retention class so recomputable surface tiles go to the evictable `cache` store (`store.cache`) and are not pinned. This changes the guest.

## Collector (host, once the contract holds)
- Holder becomes `guest:<plugin>:<session>`. The page holds Web Lock `semio-blob-lease:<session>` for its lifetime (same pattern as `M/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts:103`). No Web Locks means no collection.
- One collector at a time: `semio-blob-collect`, exclusive, `ifAvailable`.
- `collectable(holder)`: a tagged `guest:` holder whose lease is free. Untagged `guest:<plugin>` pins stay forever. Outbox holders are never collectable.
- `live`: the closure of every ledger's roots through `imageLink`/`blobLinks` (`🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts:335`) and the byte-file trees. Any incomplete ledger, unreadable tree node or unknown document aborts the whole pass.
- Run `store.collect` (`M/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts:308`): it already slices by 32 and marks before it deletes (`graceMs`). Call it from idle time only, with an `AbortSignal` fired when any document starts opening.
- `collect` takes `live` once. A ledger write during a pass must abort the pass, so a new reference to an old hash is not lost.
- Tests: two tabs (a leased holder survives), a closed document (its ledger keeps its blobs), an incomplete ledger deletes nothing, with `marked` and `deleted` counters.

## Related open items
- wgpu web (`…/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🫙️guest-blobs/🟦️.ts`) shows no storage-full notice, and its lane was not checked for the reply deadlock.
- `holdNaturalSourceLane` and `openOriginalMediaIngress` route effects inside the lane but do not take guest replies into their own turns. No guest path is known that waits for a blob there.
- Leases (content, 2026-12-24): an import writes its tiles before any row names them and may wait long, so a live session's guest pins stay live by lease even when no ledger names them.
