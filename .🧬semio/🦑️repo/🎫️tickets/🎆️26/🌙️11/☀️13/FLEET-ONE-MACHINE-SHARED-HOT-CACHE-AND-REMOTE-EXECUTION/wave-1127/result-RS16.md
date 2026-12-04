ready to land: RG1b, TRb, FR1c (queued after LS1c); RG2b re-chained on RG1b; RP1c, WS1b, WS4, RM1c, N9b/c/d, F1a2/3, FS1b afters renamed

# RS16 restage (12/04 16:50)

Overlay `~/.l/3f08/boot-RS16` (nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, one process at a time, deleted at the end). Scratch: `/Users/ueli/semio-wave-sp/1204/RS16/` (`rb.py` = 3-way rebase of a stage onto live, `q.py` = queue rewrite, `proof.py`/`imp.py`/`runt.sh` = proof). No in-flight stage was touched (B160451 held PN1, N5b, LT1, TO1, L13, TO2b).

## Stages
- **RG1 -> RG1b** (`1203/RG1/stage`): the refused file `rust-change/🟦️.ts` was one hunk next to live's new `rustMountedRootsByCrateV1`; both kept (live's function, then the stage's `selections` signature and docstring). The texts json, land gates, land schema and rust gate re-merged clean onto live (their bases had also moved). Root cause of the TS2305 `rustMoun…` in `🧭️invocation/🗓️schedule` and `🗓️schedule/🦀️source`: the old RG1 tree lacked live's `rustMountedRootsByCrateV1`, so layering it deleted that export; it is back, and so is the failing rust-change test "the local run starts the repo tool from the live door ..." (rust-change tests 24 pass). No export was removed or renamed by RG1.
- **RG2 -> RG2b** (`1204/RS9/RG2/stage`): chain-dependent on RG1b. Its one base (`rust-change/🟦️.ts`) is now RG1b's tree file (3-way of its tree between the old and new RG1 tree, clean). Manifest tests 3 pass.
- **TR -> TRb** (`1203/TR/stage`): `🪟️overlay/🟦️.ts` conflict was the `node:fs` import line only (live moved to async `cp`/`rm` from `node:fs/promises`); resolved to live's imports plus `renameSync`, which the stage's symlink swap still uses. `🧭️flow` re-merged clean. Slots 4, rust-root 4, land suite 74 tests pass (the `landLinkRustRootV1` failure A0F saw is gone).
- **FR1b -> FR1c** (`1203/FR1/stage`): ready `🟦️.ts`, resident host `.mjs` and resident schema re-merged clean onto live (live already has async `createReadyPortsV1` and `drainGate` in the ready port type, so TS2339 at 1855 is gone). The wiring test now awaits `createReadyPortsV1` in the two tests that call it (TS2339 `attempt`/`attemptsSettled` and the 2 failing tests); the typed-hold fixture already passes the private capacity directory. Intent kept: typed failure codes, inode budget, warden-hold event. Tests: attempts 10, wiring 5, typed-hold 4, resident hold-frame 5, fleet-status diagnosis 4, slice-report hold 3, all pass.
- **RP1c**: unchanged (its chained fleet-status `command` base equals FR1's unchanged tree file, so no re-chain and no id bump); `after` now `U1c,FR1c`.
- WS1b, WS4: `after` renamed FR1b -> FR1c (their bases are FR1's new attempts files, unchanged).

## Typecheck (stage files plus 131 importers, 158 files)
No error in any stage file. 15 errors remain (TS2769/TS2352/TS7016 in live tests: ready scopes, store-writer, stage-completion, stage-plan, backoff-inodes, enrichment, sealed drift, snapshot frozen, fleet-collect, slice-pool worker, resident host test). The same 15 appear with the stage files replaced by live, so they are not caused by these stages (bun-types `toEqual` strictness on live tests, plus missing `.d.ts` for two `.mjs`).

## Queue (`queue.txt`, atomic rewrite, re-read right before writing)
Lines added right after `LS1c`: `RG1b`, `TRb`, `FR1c` (no `after`: LP1b, U1c, U3f, K1e are already landed). Renamed in place: `RG2` -> `RG2b`. `after` columns rewritten: RG1 -> RG1b (RG2b, RM1c, N9b, N9c, N9d), RG2 -> RG2b (F1a2, F1a3), FR1b -> FR1c (RP1c, WS1b, WS4), TR -> TRb (FS1b). Zero old ids remain.

## Notes for the train
- H445A0f (and the other A0e chain stages) keep bases on the old FR1b/RG1 trees; the 3-way merge subtracts the base, so landing after RG1b/FR1c is correct as long as the train runs the queue in order. Not touched.
- Live moves under restages; RG1b/TRb/FR1c bases were checked against live at 16:48.
