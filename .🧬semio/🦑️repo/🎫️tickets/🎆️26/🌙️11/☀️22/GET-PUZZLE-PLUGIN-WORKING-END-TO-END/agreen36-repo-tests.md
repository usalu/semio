# agreen36 repo test files after the merge-back

Paths are relative to 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build.

| File | Cause | Fix | Result |
|---|---|---|---|
| 🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts (registry command check) | test stale: `cargo-unit-hashes` is a native area of `repo cache gc`, deliberately not a ledger area (the sweep test asserts that) | the test accepts the native area besides the ledger areas | 32 pass |
| same file (inode sweep order) | test stale: the byte-priority sweep now starts with `cargo-unit-hashes` (priority 8); the Python oracle already agreed | expect the first two calls to be `cargo-unit-hashes`, `cargo-incremental` | pass |
| 🧹️cache-gc/🧪️tests/🟦️.ts (inode scope) | test call sites had no language; no default is added | pass `--language=en` explicitly in both calls | 35 pass |
| 🧹️cache-gc/🧪️tests/pressure-adoption.test.ts | code lost the exports `runCasCollectionPhasesV1` and `runCacheDedupePhaseV1` (targeted `--reclaim` skips adoption and dedupe; the JSON fixture and SQL oracle pin it) | restored both in ⌨️command/🟦️.ts and wired them into `collectHostStoreV1` and the dedupe phase | 4 pass |
| 🧹️cache-gc/🔢️inode-pressure/🧪️tests/🟦️.test.ts, dedupe-policy, rust-scope, disk-recovery/🧪️tests/🚀️image-launch.test.ts | none | none | pass |

| 🚉️land/🎭️stage-run/🔒️lock/🧪️tests/🟦️.ts | test: the second CLI call put `--language en` after `--`, where it counts as a file, so no language was selected | moved `--language en` before `--` | 13 pass |
| 🚉️land/🎭️stage-run/🩹️patch/🧪️tests/🟦️.test.ts | test: `runStageCliV1` call had no language | added `--language en` before `--` | 7 pass |
| chunk aa (34 land files) | - | - | 32 passed, 2 failed before the two fixes above, all passed after |
| chunks ab and ac (65 land and snapshot files) | still running when reported | outputs in /tmp/claude-1000/s/chunk_ab.out, chunk_ac.out | NOT VERIFIED |

## Chunk ab (26 passed, 8 failed) and follow-up

| File | Cause | Fix | Result |
|---|---|---|---|
| 🚉️land/🧪️tests/♻️overlay-update/🟦️.ts | test: the freed inode of the replaced file is reused by the new one (inode shortage just before), so `not.toBe(touched)` is flaky | the test keeps a hard link to the old file so its inode cannot be reused | re-run pending |
| 🚉️land/🧪️tests/🟦️.ts (batch) | test: no language on the two `batch` calls | added `--language en` | passed (4/8 of the re-run) |
| 📸️snapshot/⏩️advance/🧪️tests/batch-acquire.test.ts | test: the only test was `skipIf` without the native binary, so the file ran nothing | the retained cold/hot acquisition always runs; the native part runs only with the binary | re-run pending |
| 📸️snapshot/⏩️advance/🧪️tests/empty-directories.test.ts | code: a journal delete naming a folder that holds no file left the folder in the snapshot | new `snapshotRemoveEmptyFolderV1` (📸️snapshot/🟦️.ts) called by the advance when the live path is gone and not in the manifest | re-run pending |
| 📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts (2 tests) | code: the used module closure reaches 🖱️ui react build-tooling (imports vitest) through a 3742-file cluster | decoupled the edit-health scope types into a leaf (🚒️edit-health/🎯️scope/🟦️.ts) and typed the lazy Cargo loader in 🔬️test-file/🟦️.ts without `typeof import`; this is not enough: the closure still reaches vitest through `📥️caller/📤️child` (and the `native-build -> dev/📸️cut` dynamic import the store added) | STILL FAILING, needs a decision on where to cut |
| 📸️snapshot/🧮️digest, 🧊️frozen/🗂️selection, 📋️inventory/same-size | infrastructure: `build:neutral-child failed (1)` during the graph slice read, while the disk was at 97% inodes | none yet | re-run pending (machine capacity wait of 900 s) |

Chunk ac: not started when this was written.

## Used-closure layering and reruns (final state of this pass)

| Change | Why |
|---|---|
| New framework port `⚡️caching/📸️source-cut-port/🟦️.ts` (cut types, `SourceCutPortV1`, `registerSourceCutPortV1`, `requireSourceCutPortV1`); the dev side `🛠️dev/📸️cut/🟦️.ts` registers at load and re-exports the types | framework modules must not import 🛠️dev products |
| native-build, enforcement compiler (2 dynamic imports), 🕸️wasm/👓️reading, 🔎️verification, custody, custody replay, bootstrap dependencies now use the port | same |
| Result | the import closure of the used module is 2674 files and holds no vitest (checked with the closure helper); the `used` test itself is not yet run |

| File | Result |
|---|---|
| 🚉️land/🧪️tests/♻️overlay-update, 🚉️land/🧪️tests/🟦️.ts, 📸️snapshot/⏩️advance batch-acquire and empty-directories | passed |
| 📸️snapshot 🧊️frozen/📋️used, 🧊️frozen/🗂️selection, 📋️inventory/same-size, 🧮️digest | NOT RUN: `/home` is out of inodes (100%), the run failed with ENOSPC at `~/.cache/semio/host-capacity/lock` |
| touched-area tests (60 files, `/tmp/claude-1000/s/touched.out`) and chunk ac (`chunk_ac.out`) | started, no result read; blocked by the same inode shortage and capacity waits |

## Reruns after the inode release

Touched-area list (61 files, `/tmp/claude-1000/s/touched.out`): 41 passed, 19 failed. Chunk ac (31 files, `/tmp/claude-1000/s/chunk_ac.out`): 25 passed, 6 failed.

Caused by my port change and fixed: 🔎️verification/🕸️wasm/🧪️tests/cut-current.test.ts (the cut port is now acquired lazily inside the existing try, so a plain copied cut is refused again) now passes.

Failing and not traced to my changes (merge state of the store, needs its own pass): native-build ⏱️observation, 📥️published attestation, 📥️published tests (EDQUOT), 🧊️caller-source, source-product, native-build 🟦️; 🛠️dev/📸️cut overlay-child, overlay-lease (extracted function misses `preparedPlaygroundChildArgumentsV1`), 📁️directories, short, retained-control; custody: 📸️cut tests (taxonomy schema `contractKind` invalid), 📸️replay (extracted source has `export`, `CargoPreparationExclusiveV1`), 🧬️encoding/⏱️budget, retained-bindings, stale-implementation, 🟦️ (horizon schema listed as extra input); snapshot: 📋️inventory, 📜️manifest, 📈️progress, 🧪️gate, 🧱️module-cut (unresolved import row), 🧪️tests/🟦️ (settle timeout message). `used`, `selection`, `same-size`, `digest` were not re-run.
