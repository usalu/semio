# Stale `semio-framework-pack-record` unit reused (2026-12-14)

## Verdict
Not mtimes, not the unit-cache key. Cargo declared the unit fresh and never ran rustc (so the rustc wrapper, sealing and key admission never ran for it). Same defect as `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/stale-unit-reuse.md`; its fix (`🔀️snapshot-rebase`) existed but was wired into no entry point.

## Evidence
- `.cargo/config.toml` sets `checksum-freshness = true`: freshness is the blake3 of the files in `fingerprint/dep-lib-*`, mtimes are ignored.
- Crate lib roots sit outside the package root (`[lib] path = "../../🦀️.rs"`), so Cargo records those sources by absolute path in the cut that first built the unit.
- `fingerprint/dep-lib-pack` (semio-framework-pack, written 20:00:11) holds `/Users/ueli/.lv/o/3f08/c/8d0111e3547e/...` with blake3 per file. 8d0111e3547e is the 19:54 cut with the OLD `document-codec/🦀️.rs` (24535 bytes, no `decode_document_from_source`; later cuts f13afe3f564f and 6246defabdda have 26806 bytes with it).
- Of 513 `dep-lib-*` files in lane q7134ea, 442 name `8d0111e3547e`, 0 name f13a, 11 name 6246 (only the units that were recompiled).
- `semio-cargo-logs/cargo-artifacts-{1aCcRE,gVuS4U}.log` (launches 51/52) compile 7-8 units, none of them pack-record; first Ox7mur.log (cut 8d01) did compile it; `semio-framework-pack` then fails E0432 against the old rmeta.
- The old cut is read-only and still on disk, so its files hash equal: fresh. The stale rlib/rmeta pair was never recompiled.
- No `semio-snapshot-root.json` marker exists in the lane and no source file calls `rebaseBuildDirectoryToSnapshotV1` (only its tests): the wiring listed in the Nov 26 ticket is absent (never committed to git, lost in the replicated worktree).

## Fix (done)
Wired `rebaseBuildDirectoryToSnapshotV1` (renames recorded dep-info roots to the current cut, drops dep-info that names a sibling snapshot when no marker exists, marker written last) before every Cargo spawn, under `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`:
- `🟦️.ts` (`captureCargoArtifacts`, `buildDirectory: policy.buildDirectory`, `root: policy.cwd`)
- `🌊️relay/🟦️.ts` (before relayed Cargo)
- `🧩️component-pass/🟦️.ts` (per generation, `generation.build`, `options.cwd`)
- `🔀️snapshot-rebase/🧪️tests/🟦️.ts`: added a wiring test; existing real-Cargo scenario tests (changed lib root recompiles, unchanged unit stays fresh, with and without marker) pass.

First launch after this change finds no marker, drops the 442 foreign dep-info files, Cargo re-invokes the wrapper for those units, and the unit cache restores them by content key (one wrapper call per unit).

## Not wired
Exact-test runner (`🧪️testing/🦀️cargo/🎯️exact`) and admission broker spawn; same one-line call needed if they share a lane across cuts.

## Tests
`repo test-file .../🔀️snapshot-rebase/🧪️tests/🟦️.ts`: 7 pass, 0 fail. Typecheck of the three edited files not run (capacity).
