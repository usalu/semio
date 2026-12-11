# 🧭 Fleet Census 12/11 (census-1211)

Read-only audit by lane CEN, taken 12:54 to 12:56 on 2026-12-11. Sources: `/Users/Shared/semio-store/v1/origins/<origin>/` (ready.json, newest `ready-log-*-failed.txt`, `service-failure*.txt`), `SEMIO_LANGUAGE=en repo fleet status --origin=<origin>` (saved to `🗑️generated/fleet-status-by-origin.txt`), and `repo fleet status --section=health` (saved to `🗑️generated/health.txt`). No code was edited and no ticket was opened or closed.

Legend: "stale beat" = readiness beat is stale, the worker has not reported. "offline" = fleet reports the machine as offline with a record older than 1 h. Disk and swap are taken from the worker's own fleet line when it is fresh; otherwise they are marked "not reported" (the fleet says "disk reading … old, not judged").

## Per-origin table

| Origin | Liveness (fleet) | Stage | Attempts | Last record age | First error line (verbatim, shortened) | Disk free | Swap | Classification |
|---|---|---|---|---|---|---|---|---|
| g1-m01 | offline (ready flag set) | repo-mcp (2/5) | 0 | 6.1 h | `TypeError: undefined is not an object (evaluating 'tiersSchema.definitions.StaleBasePolicy.const')` | not reported | not reported | code bug |
| g1-m02 | stale beat | workspace (5/5) | 153 | 22.3 h | `Concrete captured workspace path required: ".cache/b/d/m/j/…/node_modules/vitest/dist/config.js"` | not reported | not reported | code bug |
| g1-m03 | working | repo-mcp (2/5) | 14 | 16 s | `Internal error: Repository tool dispatch exited with 1 / Repo-Werkzeugaufruf endete mit 1 (reference 70e792a2)` | 31.28 GiB of 228 GiB | 1798 MB | unknown (no compiler error in its log) |
| g1-m04 | offline (linux) | repo-mcp (2/5) | 13 | 64.4 h | none in ready.json; last failure log (8 Dec): `error[E0382]: borrow of partially moved value: self` in `semio-framework-repo-cli` | not reported | not reported | offline-physical |
| g1-m05 | working (windows) | native (1/5) | 39 | 6 s | `error: could not remove 'rustup-bin' file: 'C:\Users\Ueli\.cargo\bin\rustup.exe': Access is denied. (os error 5)` | 109.74 GiB of 784 GiB | not reported | unknown (host file lock) |
| g1-m06 | offline | native (1/5) | 170 | 3.9 h | `Error [ERR_MODULE_NOT_FOUND]: Cannot find module '…/launcher/🚪️shims/🟨️.mjs'` | not reported | not reported | replica lag |
| g1-m07 | offline | repo-mcp (2/5) | 69 | 19.0 h | `Internal error: Unowned Cargo compiler configuration flag (reference b8553092)` | not reported | not reported | code bug |
| g1-m08 | stale beat | workspace (5/5) | 5 | 120 min | `Concrete captured workspace path required: ".cache/b/d/m/j/…/node_modules/vitest/dist/config.js"` | not reported | not reported | code bug |
| g1-m09 | no record (never published) | not started | 0 | none | no ready.json; only `fleet-auth.json` (14 Nov) | not reported | not reported | unknown (never started) |
| g1-m10 | stale beat | repo-mcp (2/5) | 8 | 2.1 h | `Internal error: EACCES: permission denied, lstat '…/2d/📦️packages/🦀️rust/Cargo.toml'` | not reported | not reported | unknown (host permission on checkout) |
| g1-m11 | working | repo-mcp (2/5) | 196 | 9 s | `error[E0432]: unresolved imports 'semio_framework_replica_tiers::echo_revert_verdict', …` (replica-engine lib) | 5.82 GiB of 228 GiB | 1262 MB | code bug |
| g1-m12 | offline | repo-mcp (2/5) | 35 | 4.8 h | `Internal error: Repository tool dispatch exited with 101 / Repo-Werkzeugaufruf endete mit 101 (reference 58a5f46e)` | not reported | not reported | code bug (lockfile: crate not in shared registry, per log) |
| g1-m13 | offline | workspace (5/5) | 0 | 137.2 h | `Unexpected error: stat …/.cache/b/d/m/j: no such file or directory` (dependencies log, 5 Dec) | not reported (dry run) | not reported | offline-physical |
| g1-m14 | stale beat | native (1/5) | 44 | 2.0 h | `Repository runtime registry handoff refused. / Übergabe der Repo-Laufzeitregistratur verweigert.` | not reported | not reported | unknown |
| g1-m15 | stale beat (ready flag set) | repo-mcp (2/5) | 4 | 12.0 h | none in ready.json (last failure log, 10 Dec: `AggregateError: Native borrowed operation and accepted descendants failed`) | not reported | not reported | unknown (stale beat, no current fault) |
| g1-m16 | stale beat (waiting for disk) | repo-mcp (2/5) | 15 | 12.0 h | `Stage repo-mcp needs 1024 MB free in …/.cache but only 1002 MB are free` | 1002 MB free in .cache | not reported | disk |
| g1-m17 | working | native (1/5) | 86 | 33 s | `The replica of this machine still has 65791 fleet events to apply, so the checkout is incomplete` (refusal); fault: `ERR_MODULE_NOT_FOUND … launcher/🚪️shims/🟨️.mjs` | 7.33 GiB of 228 GiB | 12057 MB | replica lag |
| g1-m18 | stale beat (ready flag set) | workspace (5/5) | 10 | 10.2 h | none in ready.json (newest failure log has no error line) | not reported | not reported | unknown (stale beat, no current fault) |
| g1-m19 | offline | repo-mcp (2/5) | 14 | 64.1 h | `error: could not compile 'semio-framework-repo-cli' (lib) due to 1 previous error` (8 Dec log: `error[E0382]: borrow of partially moved value: self`) | not reported | not reported | code bug (evidence is 8 Dec) |
| g1-server | working (worker idle, 4 running) | none reported (no ready.json) | n/a | no stage record | none; directed restart 12 completed 09:58, state `restarted` | not reported | host swap 75 MB | none recorded (live) |

Notes on the table:
- g1-m01 has ready.json `ready: true` but fleet reports offline with a 6.1 h record, so it is listed as offline and its fault is a code bug.
- g1-m04 and g1-m19 both carry the same repo-cli E0382 error in their last failure logs (8 Dec); the current ready.json for both has no compiler fault, so the error may be stale. Re-check before acting on it.
- g1-m03 and g1-m19 share the host name `uelis-mac-mini` family (m03 reports `uelis-mac-mini-2`, which is also on g1-m19). The fleet asks for `repo fleet hostname apply` on these machines.
- Every origin shows "record of revision FI2h-… 7 h old (behind)" for g1-m17, which is consistent with the replica lag on m17 and m06.
- The host-level "swap 75 MB" in the headers is the warden of g1-server, not per-origin swap.

## Summary by classification (20 entries, g1-m01..g1-m19 plus g1-server)

| Classification | Count | Origins |
|---|---|---|
| code bug | 7 | m01, m02, m07, m08, m11, m12, m19 |
| unknown | 7 | m03, m05, m09, m10, m14, m15, m18 |
| offline-physical | 2 | m04, m13 |
| replica lag | 2 | m06, m17 |
| disk | 1 | m16 |
| none recorded (live) | 1 | g1-server |

## Workers grouped by root cause (ranked by workers blocked)

1. **Code bugs, 7 workers, four distinct causes**
   - Captured workspace path resolution for vitest (`Concrete captured workspace path required`): **g1-m02, g1-m08** (2). Workspace stage, same importer chain under `🧪️vitest` and `snapshot/frozen`.
   - Replica-tiers schema and import drift (`tiersSchema.definitions.StaleBasePolicy` undefined; unresolved `semio_framework_replica_tiers::…`): **g1-m01, g1-m11** (2). Fresh on m11 (9 s record, replica-engine does not compile).
   - Cargo compiler configuration and lockfile ownership (`Unowned Cargo compiler configuration flag`; crate not in shared registry with no network grant): **g1-m07, g1-m12** (2).
   - Repo CLI borrow error (`E0382 borrow of partially moved value: self` in `semio-framework-repo-cli`): **g1-m19** (1). Evidence is from 8 Dec.

2. **Unknown cause, 7 workers** (no compiler or fault recorded in the current state, or host-local errors)
   - **g1-m03** (dispatch exit 1, no compiler error in its log), **g1-m05** (Windows `rustup.exe` locked, Access denied), **g1-m10** (EACCES on `Cargo.toml` in its checkout), **g1-m14** (registry handoff refused, exit 2; brew warnings in its log).
   - **g1-m09** never published a record. **g1-m15** and **g1-m18** have stale beats (12 h and 10 h) with no current fault.
   - This is the largest group and needs triage on each host before a fix is possible.

3. **Offline-physical, 2 workers**: **g1-m04** (64 h, linux) and **g1-m13** (137 h, its last collection was 266 h ago). Neither can be fixed from the repo side until the machines return.

4. **Replica lag, 2 workers**: **g1-m06** (checkout missing `launcher/shims/🟨️.mjs`) and **g1-m17** (65791 fleet events still to apply). Both clear when the replica catches up; m17 is working and should clear on its own.

5. **Disk, 1 worker**: **g1-m16** needs 1024 MB in `.cache` and has 1002 MB free. Watch **g1-m11** (5.82 GiB free) and **g1-m17** (7.33 GiB free) as well.

Total workers blocked: 19 of 19 origins are not ready and working in the census. Four (m03, m05, m11, m17) are live but in retry loops. The rest are stale, offline or without a record.

## Health section by crate

Source: `repo fleet status --section=health`. Header: "Compile health at revision OPS1c-20261208T120747-79edd9 (72 h old): 3825 broken, 93 blocked, 845 ok over 4763 crate checks; 68 of 827 jobs done on 18 machines (round still running)". The health section lists 18 broken rows and 2 cargo timeouts:

- **semio-os-kernel (9 rows)**: kernel itself, and db sub-crates `db-artifact-history`, `db-io-driver`, `db-preview`, `db-snapshot`, `db-storage-memory`, `db-storage-sqlite`, `db-sync`, `db-sync-laws`. Errors include E0433, E0308, E0599, E0046, and an unexpected closing delimiter in the kernel crate (broken since revision FX6b-20261208T063603-e9e60f).
- **semio-framework-repo (5 rows)**: `repo-cache-status` (E0425), `repo-cargo-generated-sources` (E0061), `repo-command-release` (E0046), `repo-land-status` (E0603), `repo-launcher-workspaces` (E0432).
- **semio-framework-replica-git (1)**: E0425 `made` not in scope.
- **semio-framework-artifact-infinite-dag (1)**: E0277 trait bound `NativeSnapshotFailure: OriginalNativeRefusalReceipt`.
- **semio-os-flow-wasm (1)**: E0308/private type `FlowSession<MockDomain>`.
- **semio-os-mcp (1)**: E0433 `semio_framework_diagnostic` not found.
- **(cargo) [tests] and (cargo) [wasm]**: the check did not finish in 2400 s (broken since TG1b and RX1d).

Most rows are "no landing in the window touches the crate or its dependencies (edited outside a landing?)". The breakage is therefore not explained by a recent landing.

## Next steps (for the coordinator, not done here)

- Fix the four code-bug clusters in priority order: vitest captured path (2), replica-tiers drift (2), cargo flag and lockfile (2), repo-cli E0382 after confirming it still reproduces (1).
- Triage the seven unknown-cause workers on their hosts, starting with m03 and m14, which have the freshest records.
- Run `repo fleet hostname apply` on g1-m03 and g1-m19 to clear the shared host name.
- Wait for the replica to catch up on g1-m06 and g1-m17. Free disk on g1-m16.
