ready to land: /Users/ueli/semio-wave-sp/1204/LT2/stage (id LT2a, 15 files, `after` SI1c which is after JH1b; precheck OK; queued last)

# LT2: light commands classified by the operations catalogue, door derives the light route

Design
- Catalogue schema (operations/🧬️schema): every operation has required `needs` = `light` (files only: no install/readiness, no capacity grant, no graph, no collector), `graph`, `build`; optional `entry` {export, call, full?} binds a light operation to its command module; a subcommand may carry `needs` or `lightOption` (option before `--` lowers it to light: `tools exec --light`).
- Classes: light = leases doctor capacity fleet scheduler test-file typecheck land stage limits job session claim (+ `tools list`, `tools exec --light`); graph = graph show inputs; build = the rest.
- Door (🚪️door/🟦️.ts): `buildDoorNeedsV1` reads the class from the catalogue; the light route needs `needs==="light"` and an `entry`; the policy `light` array is removed (door json + schema). New calls `root-args-context` (session, claim) and `args-context` (tools, guarded by `requiresNativeToolchainScopeV1` -> falls back to full). Loaders map gained session, claim, tools.
- Consumers now read the catalogue: sealed trampoline (+test), host-capacity admission test (+fixture: session/claim no longer "ungated", they are light), land test.
- Tests: new door/🧪️tests/🚥️needs (schema validity, light-implies-requires-none/no graph request/entry, export existence, fixture of 20 command lines vs door plan, independent Python model + SQLite json_each oracle); 4 new startup-law rows (session, claim, tools list, tools exec --light).

Measured (door script via bun, cwd checkout, nice 15, load 55-70, 3 runs each, seconds; processes = door tree)
| command | before (live) | after (overlay) |
| session status | 0.78-1.28, 2 proc | 0.36-0.55, 2-4 proc |
| claim list | 0.82-1.17, 2 | 0.39-0.59, 2 |
| tools list | 0.72-0.83, 2 | 0.35-0.45, 2 |
| tools exec --light node | 0.85-1.32, 4-5 | 0.42-0.83, 4 |
| capacity status / help (control, unchanged) | 0.77-1.28 / 0.17-0.22 | 0.75-1.31 / 0.17-0.25 |
Gain is about 2x (script.ts, disk reclaim, session attach/collector skipped); process count equal. Outputs equal for session status, tools exec --light.
Startup law numbers (modules/bytes): session 176/2.09 MB, claim 122/1.37 MB, tools 192/2.28 MB; limits set ~8% above.

Proof (one overlay ~/.l/3f08/boot-LT2, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, direct bun --timeout 120000, pinned python 3.14.4; overlay = JH1b + SI1c + LT2a trees; deleted): needs 5/5, admission 9 pass, quiet pass, land "declare land" pass, new startup rows pass (probe asserting only them), stage-restricted tsc 0 errors in touched files. Chain replay of all 15 files on live + JH1b + SI1c is clean.
Red but not mine: door test "liveness ... SQLite" (SI1c's idle/ended texts vs its own test), sealed trampoline "kernel table" (red on live: graph-pinned), startup law first row `help` (red on live: routing/workspace module), so the full startup test cannot reach later rows.

Limits / follow-ups
- Module-level: session/claim/tools still load graph-roster, caller, store-receipt, revision modules (same floor as the existing fleet-door row); rows forbid only groups absent today. Behaviour-level there is no graph build, capacity grant, readiness check or collector on this path.
- `tools exec` without `--light`, `tools verify/setup`, `cache status`, `preflight`, `show` stay `graph`/`build` (not served by the door); native launcher handlers (nativeHandlers) are unchanged and still win first.
- If SI1c is restaged (precheck shows `conflict:🚪️command` on it) the `after` id here must follow it.
- No live file touched.
