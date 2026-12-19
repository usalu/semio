# Dependency-stage faults: g1-m06 placeholder, g1-m17/g1-m20 typescript drift

S = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/`
B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/`

## 1. g1-m06 `Original underlying placeholder directory required (reference 4bdcfd6b)`

Raised in `S/📁️directory/🟦️.ts` `observeNativeDirectoryStateV1`, reached from `directory-partition` geometry `attached` via `fixedPersistentState`.
The anchor `fixed.dir` stores the identity (dev, ino, mode) of the empty placeholder directory. If neither `m` nor `v` matches, the partition is "lost" for ever.
The old match was exact on all three fields, so three states made it permanent:

1. The directories were replaced (real loss): only a rebirth helps.
2. The permission bits of the placeholder drifted (chmod): same directory, refused for ever.
3. The device number changed (macOS may renumber a volume's `st_dev` at a remount or reboot while inodes stay): same directory, refused for ever. Not proven on g1-m06 (no shell on workers).

Evidence on the worker: the stack in `ready-log-dependencies*.txt` has line numbers (1157, 227) that the current files do not have, so g1-m06 runs an older sealed snapshot. Its logs show `The live tree is not promoted ... cargoProfileConfigurationV1` (half-written peer edits), so it cannot take the rebirth route that exists since `torn-native-images.md` (cause 3). Whether the tree promotes now is not verified.

Changes:
- `nativeDirectoryHoldsPlaceholderV1` (new, exported): equal inode and file type; the device only has to be the device of the partition directory; permission bits may drift. States 2 and 3 heal in place, nothing is moved or rewritten (the anchor stays immutable).
- A truly lost placeholder now throws a refusal `failed native-build.storage.directory-partition-placeholder-lost` with a bilingual, actionable text (EN/DE, nothing deleted, next exclusive open sets the partition aside and creates a new one) instead of `Internal error`. `nativeDirectoryPlaceholderLostV1` recognises it by key. The existing rebirth verdict is unchanged.
- Text added in `S/../📖️texts/🔣️.json`.

Tests (vectors `S/📁️directory/🧪️tests/🪪️placeholder/placeholder.json`, Python oracle `placeholder.py`, TS test `placeholder.test.ts` with physical chmod, renumbered anchor device, replaced directories). Old directory test expectation updated to the new refusal key.

## 2. g1-m17 / g1-m20 `Installed package changed since capture: typescript (typescript@absent -> installed)`

Capture (`🔏️authorizers/🟦️.ts`): a specifier that `Bun.resolveSync` cannot resolve is a miss and is marked `installed:<pkg>@absent`.
Guard (generated loader in `B/🟦️.ts`, `absentInstalled`): for an absent mark it refused as drift whenever `node_modules/<pkg>` exists as a path (`fs.existsSync`).
A directory that exists but does not resolve (empty, interrupted install, manifest whose `main` is missing; verified with Bun 1.4.2: exists true, `resolveSync` throws) is absent for the capture and installed for the guard. Every recapture records absent again, the guard refuses again, the front door is withdrawn (exit 75) and the stage loops (2821 attempts on g1-m17). The existing transient retry (`sealedCanaryTransientV1`) assumes the next capture sees the package, which cannot hold here.

Change: `absentInstalled` reports drift only if `Bun.resolveSync(specifier, dirname(importer))` succeeds now (same resolution as the capture). A package that really became installed still triggers the drift and the recapture (the next capture records the version, so the same-run install converges); an unresolvable directory stays absent and fails only at an actual import, as at capture time.

Tests: `B/🧪️tests/🧲️absent-package/` (`absent-package.json` vectors, `absent-package.py` oracle, `absent-package.test.ts` runs the real generated loader on four layouts). Verified red on the old guard, green on the new.

## Not verified
- Which of the three states g1-m06 is in; and that g1-m17/g1-m20 have an unresolvable `node_modules/typescript` (no shell; `repo fleet mesh call` has no read of `node_modules`).
- Nothing was observed on a worker after the change; workers need a promotion of this tree.
- g1-m20's current fault is a different one (APFS host commitment above reserve), not touched.
- `🏛️sealed/🧪️tests/🧲️installed-drift-retry/🟦️.ts` test 3 fails (`fresh` instead of `promoted`): `sealedTreeOfCaptureV1` ignores `package` observations, so an absent package installed without a lock-file change is not seen by freshness. Not caused by this change (it touches no sealed module); not fixed here.

## Installed-Drift Refusal Repeats For Ever: A Capture Never Records An Unresolved Package As A Path

Symptom: worker g1-m17 fails the `dependencies` stage on every retry with `Installed package changed since capture: typescript (typescript@absent -> installed)`.

Root cause:

- A capture that cannot resolve an installed package marks it `installed:<pkg>@absent` in the snapshot imports and remembers a `package` observation with `candidate: null` in its structure (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`).
- The sealed receipt tree is built by `sealedTreeOfCaptureV1` (`🏗️build/🏛️sealed/🟦️.ts`). It turned `absent` and `directory` observations into drift facts and ignored every `package` observation. The receipt of the m17 snapshot (`55d79070...seal.json`) holds 1871 absent paths and none of them is `node_modules/typescript`.
- Installing typescript (it exists in `node_modules/typescript` now) therefore changed nothing the freshness check looks at (the lock file and source stamps were unchanged), so `sealedTreeDriftV1` kept answering `fresh`, the same snapshot was served again, and the loader guard (`absentInstalled`, which only refuses when `Bun.resolveSync` succeeds) refused it again: the message's own advice (rerun, so the capture is taken again) could never take effect.
- The committed test `🌳️drift/🧪️tests/🕳️unresolved-package` already demanded `sealedUnresolvedPackagePathsV1`, which did not exist (the test failed on import), and the freshness test `🧲️installed-drift-retry` injected its package only into the imports, never into the structure, and ran with `commandStartedMs:0` (adopts every snapshot), so neither covered the real path.

Fix (`🏗️build/🏛️sealed/🟦️.ts`):

- `sealedUnresolvedPackagePathsV1(specifier, from)` lists every `node_modules/<package>` path (scope aware, nearest first, up to the root) that an installation would create.
- `sealedTreeOfCaptureV1` records each of them as an absent path of the tree; a path that already exists but did not resolve (empty directory, manifest without its main) is recorded as a directory listing instead, so it settles instead of drifting on every command and still drifts when its content changes. The snapshot is therefore taken again automatically when the package appears; the drift guard is unchanged.
- `SealedStructureV1` now types the `package` observation (`specifier`, `from`, `candidate`).

Tests (bun 1.4.2):

- `🏛️sealed/🌳️drift/🧪️tests/🕳️unresolved-package/🟦️.ts`: 3 pass (absent to installed drift, partial installation settles on its listing, vector table `unresolved-package.json` against the Python oracle `unresolved-package.py` and Node's `require.resolve.paths`).
- `🏛️sealed/🧪️tests/🧲️installed-drift-retry/🟦️.ts`: 3 pass (structure now carries the package observation, `commandStartedMs:0` dropped, `realpathSync` for macOS `/var` vs `/private/var`); before the fix the third promotion answered `fresh`.
- `📥️source/🔏️closure/🍞️bun/🧪️tests/🧲️absent-package/absent-package.test.ts`: 1 pass. `🏛️sealed/🧪️tests/🗂️store`: 27 pass, `🌳️drift-session`: 1 pass.

Open point: receipts written before this fix still lack the absent paths; they are replaced the next time a promotion takes the tree again (any lock, source or structure change, or a withdrawn pointer).

## g1-m08: Workspace Package With A Deep JSON Subpath, Stale Pre-Fix Receipts, Install After Capture

Symptom: g1-m08 fails `dependencies` at 00:07 with `Installed package changed since capture: @semio-tech/process/artifacts/publication/sources/schema.json (@semio-tech/process@absent -> installed)`.

1. Coverage of scoped workspace packages, deep subpaths, symlinks. `sealedUnresolvedPackagePathsV1` reduces `@semio-tech/process/artifacts/.../schema.json` to the package `@semio-tech/process` (two segments for a scope; the subpath and the `.json` ending play no part) and lists `node_modules/@semio-tech/process` for the importer directory and every ancestor. The tree check uses `lstat`, so a symlink that appears (what the workspace install creates under `node_modules/@semio-tech`) counts as appeared; a symlink to a directory is no different from a directory. Vectors: `unresolved-package.json` row `scoped-workspace-json` (Python oracle and Node's module lookup) and the test "a scoped workspace package imported by a deep JSON subpath drifts when its symlink appears".
   - Gap found and closed: my first version recorded a path that already existed at tree time as a directory listing (so an empty or unresolvable directory settles). When the install finishes between the capture and the tree, the path exists, is not absent any more and the tree was born consistent with a snapshot that says `absent`: fresh for ever. `sealedTreeOfCaptureV1` takes `capturedSinceMs` now (the capture start, `min(begun, generationStartedMs)` in a dependency generation): a package that was unresolved at capture and appeared (ctime) since stays an absent path, so the tree drifts at once, and the promotion counts such a path as a moving path and captures again within the same promotion (`moving` in `📤️promotion`).
2. Why pre-fix receipts were served. Their trees hold no absent path for an unresolved package, so the drift check had nothing to compare: they stay fresh until a lock, source or structure change. Fix: the receipt format is version 2 (`SealedReceiptV1.version`, `sealedReceiptOfV1`, the `Receipt` definition of `🧬️schema`, the Rust reader `🚢️fleet-status/📥️readers/🏛️sealed/🦀️.rs`, every receipt written by tests and fixtures). A version 1 receipt is not readable, so a worker with old receipts promotes the tree again once, with no migration code. `rebuildSealedReceiptV1` (rewrites a lost receipt from its snapshot) would have blessed an old snapshot again with an empty absent list; it now claims every `installed:...@absent` import of the snapshot as absent paths, so a rebuilt receipt is stale as soon as the package exists. Test: "a receipt of the version before the unresolved package facts is not readable, and a rebuilt receipt claims the absent packages of its snapshot".
3. Install after capture. The front door is promoted at command start, before the `dependencies` stage installs `node_modules`, so on a machine without an installation the first snapshot records the workspace packages as absent and the install then creates them: every first run drifts. Nothing is recaptured inside the same command by design; with the fixes the receipt tree drifts the moment the symlink exists, the loader refusal withdraws the pointer and the retry of the start (`SEMIO_SEALED_START_RETRY`) promotes the tree again, which now captures the installed package (the memo refuses its absent record because the package resolves). So the first run converges after one retry instead of never. A capture during the install itself (generation) is covered by the `capturedSinceMs` rule above.

Not verified on a worker: the g1-m08 cache is not readable from this machine (no snapshot here records `@semio-tech/process@absent`).
