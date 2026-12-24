# 🟦️ Layout TypeScript baseline

`@` = `L/🏅️standards/🔖️1/🪆️subsets/✳️any`. Scope: 398 `.ts`/`.tsx`/`.mts` files (Layout, variant, `Canvas2dHost`, `🎞️Scenes`, media clipboard, file drop port), 320 of them in the renderer and Layout folders of the first list.

## Progress
- Type check, batch 1 (250 files): running, waiting for host capacity.
- Test runner routing (dry run of 210 test-like files): 82 routed to `test-file`, 124 helpers or check functions without a runner of their own, 4 `Canvas2dHost` Vitest files that no config includes.
- Orphans (check functions nobody calls): 7, now wired into `🧪️tests/🔬️typescript-package-commands/behavior.test.ts` with independent oracles in `portable-oracles.mjs`: export metadata, export work, drawing read, PDF drawing, inherited resources, bounded editor, page artboard. Not yet run.
- Standalone `.mjs` oracle scripts nobody calls (not in scope of this lane, listed only): align-selection, asset-source payload, asset-source coordinator, page-drawing-grant (reads Rust output on stdin).
- Vitest include: added `original-cap`, `image-startup`, `capture-cancel`, `scene-cache` to `📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`. Not run.

## Stopped early (usage limit on the work)
Both runs were cancelled before finishing.

| Check | Before | After |
|---|---|---|
| Type check | no result (0 of 2 batches finished) | not run |
| Tests | no result (Layout run of 40 routed files cancelled at start) | not run |

## Open
- Type check of all 398 files: still never completed.
- All routed test files (41 Layout, 43 renderer) and the 7 newly wired checks: not run, so no failures are known yet.
- The `.d.mts` additions in `portable-oracles.d.mts` and the new imports in `behavior.test.ts` are not type checked.
- `inventory.test.ts` gets no `test-file` runner (imports no test API); it is run by the package `test` script. Passing it to `repo test-file` reports that and skips it.
- 4 `Canvas2dHost` Vitest files: now included, not run.
