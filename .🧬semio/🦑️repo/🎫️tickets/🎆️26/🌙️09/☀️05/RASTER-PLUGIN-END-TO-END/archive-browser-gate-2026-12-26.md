# Editable archive browser gate

`site/raster-archive-gate.ts` exports `verifyRasterArchive(browser, origin)`. It owns two clean contexts, without the acceptance harness that intercepts anchor and input clicks. It uses File menu Import Image, Export PNG, Export Document and Import Document with Playwright's actual download and filechooser events; Sharp independently encodes a nonconstant fixture and decodes exported PNGs. It checks a stroke before archive download, exact decoded pixels after fresh-context import, another editable stroke, and exact Undo/Redo pixels. The restored image layer and key are observed in the compositor.

The commands follow the existing `site/acceptance-harness.js` menu selectors and `site-archive-import-trap-2026-12-24.md` File menu observations; the shell's imported notice is used as in `🔬️raster-archive-workflow.ts`. The imported document is then observed through the current Composite; archive adoption, editor targeting and selectors still require execution against the candidate.

Light verification: `SEMIO_LANGUAGE=en repo tools exec --light bun -- -e ...` imported the final module and confirmed its export (run `20261226T184050399Z-15488-4a0p5g`, exit 0). No browser execution or compilation was requested or performed. The central release runner has not yet integrated this helper.
