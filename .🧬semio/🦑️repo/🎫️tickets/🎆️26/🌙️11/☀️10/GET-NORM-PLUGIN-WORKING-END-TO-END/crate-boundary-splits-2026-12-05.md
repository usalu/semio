# Crate boundary splits 2026-12-05

Source boundary (`maxSourceBytes` 262144, `maxSourceFiles` 32): each unit split along the domain taxonomy, targeting about 85 percent. Manifest limits were not touched. Ratios come from `source-boundary-audit.py` and the per-unit `closure.py` helper (build unit and test unit, worse of bytes and files).

## Results

| Crate | Before | After | Mechanism |
| --- | --- | --- | --- |
| semio-framework-pack-json | build 98.8 percent (17 files, 259,043 B); test 116.8 percent (32 files, 306,057 B) | build 26.6 percent (4 files, 69,676 B); test 36.8 percent (10 files, 96,485 B) | New layered core crate `semio-framework-pack-json-core` (`🧱️core`): syntax layer (members, error, number, object-and-value, dsl-value-bridge, lexer, u32 array, parser and grammar cursor, text writer, controlled and borrowed bridge, borrowed read source, read operation). pack-json stays the facade (`pub use core::*`, original_receiving, native_borrow, `json!`, testkit). Core: build 72.3 percent (14 files, 189,558 B), test 80.0 percent (23 files, 209,763 B). |
| semio-plugin-reactor-turn (all features) | build 95.9 percent (251,383 B); test 104.3 percent (28 files, 273,320 B) | build 81.7 percent (17 files, 214,307 B); test 84.0 percent (23 files, 220,219 B) | Production module extraction plus companion tests crate `semio-plugin-reactor-turn-tests`; new `semio-plugin-reactor-extension-ingress`. |
| semio-s-plugin-norm-app-surface-live-editor | test 99.5 percent (16 files, 260,937 B) | build and test 89.4 percent (12 files, 234,227 B) | Companion `semio-s-plugin-norm-app-surface-live-editor-tests` mounts the editor-wiring unit tests, the viewer-surface tests and the retained-command publication tests through the public API plus the shared prelude. The rest of the closure is feature-gated oracle macros (`compliance-testing`) that dependents stamp, so it cannot leave the crate; remaining 89.4 percent is below the 96 percent line but above the 85 percent target. |
| semio-s-artifact-norm-en1998-schema-formulas | build and test 99.1 percent (259,669 B) | 64.1 percent (10 files, 168,061 B) | Case catalogue extracted to `semio-s-artifact-norm-en1998-schema-formulas-catalogue` (35.0 percent, 4 files, 91,657 B); the en1998 schema crate reexports it so paths stay valid. |
| semio-s-artifact-norm-en1997-mutations | test 98.9 percent (10 files, 259,156 B) | test 78.9 percent (8 files, 206,743 B; companion 20 percent, 3 files, 52,928 B) | Companion `semio-s-artifact-norm-en1997-mutations-tests` mounts the dispatch unit tests and the kind catalogue test. |
| semio-s-artifact-norm-en1991-mut-rail-load-groups | build 96.9 percent (31 files, 49,299 B) | 68.8 percent (22 files, 34,440 B) | Split by domain family: the three load factor leaves (vertical, lateral, longitudinal) moved to `semio-s-artifact-norm-en1991-mut-rail-load-group-factors` (10 files, 16,337 B, 31 percent), aggregated by the `RailLoadGroupFactors` variant of the en1991 mutation enum. The original crate keeps row insert and remove, load group assignment and the four assumed-load leaves. An earlier arbitrary "more" split was replaced; no reference to it remains. |
| semio-s-artifact-norm-en1994-scene | test 96.1 percent (14 files, 251,975 B) | test 69.8 percent (11 files, 182,975 B, equal to the build unit; companion 26.7 percent, 4 files, 69,917 B) | Companion `semio-s-artifact-norm-en1994-scene-tests` mounts the unit, live-law and cases tests. `slip_arrows` became `pub mod` with public `MAX_ARROWS`, `arrow_length`, `arrows` so the tests need no private access; fixture and oracle paths in the mounted unit test were adjusted for the deeper manifest. |

The full audit re-run (1138 manifests) lists no crate above 98 percent except unrelated `semio-plugin-decl-app` (97.5 percent) and `semio-s-artifact-norm-en1993-schema` (94.6 percent), which were not part of this task. None of the seven crates is above 90 percent apart from live-editor (89.4 percent).

## Registration

- Norm artifact crates: member entries in the artifact workspace `Cargo.toml` (en1994, en1997, en1991, en1998 and the norm workspace) and entries in `📋️build-owners.json`.
- Framework crates (pack-json-core, reactor turn crates): auto-discovered members (`member-manifests` glob), entries in `📋️build-owners.json`, `📋️project.json` beside the manifest.
- Every new crate declares `rust-source-boundary` 262144 / 32 / 4000 where siblings do; no manifest limit was raised.

## Compile verdicts

Command per group: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-run -p <crate> -p <companion or new crates>`. The host scheduler queue (position 14 to 18) did not drain while this report was written, so no group has a finished verdict yet; the runner `seq.sh` in the session scratchpad runs the groups one at a time (after the en1998 run) and writes `seq-<group>.log` with a final `rc=` line (`seq-done` marks the end).

| Group | Command target | Verdict |
| --- | --- | --- |
| pack-json | pack-json-core, pack-json, pack-json-tests | pending (seq-packjson.log) |
| reactor-turn | reactor-turn, reactor-extension-ingress, reactor-turn-tests | last finished run failed: `OriginalPublicationReceiptRefusal` and `OriginalPublicationReceipts` private; helper resumed to fix, rerun queued (forkB-build3.log) |
| live-editor | live-editor, live-editor-tests | pending (seq-liveeditor.log) |
| en1998 formulas | formulas, formulas-catalogue, worked-examples, en1998 schema | running (forkC-en1998.log) |
| en1997 mutations | en1997-mutations, en1997-mutations-tests | pending (seq-en1997.log) |
| en1991 rail load groups | rail-load-groups, rail-load-group-factors, en1991-mutations | pending (seq-en1991.log) |
| en1994 scene | en1994-scene, en1994-scene-tests | pending (seq-en1994.log) |

Static checks done instead: closure ratios per unit, no stale reference to the removed names, JSON of `📋️build-owners.json` parses, mounted tests use only public items (`slip_arrows` made public for en1994).
