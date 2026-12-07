# TG6 result: land typecheck cost follows the stage, not the library

Stage: /Users/ueli/semio-wave-sp/1206/TG6 (after TG5, queue line after TG5). Gates base = TG5's tree.

## Options measured on TC1o (31 checked files, load 60-100)
| Option | Result |
|---|---|
| Full 31-root program (today) | 8144 files, 168 s wall, 74 CPU s, 69 errors elsewhere |
| TS project references / per-package d.ts | not feasible: the library is one monolithic project; splitting it is a restructure, not a gate change |
| isolatedDeclarations | 1701 TS9xxx errors on the library; not viable without rewriting exports |
| Stage + direct importers vs declaration snapshot (prototype) | 1354 files, 27 s wall, 10.8 CPU s; with importers (147 roots) 5143 files, 313 s |

Chosen: (1) exact importer pruning, (2) declaration-snapshot shadow check with the full check kept as judge.

## What TG6 adds
- `🍃️typecheck-leaves`: a staged file pulls its importers into the check only if it changed vs live and is not a leaf (import/import.meta, no export, no declare global/module/namespace, no reference) before and after. TC1o: 0 of 31 files can change what others see, 0 importers.
- `🪞️typecheck-declarations`: a full emit run harvests d.ts into a store keyed by source sha256; later landings check the stage in a shadow tree (unchanged files as d.ts, changed files real sources). Only a clean pass is accepted; red, unresolved modules or no snapshot fall back to the full check (the emit run also extends the snapshot).
- Tests: leaves 4 pass, declarations 4 pass (schema, vectors vs independent Python oracle, en/de texts, real tsc 5.9 fixture: pass, stage type error with identical error to the full check, changed dependency, module missing from the snapshot).

## Measured on TC1o with the real gate
- Cold (empty cache): 293 s (emit run = full check plus snapshot, at load 89 with a capacity wait).
- Second run: 93 s total; the shadow check ran 31 roots but reported 51 errors, so the full check judged (verdict identical to the full check: only the 3 pre-existing declaration drifts).
- So on TC1o the fast path did not hit: the harvested declarations are lossier than the prototype's (test files read JSON-typed and inferred types as unknown/never; the library has 69 pre-existing errors that degrade emitted declarations). Correctness is unaffected (clean pass only), cost is one extra ~30 s shadow check on a miss.

## Risks and follow-ups
- Target "under 120 s cold under load" is NOT met by the first run (293 s); repeat runs 93 s via fallback. Follow-up TG7: diagnose the 51 shadow-only errors (compare the prototype snapshot, which gave 1) and either fix declaration fidelity (emit with the exact project options) or disable the shadow when the miss rate is high.
- Snapshot staleness is handled per file by sha; deleted files are not served.
- History label mixes shadow/full CPU.
- TG4: live gates sha at last check equals TG5's base; if TG4 lands first, restage TG5 and TG6 in place.
