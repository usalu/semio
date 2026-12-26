# Version 1 test site: browser findings (2026-12-24)

Test build only (`/private/tmp/p6/site-v1`, 247 MB, served by `site/serve.ts` on 127.0.0.1:6173). Nothing is in the target folder.

## Works

- The page loads; editor, canvas, rulers, panels and tools render. A blank document is stored.
- The brush draws while the pointer is down and after release (until reload).

## Blockers

1. Brush paint lands about 112 px left and 99 px above the pointer (the document frame's offset in the canvas). The cursor ring is correct.
2. Strokes are never committed: Undo and Redo do nothing, History says "Nothing to commit", strokes are gone after reload. With `SEMIO_RUNTIME_DIAGNOSTICS=1` the guest logs `op 448 'paintStroke' ... rej=true/true ... refused_job=true refused_pending=true`, never retiring.
3. Importing `near-budget-3900x3000.png` crashes the plugin: `original-turn.native-return-refused: WorkLimit: original close demand exceeds the remaining Source grant` (demand release_bytes 1,572,864, grant 1,526,592). Before it: "Unsaved: The folder changed outside this app".

## Smaller

- Console: one 404 for `/@react-refresh` (the development preamble is left in `index.html`; `pack.ts` should strip it).
- No "Demo" entry in the File menu; the history panel offers "Set Active Example" (not tried).
- Import opens a detached file input; the test captured it by overriding `HTMLInputElement.prototype.click` in the page.

## Not tested

Reload-and-export after large import, document archive round trip, eraser, selection, layers, PNG export, second visit, German, the 15 loads on an empty origin.

## Shortcuts in this build (p6 only, none may be copied)

See `site-p6-difference-2026-12-24.md`, `version-1-bundle-without-flow-and-puzzle-test-only.patch`, `version-1-distribution-node-modules-path-test-only.patch`; unowned distribution files get default names; canvas assets staged by hand (`stage-runtime-assets`); two development `package.json`/`tsconfig.json` files removed from the packed folder; surface-paint line limit raised.

## Findings for version 2

- Distribution layout is stale (unowned `MapLabelSans.ttf`, `pdf.worker`, flow and host-port chunks).
- The bundle requires flow and puzzle engines that raster never loads.
- About 150 MB of unrelated demo assets (`images`, `metabolism`) are shipped.
