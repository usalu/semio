ready to land: BC1b, TO2e, U6d (queued after LP1b at 12:2x on 12/04)

# RS11: owners of the B095418 cumulative reds

Reds (land-B095418.json, runs: all 6 red, [H419r, R7b, W1] green):
- typecheck `🧂️salt/🟦️.ts(36,105)` TS2769: owner BC1 (its own new test). `Bun.env` is vite-typed (`DEV: boolean`), so spreading it into `spawnSync` env fails. Fixed: env is built from `Object.entries(Bun.env)` filtered to strings. Tests then 3 pass; typecheck clean.
- `🚦️pool` 1 failing test: owner TO2 (gate marked it "green on the live tree: caused by this stage"). Root: its new 150 s per-Cargo-run bound fired at load ~100 inside the cumulative gate (`wrapped-pipe-high`, whole test 393 s). On an overlay at load ~55 the staged test passes (4 pass, 924 s). Fixed: `BOUNDED_RUN_MILLISECONDS_V1` 150 s to 420 s (budgets derive from it); `⏱️bounded` 3 pass, `🧱️workspace` 3 pass.
- `🗃️unit-cache/🧪️tests/🟦️.ts` 5 failing: owner is none of the three. Reproduced on an overlay of current live (plain bun, the image plugin that BC1 changes is not in play): 6 fail / 24 pass on the same tests ("mac compiled once" 3 vs 1, focused lane, artifact names, launcher block, broker hits, jobserver stand-in; one "no sealed snapshot ... 📜️script.ts does not load"). Red on live after H419u/R7d/W1c, not caused by these stages. Needs a unit-cache owner (not fixed here).
- `process/🧪️testing/🗂️suites/🧪️tests/🟦️.ts` (U6's file): "every test file ... exactly one suite" fails on live: `🔌️providers/🧪️tests/port-declaration.test.ts` is unrouted. The gate itself marked it "red on the live tree too". U6 owns no red (its other 9 tests pass).

Stages:
- BC1b: restaged (test fix), after LP1b. stage.json id BC1b, after LP1b.
- TO2e: restaged (bound fix), after LP1b. stage.json id TO2e.
- U6d: unchanged, id bumped in the queue only (stage.json id is its long slug), after LP1b.
- Queue: `SA1b` after column U6c -> U6d; `PS1b` after column TO2d -> TO2e. No in-flight stage was touched (B115344 held none of them).
- Bases of all three stages were fresh against live (no stale file).

Proof: one overlay at nice 15 (`boot-RS11`, deleted): salt 3 pass, bounded 3 pass, workspace 3 pass, pool 4 pass (before the bound change; the change is a constant), suites 9 pass + 1 live red; tsc over staged files plus 58 importer files: no error in any touched file (other errors in importers are live reds in untouched files, listed in SP/1204/RS11/tsc.log).
