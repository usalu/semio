# Storage Directory Backend: Running Log

Scope: design steps 1, 2, 6 and 7 of [storage-without-disk-images-design.md](storage-without-disk-images-design.md). Steps 3 and 4 belong to another agent; step 5 follows.

## Step 1: Fold-safe directory partitions on darwin

- `📁️directory/🧬️schema`: `foldSafeExchange: ["darwin"]`, `foldGuard.texts` (en, de), refusal `foldCollision`.
- `📁️directory/🟦️.ts`: `allocateNativeDirectoryV1(…, platform)` declares an exchange-port partition on a case-insensitive darwin volume `caseFold: "insensitive"` instead of refusing it; other exchange hosts still refuse.
- `📁️directory/🪞️fold/🟦️.ts` (new): census (moved), `requireNativeDirectoryFoldFreeNamesV1`, read-only `scanNativeDirectoryFoldCollisionsV1`, tree guard.
- `🔌️backends/📁️directory-partition/📤️publication`: `freshUsedBytes` runs the tree guard first on a fold-safe partition.
- Test `📁️directory/🧪️tests/🪞️fold/🟦️.ts` with fixtures and a Python oracle; the hdiutil based APFS test is gone (images are banned).
- `🩺️preflight` (TS, Rust, Python oracle, fixtures, matrix): a darwin exchange host that folds case probes `fold-safe`, and `fold-safe` satisfies the case requirement on `win32` and `darwin`.
- Rust twin `🏪️store/📁️directory/📋️observation` accepts `caseFold: insensitive` on macOS; its fixture row `case-fold-anchor` carries a `macos` override.
- Test harness note: `repo test-file` runs a sealed snapshot of the live tree; while another agent's half-written file blocks promotion it serves a stale snapshot (first run of the fold test was such a case and was cancelled by my timeout). Re-run after the tree is consistent.

## Step 2: Single storage backend

- `🔌️backends/🧬️schema`: `mounted-image` removed; capabilities `kernel-quota`, `mounted-volume`, `volume-events` removed; `clone`, `fold-safe` added to the enum and to `directory-partition`; `preferred` is `declared-envelope`. Darwin selects `directory-partition` (dispatch row `linux`).
- `🔌️backends/🧩️builtin` binds only `directory-partition`; selection TS and Rust are schema-driven and needed only test changes (Rust declarations test, TS selection test, concurrency test now isolates platforms).
- Selection fixtures: all three OSes choose `directory-partition`; `mounted-image` and the retired capabilities refuse (`unavailable`, `capability`).
- Laws fixture: mounted-image entanglements dropped, image tools may no longer appear in `directory-partition` modules; publication fixture lost its mounted-image receipt row.
- Consumers: `🏪️store/🟦️.ts` (backend only `directory`), `compiler_telemetry.rs`, `cache-gc … 🎬️tasks/🦀️.rs`, `public_catalogue.rs` no longer select `mounted-image`; `private-repository` quiet invocation no longer wraps the mounted-image geometry.
- Left for step 5 (dead image modules and their tests, `⏱️verification` backend labels, `physical.rs` image lookup, `GraphStoreBackend::Mounted` and `🍎️mounted` store).

## Step 6 - CAS store volume is a plain directory

- `🗄️cas/🧊️volume` now holds only schema, `🟦️.ts` (`ensureCasVolumeV1`, `createCasVolumeMeterV1`, plan/observe) and its test; `🗜️compact`, `🚪️gate`, `📏️physical`, idle and command tests are deleted.
- Consumers: `🗄️cas/⌨️command`, `🌐️remote-cache/⌨️command`, `🗃️store` (no mount requirement), sidecar `🗄️cache` (no gate, healing timer or compaction), `🌡️host-capacity/🧹️disk-recovery` (collector `cas-volume` removed from schema, type and real writers; `relieveMachineVolumeV1` has no backing-floor branch), `🌡️disk-watermark/🔌️real` (no measured-path indirection).
- `🗄️cas/🌡️partition`: owned-volume and host-bound derivations deleted (`casOwnedVolumePartitionV1`, `casHostBoundV1`, `casMeasuredPathV1`, `ownedVolume`); tests `🧊️owned-volume`, `🪢️host-bound-cap`, `🏝️allocated` deleted; remote-cache status `casCapacity.ownedVolume` removed from server and schema `🌐️remote-cache.json`; its status-contract test removed; write-gate test uses an inline gate.
- Residual (step 5): protected-module lists in the `image-detach` twins still name `🧊️volume/🗜️compact`; Rust status still includes the volume schema for hashing; `hostBound` optional field remains for the watermark policy.

## Step 7 - Budget schema, floor and ENOSPC relief

- Policy `📦️budget/🔣️policy.json` gained `hostFloor` (16 GiB minimum, 10 percent of the volume), `budget` (meter `native-directory`, `reliefAttempts` 1) and `laneBudget` (32 GiB, 2 GiB per capture, 16 lanes); `🧬️schema/🔣️.json` owns the three shapes (required, closed).
- New `📦️budget/🛡️floor` module: schema of the cases and bilingual texts, TS (`repositoryHostFloorBytesV1`, `repositoryAdmissionV1`, `repositoryReliefStepV1`, `repositoryLaneAdmissionV1`, `withEnospcReliefV1`, `sampleRepositoryHostFloorV1`), Rust twin `🦀️.rs` (mounted from the budget crate as `floor`), independent Python oracle, one shared fixture file (floor arithmetic, admission, relief steps, lane admission).
- Sampling: `🌡️host-capacity/📡️sampling/💾️free` samples statfs free and total bytes of a path; the floor module feeds them into the floor.
- NOT done: deletion of `elastic.*` from policy and schema. The keys are consumed by the whole image-grow stack (`📐️elastic`, `repositoryPartition*` regrow, headroom and reclaim functions in `📦️budget/🟦️.ts`, `♻️reset` maintenance and headroom, `🔌️nx/📦️graph`, `🧹️cache-gc/🏃️runner`, bench runner, about 15 tests), all of which call the image modules of step 5. Removing the keys before that deletion would break the load of `repositoryCacheBudgetV1`, which the live partitions use. Delete them together with the image stack.

## Fold scan (step 1)

`fold-scan.py` walked the names (scandir only) under the seven `.cache/b/*/m` directories (d, g, l, o, p, r, t): 0 collisions in 1,527,417 entries, none truncated. Result in `🗑️generated/fold-scan.json`.

## Test runs

- `repo test-file` of `📦️budget/🛡️floor/🧪️tests/🟦️.ts`: run `20261215T142321960Z-13470-8r3uis` (also `20261215T140411563Z-4813-53306p` for the fold test) never reached a verdict. The live tree does not promote (`ENOENT lstat .../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧹️disk-watermark`, a path another agent's in-flight edit names; earlier a missing export in `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️replay`), so the command kept promoting or ran the 20 h old snapshot, which has none of these files. I stopped it (exit 143) rather than pile load on the host.
- Verified without the suite: the fold fixture and selection fixture against their Python oracles; the floor fixture against `🐍️.py` (expected values generated separately).
- To run once the tree promotes, one at a time: fold `📁️directory/🧪️tests/🪞️fold`, `🔌️backends/🧪️tests/🧭️selection`, `⚖️laws`, `📤️publication`, `🧭️selection/🧪️tests/🦀️.rs`, preflight tests, `🧊️volume/🧪️tests`, `📦️budget/🛡️floor/🧪️tests`, and `📦️budget/🧪️tests/🦀️.rs` (mounts the floor twin).
