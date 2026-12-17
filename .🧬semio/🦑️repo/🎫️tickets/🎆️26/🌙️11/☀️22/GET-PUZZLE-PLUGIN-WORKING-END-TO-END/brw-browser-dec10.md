# Browser core re-proof (2026-12-10)

## Result: verified end to end on the live tree

| Check | Result |
| --- | --- |
| wasm32-unknown-unknown core build (`semio_hub_puzzle_component.wasm`, prototype profile) | Linked 18:11; SHA-256 `add3371ff17aaa698d42e28f484fe351b0e5ed050f796bac3f970d7e0cafcd4d`; post-build audit: 0 closure sources modified during the compile |
| wasm-bindgen bindings | Package generated; smoke passes |
| Production catalog and Vite bundle | board, puzzle-2d, puzzle-3d, puzzle-5d bundled with the generated WASM |
| Four Board sessions in Node | Loaded the bundled WASM once, 7 runtime assets, 4 distinct sessions |
| Painted 2D boards vs Board snapshot schema | concrete-forest 1 node / 0 edges; nakagin-capsule-tower 180 / 179; both valid |

## Approach

- No snapshot (a whole-tree snapshot costs ~300k inodes; a closure-only one is not possible before a first build because Cargo needs every workspace member manifest and its targets). The build runs from the live tree with a post-build audit: every Cargo depfile source must have an mtime older than the compile start, otherwise the build is repeated (up to 5 rounds). Result: round 1, 0 modified.
- Inode use stayed low (free inodes 258k to 525k during the run, never above ~150k consumed by this work).

## Fixes

1. `ui-painted-probe.rs` (ticket probe): the board projection source now calls `super::board_kind_catalogs_json_or_inferred` (moved to the kind-catalogs file), so the probe failed with E0425. The probe adds a stub returning `None` (the painted projection never reads catalogs). Real regression in the harness, not in the product.
2. Retry wrapper: `repo capacity run` killed the cargo build with SIGTERM under host memory pressure ("Signals.SIGTERM", exit 143) and the old wrapper did not retry that pattern. New `brw-build-retry.sh` retries it.
3. Observed tooling defect (not fixed, outside scope): after the wrapped python exits, `repo capacity run` sometimes stays alive indefinitely (seen twice, after a SIGTERM failure and after a success). I stopped my own stuck runs by PID and continued manually.
4. Ordering: `verify-current-browser-core.py` needs the painted board JSON that the painted step produces, so painted must run before the smoke/bundle/session verification. `brw-after-build.sh` has the old (wrong) order; the run used: painted first, then `claude-browser-bindgen-chain.sh`.

## Touched files (all under the ticket folder)

- New: `brw-check-browser-core.py` (live-tree build + mtime audit), `brw-browser-chain.sh`, `brw-build-retry.sh`, `brw-after-build.sh`, this report.
- Edited: `ui-painted-probe.rs`.
- Logs: `🗑️generated/brw-*.log` (delete at close). Output packages: `🗑️generated/browser-linked-*`, `🗑️generated/current-wasm`, `🗑️generated/painted-probe`.

## Blockers

None for the browser core. Note the `repo capacity run` lingering defect above.
