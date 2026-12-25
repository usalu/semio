# Linked reads of closed targets

**Known gap for this release (coordinator decision, 2026-12-23): framework work stopped.** A plugin run reads a linked head or checkpoint only while the target is open (browser), and not through this design natively. Snapshot pins are unaffected in the browser. This file is the hand-over for a new session.

**Goal:** a plugin run reads a linked artifact nobody has open. A read-only actor opens the persisted head, serves paged reads and closes after the last reader or on cancel; readers of one target share it; a reader keeps the revision it started with; every refusal has EN and DE text. Ruled out: EPW copies in the energy document, an invisibly kept-open artifact.

**Order of work:** (1) decide where the persisted head comes from, (2) read-only actor per host, (3) mount, (4) show the refusal text.

## Browser

`W` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker`, `L` = `W/🧷️actor-reservation/🔗️linked-read`.

**Status: the pool is written and passes alone under node 24. A closed target still cannot be read in the browser: the mount and the host store below are missing.**

### New files (`L/🪟️closed-target`)

`🟦️.ts` (pool, store and actor ports, mount point), `🔣️.json` (4-actor cap, EN and DE refusals), `🧬️schema/🔣️.json`, `🧪️tests/{🟦️.ts,🔣️.json}` (closed, deleted, absent, wrong dialect, cancelled, two readers, one of two cancels, edited during read).

Behaviour: one actor per (space, artifact, head revision). Readers of one revision share it and its bytes (each gets a copy). A reader after an edit gets a new actor; earlier readers keep theirs. The last reader to finish or cancel closes it. The wrong dialect is refused before anything opens.

### What an open artifact provides today (`L/🟦️.ts`)

`ArtifactState` with a live `executionTargetLease` (verified component, descriptor, parent dialect, hub-issued actor grant) and a `browserActorReservation` (child actor on the accepted socket, holding the head), whose `readSnapshotHead`/`readSnapshotCheckpoint` export `semio.snapshot.pack` in 4 KiB chunks. `link-read.target-unavailable` is raised at `L/🟦️.ts:86` when any of these is missing. Snapshot pins bypass this and read the hub blob.

### Shared host files to touch

**None is applied. The pool stays unmounted until a store exists.**

1. `L/🟦️.ts`: import `{ readClosedTarget } from "./🪟️closed-target/🟦️.ts"` and replace the line `if(!target || !lease?.live || !reservation)throw Error("link-read.target-unavailable");` with:

```ts
if(!target || !lease?.live || !reservation){
 const timer = globalThis.setTimeout(abort,120000);
 try { return await readClosedTarget({spaceId:session.scope.spaceId,artifactId:link.target.artifactId,dialect:link.target.dialect,checkpointId:link.pin.kind==="checkpoint"?link.pin.id:null},{signal:controller.signal,progress:()=>{}}); }
 finally { globalThis.clearTimeout(timer); }
}
```

With no store mounted the behaviour is unchanged, so the `missing` case in `L/🧪️tests` still holds.

2. Worker start-up (`W/🟦️.ts`): call `mountLinkedTargetStore(store)` once. **`store` does not exist yet.**
3. `W/🧷️actor-reservation/🚀️guest-activation/🟦️.ts`, `🗃️state/🟦️.ts`, `W/🪪️execution-lease/🟦️.ts`: needed by the store, see below.
4. Test registration: I found no caller of `verifyLinkedReadLedger`; register it and `verifyClosedTargetReads` in the worker test run.

### Still missing: the `LinkedTargetStore` adapter

- `head()`: the browser keeps no persisted head of a hub artifact that I found (OPFS/IndexedDB hold outbox and blobs). Available: the folder archive for folder-bound artifacts, and the hub's `active-checkpoint/pair`, which is the last checkpoint and not the head (the tail arrives over the document socket). It needs a persisted local head, or a hub read that returns pair plus tail with a revision, and must report `deleted` apart from `absent`.
- `open()`: lease installation takes an `ArtifactState`, and activation requires a socket, a `Session` and the granted actor id. Needed: a read-only admission (hub grant for a read intent) and a socket-less activation that cold-loads the pair and refuses every command except identity and media export. Opening the artifact through `openArtifact` would be the hidden open document ruled out for this task.

### Refusal text

The fault carries the code as `message`. The surface that shows it must call `linkedReadRefusalText(code, language)`; no such call exists yet. `link-read.target-deleted` is new.

### Schema and checks

The schema covers the policy and refusal catalogue; the two ports are TypeScript types only, so a second implementation needs them in schema first. The test validates the catalogue with ajv; the pool behaviour has no third-party comparison. No typecheck or repo test was run. Context: `schema-change-design.md`, Row 1, "Limits".

### Tests

Run the existing pool test from the repo root (passed 2026-12-23):

```sh
node --input-type=module -e "const m=await import('file://'+encodeURI(process.argv[1]));await m.verifyClosedTargetReads()" "$PWD/L/🪟️closed-target/🧪️tests/🟦️.ts"
```

(expand `L` to its path). Still to write, fixtures first:

- Pool: capacity refusal, checkpoint pin, failed `open` followed by a retry, progress reaching every reader, checkpoint and head on one actor running in turn.
- Store adapter: `deleted` against `absent`, a new revision after an edit, cancel closing the child actor, any command beyond identity and export refused, parity of exported bytes with the open-target read.
- Mounted: the `missing` case of `L/🧪️tests` with a store mounted returns bytes; requester retirement cancels the read and delivers no completion.
- Browser run: import an EPW, close it, run the simulation in EN and DE.

The mount lines pass a no-op `progress`; the guest contract needs a progress path before long reads are visible.

## Native

`N` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️linked-read`.

**Status: executor, folder-store source and effect mapping are written, not compiled or run. Only the TypeScript oracle ran (`node --experimental-strip-types N/🧪️tests/🟦️.ts`: 15 transcripts, Ajv + an independent model). A native run still cannot read a closed target: the materializer and the pool wiring below are missing.**

### Shared with the browser

The Rust tests read `W/🧷️actor-reservation/🔗️linked-read/🪟️closed-target/🧪️tests/🔣️.json` (8 cases) and `…/🪟️closed-target/🔣️.json` (refusal codes, EN/DE texts, actor cap) directly. A change there changes native. Native-only paging cases: `N/🧫️fixtures/🔣️.json`, schema `N/🧬️schema/🔣️.json`.

### New files

`N/🦀️.rs` (std-only executor and ports), `N/🗄️folder-source/🦀️.rs` (`FolderEventLogStorage`), `N/📮️effect/🦀️.rs` (`Effect::LinkResolve` to `Event::Completed`), `N/🧪️tests/{🦀️.rs,🟦️.ts}`, the fixture and its schema.

### Mount lines (executor and tests)

1. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs`:
```rust
#[path = "../../../../🔗️linked-read/🦀️.rs"]
pub mod linked_read;
```
2. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📦️packages/🦀️rust/Cargo.toml`, under `[dev-dependencies]`: `serde_json = { workspace = true }`
3. Register `N/🧪️tests/🟦️.ts` in a TypeScript test run.

### Still missing before a plugin run can read

- **`HeadMaterializer` implementation** (none exists). The stored pack is not the head once history grew (`pack`, `spr`), so replay and the stored dialect need the target dialect's codec, probably a read-only guest instance that loads the pair and exports `semio.snapshot.pack`. Checkpoint pins go through it too. Snapshot pins do not.
- **Pool wiring**, only once a materializer exists:
  - `📺️renderer/…/🧠️kernel-runtime/📦️packages/🦀️rust/Cargo.toml` (non-wasm dependencies): `semio-os-store-sync-folder`, `semio-os-store-link-schema`.
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🦀️.rs`:
```rust
#[path = "../../../../../../../🏪️store/🔗️linked-read/📮️effect/🦀️.rs"]
mod link_resolve;
```
  - `KernelPoolState`: a `LinkedReads<FolderHeadSource<M>>` over the space's folder; `admit_link_resolve` next to `serve_guest_blob` in `🛰️background-settle`; one `step` per `background_step`, delivering `link_completion`; `retire(instance)` in `forget_background`; `cancel` on the guest's cancel.
- The MCP host (`🌉️mcp/…/📨️plugin-artifact-channel`) needs the same three calls.
- The async import `link_resolve` (`🔌️plugin/🖥️host/📥️imports/🦀️.rs`) still answers `not_wired`. That world has no production caller and its router handler is unwired, so I left it.

### Differences and limits

- The folder log records no document deletion, so a missing head is `link-read.target-unavailable`; `link-read.target-deleted` comes only from a missing snapshot blob (and from the port in tests).
- Over 32 MiB or an invalid link is `target-unavailable` (the shared catalogue has no other code).
- Folder source: `head` reads and hashes the whole pair on the calling thread, and the materialized bytes are held in memory; only the hand-out is paged.
- The fault carries the code as `message`; the surface showing it must call `Refusal::text(language)`.

### Shared host files to touch

The two sync-folder files (1, 2); for wiring also the kernel-runtime `Cargo.toml`, the kernel-pool `🦀️.rs`, `🛰️background-settle/🦀️.rs` and the MCP channel.

### Tests

- Written, never compiled or run: `N/🧪️tests/🦀️.rs`. First step: apply mount lines 1 and 2 and run the sync-folder crate's tests through the repo test tool.
- Run so far: `N/🧪️tests/🟦️.ts` only (see Status).
- To write with the materializer: replay of a grown history against the browser's exported bytes, stored-dialect refusal, checkpoint pin, cancel and instance retirement through the kernel pool, then a native and an MCP plugin run on a closed EPW.

## Follow-up: owned members that travel outside the document archive (energy imported weather, not tonight)

Imported weather no longer needs either item: it is stored in the model document. Item 2 still stands for other `ChildEmitGenesis` users.

Two framework gaps found while designing weather carried by the energy model (mount plan step 1c). Read from source; nothing run. Paths under `🧰️framework/🛍️products/💻️os/🔨️modules`.

1. **A decoded natural file cannot carry members.** `NaturalFileStream<Snapshot>` answers a snapshot only; `🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs::document_reference_load_emit` loads it with `members: []`. So the native JSON, text and ZIP exports cannot bring weather back. Wanted: the decode result is `{ snapshot, members: [{ slot, childId, dialect, initialPack }] }`, schema first; the load emit builds the recursive archive from it; the exporters receive the member contents (`doc.children`). Until then the export says so (EN and DE) and the reopened model shows the weather as missing.
2. **A member a gesture creates cannot be undone safely.** `🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🦀️.rs::archive_member_entries` exports every live member, the load walk (`🏪️store/🧩️composition/🌳️closure/🦀️.rs`, `walk`) refuses a member no parent projection names (`Incomplete`), and `follow_derivable_children` retires an unnamed member only when the same slot derives a new one. So "create a child with a genesis pack, then undo" leaves a document that does not load again. This applies to every `ChildEmitGenesis` user (CAD transform, Layout page drawing and import); confirm it there with a law. Wanted: the archive carries the members the document's history can reach and the walk accepts members named by history, or undo retires the member and redo restores it.
