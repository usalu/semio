# Raster crate admission sizes (2026-12-23)

## Crate sizes

Limits per crate: 262,144 source bytes, 32 files, 4,000 active lines. Measured with `measure-raster-crates-2026-12-23.ts` (this folder), which uses the admission's own closure reader (`readRustSourceClosureV1`, `rustSourceCountsV1`, `effectiveCargoSourceBoundaryV1`). Lib targets take the maximum of the host and wasm32 cfg sets; test targets use host plus `test`. Run from the repository root with the semio Bun runtime.

### Over the limit before the split

| crate | target | measured | limit |
|---|---|---|---|
| semio-s-artifact-raster-raster-tests | lib-test | 279,619 bytes | 262,144 |
| semio-s-artifact-raster-raster-editor | lib-test | 274,786 bytes | 262,144 |
| semio-s-artifact-raster-raster-editor-commands | lib-test | 265,055 bytes | 262,144 |
| semio-s-artifact-raster-raster-model | lib-test | 4,202 lines | 4,000 |
| semio-s-artifact-raster-raster-editor-commands-2 | lib-test | 39 files | 32 |

### What was split

| new crate | home (under `✳️any`) | content |
|---|---|---|
| semio-s-artifact-raster-raster-io-tests | `🚪️io/🧪️tests/🥣️companion` | binary and text snapshot, SQLite and binary mutation laws, moved out of `raster-tests` |
| semio-s-artifact-raster-raster-flatten-tests | `✏️editor/🎮️commands/🥞️flatten-layers/🧵️work/🧪️tests/🥣️companion` | layer bake owner laws, moved out of `editor-commands` |
| semio-s-artifact-raster-raster-editor-commands-2-tests | `✏️editor/🎮️commands/🪜️commands-2/🧪️tests/🥣️companion` | the 7 in-lib test modules of `commands-2` |
| semio-s-artifact-raster-raster-owned-map | `🧬️schema/🗺️owned-map` | library crate: the paged owned map and its adjustment-map receiving, moved out of `raster-model` |

- No test was deleted or changed. The new wrappers mount the same test files.
- The `raster-model` tests exercise private types, so they could not move. The library was split instead.
- Editor root: no test split was needed. Another agent's `editor-assembly` library split brought the editor `lib-test` to 232,615 bytes.
- `stepped_brush_size` in `commands-2` is now `pub`, because its law lives in another crate.
- Registered in the raster `Cargo.toml` (members and workspace dependencies), `📋️build-owners.json` and the package list of `📦️packages/🦀️rust/📜️script.ts`. `📋️project.json` lists no crates, so it is unchanged.
- Removed a duplicated `editor-geometry-work` dependency line in the editor `Cargo.toml`, which made that manifest unparsable.
- `repo cargo … update --workspace --offline` exited 0, and the lock lists the new crates.

### Not verified

Nothing was compiled or tested. The new wrapper imports and the `owned-map` visibility and orphan-rule changes need a compile:

`check-raster-crates.sh test <log> semio-s-artifact-raster-raster-owned-map semio-s-artifact-raster-raster-model semio-s-artifact-raster-raster-tests semio-s-artifact-raster-raster-io-tests semio-s-artifact-raster-raster-editor-commands semio-s-artifact-raster-raster-flatten-tests semio-s-artifact-raster-raster-editor-commands-2 semio-s-artifact-raster-raster-editor-commands-2-tests`

### Open

- `commands-2` library sits at 32 of 32 files. The next new file there needs another crate.
- `test-snapshot-sqlite native` runs only the root crate `semio-s-artifact-raster-raster`, so it did not reach these laws before the split and does not now.

### Table after the split

| crate | target | bytes | byte headroom | files | file headroom | lines | line headroom | state |
|---|---|---:|---:|---:|---:|---:|---:|---|
| semio-s-artifact-raster-raster-editor-commands | lib-test | 258075 | 4069 | 19 | 13 | 2373 | 1627 |  |
| semio-s-artifact-raster-raster-editor-commands | lib | 251742 | 10402 | 17 | 15 | 2323 | 1677 |  |
| semio-s-artifact-raster-raster-editor | lib-test | 232615 | 29529 | 21 | 11 | 2888 | 1112 |  |
| semio-s-artifact-raster-raster-model | lib-test | 229093 | 33051 | 20 | 12 | 3541 | 459 |  |
| semio-s-artifact-raster-raster-model | lib | 225493 | 36651 | 19 | 13 | 3324 | 676 |  |
| semio-s-artifact-raster-raster-editor | lib | 218440 | 43704 | 15 | 17 | 2682 | 1318 |  |
| semio-s-artifact-raster-raster-editor-clipboard | lib | 188819 | 73325 | 23 | 9 | 3002 | 998 |  |
| semio-s-artifact-raster-raster-editor-clipboard | lib-test | 188819 | 73325 | 23 | 9 | 3524 | 476 |  |
| semio-s-artifact-raster-raster-editor-session | lib-test | 183082 | 79062 | 17 | 15 | 2589 | 1411 |  |
| semio-s-artifact-raster-raster-mutations-tests | lib-test | 175183 | 86961 | 19 | 13 | 2102 | 1898 |  |
| semio-s-artifact-raster-raster-host | lib-test | 170322 | 91822 | 9 | 23 | 2404 | 1596 |  |
| semio-s-artifact-raster-raster-editor-tests | lib-test | 153478 | 108666 | 19 | 13 | 1985 | 2015 |  |
| semio-s-artifact-raster-raster-editor-session | lib | 151031 | 111113 | 12 | 20 | 2188 | 1812 |  |
| semio-s-artifact-raster-raster-mutations-pixels | lib | 149816 | 112328 | 18 | 14 | 2425 | 1575 |  |
| semio-s-artifact-raster-raster-mutations-pixels | lib-test | 149816 | 112328 | 18 | 14 | 2425 | 1575 |  |
| semio-s-artifact-raster-raster-tests | lib-test | 140303 | 121841 | 9 | 23 | 1716 | 2284 |  |
| semio-s-artifact-raster-raster-io-tests | lib-test | 139511 | 122633 | 6 | 26 | 1640 | 2360 |  |
| semio-s-artifact-raster-raster-host-pixel-pipeline | lib | 138116 | 124028 | 9 | 23 | 1539 | 2461 |  |
| semio-s-artifact-raster-raster-host-pixel-pipeline | lib-test | 138116 | 124028 | 9 | 23 | 1539 | 2461 |  |
| semio-s-artifact-raster-raster-editor-panels | lib-test | 129468 | 132676 | 15 | 17 | 1842 | 2158 |  |
| semio-s-artifact-raster-raster-mutations | lib-test | 128241 | 133903 | 12 | 20 | 2067 | 1933 |  |
| semio-s-artifact-raster-raster-mutations | lib | 116683 | 145461 | 9 | 23 | 1693 | 2307 |  |
| semio-s-artifact-raster-raster-host | lib | 115294 | 146850 | 7 | 25 | 1627 | 2373 |  |
| semio-s-artifact-raster-raster-command-tests | lib-test | 107214 | 154930 | 6 | 26 | 945 | 3055 |  |
| semio-s-artifact-raster-raster-host-retirement-bounds | lib-test | 101182 | 160962 | 6 | 26 | 1864 | 2136 |  |
| semio-s-artifact-raster-raster-diff | lib-test | 99685 | 162459 | 8 | 24 | 1781 | 2219 |  |
| semio-s-artifact-raster-raster-mutations-pixels-tests | lib-test | 97100 | 165044 | 8 | 24 | 1501 | 2499 |  |
| semio-s-artifact-raster-raster-host-retirement-bounds | lib | 93064 | 169080 | 5 | 27 | 1787 | 2213 |  |
| semio-s-artifact-raster-raster-selection | lib-test | 92873 | 169271 | 9 | 23 | 985 | 3015 |  |
| semio-s-artifact-raster-raster-diff | lib | 89439 | 172705 | 7 | 25 | 1580 | 2420 |  |
| semio-s-artifact-raster-raster-editor-commands-2 | lib | 88959 | 173185 | 32 | 0 | 1386 | 2614 |  |
| semio-s-artifact-raster-raster-editor-commands-2 | lib-test | 88959 | 173185 | 32 | 0 | 1407 | 2593 |  |
| semio-s-artifact-raster-raster-selection | lib | 81781 | 180363 | 7 | 25 | 851 | 3149 |  |
| semio-s-artifact-raster-raster-editor-panels | lib | 79701 | 182443 | 10 | 22 | 1173 | 2827 |  |
| semio-s-artifact-raster-raster-io-formats | lib-test | 74780 | 187364 | 22 | 10 | 1212 | 2788 |  |
| semio-s-artifact-raster-raster-import-ingress | lib-test | 73717 | 188427 | 3 | 29 | 701 | 3299 |  |
| semio-s-artifact-raster-raster-io-media-bridge | lib-test | 72486 | 189658 | 8 | 24 | 781 | 3219 |  |
| semio-s-artifact-raster-raster-import-ingress | lib | 72013 | 190131 | 2 | 30 | 534 | 3466 |  |
| semio-s-artifact-raster-raster-editor-geometry | lib-test | 66617 | 195527 | 14 | 18 | 1231 | 2769 |  |
| semio-s-artifact-raster-raster-editor-mounted-tests | lib-test | 65818 | 196326 | 6 | 26 | 820 | 3180 |  |
| semio-s-artifact-raster-raster-editor-modes | lib-test | 60435 | 201709 | 18 | 14 | 1075 | 2925 |  |
| semio-s-artifact-raster-raster-io-formats | lib | 60236 | 201908 | 20 | 12 | 980 | 3020 |  |
| semio-s-artifact-raster-raster-io-media-bridge | lib | 60177 | 201967 | 5 | 27 | 678 | 3322 |  |
| semio-s-artifact-raster-raster-editor-wire-tests | lib-test | 54317 | 207827 | 5 | 27 | 608 | 3392 |  |
| semio-s-artifact-raster-raster-editor-modes | lib | 49313 | 212831 | 14 | 18 | 820 | 3180 |  |
| semio-s-artifact-raster-raster-fault-notices | lib | 48793 | 213351 | 1 | 31 | 217 | 3783 |  |
| semio-s-artifact-raster-raster-fault-notices | lib-test | 48793 | 213351 | 1 | 31 | 217 | 3783 |  |
| semio-s-artifact-raster-raster-editor-geometry | lib | 47998 | 214146 | 9 | 23 | 874 | 3126 |  |
| semio-s-artifact-raster-raster-model-tests | lib-test | 45796 | 216348 | 11 | 21 | 722 | 3278 |  |
| semio-s-artifact-raster-raster-mutations-layer-props | lib | 44464 | 217680 | 19 | 13 | 728 | 3272 |  |
| semio-s-artifact-raster-raster-mutations-layer-props | lib-test | 44464 | 217680 | 19 | 13 | 728 | 3272 |  |
| semio-s-artifact-raster-raster-viewer | lib-test | 41378 | 220766 | 13 | 19 | 702 | 3298 |  |
| semio-s-artifact-raster-raster-editor-assembly | lib-test | 40992 | 221152 | 2 | 30 | 393 | 3607 |  |
| semio-s-artifact-raster-raster-editor-commands-2-tests | lib-test | 40867 | 221277 | 8 | 24 | 660 | 3340 |  |
| semio-s-artifact-raster-raster-editor-assembly | lib | 39857 | 222287 | 1 | 31 | 373 | 3627 |  |
| semio-s-artifact-raster-raster-editor-layer-tests | lib-test | 38698 | 223446 | 5 | 27 | 536 | 3464 |  |
| semio-s-artifact-raster-raster-mutations-layers | lib | 38510 | 223634 | 20 | 12 | 727 | 3273 |  |
| semio-s-artifact-raster-raster-mutations-layers | lib-test | 38510 | 223634 | 20 | 12 | 727 | 3273 |  |
| semio-s-artifact-raster-raster-viewer | lib | 36444 | 225700 | 9 | 23 | 564 | 3436 |  |
| semio-s-artifact-raster-raster-editor-view | lib-test | 31888 | 230256 | 14 | 18 | 553 | 3447 |  |
| semio-s-artifact-raster-raster-io | lib-test | 29948 | 232196 | 10 | 22 | 487 | 3513 |  |
| semio-s-artifact-raster-raster-owned-map | lib | 29750 | 232394 | 2 | 30 | 660 | 3340 |  |
| semio-s-artifact-raster-raster-owned-map | lib-test | 29750 | 232394 | 2 | 30 | 660 | 3340 |  |
| semio-s-artifact-raster-raster-editor-view | lib | 29514 | 232630 | 13 | 19 | 498 | 3502 |  |
| semio-s-artifact-raster-raster-content-render | lib-test | 28158 | 233986 | 2 | 30 | 557 | 3443 |  |
| semio-s-artifact-raster-raster-editor-scene-tests | lib-test | 25284 | 236860 | 5 | 27 | 419 | 3581 |  |
| semio-s-artifact-raster-raster-content-render | lib | 24570 | 237574 | 1 | 31 | 483 | 3517 |  |
| semio-s-artifact-raster-raster-editor-content | lib-test | 24213 | 237931 | 7 | 25 | 508 | 3492 |  |
| semio-s-artifact-raster-raster-editor-commands-paint | lib | 22825 | 239319 | 7 | 25 | 354 | 3646 |  |
| semio-s-artifact-raster-raster-editor-commands-paint | lib-test | 22825 | 239319 | 7 | 25 | 354 | 3646 |  |
| semio-s-artifact-raster-raster-editor-content | lib | 20233 | 241911 | 6 | 26 | 412 | 3588 |  |
| semio-s-artifact-raster-raster-host-navigation | lib | 19742 | 242402 | 1 | 31 | 321 | 3679 |  |
| semio-s-artifact-raster-raster-host-navigation | lib-test | 19742 | 242402 | 1 | 31 | 321 | 3679 |  |
| semio-s-artifact-raster-raster-host | test undo_regions | 18353 | 243791 | 1 | 31 | 317 | 3683 |  |
| semio-s-artifact-raster-raster-editor-content-work | lib | 16211 | 245933 | 1 | 31 | 276 | 3724 |  |
| semio-s-artifact-raster-raster-editor-content-work | lib-test | 16211 | 245933 | 1 | 31 | 276 | 3724 |  |
| semio-s-artifact-raster-raster | lib-test | 15381 | 246763 | 4 | 28 | 236 | 3764 |  |
| semio-s-artifact-raster-raster-content | lib-test | 15376 | 246768 | 2 | 30 | 337 | 3663 |  |
| semio-s-artifact-raster-raster-content | lib | 14056 | 248088 | 1 | 31 | 307 | 3693 |  |
| semio-s-artifact-raster-raster-io | lib | 13798 | 248346 | 8 | 24 | 245 | 3755 |  |
| semio-s-artifact-raster-raster-editor-view-aids | lib-test | 12855 | 249289 | 2 | 30 | 243 | 3757 |  |
| semio-s-artifact-raster-raster-editor-geometry-work | lib | 12315 | 249829 | 1 | 31 | 220 | 3780 |  |
| semio-s-artifact-raster-raster-editor-geometry-work | lib-test | 12315 | 249829 | 1 | 31 | 220 | 3780 |  |
| semio-s-artifact-raster-raster | lib | 11997 | 250147 | 1 | 31 | 168 | 3832 |  |
| semio-s-artifact-raster-raster-host | test stroke_performance | 11572 | 250572 | 1 | 31 | 169 | 3831 |  |
| semio-s-artifact-raster-raster-editor-controls | lib-test | 10783 | 251361 | 2 | 30 | 250 | 3750 |  |
| semio-s-artifact-raster-raster-editor-view-aids | lib | 10700 | 251444 | 1 | 31 | 198 | 3802 |  |
| semio-s-artifact-raster-raster-editor-controls | lib | 7734 | 254410 | 1 | 31 | 175 | 3825 |  |
| semio-s-artifact-raster-raster-flatten-tests | lib-test | 7675 | 254469 | 2 | 30 | 42 | 3958 |  |
| semio-s-artifact-raster-raster-editor-merge | lib | 6319 | 255825 | 1 | 31 | 95 | 3905 |  |
| semio-s-artifact-raster-raster-editor-merge | lib-test | 6319 | 255825 | 1 | 31 | 95 | 3905 |  |
| semio-s-artifact-raster-raster-examples | lib | 3889 | 258255 | 3 | 29 | 77 | 3923 |  |
| semio-s-artifact-raster-raster-examples | lib-test | 3889 | 258255 | 3 | 29 | 77 | 3923 |  |
| semio-s-artifact-raster-raster-mutations-tests | lib | 2808 | 259336 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-editor-commands-2-tests | lib | 2775 | 259369 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-authoring-law-tests | lib | 2240 | 259904 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-authoring-law-tests | lib-test | 2240 | 259904 | 1 | 31 | 30 | 3970 |  |
| semio-s-artifact-raster-raster | test authoring_law | 2240 | 259904 | 1 | 31 | 30 | 3970 |  |
| semio-s-artifact-raster-raster-editor-draft-preview | lib | 2106 | 260038 | 1 | 31 | 30 | 3970 |  |
| semio-s-artifact-raster-raster-editor-draft-preview | lib-test | 2106 | 260038 | 1 | 31 | 30 | 3970 |  |
| semio-s-artifact-raster-raster-descriptor | lib | 2036 | 260108 | 1 | 31 | 27 | 3973 |  |
| semio-s-artifact-raster-raster-descriptor | lib-test | 2036 | 260108 | 1 | 31 | 27 | 3973 |  |
| semio-s-artifact-raster-raster-editor-tests | lib | 1816 | 260328 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-tests | lib | 1188 | 260956 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-mutations-pixels-tests | lib | 1037 | 261107 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-model-tests | lib | 999 | 261145 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-descriptor-diff | lib | 790 | 261354 | 1 | 31 | 11 | 3989 |  |
| semio-s-artifact-raster-raster-descriptor-diff | lib-test | 790 | 261354 | 1 | 31 | 11 | 3989 |  |
| semio-s-artifact-raster-raster-flatten-tests | lib | 752 | 261392 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-command-tests | lib | 680 | 261464 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-io-tests | lib | 664 | 261480 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-editor-mounted-tests | lib | 174 | 261970 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-editor-layer-tests | lib | 172 | 261972 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-editor-scene-tests | lib | 172 | 261972 | 1 | 31 | 0 | 4000 |  |
| semio-s-artifact-raster-raster-editor-wire-tests | lib | 171 | 261973 | 1 | 31 | 0 | 4000 |  |

## Round 1 (2026-12-23, ended 02:41, rc 101, log `🗑️generated/round-1.txt`)

- 56 raster workspace members: 24 without errors, 4 with errors (raster-model lib test, raster-editor-session, raster-mutations-tests lib test, raster-host lib test), 28 not reached because they depend on editor-session or pixels-export (counted from the dependency graph in the manifests).
- 10 distinct error sites: colour 6 (editor-session `🎚️config/🦀️.rs` 13/18/19 ×4 diagnostics, `pixel-work.rs` 9 and 67), content 4 (pixels-export `PngRowEncoder`, paged-transform test `content`, config unit test `paint_tools`, change-layer-content test crate dependency), geometry 0.
- No Rust test was run.
- After the round: the image sync limit uses `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES` (`image-storage.test.ts` 3 pass, Rust uncompiled); `🤝️two-client-collaboration` is mounted in raster-editor-mounted-tests (uncompiled).
- `🧪️tests/🖨️mutate-raster-1` is a repo test-host adapter (`semio_repo_test_host`, `.feature`, `.py`), not a Cargo module: run it through `repo test-file`, do not mount it.
