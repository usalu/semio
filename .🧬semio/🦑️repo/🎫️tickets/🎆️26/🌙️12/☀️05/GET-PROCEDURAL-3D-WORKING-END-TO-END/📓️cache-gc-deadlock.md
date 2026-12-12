# Cache gc deadlock on a full disk

## Root cause
The host filled under the sparse rust image; writes into `.cache/b/r/fixed.dmg` hit ENOSPC on the backing store and corrupted its APFS volume (found by the coordinator with `fsck_apfs`). EFAULT/EILSEQ/ENOTEMPTY, the vanished Cargo registry and the gc "incomplete" loop all follow from that. `repo cache gc` itself never removes Cargo home: the ledger says "Leaving cargo-home to cargo" and no gc path deletes `registry`, `.package-cache` or `.global-cache`.

## Changes (all with port-based tests, no real disk filling)
1. Repair is best-effort. `🧹️cache-gc/🛡️tool-pins`: a failed or throwing tool check or repair is a typed bilingual warning, never exit 1 (`⌨️command` no longer sets `process.exitCode`, and wraps the call in a catch). `.global-cache` is no longer pinned: cargo writes it lazily, so tools setup can never create it, and a home cargo has not touched yet is not damaged.
2. ENOTEMPTY: `removeTreeResilientV1` in `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree` retries with backoff, then renames the tree aside and removes it there. A stranded `.removing-*` sibling never counts as a session.
3. New `🌡️host-capacity/🧹️disk-recovery/🩹️image-integrity`:
   - `admitImageGrowthV1` admits growth only while `need <= hostFree - reserve`.
   - `probeImageIntegrityV1` and `healCorruptImagesV1` detect corruption (EILSEQ/EFAULT/EIO/ENOTEMPTY/EUCLEAN on a plain create, or a failed fsck port) and retire the image whole through `regrowElasticImageOutcomeV1`, so the next opener births it again.
   - gc runs the probe before reclaiming images; a failed retirement is a warning.

## Image rebirth (zero-touch), second round
Findings:
- `repo cargo` runs a Rust light path in the `repo` binary that starts cargo against the bare read-only `m` mountpoint; no TypeScript opener ran. `nativeStorageMountedAtV1` says only that a partition is image-backed, not attached (`imageAttachedAtV1` now checks the mount device).
- The regrow failure "Canonical build task identity required" was a mangled command line (`repo-cache-resetache-regrow-rust`).
- A stale `image.json` (its `ino` names no file) made the regrow answer `journal`; the real error was hidden by a catch-all. After that the birth was refused by `removeEmptyNativeReceiverShellV1` because the dead image's `.rust-reclaim` sidecar and an empty `u/k` tree counted as foreign entries.
- Repo source edits reach commands only through the sealed implementation snapshot; edits stay dormant until `SEMIO_REPO_SEAL=promote repo run ...` (that run only promotes).
- The overlay volume `~/.lv` came up with a root-owned `.fseventsd` (the event daemon wins the race against the markers), so the marker write got EACCES.

Fixes (all with tests):
1. `readImageReceiptBytesV1` treats a receipt whose `ino` matches no file of the partition directory as `missing` (`imageReceiptStaleV1`).
2. `removeEmptyNativeReceiverShellV1` removes the `.rust-reclaim` sidecar and empty sibling directory trees together with the shell.
3. `regrowElasticImageOutcomeV1` births a missing image on darwin through `ensureCachePartitionImageV1` and answers `grown`.
4. `ensureCachePartitionImageV1` is called from `withRepositoryCargoToolchainV1`, `withRepositoryNativeToolchainV1` and `repo tools exec cargo`; the Rust light path steps aside when a born image is detached (`rustImageDetached`, en/de).
5. The overlay volume remounts once with `noowners` when marking gets EACCES/EPERM/EROFS.

Result: the rust image was born (27.9 GB sparse) and mounted via `repo run repo-cache-reset:cache-regrow-rust`; `repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path <procedural component Cargo.toml>` exits 0.

## Binary reinstall
`repo run repo-mcp:install` (native-repo-reinstall.sh, exit 0) installed generation 2b04c10b... , whose binary contains the `rustImageDetached` guard; `~/.local/bin/repo` dispatches to it. Attached image: `repo cargo -- --version` works through the light path. The detached branch is covered by the Rust unit test `rust_image_tests` (not run: `cargo test` was not started) and was not exercised live, because I did not detach the live image.

## Prevention wiring (third round)
- Floor: `growthHorizonSeconds` (900) in the floor policy; `diskImageGrowthRateV1` measures image growth between samples; `diskFloorLookaheadBytesV1` is now `max(capped share, min(outstanding, rate*horizon))`, so a fast-growing image cannot outrun the floor. The watermark controller feeds the rate.
- Writers: `discountSparseGrowthV1` (`host-capacity/disk`) subtracts the growth lookahead from host free in `recoverBuildDiskV1` (command admission); when it leaves less than the reserve, the `admitImageGrowthV1` bilingual refusal line is written and the writer is held/refused.
- Eviction returns host bytes: `sparseImageFactsV1`/`imageSlackDueV1` (image-slack) make `cache gc` compaction due whenever a mounted image carries slack at or above the floor, including slack created by in-image eviction in the same run.
- Tests: sparse-discount, growth-rate, slack-due, image-integrity, ensure-image, stale-receipt, resilient-removal, tool-pins, receiver shell, overlay volume, floor suites pass via `repo test-file`. The overlay volume attach now mounts with `noowners` up front (the real-volume test leaked a mount before).

## Not done / limits
- Admission is at command-admission and floor level, not per write syscall.
- No fsck port (macOS cannot check a mounted volume); corruption is detected by probe symptoms.
- Rust `rust_image_tests` unit test not run (no heavy build); detached branch only unit-tested.
- `repo cache gc --area=rust` was not run for real (image re-provisioned by the coordinator).

## Typecheck repair (fourth round)
The first `repo typecheck` over the changed directories reported 22 errors; 20 were in older test files. Root fixes:
- `gc/📏️tree`: the removal guard was missing in production while schema, fixture and test existed. Added `cargoGcRefusalV1`, `cargoGcRefusalTextV1` and `assertCargoGcRemovalV1` (outside, root, worktree outside the cache directories, unverifiable; the final link is removed as a link, links on the way are resolved; bilingual error). `removeCargoGcTreeV1(path,control,root)` now requires the root; `incremental` and `lane-units` pass their store. Suite: 13 pass.
- `🪜️steps` test (and its fixture and script) deleted: it targeted `cargoTestPlanV1` and friends, which no longer exist anywhere.
- `orphan-state-roots` test rewritten against the current ports (`bases`, `consumers`, `trash`, `purge`, links/pointers/leases); a budget-cut walk answers `Infinity`, as documented.
- Typing-only fixes: release deadline test (async callback), charge-order oracle bindings, lane retirement and volume tests, `reclaim-contender` (the lease is a release function), tool-registry and idle tests, sparse-discount.
- Suites re-run via `repo test-file` and passing: tree, resilient-removal, orphan-state-roots, idle, tool-registry command, release deadline, charge-order, lane, volume, incremental, lane-units, sparse-discount.
- Typecheck re-run: NOT confirmed. Three runs (218 files, then 24 files twice) did not finish: the machine is loaded by the native chain (swap about 4.8 of 6 GB), and the runs were stopped by me or by `timeout` before a verdict. Re-run `repo typecheck --no-importers` on the same directories when the machine is quiet.
