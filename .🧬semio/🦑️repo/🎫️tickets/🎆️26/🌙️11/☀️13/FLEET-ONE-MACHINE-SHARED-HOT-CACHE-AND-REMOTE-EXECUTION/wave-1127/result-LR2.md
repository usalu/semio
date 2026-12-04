ready to land: /Users/ueli/semio-wave-sp/1203/LR2/suites (queued as LR2a after LP1b)

Ranking (land logs, "red on the live tree too" count): caching suites law 108+28, process suites law 98+21, platforms law 58, nx graph enforcement 14+10, caller birth 10, inputs 9+7.

Fixed (re-run red on live, green in overlay, config typecheck clean):
- process suites table: peer test providers/port-declaration.test.ts routed into suite routing.
- caching suites table: frozen-origin test (spawns python3) routed into artifacts-processes (300 s class); this also cleans the artifacts suite platform causes.
- caching suites table: graph-publication platforms now darwin, linux, win32 with no causes (the test picks junction on win32 itself), as the platforms law demands.
- Cargo configuration source: revision wrapper matched the refusal message exactly, but the revision reader now appends ": path"; matches by prefix. 13 of 18 tests were red, 17 green after.
Overlay proof: process suites law 10 pass, platforms law 8 pass (with --timeout 120000; the 5 s default times out at load 45), caching suites law 5 pass, configuration test 17 pass, typecheck of the configuration file passed.

Left:
- storage tests (shared-writer, lifetime, scoped-retirement): 🏗️build/📥️inputs/💾️storage/🟨️.mjs changed 06:45 (peer mid-work, ledger already dropped them); skipped.
- build/typecheck/configuration, build/suites, land/inputs/missing, land/claims, watchdog/cancel-first ("fails without a named test"): re-run under load 45 gave no verdict; not fixed.
- engine-closure-pin typecheck TS2769/TS2339 (readonly string[]): not examined, out of time; the typecheck reds named in the task (invocation plan, door script, build-producer) no longer appear in the ledger.
