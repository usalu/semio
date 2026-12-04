ready to land: /Users/ueli/semio-wave-sp/1203/M2/stage

# M2: graph inference per-owner heap retainer found and removed

## Holder
`scheduleClosureGraphSaveV1` (`🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs`) kept the save state per script input CACHE (`cache.closureGraphSave = { directory, cache, ... }`). That state sits in `closureGraphSavesV1` and under a 30 s `setTimeout` (`CLOSURE_GRAPH_POLICY_V1.saveDelayMilliseconds`) until the graph is written, and `saveClosureGraphStateV1` read `state.cache.closureGraph`. So every owner whose pass built a node (`built > 0`) pinned its whole `createScriptInputCache` for at least 30 s and for as long as saves queued behind each other: `walkNodes` (parts = the observation rows of every visited module), `files`, `closures`, `declared`, `paths`, the per-cache WeakMaps. Saves of the same graph by several caches also ran side by side, each brotli-compressing the whole 17.8k-node graph.
Not the closure graph (records 17813 -> 17818 over owners, families 2, flat), not the observation module maps (H487), not the deriver caches. The earlier probes missed it because the holder is a timer closure plus a module Set, not a Map owned by the observation module; H485/H487/L2 measured 10-83 MB per owner, which is one owner cache.

## How it was found
1. Graph stats after each owner (preload patching `createClosureGraphV1`): graph flat while heap +146 MB for owner 1.
2. L2's Map/Set/WeakMap creation-site tracker, diff owner0 -> owner1: `createScriptInputCache` maps (script-inputs:76, 6 Maps + 2 Sets), `walkNodes` (:552, 7.5k nodes), round tables (:817, :499), owner-discovery :70/:358/:360/:366/:400/:403 all doubled, i.e. the whole owner-0 cache was alive at owner 1.
3. Probe line `pendingSaves` (size of `closureGraphSavesV1` after each owner): live 1,2,3,4,5,6,7 (one per finished owner), staged 1 for every owner.
4. After the fix the tracker diff owner0 -> owner1 shows no doubling site; remaining deltas are < 1.4 k entries (row-table +657, source names, a few stats maps).

## Fix (1 live file + 3 new test files)
- Pending save state is one per GRAPH (`closureGraphSaveStatesV1`, a WeakMap keyed by `cache.closureGraph`) and holds `{ directory, graph, dirty, timer, running }`: no cache. A graph is shared by every cache of the workspace/designation, so concurrent owners now coalesce into one pending and one running save (the existing dirty/loop already re-saves when the graph changed meanwhile); bounded by construction: one state per live graph, released from `closureGraphSavesV1` when the save finishes. Docstring updated. No restart, no new cache, no new bound needed.
- Test `🌳️closure-graph/🧪️tests/🕰️pending-save/` (`🟦️.ts`, language-agnostic `🔣️.json` 1/3/8 owners, independent Python oracle `🐍️.py` = reachable owner+shared files per owner and 0 retained caches): finished owner caches are WeakRef-checked after a full GC while the save is still pending (0 must remain), then flush and the stored graph (loaded with `loadClosureGraphV1`) must name exactly the oracle's reach per owner.
  - Unfixed live: FAIL (1 of 1 owner cache retained, "Expected 0, Received 1").
  - Stage: PASS (16 expects).
  - Existing `🚶️walk-pass` test (flush / cancellation / overlapping stores) with the stage: 2 pass, 33 expects.
- Run via `bun test --preload` plugin that substitutes the staged module on load (no live edit); scratch in `/Users/ueli/semio-wave-sp/1203/M2/` (`dbg3.mjs`, `multi5.mjs`, `run/`). No tsc run (one `.mjs` plus one `.ts` test that bun transpiles; stage-restricted typecheck not run, `repo stage` not live).

## Measurement: heap MB (heapSize+extraMemory after 4 full GCs, 300 ms settle) after each successive owner, same process shape, real workspace, registry owners at stride 40, load 45-60
| owner (registry index) | rows | live (before) | stage (after) | live pending saves | stage pending saves |
|---|---|---|---|---|---|
| 0 | 28506 | 504.0 | 463.6 | 1 | 1 |
| 1 | 28924 | 614.5 (+110) | 523.0 (+59) | 2 | 1 |
| 3 | 71781 | 847.4 (+233) | 553.5 (+31) | 3 | 1 |
| 5 | 28228 | 973.5 (+126) | 577.3 (+24) | 4 | 1 |
| 6 | 29623 | 1167.2 (+194) | (module-resolution error, live tree edited meanwhile) | 5 | 1 |
| 7 | 30445 | 1233.4 (+66) | 586.0 (+9 over 2 owners) | 6 | 1 |
| 8 | 28659 | 1459.8 (+226) | 621.0 (+35) | 7 | 1 |
Growth over owners 1..8: live +955 MB (about 137 MB per owner, linear in owners, RSS 834 -> 2942 MB), stage +157 MB (about 22 MB per owner and falling; the first owners also add the module graph nodes that later owners reuse, owner 6 and later add only 5 records each). Objects at owner 8: 5.14 M live vs 2.31 M stage. Owner 4 and 2 are unusable in this stride (unknown target), skipped in both runs.

## Residual / not claimed
- About 10-35 MB per owner remains after the fix and is not retained owner caches (tracker shows no cache site doubling). Candidates left: the graph and its shared witness tuples (they grow only by genuinely new nodes), the row-table (+657 entries per owner), JSC heap fragmentation. L2's round-table release (`LND/L2`, queued) targets part of this; it overlaps this stage in the same file (L2's `saveClosureGraphStateV1` hunk is based on the older version without the signal parameter): expect a three-way merge on the save functions when the train lands both, take M2's version of `scheduleClosureGraphSaveV1`/`saveClosureGraphStateV1`/`flushClosureGraphsV1`. No dependency on L2 is declared on purpose (a refused L2 must not block this).
- A process whose store binding is read-only returns before scheduling a save (`bound.writable` false), so it never held caches this way; the probe and any in-process writer (the parent) did. Not verified on a live farm child.
- Not measured on a full 4104-owner run (load 45-65 and cost). The pendingSaves count is the structural proof: it was one per finished owner on live and is one per graph on stage.

## Housekeeping
Base sha of the staged file: 9051b00858da8a4e6ae0ed81813731e2036228e76c8157fb4e20fedb83602f9f (live at 15:57). Queued `M2 /Users/ueli/semio-wave-sp/1203/M2/stage U1c,U3`. All own probe processes stopped, no overlays created under `~/.l`, no symlinks in the stage (`find -type l` empty), nothing live edited.
