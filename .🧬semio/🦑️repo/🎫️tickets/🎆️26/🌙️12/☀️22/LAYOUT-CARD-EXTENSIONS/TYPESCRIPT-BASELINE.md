# 🟦️ Layout TypeScript baseline

`@` = `L/🏅️standards/🔖️1/🪆️subsets/✳️any`. Scope: 398 `.ts`/`.tsx`/`.mts` files (Layout, variant, `Canvas2dHost`, `🎞️Scenes`, media clipboard, file drop port), 320 of them in the renderer and Layout folders of the first list.

## Results, 2026-12-24 18:30 (tests done, type check pending)

All runs local, one file at a time (the capacity queue stalled for more than 10 minutes): `bun test` for bun files, vitest 4.1.12 under bun with the owning config (`SEMIO_TEST_LEVEL=long`) for renderer files, a minimal include-only config for vitest files without an owner. No result came from `repo test-file`.

| Set | Files | Pass | Fail | Skip |
|---|---|---|---|---|
| bun | 51 | 231 | 0 | 20 |
| vitest (Layout, renderer) | 48 | 490 | 3 | 0 |
| canvas react renderer (own config) | 2 test files + in-source | 11 | 0 | 0 |

- 3 failures: `Canvas2dHost/🧪️tests/🖼️original-cap`. `JsonLayersCanvasSession` has no original-image loading and no `disposeOriginals`; no commit checked (HEAD, 0aa75758822 and its parent) ever had it. Only `📦️original-port` exists, unused. Renderer feature missing, not Layout.
- 20 skips: card oracle cases that need `SEMIO_CARD_SVG` / `SEMIO_CARD_PNG` output from a Rust run.
- Without a runner: `inventory.test.ts`, `Canvas2dHost/🔮️oracles/🖱️mounted-input`.
- Other lanes were editing while this ran; numbers are for the tree at about 18:30.

Fixed:
- Production: `🖼️canvas/🎨️react-renderer` kept a stale contact after `pointerleave`, so the next press became a phantom pinch (capture-cancel test).
- Production: Layout sqlite snapshot reader lacked the `group` / `group_frame` column widths (card round trip, `verifyPageDrawing`).
- Test adapter: added `fireEvent.select` to `ui` react test API (text overlay).
- Test wrong: `🖼️svg-pane/residency.test.ts` asserted Rust source lines from before the stale-preview design.
- Test wrong: `🔄️scene-cache` fake canvas lacked `ownerDocument` / `getTransform`, called `disposeOriginals`, and expected a one-entry parse cache; the cache now holds several pictures.

## Type check
Both batches were cancelled (queue, then coordinator request). Still never completed. Run in smaller batches after the central compile.
