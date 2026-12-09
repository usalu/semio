ready to land: CW1g (precheck OK, relief test fixed), CW1d; CW1a2+CW1a4+CW1c unit-proven, chain-conflict with GP1a (queue after GP1a); outside end-to-end check not completed (host memory kills runs 29/30)

# CW1 (12/06): land cache outside the repository, and live drift versus a pinned snapshot

## Dedupe
- No queued or landed lane touches `🗂️workspaces/🦀️cargo/🟦️.ts` (preparation selection) or `📸️snapshot/🧾️terminal`. FI2 (sealed-only) and FI1 touch other files; no `after` needed.
- Existing, reused: `findWorkspaceRoot` (paired build and package markers), `sourceRootOfV1` (snapshot source root) as precedent for "the root whose files a request reads".

## (a) Cause, reproduced
`rustSpawnV1` (rust-change/gate) starts the live door with `SEMIO_WORKSPACE_ROOT=<live>` and `--manifest-path <overlay>/Cargo.toml`; with `SEMIO_LAND_CACHE=$HOME/.l-H403` the overlay is `~/.l-H403/o/3f08/warm-N`, outside the repository. `cargoWorkspacePreparationInvocationV1` (🗂️workspaces/🦀️cargo/🟦️.ts) spelled the manifest as `relative(root, manifest)` = `../../.l-H403/o/3f08/warm-1/Cargo.toml` and read it through `physicalPlan(root, path)`, whose guard throws `Cargo workspace path escapes repository: <path>` (an uncaught Error, so "Internal error ... (reference ...)"). Every cargo gate group of a land with an outside cache died after the capacity wait, hence the 29 rust entries.
- Before (live code, unit reproduction `🧰️scripts/CW1/before-a.ts`: live root + overlay workspace outside it): `THROWS Error: Cargo workspace path escapes repository: ../cache/warm-0/kernel/Cargo.toml`.
- After (staged code, same shape, test below): the request is `cwd=<overlay>`, `SEMIO_WORKSPACE_ROOT=<overlay>`, `--manifest Cargo.toml --package owned-kernel`.

## (a) Change (CW1a, 4 files)
1. `cargoInvocationRootV1(root, manifest)` (new export): the manifest inside `root` (by real path) keeps `root`; outside, the root is the workspace root (`findWorkspaceRoot`, paired markers) that holds it, returned as its real path; a manifest in no workspace, or in a workspace that contains `root`, is still the escape error (same text). The nonexistent tail of a path is resolved through its existing real ancestor (symlinked aliases).
2. `cargoWorkspacePreparationInvocationV1` reads, selects and prepares from that root (`cwd`, `SEMIO_WORKSPACE_ROOT` of the `synchronize` child); `prepareCargoWorkspaceInvocation` judges the witness and source edit with the request's root.
3. Test `🧪️tests/🏝️external-source`: 8 vectors in a schema-style JSON (layout + cases), independent Python oracle (own marker walk with `os.path.realpath`), plus the end-to-end preparation request for an outside overlay and the refusal for an unmarked tree.
- Not done: the launcher's later steps (`admitCargoSourceBoundariesV1`, generated sources, store lane) still receive the live `workspace`; a full `repo cargo` run over an outside overlay was not completed (see Not proven). The preparation step was the measured first fault. No new user-facing text (the refusal keeps its existing English-only text).

## (b) Finding and change (CW1b, 5 files)
- The drift line (`N of the M files this command used changed on the live tree while it ran`) is a notice only: `snapshotRunV1` returns `code||(publishFailed?1:0)`, the verdict never changes the exit code, and nothing in `rust-change`/`land` parses it. In the logs it sits next to the real failure (the escape error) in the gate tail, it did not fail the rust gate.
- The one place a `void` verdict withdrew a result: `snapshotTerminalVerdictV1` refused a held root snapshot terminal unless `verdict==="valid"`, so a peer edit to any used file made an offloaded native test result unusable although the result is bound to the snapshot digest (`snapshotDigest`, checked by the consumer against the issuer's held source).
- Change: `snapshotTerminalIssueV1` (renamed, no verdict parameter) issues for mode root + consistent snapshot + matching token/digest + exit 0; `publishSnapshotTerminalV1` and the call in `snapshotRunV1` drop the verdict. Vectors: `void` becomes `live-drift` (issued), Python oracle without verdict, owner test: a peer edit meanwhile still ends in a terminal bound to the snapshot digest; an inconsistent snapshot and a wrong token still refuse.

## Proof (proof slot, nice 15, sparse spine overlay `🧰️scripts/CW1/spine.py`, direct bun --timeout 120000, pinned Python)
- `🏝️external-source` 2/2, terminal tests 9/9 (11 pass, 0 fail, 74 expects) on the staged files (test-final.txt); after a last disjoint 3-way rebase of the cargo file onto a peer edit the same run was started again (test-final2) and had not got a slot when this was written.
- `repo stage chain`, tsc and the full cargo launcher run were not run (slots starved: the proof slot cap shrank under running lands).

## Not proven / follow-ups
1. End-to-end `repo cargo -- check --manifest-path <outside>/Cargo.toml` from the live door: my first attempt used the wrong argument form; after the capacity grant and snapshot capture (several minutes at load 100 to 115) it was cut. After CW1a lands, re-run a batch with `SEMIO_LAND_CACHE` outside the repo and read the next fault (candidates: `admitCargoSourceBoundariesV1(…, workspace)`, `prepareGeneratedSourcesV1`).
2. `repositoryCargoTestPolicyV1` and `test-file` resolve `relative(repository, manifest)` the same way; they run inside the checkout today and were not changed.
3. The rust gate prints the snapshot notice inside "named no failing crate: …"; filter `verdict.void`/`run.report` from the gate tail so attribution reads clean.

## LIVE INCIDENT (mine, restored)
My proof overlay builder (`spine.py`) symlinked every sibling of the staged file into the overlay, and its `copyfile` then wrote through the symlink into the LIVE file. Between about 03:20 and 04:00 the live files below held my staged bytes (a peer auto-commit at 03:39 also captured the cargo one):
`🗂️workspaces/🦀️cargo/🟦️.ts`, `📸️snapshot/🧾️terminal/🟦️.ts`, `🧾️terminal/🧪️tests/{🔣️.json,🐍️.py,🟦️.ts}`, `📸️snapshot/🟦️.ts`.
Restored at 03:48 from `git show HEAD` (b files) and by a reverse 3-way merge that kept a peer's concurrent edit of the cargo file (`restore.py`; live == my bytes for the b files, so they are exactly the committed originals). Verified: no `cargoInvocationRootV1`/`snapshotTerminalIssueV1` left in live, mtimes of the b files unchanged since. `spine.py` now unlinks any symlink at the destination and asserts a real directory. During the window, anything that imported those modules from live ran my staged code; the changes are the ones listed above.


## Update 12/06 (CW1c, CW1d, restage)
- Train verdict 08:45: CW1a red (cumulative tests, no file named), CW1b stale on the snapshot owner. Both restaged on current live (git merge-file, no conflicts) and requeued at the front.
- CW1c: the launcher took the live workspace for every source read. `cargoInvocationRootV1` now feeds `.cargo/config.toml`, memory preflight, generated sources, source admission, the plan root, attestation, and `sourceRoot` of the ingress inputs. Run 3 failed at `cargo:workspace-selection`; runs 4/5 passed it.
- CW1d (the hang): after a failed command the door waited in `finishSnapshot` for the live-tree verdict of the held snapshot (information only), minutes at 0% CPU after the error was already printed. `snapshotWatchV1.finish(signal, failed)` skips the verdict for a failed command; the door passes `process.exitCode!==0`. A missing `taxonomy.json` now fails with an English and German text. Tests: frozen/tests/failed (JSON + Python oracle + TS, failed finish under 1 s) and generated-sources/tests/missing-taxonomy (non-zero exit within seconds, both texts).
- Proof: `repo stage test` on the CW1d proof stage (20 files): all CW1a-d tests, terminal tests and the icon-consumer test pass. Two tests in workspaces/cargo/tests (batch owner inventory, physical workspace admissions) fail the same way on a baseline stage without my changes: pre-existing, not mine.
- Open: a full `repo cargo check` over an outside overlay never finished; run 5 over a stale clone stopped on a path dependency missing in that older revision (fixture, not code). No live files were written (overlay copies are real files).

## Update (outside overlay run, findings)
- not ready for the real gate: a full `repo cargo check` over an outside overlay still fails after the CW1a/CW1c path model, at the retained preparation bridge. Tried: (1) door program with the outside root as workspace: stops at `admitCargoPreparationObservationV1` (`bridge && row.root !== row.sourceRoot`: "Preparation defining root differs from its owner"), the retained bridge requires the preparation workspace root to be the door's own checkout; (2) program copy from the outside checkout: two module roots in one process (`requireIssuedResourceControlV1` of one checkout called from `acceptResourceLeaseTerminalV1` of the other): "Live Original resource control issuance required". (2) is unsound and is NOT part of CW1e (`1206/CW1/a2`, same content as CW1a without the program-path edit); `1206/CW1/a` carries edit (2) since my in-place restage at 12:36, made before the coordinator's warning, while B113014 was in flight: if CW1a lands from `a`, queue CW1e to revert it.
- Open design question for the owner of the retained bridge: either the bridge admits a preparation whose workspace root is an external checkout declared by the caller (relax `row.root===row.sourceRoot` with an explicit source-root field), or outside manifests are prepared without the retained bridge.
- Failed outside run keeps its door: after `Internal error` the door starts the whole command again (second `source.inventory.imports`, then the cache-partition space gate message); cause not yet found (not the stale-edit restart: it needs edit markers; not proof-slot; not the repo-door shim). Needs its own stage once located.

## Update 12/06 (toolchain, run 11, retry fault)

- Run 11 (real `repo cargo check` over the outside overlay, `🗑️generated/CW1/cargo11.txt`) is alive (~13 min, phase `source.inventory.imports`); no verdict yet.
- The 7 "cargo binary not applicable to the stable toolchain" failures are not a land-gate fault: 0 hits in every `land-*.txt`. Cause: my `SEMIO_TEST_ARTIFACT_DIR` was outside the repo, so native cargo run in temp dirs there never saw `rust-toolchain.toml` (nightly-2026-07-20) and fell back to the default `stable`, which lacks the cargo component. Gate artifact dirs are inside the checkout. No code change.
- Retry fault, narrowed (cargo4.txt): the single `repo cargo` command prints `Internal error: ENOENT … taxonomy.json` at line 274, yet the door stays in `source.inventory.imports` for ~1000 s (`still working` ticker) and three disk-gate cycles run (lines 275, 340, 407: "below the 16 GiB this command needs … freeing derivable caches", each ending "Collector land-overlays could not free space: The operation timed out" / "bun-cache … exited with 1" then "the command starts") before `repository:command failed with exit code 1` (line 404) and the snapshot verdict. `Capturing a consistent source snapshot` appears once and no `[capacity] running again after preemption` line, so it is not `rerunPreemptedV1`, not `runWithStaleReexecV1` (no restart text) and not `runThroughBreaksV1` (only used by planned invocations in `🏃️run`). Each cycle is one more heavy-command admission (`admitBuildDiskV1`, called once per attempt at `🌡️host-capacity/🟦️.ts:420`) after the failure; the failing inner process does not exit when it reports its error. Open: which caller issues the follow-up admissions; CW1d already ends the verdict wait for failed runs. Next: trace with a failing outside run under CW1d and print the stack at `admitBuildDiskV1`.

## Update 12/06 15:30 (runs 11-13, retry fault, CW1a risk)

- Runs 11, 12, 13 (real `repo cargo check` over the outside overlay `out/warm-2`, door from `ov/c` with CW1a content, lane clone `/Users/ueli/.l/1e06/s/repo-2`) all end the same way: `Internal error: Native Cargo owner preparation failed ... Preparation defining root differs from its owner: <lane>/repo-2 is neither the root of this checkout nor the declared external source root`. So the declared-external-source admission of CW1a is NOT yet sufficient end to end: the row's `sourceRoot` (the code root of the producing process, here the lane clone) is compared with `owner`, and in the CW1a branch `owner` becomes the external root whenever `row.root` equals it, although `sourceRoot` is by construction the code root (`cargoPreparationSourceRootV1()` of the producer, see custody `🟦️.ts` line ~202: `root=SEMIO_WORKSPACE_ROOT`, `sourceRoot=cargoPreparationSourceRootV1()`). Conclusion: `sourceRoot` must keep being compared with the code root, and only `root` may differ (declared). The ADMIT row trace (BUN_OPTIONS preload) never printed: BUN_OPTIONS does not reach the sanitized preparation child, so the exact root/sourceRoot/own values are unconfirmed. CW1a stays queued but is flagged unproven end to end; CW1a2 not staged yet.
- Retry fault, third narrowing (trace in `f/trace.log`, 80-frame stacks): three heavy admissions in the lane child: #1 outer door, #2 lane child `door.capacity` (waits ~280 s for memory), #3 immediately after #2 is granted, with the granted `--parallelism=1` in the args, from `⌨️command/🏃️invocation/🟦️.ts:15` (`withBuildCapacityV1` -> `runScheduledInvocationV1` -> `rerunPreemptedV1` -> `admitBuildCapacityV1` -> `admitDisk`). The `Internal error` comes ~720 s later; the `Partition ... 16 GiB` recovery cycles only start after it and are not in the traced process (BUN_OPTIONS is stripped in children), so they come from a spawned `repo` child of the lane child (`repo cache gc --area=...` children seen in ps, parent = lane child, plus a termination reaper). Not preemption (no `running again` line), not `runWithStaleReexecV1` (no restart text), not `runThroughBreaksV1` (no breakRetry text). Still open: why the failed lane child does not exit but runs disk-recovery collectors for ~1000 s on a partition at 12.52 GiB free vs the 16 GiB need. Suspect: a post-failure admission that does not look at the failure; fix target `admitBuildDiskV1`/`waitForDiskReclaimV1` honoring the command's decided result (abort the wait when the control signal or exit code is set) with a bounded deadline + en/de text. Not staged (CW1g open).
- CW1d: rebased onto the live door `🏃️main` (peer added a warden hold); precheck OK for CW1a, CW1c, CW1d.

## Update 12/06 16:15 (CW1a2, runs 14-15)

- CW1a2 (stage dir `CW1/a3`, queued at the head with CW1d standalone and CW1c after it): custody admission now compares `sourceRoot` only with the code root (`cargoPreparationSourceRootV1()` or the retained bridge root); `root` may differ only when it equals the declared external workspace root; the recipe script is checked against `row.root`, the code root and the root are checked as physical directories. 8-case JSON matrix + independent Python predicate + TS test (`🧾️custody/🧪️tests/🏝️external-source`), failing first (old a2 code: lane-code-external-workspace-declared refused), green on the fix (1 test, 21 expects). Precheck OK for CW1a2, CW1d, CW1c (before the last restage of a3; re-run needed).
- Run 14 (ov/c with the first CW1a2 variant) proved the owner check passes (error moved from owner mismatch to `physical`); run 15 (second variant) failed at the same `physical` line, but the lane clone (`/Users/ueli/.l/1e06/s/repo-2`, mtime 16:04) still holds the previous variant of line 163 although `ov/c` holds the new one (mtime 15:55): the lane snapshot did not pick up my in-place edits of `ov/c`. So run 15 does not judge the new code; an end-to-end proof needs a fresh overlay (cp -c clone of ov/c or an overlay built from a3) so the snapshot is re-captured.
- Retry fault: admission dump (admit-stacks.txt, ov/c only) shows no heavy admission in the lane child after the failure; the extra gate cycles after the failure are not admissions of that process (spawned `repo cache gc --area=...` children). CW1g not staged.


## 12/06 17:10
- Run 16 failed from clone artifact (node_modules symlinks into ov/c), fixed; run 17 in flight.
- CW1d drifted again on door main, reapplied on live, restaged.
- Stale runs of mine killed by pid.

## 12/06 17:37
- Run 17 blocked on host disk admission (12.5 GiB free of 16 GiB); stopped. Outside e2e unproven locally.

## 19:47
- CW1 19:47 (12/06): run 20 on own-node_modules overlay ov/n passed snapshot (195253 files, 2460 s), now past capacity admission, verdict pending; live custody tree has no semio-wave-sp reference and no symlinks (checked grep -rl and find -type l), nothing to restore; precheck CW1a2/CW1d/CW1g/CW1c OK.

## 20:08
- CW1 20:08 (12/06): run 20 (own node_modules overlay, 195253-file snapshot) FAILED in owner preparation: the outside producer runs its own code (sourceRoot=root=out/warm-2), refused by CW1a2 admission; CW1a2 widened: a row whose root==sourceRoot==declared external root is admitted (oracle case code-outside-door-declared now true, 4 admitted), restaged, run 21 started.

## 20:09
- CW1 20:09 (12/06): CW1a4 staged (external-root admission, after CW1a2, 3 files, bases = a3 content) and queued after-CW1a2; a3 reverted to its pre-fix content (my 20:08 restage of a3 touched it while B191217 ran, content differs from the batch snapshot only by the fix or by a live rebase; if B191217 refuses CW1a2, the runner requeues a3 then a4); run 21 continues on ov/n with the fix.

## 00:23
- CW1 00:23 (12/07): B211655 refused CW1g because the existing host-capacity test 'deferred disk relief runs after the owned grant ends on success and failure' pinned the old behaviour (relief after a failed body); CW1g now adjusts it (failure: events [body], success: [body, relief]), proven with bun test in ov/n (3 pass), restaged 6 files, queued after AP1c, precheck running; the other red laws in that batch are live-red files of peers (caching/process suite tables). Run 25 continues (DIAG on 'input escapes').


## CW1 $(date +%H:%M) (
- CW1 $(date +%H:%M) (12/07): CW1a4 grew (bind check, program root, resolver root for declared external rows; ov/n runs 20-28 walked the failure chain: admission, bind, program input, resolver input); runs 29/30 died exit 137 after capacity activation with ~4k free pages on the host, so the final end-to-end pass is unproven; CW1a2/a4/c wait on GP1a (chain-conflict), CW1g precheck OK.
