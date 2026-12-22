# 🧩️ Stage 1: the content-addressed state cut-over, built and tested in a full clone (round 11, 12-21)

Nothing of this is in the live tree. Deliverables (scratchpad, outside the worktree):
- files, mirroring the repo paths: `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/stage1/out/`
- manifest in the format of `landing/manifest.json`: `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/stage1/manifest.json` (17 batches, 79 files, `base` = the live sha at 12-21 about 04:45, `new` = the sha of the delivered file, `removed` for the 5 deleted test files)
- the section "Stage 1" of `APPLY.md` (order, rollback, first start)
- test results and measurements below; scripts and result files in `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/stage1/` and `.../promotion/run2-before|after/`

## What is built
**One format, no reader of the old one.** A snapshot is a manifest: `{version, root, entry, files:[{path, sha256, size, imports}]}` in UTF-8 byte order (the digest is the sha256 of that text, so `buildSourceClosureIdentityV1` is unchanged in meaning). The bytes of the files live once, by content, in `implementation/contents/<aa>/<sha256>` (read-only 0444, private temporary file, hash, flush, rename; checked against the hash on every use; copies are clones or real copies, never hard links; `🌳️state`, landed in Stage 0 and extended here). All ten entries (door and nine kernels) are manifests over that one store.
- **Loader** (`🍞️bun/🟦️.ts`, `🟢️node/🟨️.mjs`): reads the manifest, finds the store through `SEMIO_CONTENTS_DIRECTORY`, reads a file lazily on first use and refuses it when its hash or size differs. The streaming reader of the 64 MB text is gone (`splitCapturedSnapshotV1`, `streamCapturedSnapshotV1`, `capturedFileReaderV1`, and their two test folders).
- **Sealed store** (`📤️promotion`, `🔁️promoter`, `🛟️last-proven`, `🏛️sealed/🟦️.ts`): candidate rows carry `bytes()` instead of base64; contents are stored once before the manifest is published; `held.json` names the files held back at their last proven bytes (live and proven hash) and the manifest never records them, so a held-back file never moves the digest; the collection removes superseded manifests as before and then the contents no kept manifest, live lease (`leases/`) or pin (`roots/`) names, only after `quietMilliseconds` (a content a writer renewed counts as fresh).
- **Launchers** (`🚀️launch`, fallback `.mjs`, `📥️execution`, retained-Rust transport, resident warm loader): pass `SEMIO_CONTENTS_DIRECTORY`. The stored-generation fallback now counts a generation only when its manifest hashes to its name AND every content the manifest names is in the store and hashes to its name (116 files for the door: cheap).
- **Compiler lane** (`captureBuildSourceClosureV1`, compiler capture, `🏃️execute`, `🔌️runtime`): the closure carries its contents in memory (`attachBuildSourceClosureContentsV1`), `publishBuildSourceClosureV1` stores them and leases them for the life of the command; the Bazel publication pins them by name (`pinBuildSourceClosureV1`, one pin per published file name, the next publication replaces it: only the latest version stays).
- **Native materializer** (Rust, `🧱️materialization/🦀️.rs`): streams each source file into the content store while hashing it (a content the store holds is only verified and its time renewed), writes the same canonical manifest. A shared vector (`🧪️tests/manifest.json`, produced by Python) is compared byte for byte against the Rust output and against the TypeScript `manifestTextV1`.
- **Recovery commands** (trampoline, named for the merge): `tools setup`, `tools verify` and `doctor` run from the last complete stored state and never promote the live tree first (`🚦️trampoline/🧬️recovery.json`, `diagnosticStoredOnlyV1`). A readiness stage (`SEMIO_READY_STAGE`) of the same words is the worker's own flow and keeps promoting the newest settled tree with its fallback notice (an existing test requires that). With no stored state at all they refuse with the existing "no sealed partition group" text, exit 75, and promote nothing.
- **Progress** during the content write: `[implementation] Storing n of m new file contents, s s.` / German twin, every 500 contents and at the end; cancellable through the promotion signal. A cancel leaves only unreferenced contents.

## Not built
- Reuse of the source snapshot (209059 files) and the replica delta: not built.
- Running a command on the last complete state while the new one is prepared: only the predicate (`ownSourcesUnaffectedV1`, used by the serve-predicate work) and the text `using` exist; the trampoline does not use them.
- Measured memory in place of the fixed 2048 MB: `stageMegabytes` is untouched (it lives in `🏛️sealed/🔣️.json`, which Rust includes; this change does not edit that file).
- Streaming the capture itself (hash and drop per file); peak memory is still one entry's capture.
- Sharing the import maps between manifests (a manifest is about 4 MB, ten per state).
- Windows and Linux runs (`FICLONE`/copy paths are code, not run here).

## Behaviour changes to know
1. A held-back file is named in `held.json`, not in the manifest (the digest stays the same, as before).
2. `diagnosticStoredOnlyV1(argv, mode, environment)` has a third, optional parameter.
3. `nxAuthorizerCapturedBase64V1` is replaced by `nxAuthorizerCapturedImageV1` (a view, no copy; the one test that used it is adapted).
4. The runtime-entry command schema (`🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json`) requires and allows `SEMIO_CONTENTS_DIRECTORY` in its `environment`.
5. `withNativeSourceSnapshotV1` takes the contents directory before the callback; the native input schema has `contents`.

## First start after landing
- Old stores are never read. A store from the old format still has pointers whose manifest text hashes to its name; the new loader refuses such a text (`implementation-image-required`), the door does not start, the start prints "The sealed front door did not start ... the snapshot is withdrawn", withdraws the pointers and retries once: the retry promotes every entry in the new format and runs the command. Tested (`a store the old format left is never read`). Cost: one failed door start plus one cold promotion (the cold promotion measured below).
- On a worker, land only after the install flight published a green generation built from the new code (it adopts), or run `SEMIO_REPO_SEAL=promote repo` once in the quiet window. A worker is never without a sound snapshot because the new store is written beside the old one and the pointer moves last; the old snapshots are collected after the quiet time. A worker whose tree is broken at that moment and which has neither adopted nor promoted refuses with exit 75, as an empty store does today.

## Files
79 files in 17 batches (see the manifest): 28 code and schema files (batches S1-01 to S1-06; they must land together, see the risks), 5 Rust-related (S1-07), 46 test files (S1-08 to S1-17), 5 of them deleted tests.
- **Rust:** `🧱️materialization/🦀️.rs`; **included by Rust:** `🔏️closure/🧬️schema/🔣️.json` (the closure bounds, `include_str!` in the same crate), `🧱️materialization/🔣️.json` (native input schema), `🧱️materialization/🧪️tests/manifest.json` (new test vector); **crate manifest:** `📦️packages/🦀️rust/Cargo.toml` (the now unused `semio-framework-io-base64` dependency removed; `Cargo.lock` needs the path-only refresh of the lock keeper).
- **Not touched:** `🏛️sealed/🔣️.json` and every file of the serve-predicate agent (`🔬️checkout-test/👷️worker`, `🛰️agent`, `🛰️sidecar/🚦️ready`, `🛰️remote-operation/🔌️client`). The overlap with that work is the recovery behaviour of `🚦️trampoline/🟦️.ts` (above) and nothing else.
- The merge with the live tree: five files changed in the live tree after my first clone (`🏛️sealed/🟦️.ts`, `📤️promotion/🟦️.ts`, `🚦️trampoline/🟦️.ts` and two test files); they were merged three-way (`git merge-file`, no conflict) and the bases in the manifest are the live shas of 12-21 about 04:45.

## Tests (full clone `s3`: framework cloned with APFS clonefile, every other root entry linked, `target` and `node_modules` linked; the unchanged clone `s3/base` is the comparison)
- Strict parse (`landing/strict/parse.mjs`) of all 58 changed TypeScript and mjs files: "strict parse ok".
- Sealed and closure folders: 135 test files. 563 tests pass; 73 fail. Every failing file has the same pass and fail count in the unchanged clone (31 files; the last difference, the node stdin helper, was a fixture of mine and is fixed). The failures that remain are environmental in a clone (`Original parent Script process invocation required`, `private-repository-parent-too-deep`, a `currentExactSource` text the policy schema of the live tree does not list, root files that are symlinks) and equal in both.
- The whole trampoline test file exits 130 in both clones; run test by test (`-t`), 30 of its 32 tests pass in the changed clone (the 2 others: `the entry's role, kernel table and root rule` fails in both clones, and the readiness-stage test failed once after my recovery change, which is why the recovery rule now excludes readiness stages; it passes again), and a negative control (empty recovery list) makes the recovery test fail.
- New or rewritten tests: state module (12 tests, Python oracle, native vector), fallback (a generation whose content is missing or changed is not intact), recovery commands (live tree cannot be promoted, no state, readiness stage), old-format store heals, content collection (superseded, lease, fresh), held.json, scheduling/node/closure fixtures. Rust: `cargo test -p semio-framework-repo-source-materialization` 3 passed (low priority, shared target dir of my own).
- Not verified: the Bazel publication and executor change, the resident warm loader change, the retained-Rust transport change (no production caller in the clone), the native materializer end to end through `repo` (its TS test needs the native binary and is skipped), and every test that needs a script-process parent (`captureCompilerBuildSourceClosureV1` paths: they fail in both clones).

## Measurements (same probe, three repetitions, range; load average of the host 37 to 70 during all runs)
Probe = what a start does for all ten entries (`promoteLiveTreeV1` per entry in one generation), in a root of its own with its own store (`mkroot.py`; before = the unchanged clone, after = the changed one). A = first start after one edit of a file all closures contain, B = start without a change, C = start while a script edits that file every 20 s.

| Case | Before: wall | CPU | Peak RSS | Written | After: wall | CPU | Peak RSS | Written |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| cold (1 run) | 306 s | 64 s | 1745 MB | 562 MB | 113 s | 41 s | 804 MB | 103 MB |
| A | 40 to 75 s | 15 to 16 s | 1783 to 2205 MB | 544 MB | 46 to 144 s | 16 to 19 s | 623 to 809 MB | 103 MB |
| B | 2.3 to 14.6 s | 1.7 to 2.7 s | 982 to 998 MB | 0 | 2.1 to 12.6 s | 1.5 to 2.4 s | 172 to 194 MB | 0 |
| C | 47 to 97 s | 15 to 18 s | 1751 to 2187 MB | 544 MB | 46 to 103 s | 17 to 19 s | 721 to 963 MB | 103 MB |

Read plainly: bytes written fall by 81 %, peak memory by 55 to 80 % (B: from 990 MB to 190 MB, because the fresh path no longer reads ten 64 MB texts) and the cold promotion takes 63 % less time. **A and C do not get faster**: wall ranges overlap and CPU is the same, because each entry is still captured, checked and booted once (one capture per entry is about 1.5 CPU seconds; the ten boots of the candidate door are the waiting). The remaining writes are the ten manifests (4 MB each, import maps) and ten receipts (2.5 MB each). A promotion peak of 0.6 to 1.0 GB fits a 1024 MB grant, not 768 MB.

## Risks
1. **Atomicity.** S1-01 to S1-07 (28 code and schema files plus the Rust batch) cannot be split: loader, store, launchers and compiler lane must agree on the format. Between the first and the last file every `repo` command can fail. Land them in one go while the fleet is quiet; the Rust batch makes every worker rebuild. The 46 test files can follow in batches of five.
2. A manifest names contents only by hash: a collection bug or a removed content makes the loader refuse an image (fail closed). The collection takes only contents no manifest, lease or pin names and which are older than the quiet time; the throttle marker `contents/collected.json` limits how often it scans.
3. Untested paths listed above (Bazel, warm pool, retained Rust, native materializer through `repo`, Windows, Linux).
4. Each cut-over file was based on the live shas of 12-21 about 04:45; the manifest `base` values make the landing refuse a file that moved since.

## Clean-up
Deleted: `/private/tmp/claude-501/s1` (base and work from 03:00), `s2`, the root clones `m1` and `m2`, the merge folder, the cargo target and build folders and the earlier measurement stores. Kept for verification: one pair, `/private/tmp/claude-501/s3/base` and `s3/work`. Free space on `/` (`df -m /`) rose from 28.9 GB to 35.2 GB during the clean-up.

## Six regressions of unchanged consumers (12-21)

All six came from Stage 1 (rows without base64, loader reads contents by environment, closed entry environment, one `🏛️sealed` import in the executor scope); no other set was involved. Fixes are tests/oracles plus two code points; deliverables S1-01 (state module, schemas), S1-03 (execute, runtime), S1-07 (Bazel script/executor), S1-18 and S1-19 (new, tests) in `promotion/stage1/manifest.json` and `combined/manifest.json`.

| # | file | cause | change | before / now / base |
|---|---|---|---|---|
| 1 | owned-execution `🚪️entry` tests | closed entry environment now requires `SEMIO_CONTENTS_DIRECTORY` | fixtures send it; `CapturedRuntimeEntryCommandV1` type names it | 2/3 / 4/0 / 4/0 |
| 2 | `🔏️captured-worker` tests | fixtures wrote base64 rows without contents | `manifestOfFilesV1` + environment | 3/2 / 5/0 / 5/0 |
| 3 | authorizers `📈️growth` | `maximumSnapshotBytes` lowered to 16 MiB in the closure schema | restored to the base value 96 MiB (the bound belongs to the Source channel, not to the row format); census oracles count `size` | 9/2 / 9/2 as base (the two remaining fail in base too) |
| 4 | authorizers `📏️capacity` | oracle serialised base64 rows | oracle serialises rows with `size`; bound restored (see 3) | 10/0 / 10/0 |
| 5 | Bazel `🎬️scopes` | executor and script imported `🏛️sealed/🟦️.ts` only for the directory, pulling the sealed store into the closure; scope test oracle built base64 rows | new leaf `contentStoreDirectoryV1` in `🌳️state` (equal to the sealed policy store, one test compares both); executor, script, execute, runtime import it; oracle uses `size` | 6/5 / 6/5 as base (closure 673 files vs 671 in base, both above 512, fails in base) |
| 6 | project-farm `🪆️captured` | snapshot file with base64 rows | `manifestOfFilesV1`, contents environment | 8/0 / 8/0 |

A further consumer found by grep, `🚀️bootstrap/🔷️typescript-compiler/🧪️tests/🍞️captured`, was 4/1 and is 5/0 now. Uncovered or not run: authorizers `📦️snapshot` still writes its own separate base64 snapshot (an unrelated format, unchanged); `🏡️resident/…/slice-pool/🪆️captured` tests 2/2 and `🔗️process-chain` 3/7 equal base.
