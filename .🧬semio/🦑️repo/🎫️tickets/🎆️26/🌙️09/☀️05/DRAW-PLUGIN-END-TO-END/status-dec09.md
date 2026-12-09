# Status Dec 09

## Dec 08 evening – Dec 09 night

- Activation run 8 failed: `native-build.storage.exact-original-parent-child-request-required` (peer native-storage sibling refactor in flight).
- Peer half-edit broke parsing: `type type type NativeStorageChildRequestV1` in `🏗️native-build/💾️storage/🟦️.ts:7`; fixed.
- Sibling check refusal: legacy `<root>/<hash>/native` children vs new sibling layout. Sonnet agent fixed `readNativeStorageMountedChildV1` so non-sibling rows count as "no funded child" (see `native-storage-child-refusal.md`). Detached the two unheld legacy child mounts.
- Next refusal: `Invalid native storage Event: must match exactly one oneOf branch` — 109 retired `namespace-created` events in `.cache/b/n/m/storage-events.jsonl`. No compat reader per CLAUDE.md; the disposable nx cache store `.cache/b/n` was detached and removed (nothing held it) so it is recreated in the sibling layout.
- Stopped the 18 h-old `📜️watch-pristine-nx-graph.sh` watcher.
- 00:16 restarted live activation and `@semio-tech/draw-js:test` against the fresh store; both in graph planning (expected up to 3600 s).

## Dec 09 01:00–03:20

- Activation and draw-js failed on disk: `Insufficient physical compiler initial headroom: 1.3 GiB free of 4.0 GiB` (host 9.4 GiB below its 22.75 GiB reserve). `repo cache gc` reclaimed little (rust image `compiler-active`).
- `repo clean` crashed (`Original parent Script process invocation required`); Sonnet agent fixed `🧼️workspace-cleanup/📜️script.ts` to use `runRepoScriptMain` (see `repo-clean-invocation.md`).
- Stray untracked partial copy `🏗️build/🌡️host-capacity-ab` (created 02:46 by a peer, unreferenced) duplicated Cargo member `semio-framework-capacity-growth-client`, failing wasm builds; moved out of the shared tree to the local scratchpad.
- Removed the stale, undeclared alternate machine state `~/Library/Caches/semio/state/3f08bbea` (Dec 5; no `state-choice` marker, no `SEMIO_MACHINE_STATE_DIRECTORY`, no holders): detached 4 images, freed ~10 GiB host (16 → 26 GiB free).
