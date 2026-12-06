ready to land: /Users/ueli/semio-wave-sp/1204/SC3/s1 (SC3s1, after SC2s3), /s2 (SC3s2, after SC3s1), /s3 (SC3s3, after SC3s2,SC1s1); queued, precheck prints OK for all three. WS1c is not stacked on (3-way merge clean, see section 4).

# SC3 (wave 13): digest-mode `run`/`run-many` tasks execute on the cut

## 1. Finding: where tasks ran live
All paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` ("B").
- `B/⌨️command/🏃️task/🤝️shared/🟦️.ts` `runTaskGraphV1` planned against the cut and then called `projectSnapshotExecutionV1` (`B/📸️snapshot/🏃️execution/🟨️.mjs`), which rewrote every owner script, `cwd` and plugin catalog path of the planned graph from the cut back to the live tree. That is where "tasks execute in digest mode on live" was decided, so the task closure loader read live bytes and checked them against digests of the cut (`snapshot-changed`).
- Digest mode had no publication at all: outputs were written straight into the live tree.
- Census of the real checkout (5,261 owners, 4,153 targets in `project.json`): 3,808 declare no outputs, 299 literal, 46 patterns (most of them under `{workspaceRoot}/.cache/...`, i.e. machine state), 4 carry `executionSource` (all Play release tasks). This is why the default could not simply be flipped: undeclared and state outputs needed a typed rule (below).

## 2. The model (one, typed)
The execution source is decided by one fact, whether a cut is admitted, never per task:
- `SnapshotExecutionSourceV1 = {kind:"cut", root, cut, digest, receipt} | {kind:"live", root}` (`B/📸️snapshot/🏃️execution/🟨️.d.mts`).
- A cut is admitted only for the authenticated held digest lane (consistent receipt, matching digest and folder, real root equals the receipt's live root). Everything else is `live`: no store/base yet (`base.absent`), capture failure, overlay root, `SEMIO_SOURCE_SNAPSHOT_MODE=off`, a process started inside a cut, `watch`.
- Decision on plain `repo run` without a cut: it stays on live, typed as `kind:"live"`; the graph is returned as it is (identity, asserted by test). Refusing would break `repo run` on every machine that has no snapshot base yet, in overlays and with the mode off. The notices that already announce why no cut was taken (`base.absent`, `capture.failed`) stay.
- Runs with a cut: the graph already names the cut's paths (it was planned against it), so the projection is removed instead of an opt-in flag being added. The task processes are bound to the cut by their environment (`SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`; the machine state directory stays the live machine's, as in root mode).
- Outputs are admitted from the plan before the first task starts (`snapshotAdmitRunV1`, same `planBuildTasksV1` the backend uses): literal source outputs and the literal folder above a pattern are published; outputs under `.cache`/`target`/`node_modules`/... are machine state (never published); a pattern with no literal folder or an output leaving the checkout refuses the run before it starts (en+de). The closure is the declared inputs of the planned tasks matched against the cut (`buildTaskInputsV1`); an input the expansion cannot name makes the closure the whole cut.
- End of run (`finish` of the digest run in `B/📸️snapshot/🟦️.ts`): lock write-backs adopt; a file written outside the admitted outputs fails the run typed (`run.undeclared`, exit 1, nothing published); declared outputs publish through `snapshotPublishOutputsV1` (SC1s2 compare-and-swap, closure guarded) and a refusal prints `publish.refused` plus typed `drift.*` rows and sets exit 1.
- Not two paths: the per-task option is removed (SC3s3): `--source`, `metadata.semio.executionSource` (`kind: snapshot|live`) and its texts, catalog entry, help fixtures and validator entry are gone. What remains of the declaration is `metadata.semio.snapshotRoots`, the extra top-level folders the cut holds (Play needs `media`, `.cargo`, ...), which is a statement about the cut, not about where tasks run. No compat flag lingers.
- Remains deliberately: the root-mode child (`cargo`, `test-file`, `typecheck`, `test`) and its `publish` parameter; they are the same model (execution on the cut, CAS publish) with the child process as executor.

## 3. Stages
- SC3s1 (8 files): execution source, admission, bound graph, wiring in `runTaskGraphV1`, projection deleted, texts `admit.*`, `run.undeclared`; test `🏃️execution/🧪️tests` (Python oracle of the output classification, `**` glob and closure; guard that no old projection symbol remains and the shared runner asks for source and prepares the run).
- SC3s2 (4 files): the run's end (adoption, undeclared check, CAS publish, exit code) in `🟦️.ts`, shared publish closure with the root path (no duplicated block); test `📸️snapshot/🧪️tests/🏃️cut-run` (real `snapshotRunV1` digest run).
- SC3s3 (13 files): option and metadata removal described above, Play manifest, project schema (`ExecutionSource` becomes `SnapshotRoots`), door, main, catalog, help fixtures, validator values, texts, source tests.

## 4. WS1c
WS1c (queue line 41, lands before) edits `📸️snapshot/🟦️.ts`, `🔣️.json`, `📖️texts/🔣️.json`, `🧬️schema/🔣️.json`. 3-way merge `git merge-file -p <mine> <WS1c base> <WS1c tree>`: SC1s2 and SC2s3 `🟦️.ts`, texts, SC1s2 schema, and SC3s1 texts, SC3s2 `🟦️.ts`, SC3s3 texts: all exit 0 (no conflict). So no stacking on WS1c; precheck prints OK for SC3s1..3.

## 5. Proof
Overlay `~/.l/3f08/boot-SC3` (live plus SC1s1-3, SC2s1-4, SC3s1-3; nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun; synced with a realpath-under-overlay guard, the hub link was never written through).
- Peer edits a file inside the task closure mid-run: the task reads the cut's bytes (equals the oracle's), the run exits 1 at publish, nothing is published, the typed row `{path, kind:"edited", cut, live}` has digests from the independent Python sha, en and de lines asserted verbatim, no `{}`/`snapshot-changed`.
- Peer edits a file outside the closure: run succeeds, output published, peer file untouched.
- Undeclared write: exit 1, `run.undeclared` en+de, nothing published.
- Run without a cut: source `live`, graph identity, planning not even called.
- Results: execution 9 pass, cut-run 4 pass (stable over 3 runs), source 6 pass, snapshot root 38 pass, frozen 39 pass, half-landed 2 pass, operations 20 pass. Red check: cut-run against the SC2s3 `🟦️.ts`: 3 of 4 fail; guard red against live (two symbols remain).
- Stage-restricted `tsc` over the 10 stage `.ts`: 0 errors in stage code (the 3 `vitest` ImportMeta errors are pre-existing in unrelated icon files).
- Pre-existing failures not caused here: `🧭️selection/🧪️tests` fails identically on live ("Unique actual watch event predicate required").
- Not run: a real `repo run` of a Play release task on a snapshot base (no base on this machine at load 55-70); the full fleet of `run-many`. The undeclared-write detection uses the lane's mtime window plus content digest of recent files (false positives from clock granularity were found and fixed in the test).
- Measurements: before, 0 of 2 file groups of a run were safe from peer edits (tasks read live, no publication, edit = `snapshot-changed` or silent); after, a closure edit mid-run gives 0 task failures and one typed refusal at publish.

## 6. Follow-ups
- A real Play release run once a base exists; measure refusal rate of whole-cut closures (tasks with unnamed inputs) on a busy fleet.
- Declared outputs for the 3,808 tasks with none will now surface as `run.undeclared` where they write; fix them as found (typed, names the first path).
