ready to land: /Users/ueli/semio-wave-sp/1204/FX9/stage (id FX9, 18 files, `after` FX7; precheck OK; queued last)

# FX9 - the 7 newly visible startup-law reds: five were avoidable imports (cut), the rest is measured growth (budgets re-measured)

Chain proof: one overlay ~/.l/3f08/boot-FX9, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, direct bun --timeout 120000, pinned python 3.14.4. Overlay = live + JH1b -> SI1d -> LT2b -> FX7 -> FX9 (rebuilt after the coordinator renamed SI1c/LT2a to SI1d/LT2b). Overlay deleted.

## Verdict per row (modules / bytes, loaded by the law's own tracer; "full" = run to exit)
| row | red on chain+FX7 | after FX9 | case | what was done |
|---|---|---|---|---|
| bazel-status-leaf | 13 / 55.0 KB | 3 / 4.0 KB | (a) | imported `processPidExistsV1` through the identity barrel (9 modules: ancestry, runtime selection, language catalog ...); now imports the `pid-existence` leaf. Limit 5/24000 -> 3/4400 |
| watchdog-leaf | 14 / 77.3 KB | 4 / 26.4 KB | (a) then (b) | same barrel import cut; the rest is the file itself (19.7 KB, grew since 11-22) + linux leaf + pid leaf + driver: limit 3/22000 -> 4/28500 (+8%) |
| capacity-entry | 324 / 4.33 MB | 30 / 365 KB | (a) then (b) | (1) `unit-waits` imported formatters from the 1000-line admission hub: new leaf `host-capacity/⏳️waits` (admission re-exports it, as it already does for ceiling); (2) command imported the admission hub, the ceiling policy and the termination module at top level though only `capacity run` uses them: loaded inside `run`. Bytes limit 316000 -> 395000 (command 7.8 -> 15.6 KB, gate/status, estimates, unit-waits, identity); modules 33 unchanged |
| test-file-entry | 1087 / 12.25 MB | 50 / 382 KB | (a) then (b) | (1) `tools/registry` imported the whole host-capacity barrel (sampling, warden, gate) only to resolve the language: now `resolveLanguageV1`; (2) `testing/suites` imported the sandbox layout (-> identity) at top level: loaded where used; (3) `--affected` imports `🎯️affected` (-> typecheck, toolchains) only when asked; (4) `test/🗂️taxonomy` imported `getSemioRoot` through the inventory barrel (1069-module closure) -> metadata leaf, and `case-discovery` imported `findWorkspaceRoot` through the routing barrel -> workspace leaf; (5) cargo workspace reader loaded on first use in `routeTestFilesV1`. Residual 50 modules = taxonomy/case mapping, rust syntax for runner, vitest owners, toolchain registry: limit 24/120000 -> 54/413000 |
| leases-entry | 50 / 534 KB | 43 / 508 KB | (b) + exception | identity chain cut (win32-only native read in `identity` loads lazily). Remaining 8 modules are new function (queue fairness, event-wait windows, tee output, identity in gate/status). `routing` hit = the 1 KB `linked-signal` leaf sampling needs: leaf exception like workspace/watchdog, plus row `linked-signal-leaf` (2 modules, 1114 B). Limit 36/400000 -> 47/550000 |
| caller-entry | 56 / 480 KB | 48 / 447 KB | (b) | identity chain cut; the rest is the split of the caller (task, owned, frozen-origin) and the routing barrel it reads for the issued envelope (workspace, linked-signal, reaper). Limit 43/430000 -> 52/483000 |
| fleet-door | 219 (killed at 1.5 s) / 3.27 MB, 326 / 4.3 MB full | 197 killed, 289 full / 3.91 MB | (a) then (b) | the front door imported the whole snapshot door (-> graph roster, caller command, store-receipt, revision) for EVERY command. New leaf `snapshot/🚏️needed` (policy table + terminal env name only) lets the door skip it unless the command is a snapshot command or carries a terminal request (equivalent: for any other line `snapshotDoorV1` returned before doing anything). All four forbidden groups are gone; the remainder is the status picture (remote-cache, remote-execution, cas, scheduler, rust-change, broken, compile-health). Limit 160/2000000 -> 312/4230000 (measured to exit, the 1.5 s kill only lowers it) |

Side effect of the door cut (rows green already, now tightened to 8% above the new measure): session-door 177 / 2.10 MB -> 119 / 1.18 MB (limit 129/1270000), claim-door 122 / 1.37 MB -> 48 / 268 KB (52/290000), tools-list and tools-exec-light 192 / 2.28 MB -> 157 / 1.93 MB (170/2090000). Help rows unchanged (19 / 90 KB, limit 21/97000).

## Proof
- Startup law (overlay): 6 pass, 0 fail, every row.
- New test `📸️snapshot/🚏️needed/🧪️tests` (fixture of 11 command lines/environments; also asserts that any line the gate lets pass has no mode in `snapshotDueV1`): pass.
- Also green in the overlay: unit-waits, admission waits, identity, watchdog, door tests, test-file/affected/runner/tool-binding tests, tools registry, host-capacity test, discovery-contract/boundaries. 131 pass / 4 red (+2 deliberate fixtures) in the last combined run; the 4 red are red without my files too (checked by swapping the 11 live originals back into the overlay): Python oracle routing, Python oracle SIGINT (both python-environment), cargo floor 1024 vs 1536, `suites` coverage (unrouted `providers`, `stdio` tests). Also not mine: pid-liveness law (14 files), `declared primary invocations` in tools/resolve.
- Stage-restricted typecheck (land gate, 16 .ts files): 0 errors in touched files (15 in other test files, none touched here).
- A timing probe caught a real bug mid-way: my first `test-file` cut used a sync `require` of the taxonomy module, which has top-level await -> TypeError at run time. Reverted; the taxonomy closure was cut at its two barrel imports instead.

## Startup time (door script, cwd checkout, nice 15, load 48-55, 5 runs, min / median seconds)
| command | before (live code) | after |
|---|---|---|
| test-file --dry-run (entry cut) | 0.76 / 0.81 | 0.20 / 0.23 |
| capacity status | 0.50 / 0.51 | 0.30 / 0.34 (first run 0.39 / 0.43) |
| session status | 0.22 / 0.25 | 0.20 / 0.24 (second run 0.25 / 0.31) |
| claim list | 0.22 / 0.23 | 0.18 / 0.19 (second 0.24 / 0.27) |
| tools list | 0.20 / 0.23 | 0.18 / 0.18 (second 0.21 / 0.30) |
| leases status | 0.23 / 0.26 | 0.16 / 0.19 |
| fleet status | 3.21 / 3.32 | 2.77 / 3.65 (dominated by its own sampling; noise > gain) |
The door/session/claim/tools gains are at or below load noise on wall clock; the module counts above are the stable evidence.

## Files (18)
Modified: `host-capacity/⌨️command`, `host-capacity/⏳️unit-waits`, `native-build/🎟️admission/🟦️.ts`, `test-file/🟦️.ts`, `test-file/⌨️command`, `tools/📖️registry`, `testing/🗂️suites`, `identity`, `watchdog`, `bazel/.../📖️status`, `door/🏃️main`, `test/🗂️taxonomy`, `test/🧭️case-discovery`, startup fixture json (stacked on FX7).
New: `process/🏗️build/🌡️host-capacity/⏳️waits`, `snapshot/🚏️needed` (+ test ts + test json).

## Not done / follow-ups
- `fleet-door` is timing dependent by design (settleMs kill at 1.5 s): its counts differ with load (197 vs 289); limits are set from the full run.
- The pid-liveness law and the 4 reds above need their own lanes.
- `identity/🟨️.mjs` (a twin without the lazy win32 read) is untouched.
- No live file touched. Chain note: the stage replays on JH1b -> SI1d -> LT2b -> FX7; precheck OK.
