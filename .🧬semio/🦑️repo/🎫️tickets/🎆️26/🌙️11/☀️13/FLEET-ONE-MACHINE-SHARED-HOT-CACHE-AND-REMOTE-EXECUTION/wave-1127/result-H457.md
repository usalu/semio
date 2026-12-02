ready to land: /Users/ueli/semio-wave-sp/1201/H457/stage (1 new module with test, 2 edited files; gate check pending (train); no dependency on another stage)

# H457: immutable input manifest per build (worker blocker #1)

## Finding (where builds still read the live tree)
- H332 froze `cargo`, `test-file`, `typecheck`, `test` (root mode: child checkout = lane snapshot). `run` and `run-many` stay `digest` mode in `📸️snapshot/🔣️.json` (`commands`): the children read the LIVE tree and the snapshot only reports a digest and judges at exit (>= 60 s). So a provider + caller edit during a long `run` still mixes sources.
- Nothing verified at publish/cache-store time that the result still matches the live sources; the verdict was only a notice and a ledger row.
- Root-mode for run/run-many is blocked by the storage-law markers of `workspaceBound` (H332 rev 3: only the "Exact Original workspace" marker was made snapshot-aware, via `workspaceOfFrozenOriginV1`; source binding, reset intent, recovery ancestry and capsule markers are not in TypeScript I could locate). I did NOT flip the policy: unprovable at this budget and it would break every `run` if a marker refuses.

## What the stage does (reuses `snapshotCutV1` hashes, no new snapshot)
New `📸️snapshot/📜️manifest` (policy json, TS, Python oracle, fixture, tests):
1. `InputManifestV1` = cut digest, hash of every file the build may read (used list when known, whole cut otherwise; `null` = absent), lock files, generated-inputs digest, toolchain identity (node version + pinned tool hash) and effective flags (the command arguments). Key = SHA-256 of the canonical text (UTF-8 byte-ordered keys).
2. `manifestAppliesV1`: current iff every named file and lock file has the same live hash now (an adopted own-written lock counts as unchanged); otherwise `keep` with the changed paths.
3. `manifestGateV1(env)`: the call for every publish/store. No manifest in the environment = claims nothing, publishes (build outside the policy). Stale = `keep`; `manifestKeepV1` stores the result under `<base>/manifests/<key>/` (200 keys kept).
4. Wiring: `snapshotRunV1` writes `<lane>.manifest.json` atomically in BOTH modes (so run/run-many get one too) and exports `SEMIO_INPUT_MANIFEST` / `SEMIO_INPUT_MANIFEST_KEY` to the child (root mode: the used closure of test-file/test is the manifest's file set). Graph publication (`publishGraphGenerationV1`) is the first gated publish: a stale manifest keeps the generation files list under its key in the graph storage and returns instead of publishing as current.

## Proof
- `📜️manifest/🧪️tests/🟦️.ts`: 6/6 (bun, nice 10, one process): 8-row applies table equals the Python oracle and declared expectations (same, moved, vanished, appeared, absent-stays-absent, lock moved, lock adopted, byte order); key content-addressed (order irrelevant, toolchain/flags/generated/sources/hash each change it); used list narrows (unused edit never stales); write/read round trip + gate with environment, no manifest, broken file; keep and 200-key retention; ACCEPTANCE: provider `f(a)` + caller `f(1)` captured as build 1, live edited to `f(a,b)`/`f(1,2)` mid-build, a live-reading build fails with mixed sources ("caller passes 2 but provider takes 1"), build 1 (manifest copy) and build 2 (new manifest) both compile, keys differ, build 1 `keep` with both paths changed, build 2 `current`, stale output kept under its key.
- Stage-restricted `tsc` (rootDirs stage + live, 4 files incl. both edited): 0 errors.
- Never ran: existing snapshot/frozen suites against the edited `snapshotRunV1`, a real `repo run`, graph publication test, Windows. `repo land check` not run (rule 02:15).

## Open (honest)
- run/run-many still read the live tree while running; the manifest only guarantees stale results are never published as current. Closing the read side = flip `commands.run/run-many` to `root` once the remaining `workspaceBound` markers accept a snapshot root (H332 rev 3 item 3), or take `captureCheckoutSnapshotV1` in the front door.
- Only graph publication is gated; unit-cache store, descriptor cache, wasm component publish, run output caches must call `manifestGateV1` next (one line each).
- The manifest is fixed at start: for commands that record used files only during the run, the whole cut is the file set (conservative: may keep results that were actually fine).
- The kept result is a marker list for the graph, not a full copy of the generation.
