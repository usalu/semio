# Census 1208a: Why Fleet Workers Are Not Ready

Read-only audit lane `census-h1`, wave 1208a. Snapshot taken about 11:14 local (CET, UTC+1) on 2026-12-08. Source: `/Users/Shared/semio-store/v1/origins/*/` (`ready.json`, newest `ready-log-*-failed.txt`, `ready-log-*-stalled.txt`, `service-failure-*.txt` by mtime). The logs are live and drift within minutes (e.g. E0308 hits moved between m12/m14 and m10 during the audit), so re-check before acting.

Scoring: score = sum over affected origins of recency weight (1.0 if the newest matching file is under 24 h old, 0.5 under 7 days, 0.2 older). Attempts are the `attempts` field of each origin's `ready.json`.

## Ranked root causes

| Rank | Score | Workers (n) | Active <24 h | Latest seen (local) | Attempts (sum) | Root cause |
|---|---|---|---|---|---|---|
| 1 | 11.0 | 12 | 10 | 12-08 10:53 | 414 | Host capacity waits: `not enough free memory` (run / run-many) |
| 2 | 6.6 | 12 | 3 | 12-08 07:32 | 448 | Stage process killed without exit file (SIGKILL / `Original Script process terminated`) |
| 3 | 6.6 | 11 | 4 | 12-08 10:28 | 289 | Resident slice worker exited with code 1 |
| 4 | 6.4 | 13 | 1 | 12-08 03:17 | 497 | Build owner cannot be inferred (`BUILD_OWNER_FAILED`, unchanged inputs) |
| 5 | 6.1 | 12 | 2 | 12-08 02:41 | 372 | `graph-plan` needs more memory than its enclosing grant (`HostCapacityRefused`, nested) |
| 6 | 6.0 | 7 | 5 | 12-08 11:13 | 327 | Capacity grant format mismatch (older/newer format), isolated instead of refused |
| 7 | 6.0 | 6 | 6 | 12-08 03:03 | 264 | Captured inventory Source module load failed / `repositoryCommandReadsGraphV1 is not a function` |
| 8 | 5.0 | 5 | 5 | 12-08 02:26 | 215 | Run-many plan stale (`3 stale of 3 planned tasks`) |
| 9 | 4.0 | 5 | 3 | 12-08 10:11 | 65 | Dependencies stage: `stat .cache/b/d/m/j` ENOENT |
| 10 | 4.0 | 4 | 4 | 12-08 11:14 | 80 | rustc E0308 mismatched types in `semio-framework-repo-graph-generation-reader` |
| 11 | 1.7 | 4 | 0 | 12-04 05:20 | 88 | Build owner registry inconsistent after follow-up rounds |
| 12 | 1.5 | 2 | 1 | 12-08 08:05 | 122 | TypeScript compiler absent or not the declared version (tooling) |
| 13 | 1.5 | 3 | 0 | 12-06 17:11 | 216 | `firstConflictStreamV1 is not defined` |
| 14 | 1.0 | 2 | 0 | 12-04 21:48 | 8 | Admitted canonical build owner differs |
| 15 | 1.0 | 1 | 1 | 12-08 11:13 | 52 | Cargo workspace member has a missing or duplicate name (native owner prep) |
| 16 | 1.0 | 1 | 1 | 12-08 03:01 | 74 | Windows: `repo.exe run repo-mcp:install` failed (PowerShell wrapper) |
| 17 | 1.0 | 1 | 1 | 12-08 03:21 | 28 | Live tree not promoted (compile-time refusal in budget/opening) |
| 18 | 1.0 | 1 | 1 | 12-08 10:35 | 25 | rustc E0502 borrow error in `semio-framework-filesystem-workspace` |
| 19 | 1.0 | 1 | 1 | 12-08 06:32 | 14 | ENOENT under `compile-health/` (missing `.json` in resident scratch) |
| 20 | 1.0 | 1 | 1 | 12-08 11:12 | 28 | Undeclared compiler-captured physical Source read refused |
| 21 | 1.0 | 1 | 1 | 12-08 03:01 | 74 | `refuseBuildV1` declared twice (Windows native) |

Wrappers, not root causes (excluded from ranking): `repository:command failed with exit code 1`, `build:neutral-child failed`, `Cargo artifact build failed`, `stage-failed (exit status 1)`.

## Per-cause evidence (short)

1. Host capacity waits: `[capacity] waiting 0s for run: not enough free memory (need 2048 MB; 1725 MB spare = 6869 MB available - 3276 MB floor - ...)` (m18). Repeats in m04, m07, m08, m10, m11, m15, m16, m17.
2. Stage killed: `the stage process 3750 is gone: it left no exit file and no signal was recorded ... (a SIGKILL ...)` (m12). Cause is unverified; memory pressure is the likely trigger (fleet swap 5007 MB).
3. Slice worker: `Error: Slice worker exited with code 1` (m14, service 42463284); `failed build.resident.slice-worker-exited-with-code` (m03, e4600359, 12-08 10:28).
4. Build owner: `Build owner @semio-tech/framework-actor-rs cannot be inferred: the failure reproduces on unchanged inputs` (m07, a0379271). Also `Build owner repo cannot be inferred ... (invalid build.test.aggregate-stale)` (m05, 32cdc5b3).
5. Nested grant: `HostCapacityRefused: graph-plan needs at least 2048 MB, but the enclosing grant @semio-tech/framework-os-dev:activate-cad-react-prototype holds 1689 MB` (m16, 8326b343).
6. Grant format: `[capacity] grant ...: newer format 7 (this reader: 6); held by pid ...; isolated instead of refused` (m04, m10, m11, m17). Older-format variant: `older format 3 (this reader: 6)` (m02, m18).
7. Inventory load: `Internal error: (await import(...)).repositoryCommandReadsGraphV1 is not a function` (m10); `worker cause: error: Captured inventory Source module load failed` (m10, a662dead).
8. Stale run-many: `Failed: repo run-many --projects=@semio-tech/norm-din4108,... --targets=build in the execution phase (3 stale of 3 planned tasks ...)` (m12, m17, m18).
9. Dependencies path: `Unexpected error: stat /Users/ueli/Documents/semio/.cache/b/d/m/j: no such file or directory` (m13; also m01, m07, m14 on 12-08).
10. E0308: `error[E0308]: mismatched types` then `error: could not compile semio-framework-repo-graph-generation-reader (lib) due to 1 previous error` (m10, m01, m03, m07, m16 in current logs).
11. Owner registry: `The build owner registry is inconsistent for ... after 0 follow-up rounds (registry moved: true)` (m04; also m01, m08, m02 older).
12. TypeScript: `No TypeScript compiler is installed where the tooling looks for it` (m18, cec13701); m03 current (5dc257a8, 12-08 08:05). m06 ready.json reason moved from `tooling-compiler` to `binary-missing` during the audit.
13. `firstConflictStreamV1 is not defined` (m02, m06, m10; all 12-06). Code regression, not recent.
14. `Admitted canonical build owner differs: .../📋️project.json` (m13, 02f104c3; m07, f1bf4212).
15. Cargo member: `Cargo workspace member has a missing or duplicate name` (m17, current; m06 earlier).
16. `"refuseBuildV1" has already been declared` (m05, native-failed, 12-08 03:01) together with the Windows `repo.exe run repo-mcp:install` failure.
17. `error[E0502]: cannot borrow chunk as immutable because it is also borrowed as mutable` (m08, repo-mcp-failed, 12-08 10:35).
18. `ENOENT: no such file or directory, open '.../compile-health/.../🔣️.json'` (m01, 43dfab43, 12-08 06:32).
19. `Undeclared compiler-captured physical Source read refused` (m11, b7f25a84, 12-08 11:12); `The live tree is not promoted` (m11, 12-08 03:21).

## Per-origin state (ready.json at snapshot)

Cause column uses the rank numbers from the ranked table above.

| Origin | State / stage | Attempts | Causes (rank) |
|---|---|---|---|
| g1-m01 | ready / repo-mcp (refreshing) | 14 | 1, 4, 5, 7, 8, 9, 10, 11, 19 |
| g1-m02 | running / native (adopted, record 8.9 h stale) | 21 | 1, 3, 4, 5, 6, 11, 13 |
| g1-m03 | ready / repo-mcp (refreshing) | 7 | 1, 3, 5, 10, 12 |
| g1-m04 | running / repo-mcp (adopted) | 28 | 1, 2, 6, 9, 11 |
| g1-m05 | running / native (adopted, offline 7.9 h) | 74 | 2, 3, 4, 6, 16, 21 |
| g1-m06 | backoff / native (now `binary-missing`) | 144 | 2, 4, 5, 13 |
| g1-m07 | backoff / repo-mcp (refresh-exhausted) | 8 | 2, 4, 5, 9, 10, 14 |
| g1-m08 | running / repo-mcp (adopted) | 25 | 1, 2, 3, 4, 5, 7, 11, 18 |
| g1-m09 | no record, no files | - | enrolled, silent |
| g1-m10 | backoff / repo-mcp (refresh-exhausted) | 51 | 1, 3, 4, 5, 6, 7, 10, 13 |
| g1-m11 | backoff / repo-mcp (refresh-exhausted) | 28 | 1, 2, 3, 4, 5, 6, 17, 20 |
| g1-m12 | ready / repo-mcp (refreshing) | 9 | 2, 3, 5, 6, 8 |
| g1-m13 | ready / workspace, offline 63.5 h | 0 | 2, 3, 4, 5, 9, 14 |
| g1-m14 | ready / repo-mcp (refreshing) | 15 | 3, 4, 9 |
| g1-m15 | running / repo-mcp (previous-failed) | 58 | 1, 2, 4, 5 |
| g1-m16 | ready / repo-mcp (refreshing) | 7 | 1, 2, 3, 4, 5, 7 |
| g1-m17 | backoff / repo-mcp (refresh-exhausted) | 52 | 1, 2, 3, 4, 6, 7, 8, 15 |
| g1-m18 | ready / repo-mcp (refreshing) | 115 | 1, 6, 7, 8, 12 |
| g1-server | no ready.json; collector directory, not a worker | - | - |

## Fleet status (`repo fleet status --lang=en`, 11:13)

Workers: 6 ready, 7 working, 0 idle, 2 silent, 2 offline, 2 without a record. Healthy: m01, m10, m12, m14, m16, m18. Stale readiness beats: m02 (native, 8.9 h), m03 (repo-mcp, 7 min). Offline: m05 (7.9 h), m13 (63.5 h). No record: m09, m19. The fleet status shows m06 and m11 as "working" while their ready.json says backoff.

Findings:
- alert: the implementation snapshot `⌨️command/🧰️utility` is blocked at `🧰️utility/🟦️.ts:55:3`.
- alert: 2 workers silent (m05, m13); fleet expects 17 workers, 13 present; missing m02, m03, m05, m13.
- warning: backlog reader timed out (0.4 s), 8 of 16 sources failed (backlog, broken, health, storage, fleet, workers, memory, rates).
- warning: m02 readiness beat stale (8.9 h); m03 stale beat.
- info: live tree changed after snapshot `⌨️command/⚙️runtime` (229 changes); m09 and m19 enrolled but never wrote a record.
- Memory: 5120 MB admitted, pressure normal, swap 5007 MB, load 66.5. Offload: 1042 refused, 4077 fell back.

## Blocker themes

- Memory admission (causes 1, 5, 6): 12 workers wait on free memory; nested grants refuse graph-plan. Fix admission sizing, not the workers.
- Build-owner inference (4, 11, 14): 13 workers have stale BUILD_OWNER records; oldest unchanged since 11-25.
- Compile breaks in live tree (10, 13, 15, 17, 21): E0308, firstConflictStreamV1, Cargo member name, E0502, refuseBuildV1 duplicate. These are real code errors and need code fixes.
- Missing tooling on disk (9, 12, 19): `.cache/b` ENOENT, TypeScript compiler, compile-health JSON.
- Four machines offline or silent (m02, m03, m05, m13) plus m09 and m19 never enrolled.
