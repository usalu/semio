# 🪶️ What does not fit a small worker, 27 December 2026

Measured on the hub at load 40 to 65 unless another source is named. "Inferred" is marked.

## 1. Typecheck

| Selection | TypeScript 5.9.3 under Bun | TypeScript 7.0.2 native |
|---|---|---|
| 23 roots, one landing (4,767 files) | 6309 MB, 121 s | 2053 MB, 8 to 34 s; repeated with build info 1241 MB, 5 s |
| 112 roots, one landing | not run | 2326 MB, 44 s |
| 312 roots, every file with an error on live | 9528 MB, 514 s | 3463 MB, 79 s (2 checkers); 3161 MB, 50 s (1 checker) |
| the same in 3 parts, 1 checker | not run | 2775, 2477, 2291 MB |
| hand-made include over the library and process folders (19,460 files) | not run | 9478 MB, 132 s |

- One run each. CPU time is about 13 to 23 s native; wall time follows the load.
- The recorded peaks of the hub gate today are 1.6 to 7.6 GB, 24 to 210 s.
- Verdict on 312 files: of 831 errors of 5.9.3 the native compiler finds 830, some under a more specific code or another column of the same statement. The other one is an empty function where `undefined` is allowed; 7.0.2 infers `undefined`, which is what it returns. Only one clean statement turns red (`green-heal/🔌️real`, lines 38 and 39).
- **Limit of this comparison:** the 312 files were chosen because 7.0.2 reports errors in them. 5.9.3 saw them and everything they import, but not the 5,999 other test files that 7.0.2 finds clean. An error only 5.9.3 reports there would not have shown. A random sample of 500 of them is prepared.
- The parts report the same 849 diagnostics as the whole.
- The compiler is already locked and installed (dependency of jco). Not measured on a worker yet.

## 2. Compile units (`.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl`, 4,247 records)

- 12 units above 1.5 GB, none above 3 GB. Largest: flow-brep component 2925, stdio-binary-editor 2534, stdio-txt-tests 2281, actor-input-wire 2200, actor-input-decoder 2170, energy snapshot-state 2009, flow-model 1911, four flow components about 1590, kernel 1552 MB.
- Slowest: energy snapshot-state 586 s, actor-input-decoder 475 s, actor-input-wire 448 s, puzzle-3d-model 348 s, stdio-txt-tests 252 s.
- **Above 3 GB by older records only:** the hub finals cad 8036 MB and puzzle 6148 MB, dwg snapshot objects 4894 MB (24 November). The current store has no sample of them above 1.5 GB; dwg was split since (its parts: 1433 MB and less).
- Causes per crate: `rust-units.md`.

## 3. Critical path (normal and build dependencies of 5,631 crates, 5,122 crate edits in 18 commits of 14 days)

- A changed crate reaches 27 crates in the median, 719 at 75 %, 3,653 at 90 %, 911 on average (upper bound: every dependant counted as rebuilt).
- `semio-plugin` has 1,925 direct dependants and no edits itself, but every edit of the plugin runtime below it (instance, reactor, declaration crates, 8 to 16 commits each) passes through it: about 3,390 crates.
- 448 crates declare it and never name it. **Removing those edges gains nothing** (3,369 to 3,365): they reach it through other crates.
- With a document layer (schema, snapshot, mutations, model, diff, io) free of the plugin runtime a runtime edit reaches 1,401 crates instead of 3,369 (by crate name, so approximate). The hubs that carry it in: the norm models, `stdio-semio-base`, `stdio-json`, `norm-app-surface`, `stdio-contract`.

## 4. Disk

- A stage overlay mirrors 394,000 files and 184,000 folders (git index); 194,000 of the files are tickets.
- Each stage folder gets its own overlay. **Corrected:** 89 overlay folders on the hub about 05:50 (93 a little earlier); the first number, 252, also counted their lock and side files. The sweep library has no caller, but `snapshotPruneStagesV1` (`📸️snapshot/🪨️lane-store`) already retires overlays when disk space is short.
- Not in any ledger: `~/.local/share/semio` (236 stages), hand-made checkouts and session trees in `$HOME`.
- `dependencies` image: UDRW, needs its full 27.9 GB free at birth. The ASIF birth is written and has no caller.

Scripts: `rebuild-graph.py`, `rebuild-hubs.py`, `rebuild-unused-edges.py` (read a list of manifests and a git log), `typecheck-measure.sh`, `typecheck-compare.py`.
