ready to land: /Users/ueli/semio-wave-sp/1204/RS8/H448a6 and /Users/ueli/semio-wave-sp/1204/RS8/N5b (plus H388f1c, H388f3b, M1b unchanged apart from id)

# RS8: restage of the B042503 refusals (12/04)

- H448a6 (from H448a5): restaged. Stale in `registry-consistency/🟦️.ts` (live added `runtimeStateDirectories`) and `edit-health/🟦️.ts`; both 3-way merged without conflict, bases updated. The stage's `📋️change` fixture also lacked the new required policy field: added `"runtimeStateDirectories": []`, which cleared two TS2345 errors. Queued after LP1b. `stage.json` id is kept because H469's `after` names it.
- N5b (from N5): restaged. Five bases were stale. Live replaced timeouts with `withDeadline`, made fleet `call()` return `{status, body}` with a `signal`, and added `acceptOutputs` and output-custody errors. The 7 conflict hunks in `🚀️offload`, `📡️client` and `📜️script.ts` were resolved by hand: live's mechanics kept, the breaker gate, pre-submission deadline, spans and `breaker`/`probing` bookkeeping re-applied on top. `id` set to `N5b`. Queued after LP1b. N6's after column now names N5b.
- H388f1c, H388f3b, M1b: no ownership fault in these stages. They are Rust-only (H388) or project-farm `.mjs` (M1) and own no build project. The red `published runtime state cannot own build projects` came from the stale H448a5 tree overwriting live's `runtimeStateDirectories` handling in `registry-consistency/🟦️.ts`; the failing case expects `row-in-excluded-tree` findings that only live's code produces. With H448a6 the test is 45/45 green and stays so with each of the three applied. Their files are unchanged; M1b has only its `id` bumped. Queued after LP1b,H448a6.
- H388f4b: untouched. H469b after column now names H448a6.

## Proof (one overlay, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, deleted afterwards)
- registry-consistency test 45/45 with H448a6, then cumulatively with H388f1, H388f3, M1 and N5b.
- H448a6 touched tests: `📋️change` + registry-consistency + edit-health 89/89; land tests 75/75.
- N5b tests: endpoint-breaker, pre-submission, client breaker, spans, offload breaker-deadline 15/15; client deadline, outage and main 6/6.
- Stage-restricted `tsc` over 24 stage `.ts` files: 0 errors in stage files after the fixture fix (errors elsewhere belong to live drift and are not stage files).
- Not run: the full offload suite, the real `wrapRustcV1` end to end, `repo land check`.
