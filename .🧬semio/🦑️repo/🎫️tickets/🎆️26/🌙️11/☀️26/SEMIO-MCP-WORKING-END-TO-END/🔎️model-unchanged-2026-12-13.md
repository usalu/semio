# Model unchanged after successful build (2026-12-13)

## Findings
- Publisher (`🔌️plugin/📦️model/🟦️.ts`, `componentModelLayoutV1`) and reader (`resolveComponentModelRequestV1`, `componentModelDirectoryKeyV1`) share one layout function: `<products>/browser/<mode>/component-models/<sha256(cratePath)[:24]>/head.json`. No shape mismatch between HEAD and HEAD~1 in `📦️model`, `📦️packages/🦀️rust/📦️model` or the MCP `📦️component-models` module (identical to HEAD~1; vs HEAD only test fixtures are missing). Module tests: MCP component-models 12 pass; generation-publication test file runs 0 tests (not a runner-style file).
- Diagnosis (`model-unchanged-diagnose.ts`, run with bun): products root `.cache/b/p/m` (mounted, image created 2026-12-13 07:16) has NO `component-models` directory at all, neither for note nor gis, and no source-cut `c/` root. `browser/prototype` only holds `tools` and `modules` (shard/vendor). So the reader's ENOENT is correct: nothing was ever published into the current products image.
- Run record of `repo run semio-hub-note-component:component:prototype` (`.cache/f/runs/20261213T124820231Z-80847-2ocyhu`): 3.1 s, exit 0, output only "Sealed snapshot ... (fresh)". `ComponentScript` (`🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts`) prints `[component] <id>: built, described and materialized` and the compiler run takes minutes; neither occurred. The child never reached `buildComponentClosureV1`/model stage; it is a no-op success (target resolved to nothing or served from a run/stage result cache that does not verify that its products still exist in the recreated products image; the old image with published state is `.cache/b/p-stale-221542`).

## Not a code fix
No reader/publisher root cause found, so no source edited. The `component:prototype` target resolves to a no-op for these crates in the current graph (sealed graph read refused: `show_targets` failed with "no serving copy of a sealed generation").

## Next step for coordinator
1. `repo graph --graph-policy=fresh` (seal a fresh generation), then `repo show targets` and check `semio-hub-note-component` has target `component` with mode `prototype`.
2. Re-run `repo run semio-hub-note-component:component:prototype --output=stream` and expect `[component] semio:note: built...` after minutes; then re-run `bun ./model-unchanged-diagnose.ts` in this folder to see `head.json` true.
3. If it again exits in ~3 s with no `[component]` line, inspect the run-level result cache keyed by snapshot digest (it must be invalidated when the products image is recreated).
