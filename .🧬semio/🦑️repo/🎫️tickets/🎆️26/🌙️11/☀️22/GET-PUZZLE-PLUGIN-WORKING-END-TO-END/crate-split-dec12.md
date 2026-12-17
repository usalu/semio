# Puzzle crate split (Dec 12)

## Step 1: byte closure per crate

Measured with readRustSourceClosureV1 under the gate's cfg sets (script crate-split-measure.ts). wasm = library under wasm32; max = largest over all entries and cfg sets (tests included). Limits: 262144 B, 32 files, 4000 lines. Sorted by wasm bytes, top 25 plus every crate over any limit in any configuration.

| crate | wasm B | wasm files | wasm lines | max B | max files | max lines |
|---|---|---|---|---|---|---|
| semio-s-artifact-puzzle-2d-mutations | 300181 | 32 | 3890 | 361716 | 38 | 4705 |
| semio-s-artifact-puzzle-2d-text-inverse | 253243 | 20 | 3431 | 386944 | 44 | 4685 |
| semio-s-artifact-puzzle-5d-schema | 250107 | 21 | 244 | 250107 | 21 | 244 |
| semio-s-artifact-puzzle-3d-model | 234960 | 21 | 2851 | 249233 | 26 | 3079 |
| semio-s-artifact-puzzle-5d-snapshot | 233770 | 11 | 523 | 233770 | 11 | 523 |
| semio-s-artifact-puzzle-5d-puzzle5d | 232452 | 12 | 3455 | 232452 | 12 | 3455 |
| semio-s-artifact-puzzle-2d-schema | 227847 | 21 | 200 | 247545 | 23 | 496 |
| semio-s-artifact-puzzle-2d-tambour-single-storey | 223290 | 18 | 57 | 223290 | 18 | 57 |
| semio-s-artifact-puzzle-5d-interaction | 215044 | 20 | 3685 | 237606 | 22 | 4001 |
| semio-s-artifact-puzzle-2d-tambour-end-storeys | 204418 | 6 | 35 | 204418 | 6 | 35 |
| semio-s-artifact-puzzle-5d-diff-2 | 197952 | 19 | 440 | 210917 | 22 | 678 |
| semio-s-artifact-puzzle-5d-diff | 197669 | 30 | 3233 | 233552 | 38 | 3916 |
| semio-s-artifact-puzzle-2d-snapshot | 197107 | 15 | 1048 | 198800 | 17 | 1084 |
| semio-s-artifact-puzzle-5d-dispatch | 186205 | 22 | 2986 | 186205 | 22 | 2986 |
| semio-s-artifact-puzzle-5d-tests | 182855 | 25 | 3240 | 227653 | 30 | 3867 |
| semio-s-artifact-puzzle-2d-records | 180269 | 27 | 2364 | 192799 | 29 | 2623 |
| semio-s-artifact-puzzle-2d-tests | 179424 | 19 | 3395 | 232164 | 24 | 4023 |
| semio-s-artifact-puzzle-3d-precompute-fill | 174668 | 10 | 3604 | 174668 | 10 | 3689 |
| semio-s-artifact-puzzle-2d-retained | 171592 | 27 | 2840 | 172449 | 28 | 2859 |
| semio-s-artifact-puzzle-3d-editor | 165120 | 9 | 2149 | 265631 | 16 | 3780 |
| semio-s-artifact-puzzle-2d-inferences | 164820 | 23 | 780 | 213248 | 31 | 1303 |
| semio-s-artifact-puzzle-2d-v1 | 160516 | 9 | 2279 | 223462 | 16 | 3353 |
| semio-s-artifact-puzzle-5d-mut-any-5 | 153947 | 26 | 2336 | 192791 | 43 | 2868 |
| semio-s-artifact-puzzle-2d-board-host | 153379 | 13 | 192 | 210311 | 18 | 1553 |
| semio-s-artifact-puzzle-3d-examples | 144257 | 11 | 102 | 146175 | 13 | 142 |
| semio-s-artifact-puzzle-2d-mut-any-10 | 132238 | 15 | 2431 | 268630 | 34 | 4256 |
| semio-puzzle-mutation-bridge | - | 5714 | 1 | 86 | ✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.toml |  |

Only semio-s-artifact-puzzle-2d-mutations exceeds a limit in the wasm library configuration (300181 B). No other Puzzle library is over 262144 B; the next are 5d-schema 250107, 3d-model 234960, 5d-snapshot 233770. Over a limit in test configurations: 2d-tests, 2d-mut-any-10, 2d-text-inverse, 2d-mutations, 3d-editor (bytes), 5d-interaction (lines 4001).

## Step 2: where the retained mutation code (D) is compiled

D = `2d/.../🧬️schema/🧬️mutations/🧳️retained`. It is mounted by one line in the mirror of `semio-s-artifact-puzzle-2d-mutations` (`.../🧬️retained-clone/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`, `mod retained;` plus `pub use retained::Puzzle2dMutationPreparation;`), without any cfg, so it was part of the library closure under every configuration (41.7 KB today: `🦀️.rs` 34798 B and `🟢️node/🦀️.rs` 6944 B). It implements the framework trait `RetainedMutation<Puzzle2dSnapshot>` for `Puzzle2dMutation`; by the orphan rule it can only live in the crate that defines the enum, so it stays in 2d-mutations and is gated: both lines now carry `#[cfg(any(test, feature = "testkit"))]`. The test target `retained-mutation` (`required-features = ["testkit"]`) still compiles it. No library code in Puzzle (2D store adapter, router, plugin root, 3D, 5D) names `RetainedMutation` or `Puzzle2dMutationPreparation`; Puzzle uses only the cold factories. No normal dependency enables `testkit` of 2d-mutations. the gate was later removed by the coordinator (mut-any-10 product code `typed_root_retained!` needs the impl, E0277); after the split the closure fits without it: 2d-mutations wasm 116334 B / 21 files / 1873 lines (was 300181 / 32 / 3890), max 176763 B, so about 145 KB of room remain for the retained engine growth.

## Step 3: split plan (scripts in this folder, shared helper crate_split_lib.py)

1. `crate-split-prep-apply.py`: the preparation family leaves 2d-mutations (literal-id-inverse 51 KB, create-node and delete-node prepare 117 KB, connect-handles edge prepare 14 KB; nothing in the mutation type or its leaves references them) into `semio-s-artifact-puzzle-2d-literal-id-inverse`, `-node-preparation`, `-edge-preparation`. The create-node inverse test moves with node-preparation (out of 2d-tests).
2. `crate-split-kit-apply.py`: the editor kit (160 KB, 1650 lines) leaves 2d-text-inverse into `semio-s-artifact-puzzle-2d-kit`.
3. `crate-split-selection-apply.py`: the 14 selection-transform leaf tests (about 1700 lines, 120 KB) leave 2d-mut-any-10 into `semio-s-artifact-puzzle-2d-selection-tests`.
4. `crate-split-5d-apply.py`: the transform-tool test (223 lines) moves from 5d-interaction to 5d-v1-unit-tests, whose mirror already exposes the transform utility.

## After split (wasm lib bytes / files / lines | max over configs bytes / files / lines)

- semio-s-artifact-puzzle-2d-kit: 126442 / 11 / 1374 | 162286 / 23 / 1704
- semio-s-artifact-puzzle-2d-selection-tests: 4569 / 1 / 54 | 121660 / 15 / 1636
- semio-s-artifact-puzzle-2d-tambour-single-storey: 223290 / 18 / 57 | 223290 / 18 / 57
- semio-s-artifact-puzzle-2d-tambour-end-storeys: 204418 / 6 / 35 | 204418 / 6 / 35
- semio-s-artifact-puzzle-2d-unit-tests: 6813 / 1 / 124 | 257280 / 20 / 3974
- semio-s-artifact-puzzle-2d-schema: 227847 / 21 / 200 | 247545 / 23 / 496
- semio-s-artifact-puzzle-2d-mutations: 116334 / 21 / 1873 | 176763 / 25 / 2628
- semio-s-artifact-puzzle-2d-mut-any-10: 128827 / 15 / 2408 | 148128 / 20 / 2652
- semio-s-artifact-puzzle-2d-connect-handles-preparation: 43969 / 5 / 524 | 262223 / 23 / 3781
- semio-s-artifact-puzzle-2d-tests: 179202 / 19 / 3394 | 214547 / 23 / 3787
- semio-s-artifact-puzzle-2d-text-inverse: 129220 / 11 / 2117 | 227077 / 23 / 3042
- semio-s-artifact-puzzle-5d-puzzle5d: 232452 / 12 / 3455 | 232452 / 12 / 3455
- semio-s-artifact-puzzle-5d-interaction: 214850 / 20 / 3684 | 221052 / 21 / 3776
- semio-s-artifact-puzzle-5d-v1-unit-tests: 14103 / 2 / 214 | 250158 / 12 / 3670
- semio-s-artifact-puzzle-5d-schema: 250107 / 21 / 244 | 250107 / 21 / 244
- semio-s-artifact-puzzle-5d-snapshot: 233770 / 11 / 523 | 233770 / 11 / 523
- semio-s-artifact-puzzle-5d-diff: 197669 / 30 / 3233 | 233552 / 38 / 3916
- semio-s-artifact-puzzle-5d-tests: 182855 / 25 / 3240 | 227653 / 30 / 3867

Fixes during the first check: edge-preparation mirror lacked the native_preparation_child re-export; kit mirror lacked the config re-export; 5d-v1-unit-tests root needed a cfg(test) apply_puzzle5d_mutation re-export. Locks refreshed offline: 2D workspace, hub, fixture-sweep, bridge (root and 5D locks hold none of the moved crates; the 5D workspace has no new crate).

Near the limits, no split now: 5d-schema 250107 B, 2d-unit-tests 3974 lines, 5d-diff 3916 lines.

The kit is product code (it holds Puzzle2dConfigStorePreparationFactory and Puzzle2dArtifactStorePreparationFactory, used by `use kit::*` in the editor root), so it stays a normal dependency of 2d-v1. The 4 mount-missing rows of `repo limits` come from the draft engine under D, which is not in any wasm closure (verified with the gate's reader), so the wasm admission does not count them; native test closures would.

## Results (all offline, --locked, ret target)

- cargo check --tests: exit 0 for 2d-mutations, literal-id-inverse, node-preparation, edge-preparation, kit, selection-tests, mut-any-10, text-inverse, connect-handles-preparation, 2d-tests, 2d-v1, 2d (split13-chk3.log), and 5d-interaction, 5d-v1-unit-tests (split13-chk5d.log).
- cargo check --lib without testkit (product features): 2d-v1 + 2d (split13-lib2d.log), 5d-v1 (split13-lib5d.log), 3d (split13-lib3d.log): all exit 0. The plugin-root check waits for the browser build (same graph).
- repo limits (split13-limits1.log): no OVER crate row left for Puzzle except the 4 draft-mount rows of the 2D retained engine (files not yet in D) and 5d-interaction at that time (fixed since: 3684 wasm / 3776 max lines by the gate's own measure).
- Tests (cargo test) of the changed crates were not run: queued runs were stopped by the coordinator to protect the browser build; not proven yet.
- The apply scripts and helper were deleted (applied once, no migration scripts kept). Kept: crate-split-measure.ts, crate-split-locks.sh, crate-split-check-ret.sh.
