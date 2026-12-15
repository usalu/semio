# Stale compiled crate units reused across source snapshots

## Verdict

Cargo reuses a unit as fresh because the unit's dep-info names its sources by absolute path inside the snapshot that built it. The repo reuses one lane build directory across many content-addressed snapshots. The unit-cache key was not at fault, and the unit cache was never consulted for the stale units.

## Mechanism

1. `.cargo/config.toml` sets `checksum-freshness = true` and `build-dir-new-layout = true`. Cargo's freshness check for a path unit is `CheckDepInfo{checksum:true}`: it re-hashes (blake3) every file listed in `fingerprint/dep-lib-<crate>` and ignores mtimes.
2. Every crate manifest lives at `<module>/📦️packages/🦀️rust/Cargo.toml` with `[lib] path = "../../🦀️.rs"`, so the lib root and its `mod` files sit outside the package root. For files outside the package root, cargo stores the absolute path of the file instead of a package-root-relative path.
3. The playground builds from captured snapshots `~/.lv/o/3f08/c/<id>`: read-only, one directory per content hash. The lane (`.cache/b/r/m/u/l/q7134ea`, `lane.json.workspace` = key of the live repo) is shared by all snapshots.
4. Evidence: `prototype/build/semio-ui-scene-plane/47ad7d0e23ef8a0f/fingerprint/dep-lib-semio_ui_scene_plane` was written by the 03:27 build from snapshot `b6ad838632dd`. All 8 entries are `/Users/ueli/.lv/o/3f08/c/b6ad838632dd/...` including the lib root `🖼️plane/🦀️.rs`, each with a blake3. The fingerprint JSON has `"path"` (workspace-relative hash) and the same unit hash, so nothing in the unit identity depends on the snapshot id.
5. A build from a newer snapshot (`61efdba8e824`, `064dc6953192`) gets the same unit hash and fingerprint. Cargo re-hashes the old snapshot's unchanged, read-only files, finds them equal and declares the unit fresh. rustc and the rustc wrapper (unit-cache sealing and admission) never run, so a changed lib root is never seen. Downstream crates then fail with E0432 or E0599 against the stale `.rmeta`.
6. Both cases fit: scene-plane (lib root changed, E0432 in `semio-ui-scene`) and `semio-framework-pack` (`📸️snapshot/🦀️.rs` changed, E0599 in `semio-os-store-document`). Neither is peer-overwrite flakiness.
7. mtimes are irrelevant here (checksum mode), and the unit-cache key and admission were not involved: `.semio-key` and `.semio-deps` files are only written when the wrapper runs.

## Reproduction (plain cargo, nightly-2026-07-20, same flags)

Scratch crate with `[lib] path = "../lib.rs"`, built from `snapA`, then from `snapB` (a copy with an extra `fn g`), same `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR`, `-Zchecksum-freshness -Zbuild-dir-new-layout`:

- lib outside package root: snapB prints only `Finished`, with no `Compiling`. This is stale reuse.
- lib inside package root (`path = "lib.rs"`): snapB prints `Compiling demo`. This is correct.

## Why no repo fix was made

The defect is cargo's absolute-path dep-info combined with the repo's design choice to share a lane build directory across snapshot roots. The fix is a design decision at the lane and snapshot integration point, not a localized bug. I did not touch lane or snapshot code. The unit-cache `seal`, `stall`, `key` and `admission` code is not implicated, so the g1-server reverts need no comparison.

## Fix options (recommended order)

1. Rebase dep-info on lane entry: when a build enters a lane with snapshot root R and the lane's recorded last root differs, rewrite the absolute `…/c/<oldid>/` prefix to R in every `fingerprint/dep-lib-*` file. The format is a length-prefixed binary: `u32 version`, `0xff`, `u8 flag`, `u32 count`, then entries of `u8 type`, `u32 len`, path, size and blake3. Cargo's blake3 check then compares the new snapshot's real bytes, so unchanged units stay fresh and changed ones rebuild. Record the root in `lane.json`.
2. Invalidate: on a snapshot-root change, delete `fingerprint/dep-lib-*` for units whose dep-info paths are not under the current root (cargo then calls the wrapper, which admits from the unit cache by content key, so the cost is one wrapper call per unit). Simplest and safe.
3. Make the snapshot root stable per lane (mount or rename a fixed path such as `short-base`), so absolute paths stay valid. This conflicts with immutable per-hash snapshots.

Interim manual workaround: delete the affected crate's `prototype/build/<crate>/<hash>/fingerprint` directory, as already done for the two crates.

## Fix

Option 1 (rebase on entry) with option 2 as the fallback. Before Cargo runs, every `fingerprint/dep-*` file of the build directory has the snapshot root recorded in the marker `semio-snapshot-root.json` (`{version,root}`, written last and atomically, so an interrupted pass repeats idempotently) renamed to the current root. Cargo's binary dep-info is parsed and re-encoded with correct length prefixes (digests and the environment tail are kept as recorded), so Cargo's blake3 check compares the new snapshot's real bytes. Without a marker, or for unparseable or oversized dep-info, the files naming a sibling snapshot are deleted, which forces a rebuild and re-admission through the unit cache. The pass is bounded by the policy in the schema (directories, files, bytes, depth), cancellable through the lease control, and does nothing when the marker already names the current root. Validated on 588 real dep-info files of lane q7134ea (copied to scratch): all parse, 511 rewritten, 0 dropped. The live lane was not touched.

Files changed (all under `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`):
- `🔀️snapshot-rebase/🟦️.ts` (new): `parseDepInfoV1`, `rebaseDepInfoV1`, `depInfoForeignV1`, `rebaseBuildDirectoryToSnapshotV1`.
- `🔀️snapshot-rebase/🧬️schema/🔣️.json` (new): policy and marker schema.
- `🔀️snapshot-rebase/🧪️tests/🟦️.ts`, `🧫️fixtures/🔣️scenario.json`, `🧫️fixtures/🔣️depinfo.json` (new): language-agnostic scenario and dep-info vector, plus the bun test that runs them.
- `🟦️.ts` (captureCargoArtifacts, before the Cargo spawn, root = `policy.cwd`), `🌊️relay/🟦️.ts` (before the relayed Cargo), `🧩️component-pass/🟦️.ts` (per generation, root = `options.cwd`): wiring.
- `📖️texts/🔣️.json`: one refusal text (en, de) for an exceeded scan bound.

Not wired: the exact-test path (`🧪️testing/🦀️cargo/🎯️exact`) and the admission broker spawn; they were not on the BIM playground path and need the same one-line call if they share lanes across snapshots.

Tests (bun 1.4.2, real nightly-2026-07-20 Cargo in a scratch dir, two or three snapshot copies, one shared build dir): `bun test ./🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔀️snapshot-rebase/🧪️tests/🟦️.ts` gives 6 pass, 0 fail. The baseline test proves the defect (build from the changed copy prints no `Compiling demo`). With the rebase the changed copy recompiles and an unchanged third copy stays fresh, both with a recorded marker and without one. Unit tests cover the byte-exact rewrite, cancellation, bounded marker flow and the sibling invalidation. Cargo itself serves as the third-party validator of the rewritten dep-info. Before the fix the test file cannot import the module, and the baseline case shows the stale output. A full repo typecheck was not run; the three wired modules load under bun.
