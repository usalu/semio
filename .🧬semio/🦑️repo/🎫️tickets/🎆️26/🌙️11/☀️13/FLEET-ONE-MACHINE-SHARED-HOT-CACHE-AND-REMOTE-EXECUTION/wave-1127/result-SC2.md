ready to land: /Users/ueli/semio-wave-sp/1204/SC2/s1 (SC2s1), /s2 (SC2s2, after SC2s1,SC1s2), /s3 (SC2s3, after SC1s2), /s4 (SC2s4); all queued, precheck prints OK for each. Not done: digest-mode tasks on the cut (target 2), see section 4.

# SC2 (wave 13): graph authority from the cut, typed lock write-back, cargo selected closure

## 1. Where the authority was read live (found in the real call sites)
All paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` ("B").
- `snapshotPlanRootsV1` itself only names the roots; the plan frame carries `root: live` plus `snapshot`. The slice worker then reads with `sourceRoot = cut`, and the loader already read the registry from the cut on the selected path (`options.sourceRoot??root`).
- The leaks were inside `B/🕸️graph/📥️load/🟦️.ts`:
  - `loadBuildGraphUnpinnedV1`, branch `selection.kind==="all"&&!baseline`: read the owner registry from `root` (live) and answered from the sealed generation of the live workspace, even for a read bound to a cut. A bound `all` read therefore saw the half-landed working tree.
  - `loadBuildGraphSliceV1` (generation slice read, `SEMIO_BUILD_GRAPH_SLICE_READ=generation`): registry from `root`, generation built from the live tree.
  - Two further sites used `sourceRoot??root` written out by hand, so nothing tied them to one rule.
- Not reproduced end to end: I did not run a real hour-long hub run. The leak is shown by the code path and by the test below (a read of the workspace root sees the peer's half-landed registry and file A; the same read through the new authority root does not).

## 2. What is staged (stages of 20 files or fewer, chained with `after`)
### SC2s1 (6 files): authority root and generation rule
- New `B/🕸️graph/📥️load/🚏️route/🟦️.ts`: `buildGraphAuthorityRootV1(root,sourceRoot)` and `buildGraphGenerationReadV1({baseline,sourceRoot})` (a sealed generation may answer a read only when it is neither bound to a cut nor the baseline).
- Loader: every registry read goes through `buildGraphAuthorityRootV1` (or `projectRoot`, which is the same value); a bound `all` or slice read takes the inference route over the cut (`baseline:true`, the route the `SEMIO_BUILD_GRAPH_VERIFY` oracle already trusts).
- `📌️read` doc corrected (the workspace keeps stores and caches; authority is the cut's folder).
- Tests (`🚏️route/🧪️tests`): table with Python oracle; a real `readBuildOwnerRegistrySourceV1` over a live and a cut folder (peer registry never reaches the bound read); a guard where the Python oracle parses the loader source and lists the root argument of every `readBuildOwnerRegistrySourceV1(` call, each must be an allowed authority expression. Red against the live loader (guard fails on `sourceRoot??root`), green with the stage.

### SC2s2 (3 files, after SC2s1 and SC1s2): the half-landed API repro
`B/📸️snapshot/🧪️tests/🪓️half-landed/{🟦️.ts,🔣️.json,🐍️.py}`: a real `snapshotRunV1` (root mode, the SC1s2 harness). A peer half-lands file A and the owner registry in live while the child waits (B not yet). The child calls the real `snapshotPlanRootsV1` and the new authority root and reads A, B and the registry:
- authority folder = the cut; workspace stays live; all three digests equal the independent Python digests of the cut's text and the run exits 0 (`outside` scenario: output published; `closure` scenario: exit 1);
- reading the workspace instead (the old behaviour) gives a new A and a new registry with the old B: asserted different from the cut (this is the reproduction of the leak);
- publish: a change inside the selected closure refuses before any byte, with the typed row `{path, kind:"edited", cut, live}` and both languages' lines; the same peer change outside the closure publishes. Drift rows and digests come from the Python oracle, ledger row equals them. No `{}` and no `snapshot-changed` in any line.

### SC2s3 (4 files, after SC1s2): typed lock write-back
- `snapshotAdoptOwnV1` now returns `conflicts` as typed rows `{path, decision, frozen, after, live}`, `same` as a map, and `reconciled` (adopted plus same). A peer that wrote the very content the command wrote (a deliberate lock reconciliation) used to void the run as an edit (`same` was not accepted by the verdict); now it stays valid and prints `own.same`.
- `own.conflict` names the lock file and the frozen, command and live digests; the manifests of the dependency graph that changed on live are listed as `drift.lock-graph` rows by `frozenManifestDriftV1`. All texts en and de.
- Tests (in the frozen test file): exact en and de lines with digests from the Python `sha` helper; the same-content case is valid with `conflicts:0`. Red against the SC1s2 tree (both tests fail).

### SC2s4 (4 files, independent): cargo selected closure
- `snapshotCargoSelectionV1` (shared with the edit-health proof, which is unchanged) gives the crate directories and every `Cargo.toml` the closure read. `snapshotScopeOfOperationV1` now adds, for `cargo`, the crate trees, those manifests, the `Cargo.lock` at or above each of them, and `.cargo/config*`/`rust-toolchain*`. The verdict and the SC1s2 publish guard then cover the selected closure; a workspace-wide or unknown-flag command stays unrecorded (whole closure, as before). Dep-info recording after each unit already exists in the native build and unions with this.
- Test with a Python `tomllib` path-dependency walker as oracle over a fixture workspace (5 cases). Needs `SEMIO_TEST_PYTHON_BINARY` (3.14; the system python lacks `tomllib`).
- Behaviour note: the crate directories also go into the door's `extraDirectories`, so a path dependency outside the capture roots is now in the cut.

## 3. Proof
One overlay `~/.l/3f08/boot-SC2` (live at 00:05 + SC1s1/s2/s3 trees, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun), deleted at the end.
- New and touched tests: route 3 pass, half-landed 2 pass, frozen 39 pass (37 + 2 new), used 2 pass, registry-follow and read tests pass (26 in the combined run).
- All 27 test files of the snapshot module: 236 tests, 12 fail. 10 need the native worker (`SEMIO_TEST_SNAPSHOT_WORKER`, "never skips silently") and 2 are the advance journal-recovery tests; the same 2 fail with my changes removed from the overlay (checked), so they are not caused by this lane.
- Stage-restricted `tsc` over the 10 stage `.ts` files (confirmed with `--listFiles` that they were compiled): 0 errors.
- Precheck: SC2s1..4 OK.
- Measurements: before, a read bound to a cut that took the registry from the workspace saw the peer's registry and file A (digests differ from the cut in the test); after, 0 of 3 digests differ. Lock write-back: before, a same-content reconciliation voided the run and a conflict named only a path; after, valid with `own.same`, and conflicts carry 3 digests plus the changed manifests. No wall-clock numbers: no real fleet run was possible at load 45-60.

## 4. Not done, and why
- Target 2 (digest-mode tasks execute on the cut): `run` and `run-many` stay in digest mode, which binds planning to the cut and runs tasks live. Making them run on the cut means they need declared literal outputs to publish (the existing `executionSource: snapshot` path already does exactly this for tasks that declare it). Flipping the default would change every `repo run` of the fleet without a way to prove it here; the clean route is per-task `executionSource` plus a typed refusal for undeclared outputs, as a stage of its own (needs the task manifest census first).
- Target 3, `run` selected closures: only cargo got a recorded closure.
- Queued stage `WS1c` also edits `📸️snapshot/🟦️.ts`, texts and schema (its tree is older than live); SC2s3 touches only the adoption lines of `🟦️.ts`, so the train's 3-way merge should be clean but I did not verify WS1c against my stages.
