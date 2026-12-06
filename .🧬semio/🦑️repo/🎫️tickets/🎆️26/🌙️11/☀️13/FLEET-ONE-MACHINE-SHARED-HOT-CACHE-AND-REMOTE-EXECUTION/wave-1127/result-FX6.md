ready to land: FX6a (9 files, after FX5c, which chains on FO1c), FX6b (1 file, no after); both queued, precheck prints OK for each (the queue as a whole still lists other lanes' conflicts, e.g. FX5a on plan/failure, which this lane does not touch).

# FX6 (wave 13): a claimed entry's blobs are protected by every collector for the claim's lifetime

## Root cause
With FX5c's demand-aware bound, a claimed (in-flight) entry survives the collection plan (`guarded`), but `planRemoteCachePinsV1` counted its blobs against the ceiling like any other source. A blob that fell above the ceiling was not pinned, so the host store's sweep or partition relief (which honour pins only) could free it while a write or reader still held the claim. The existing "claimed entry stays protected" test used a constant 2**30 bound and could not see it. A second fault in the same area: `inflight` was a `Set`, so two concurrent writes of one key ended the claim when the first finished.

## Fix (schema first, en/de)
- Pin policy (`⚖️pin-budget/🧬️schema/🔣️.json`): new first source `claimed` and `exempt: ["claimed"]`; description en/de. `planRemoteCachePinsV1` admits exempt sources whatever the ceiling and counts their bytes against it for the later sources; `dropped.claimed` is always 0.
- Store (`💾️store/🟦️.ts`): `inflight` is a counted claim map (`claiming`: count, secure before and after the work, release in `finally`); `holds` is the one predicate every collector reads (plan, blob-bound plan, removal guard, pin pass). Pin writes go through `serial`, so a pass that planned before a claim began has written before that claim checks the pins (`secure` pins the missing blobs behind it). Every `writePins` merges the blobs of held writes (and of the server claim table, read per pass) as the `claimed` source, so `adoptPeers` and `restorePins` cannot unpin them. `claim()` is itself a claim. The pin fingerprint folds the claim epoch and the held ids, so a claim change makes the pass due.
- Closure deletion paths are not involved (they are cache-graph code, not the remote-cache store), so no GR2s1 dependency.
- FX6b: root `tsconfig.json` drops the dead `js/compose/.storybook` include. `git grep` finds no other reference (no `js/` directory; `.gitignore` `!js/compose/lib` is a different entry and stays).

## Proof (one overlay, nice 15, transpiler cache off, direct bun `--timeout 120000`, pinned 3.14.4; overlay deleted)
- New tests: `🎟️claim-pins` (24 randomized claim/collect scripts judged by an independent Python model `🐍️.py`: entries held at every step must survive with blobs pinned and on disk after a collection and a host sweep, pins at most max(bound, claimed bytes); a write in flight; two writes share one claim), a deterministic pressure-relief case with the demand-aware bound, and pin-plan cases (exempt source; the existing Python pin oracle now reads `exempt` and compares 240 seeded passes).
- Red before (FX5c + FO1c trees, new tests): randomized (script 0 step 0 blob freed), in-flight write and pressure-relief cases fail; shared-claim fails.
- Green after: 50 tests over all store and pin-budget test files (12 + handover) pass; 3 new + pressure-relief 7 + pin-budget green.
- Stage-restricted `tsc` over the 6 touched TS files (store, pin-budget, 4 tests): 0 errors, files confirmed in the program.
- Overlay was a minimal `cp -cR` of framework library, modules, packages (no symlink into live; no write outside it).

## Left
- A server claim (`options.claimed`) is read per pass, not at the instant the table grants it; the table claims entries that are not stored yet, so the write that stores them is the claim that pins (covered).
