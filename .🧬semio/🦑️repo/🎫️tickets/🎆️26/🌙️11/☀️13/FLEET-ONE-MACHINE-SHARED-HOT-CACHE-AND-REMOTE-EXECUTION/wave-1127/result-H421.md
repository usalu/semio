ready to land: /Users/ueli/semio-wave-sp/1201/H421/stage-a and /Users/ueli/semio-wave-sp/1201/H421/stage-b (gate check pending (train); two independent stages, any order, no file overlap with any queued stage under /Users/ueli/semio-wave-sp/1201/*/)

# H421 result (12/01 03:3x): A25 blockers #4 and #6

## 1. Census (S=/Users/Shared/semio-store/v1/origins, read 12/01 03:05-03:20, local time)
Method: every `service-failure*.txt` of the 17 origins (16 workers + g1-server), grouped by first message line; mtime = last write. `refused.json` and `ready-log-*-failed.txt` read for recency.

### #4 BUILD_OWNER_FAILED (all 6 sub-families)
| family | files / origins | last seen | verdict |
|---|---|---|---|
| `invalid build.closure.provider-generated-import {port, targets @semio-tech/ui-rs:generate}` (also the `3/8 build owners cannot be inferred` joins) | 28 files, 8 origins (m01 m02 m06 m07 m08 m10 m12 m13 m14) | 11/27 01:10 | GONE (4 days). The generator of the invalid import was a tool/provider closure reaching a generated output; since package R51 (landings.md 11/15 18:23-18:26) the real-tree preflight law `provider-closures/tests/preflight` walks every declared closure and a read runs the same walk first. Nothing recurred after 11/27. No fix needed, the law exists. |
| `Build inference requires real authority ancestry: .../plugins` (m15, m01) | 3 files, 2 origins | 11/30 10:37 | GONE (land overlay shape, not seen since). |
| `invalid build.test.aggregate-refused` / `repo` | 8 files, 7 origins | 11/26 14:50 | GONE. |
| `@semio-tech/norm-din4108-rs ... Native dependency has no build project owner` | 1 | 11/24 | GONE (registry follow reconciles it). |
| **`Build owner @semio-tech/assets cannot be inferred ... (Physical Wasm compiler source owner required)`** | 6 files, 3 origins: m13 (12/01 01:49), m11 (12/01 02:01), m06 (12/01 02:50) | 12/01 02:50 | LIVE, NEW since 11/30, in worker land overlays (`~/.l/3f08/w-*`). This is the one that can recur. |

Root cause of the live one: `wasm-outputs/🟦️.ts` threw a bare `Error("Physical Wasm compiler source owner required")` when the `Cargo.toml` of a Wasm compile producer's `sourceOwner` did not exist (`existsSync` in `readBuildProducedCompileOutputV1`). It named neither the owner nor the file, had no code, and therefore was no registry fault: the owner observation counted it as an owner's own failure that "reproduces on unchanged inputs", so no registry follow, no retry. All 5 live producers have their Cargo.toml in the live tree (checked), so the absence is a late replica / overlay state, not a stage content error. Verified remedy chain by reading: code `BUILD_OWNER_MANIFEST_ABSENT` + prefix `Build owner manifest absent: ` is in `OwnerRegistryWorkerFailures` -> `isForeignFailureV1` -> thrown unchanged -> `registry-follow` `vanishedOwnerRootsV1` names the root -> `reconcileBuildOwnerRegistry` for that root and the read repeats; only a manifest that stays absent ends in the typed bilingual `OwnerRegistryRefusal`.

### #6 closure stamp mismatch, slice faults, script faults
| class | files / origins | last seen | verdict |
|---|---|---|---|
| `Closure proof leaf descriptor stamp mismatch (ctimeNs)` / `Closure reference proof leaf changed` | 5 files, 4 origins (m12 m03 m02 m07) | 11/30 12:36 | CLASSIFIED since 11/30 19:02: `sourceTransientPatterns` in `sidecar/ready/🧬️schema` matches `Closure proof (leaf|authority|pack index) descriptor stamp mismatch` and `Closure reference proof leaf changed` -> ready code `source-transient` (retry after the next tree change, bilingual refusal text). Not seen after. No change. |
| `Current Graph record format required; run repo-cache-reset` | 6 files, 4 origins (m11 m07 m08 m16) | 12/01 02:26 | H408 LANDED 02:58 (automatic discard + rebuild). No change. |
| `plan-grant-unfundable` / `Slice load grew past the memory it was granted` / nested `graph-plan needs at least 2048 MB` | ~17 files, 8 origins | 12/01 02:12 | owned by H416/H418/H420 (funding decision). No change. |
| `Closed generation fragment required: unknown edgesEnv` (15x in a row) | 1 file, m03 | 11/30 19:17 | same minute as the `graph-records-v3` format change (19:18); stale fragments of the old format; the H408 whole-image discard covers format-marked images. Single occurrence, not proven, no change. |
| `Graph cache cannot admit original required publication headroom` | 1, m07 | 11/30 12:35 | capacity, GONE. |
| `EPERM Relative filesystem fstatat failed` | 16 files, 4 origins | 11/30 06:41 | GONE (typed by the resident failure module). |
| `Slice worker exited with code 1/null/124` | 34 files | 11/28 17:41 | GONE; `code null` is classified (source-transient pattern), code 1 with OOM is deliberately not. |
| **Fake faults written by unit tests**: `secret implementation detail` (11 files), `boom` (5), `different`, `ts.preProcessFile is not a function` (11), `Object.keys(graph.projects)` (3), `Original Script process terminated` (6), ... | ~45 files, 8 origins (m01 m03 m11 m12 ...) | 11/30 09:45 | ARTIFACT, not faults. Stack frames are test files (`resident/tests/host`, `tests/failure/same-cause`, project-nodes `source-f...`). Cause: tests that start a real resident service inherit `SEMIO_FLEET_STORE_ROOT` and `SEMIO_FLEET_ORIGIN` from the worker process, so `mirrorFailureV1` wrote the provoked failure into the real shared store and the replica carried it to the whole fleet. It inflated every census (A25 counted them as blockers). LIVE cause: any test run on a fleet worker. |
| `job is not a function` in `generations/🟨️.mjs:339` | 3 files, m03 | 12/01 00:56 | UNPROVEN: m03 only, 3 in a row, deterministic text, no test frame in the trace; possibly again a test-driven build (m03 ran peers' land gates at that time). Reading `build()` gave no hole in the job table, `stored` is local per `buildOnce`. Not fixed; if it recurs after stage-b lands (when test pollution is excluded) it is a real defect and needs its own lane. |
| `refused.json` (12/01 03:03): `watchdog ended this code while it was new` (m01 m02 m03 m04 m06 m07), `self-check exited with 0` (m08 m11 m12 m14 m15 m16), m10 `daemon not ready after 900 s`, m13 ENOSPC | 14 origins | 12/01 | H415 (self-check `skipped`) and H410, not in this lane's scope. |
| `ready-log-*-failed.txt` newest | m02 dependencies 12/01 03:03, m07 workspace 12/01 02:13, m08 workspace 01:17 | 12/01 | `Complete qualified current dependency links required` = H409; the rest is the disk-facts tail. Not in scope. |

## 2. What is staged
stage-a (`lane` H421a): `owner-discovery/🕸️wasm-outputs/🟦️.ts` + `🧬️schema/🔣️.json` (new `Texts` const, en/de) + new test `🧪️tests/🕳️source-owner-absent/{🟦️.ts,🔣️.json,🐍️.py}`. `sourceOwnerAbsentV1(owner, manifest)` throws code `BUILD_OWNER_MANIFEST_ABSENT`, message `Build owner manifest absent: <root>/Cargo.toml (required by <owner>; ...) / Build-Eigentümer-Manifest fehlt: ...`. The automatic remedy is the existing registry follow (reconcile the named root, read again). The "escaping source owner" branch keeps the plain refusal (the schema pattern already forbids it).
stage-b (`lane` H421b): `testing/🟨️bun/📁️files/🟦️.ts` + `🧬️schema/🔣️.json` (new `Withheld` const: names `SEMIO_FLEET_ORIGIN`, `SEMIO_FLEET_STORE_ROOT`, reason en/de) + new test `🧪️tests/🫥️withheld-environment/{🟦️.ts,🔣️.json,🐍️.py}`. `ownedBunEnvironmentV1(environment)` replaces `Object.freeze({...options.environment})`: no test file process inherits the fleet store identity (a test that needs a store names its own, as the 33 existing ones do). Result: no more fake `service-failure-*.txt` under real origins.

## 3. Proof (what ran where)
- Ran on the coordinator machine (this Mac, load 68, one process at a time, `nice -n 10`), in an APFS clone overlay `$HOME/.p-H421` (copy of `🧰️framework` + stage tree; `node_modules` link only read; no live file touched, stage bases re-hashed fresh after the run; overlay deleted):
  - stage-a new test `🕳️source-owner-absent`: 2/2 pass (typed code, message, the real `vanishedOwnerRootsV1` and `registryFaultReasonV1` of the follow, equal to the Python regex oracle for 3 root shapes incl. emoji path and a space).
  - stage-a existing Wasm tests `🟦️.ts` (3 of 4), `🌱️flow-manifest`, `🌳️owner-lookup`: pass. The 4th (inventory over the real tree) fails in the overlay only because the overlay has no `✏️s`/`🌎️hub` producers (14 expected, 10 found); not a stage fault, the train runs it on the full tree.
  - stage-b new test `🫥️withheld-environment`: 3/3 pass (table equal to Python; a service with the test environment writes nothing into a temp store while the inherited environment writes `service-failure.txt`; bilingual reason).
- NOT run: stage-restricted typecheck (no live proof port for stages; the train's typecheck gate does it), the existing `files/🧪️tests/🟦️.ts` (needs the production Script invocation envelope, only runs through `repo test-file`), no `repo land check` (brief addendum 02:15). Test-budget/declared-test tables: not edited; if the declared-tests gate wants the 2 new test files registered the train will say so.
- Risks for the train: stage-b withholds the two variables from every local test-file process; a test that silently relied on the inherited store would turn red (only `slice-lab/machine` reads `process.env.SEMIO_FLEET_STORE_ROOT` outside a test and it is not a test file).

## 4. Land order
Independent of each other and of every queued stage (no overlapping file; checked all of `/Users/ueli/semio-wave-sp/1201/*/tree`). Land stage-b early (it stops the census pollution during the other lands), stage-a any time. `--rebase` not needed.

## 5. Left
- `job is not a function` (m03): watch after stage-b lands.
- The ~45 fake files already in `S/origins/*/service-failure-*.txt` age out (16 newest kept per origin); not deleted by this lane.
