not ready: the regenerated F3 chain is queued and the framework workspace compiles with no new failure, but only 6 of 136 plugin workspaces were compiled against the final stages (precheck on the real queue prints OK for all 11 F3 lines)

# F3: regenerated derive-root chain (replaces F2)

Stages (all under `/Users/ueli/semio-wave-sp/1205/F3/`, lane F3, titles <= 150 chars):

| queue id | stage dir | files | after |
|---|---|---|---|
| F3f | stage-f1lock | 193 | F1c |
| F3a | stage-a | 7 (new derive-root crate, expansion test, 2 locks, delete of the stray live lib) | F3f |
| F3k | stage-k | 821 (manifests only: derive-root dependency for pinned consumers, F1 macro users, CRLF manifests included) | F3a |
| F3d | stage-d | 22 (VALUE_ROOT in the derive expansion, equality default, dsl derives, fixtures, one TS dispatch test) | F3k |
| F3b1..F3b7 | stage-b1..b7 | 1333 / 1862 / 3977 / 3351 / 2299 / 1318 / 2899 | previous |

The "about 20 files" target is not reachable: a b stage moves 450 crates (manifest, lock, sources). The old F2 split was the same size. Order and chain are the old landable order a -> k -> d -> b1..; b8 disappeared (7 parts of about 450 crates).
Queue: the 11 old F2 lines (F2ac, F2kb, F2d, F2b1b..F2b8b) were replaced in one atomic write; no HOLD-F2 and no old F2 id remains in `T/🧰️scripts/H403/queue.txt`. F1c, F1a2, F1a3 untouched.

## Generator changes against live (F2 scripts ported to `1205/F3/scripts`)
- Class good: 2375 crates lose the facade dependency; keep: 603 keep it and gain the derive-root dependency; pinned: 872 (calls a pinned facade-expanding macro 301, dev-only 287, rewrite 133, foreign derive 62, manifest 66, crate re-export 17).
- Macro fixpoint (replaces RS3's manual macrofix): a crate that calls an exported macro whose body names the facade is pinned unless the macro's file is rewritten.
- Crate-level derive flag: when one file of a crate derives, all files use the root twins (fixed 76 `cannot find derive macro` errors).
- Source collection: follows `include!("x.rs")`, `# [path = ..]` with spaces, and `#[path]` inside inline modules including `#[path = "dir"] mod x { .. }` (found by a plugin compile: flow-document and instance-initialization were missing files). Remaining dep-info differences are `include_str!` embeddings only (not compiled).
- CRLF manifests of pinned deriving crates now get the derive-root dependency with CRLF kept (window-config broke every plugin workspace otherwise).
- F3d: the canonical derive accepts `semio_framework_value::bytes` as well as the root path (a pinned test crate names it explicitly).
- Cargo.lock is staged in the stage that changes the dependencies (F3f for the F1 crates that F1 did not stage). The framework lock for F3 crates equals what cargo regenerates; the only diffs in plugin locks are live drift unrelated to F3 (pack-json-core / member-index not yet in live locks).

## Compile evidence (pinned nightly-2026-07-20, `--offline`, private target dir, overlay of live + 12 in-flight stages + F1 + F3)
- Framework workspace `cargo check --workspace --tests --keep-going`: baseline (live + in-flight, no F1/F3) 77 failing units; with F3 78. The extra unit was `semio-framework-pack-json-tests` (fixed by the F3d bytes change, rechecked: Finished). All other failing units and 515 of 520 distinct error lines are identical to the baseline (pre-existing test debt). `semio-os-store-space-schema (lib)` failed only because the overlay lacked the repo root `package.json` / `📋️project.json` (MutationLeaf source authority); with both copied it compiles.
- Plugin workspaces (ordered by touched crate count, `check --workspace --tests`): 6 workspaces compiled clean (fem material, fem node, cad aec-building, aec-building-energy, aec-building-structure, spatial-shape). They found three defects, all fixed in the generator and regenerated: CRLF manifest without derive-root (window-config), `# [path` spacing (instance-initialization), inline `#[path = dir]` modules (flow-document).
- Overlay lag note: a stale overlay (live moves under the proof) produced two false failures (`with_native_receiving_adaptive_work`, `scaled_step_budget_us`); the overlay was re-synced from live twice (APFS clones, no hard links).

## TS ownership tests
17 of the 67 Rust-source-reading TS tests differed from the baseline; all 17 were updated and re-run green or equal to baseline (counts equal baseline pass/fail): derive and trait strings now name `semio_framework_value_derive_root::...` or the leaf crate (`_retirement`, `_retained_clone`, `_shared_utf8`, `_intrinsic`), the sqlite-snapshot ownership test expects the derive-root dependency, the dashboard dispatch test expects the derive-root vector root. Edits live in `scripts/addts.py` input `log/tsfix.json`; they ride in F3k (sqlite-snapshot ownership), F3d (dashboard dispatch) and F3b7 (the other 15, whose sources span b1..b7). The full 67-test list was not re-run after the last regeneration.

## Build-graph measurement (`measure.txt`)
| state | direct facade dependents | transitive dependents |
|---|---|---|
| live today | 3120 | 4276 |
| after F1 | 2960 | 4273 |
| after F1 + F3 | 585 | 4117 |
The direct fan-in drops by 81 percent, but the transitive closure only by 159 crates because the hubs (pinned macro callers 297, foreign derive 62, unresolved items 61, CRLF sources 43, re-exports 17) keep the facade in nearly every closure. Representative crate `semio-framework-2d-regions`: path-dependency closure 70 before, 71 after, facade still in the closure. So F3 does not yet deliver the build-speed theme; the hub pins must be cut next. Cold check time before/after was not measured (no proof slot).

## Not done
- 130 of 136 plugin workspaces (about 2300 touched plugin crates) were not compiled against the final stages; results.tsv under `1205/F3/log/ws` lists the 6 done. Risk: further generator holes of the three kinds above.
- Precheck (`conflicts.py queue.txt 300 train.log`, via proof-slot): F3f, F3a, F3k, F3d, F3b1..F3b7 all OK in the final state. A first run flagged F3b1 `conflict:sqlite` because a peer rewrote two files after generation; those two stage files were rebased onto the new live text (`scripts/fixdrift.py`) and the rerun is clean. A third drifted file merges cleanly. Live keeps moving: re-run the precheck right before landing.
- Full 67-test TS rerun, cold check-time measurement.

Overlay and private target dir were deleted; stages, scripts and logs remain in `/Users/ueli/semio-wave-sp/1205/F3/`; precheck logs in `T/🗑️generated/F3/`.
