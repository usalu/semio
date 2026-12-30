# Optional sealed PDF browser cases

The machine-readable inventory is [optional-sealed-index.json](optional-sealed-index.json). These are independent supplemental checks, not release watcher requirements. Run sequentially after a fresh candidate and its exact seal are available, with normal repository capacity admission; each wrapper owns a dedicated server and requests 1,400 MiB. Use a new run name each time. The ordered commands below use the repository root as the working directory. Replace `<site>` and `<seal>` with the same exact candidate directory and seal file, and prefix each listed script with `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/`.

1. New dialog, empty inspector, first-page PNG/SVG controls and saved one-page PDF.
   `repo tools exec --light bun -- <ticket>/empty-export-sealed.ts <site> <seal> empty-export`

2. Visible-only SVG text versus all-text export.
   `repo tools exec --light bun -- <ticket>/svg-layers-sealed.ts <site> <seal> svg-layers`

3. Whole-document and repeated-order Text export with a blank middle page.
   `repo tools exec --light bun -- <ticket>/text-order-sealed.ts <site> <seal> text-order`

4. Keyboard action and two-page SVG.
   `repo tools exec --light bun -- <ticket>/svg-whole-keyboard-sealed.ts <site> <seal> svg-keyboard`

5. Mixed-size paper/gutter page picking across column, spread and cover.
   `repo tools exec --light bun -- <ticket>/page-pick-sealed.ts <site> <seal> page-pick`

6. Transformed/clipped PNG and unchanged saved PDFs.
   `repo tools exec --light bun -- <ticket>/png-transform-sealed.ts <site> <seal> png-transform`

7. Form ParentTree across two Save/Reopen cycles.
   `repo tools exec --light bun -- <ticket>/form-parent-save-sealed.ts <site> <seal> form-parent`

8. Stubbed print boundary with repeated 2,1,2 sheet order and owned URLs.
   `repo tools exec --light bun -- <ticket>/print-frame-sealed.ts <site> <seal> print-frame`

9. SVG artifact plus optional Task Manager cancellation witness.
   `repo tools exec --light bun -- <ticket>/svg-task-sealed.ts <site> <seal> svg-task`

10. Desktop, native touch and explicitly synthetic diagnostic.
   `repo tools exec --light bun -- <ticket>/touch-hit-sealed.ts <site> <seal> touch-hit`

11. Released crop preview cancelled with keyboard Escape; saved page box checked by two readers.
   `repo tools exec --light bun -- <ticket>/crop-escape-sealed.ts <site> <seal> crop-escape`

Each output root is `<ticket>/🗑️generated/<fresh-run>/`, with `seal-before.json`, `seal-after.json`, `terminal.json`, `browser/journey.json`, per-locale consoles and the exact named artifacts in the JSON index. A terminal success requires the wrapper child and evidence validation to succeed. Candidate bytes and scripts remain unexercised until a sealed browser run; this index is not evidence that product behavior passed.

SVG Task may report a passing completed SVG while timing is `inconclusive`; that does not prove progress observation or cancellation. Touch native timing without a trusted browser-generated double click is explicitly inconclusive and fails the current terminal acceptance. Its diagnostic dispatch is synthetic and cannot establish native touch success. Form save route is reported as incremental only when directly evidenced, otherwise unclassified. Empty-inspector absence is scoped to the rendered tree and requires checking virtualization on the first run.

The touch wrapper previously passed `en`/`de` although its real journey requires six language/mode keys. It now passes the exact six in receipt order. The new source consistency test passed (run 20261228T160431548Z-8341-obgqei); the existing provenance, inconclusive refusal, artifact and seal tests passed (run 20261228T160431543Z-8340-ig48jz). The index check verified all seven wrappers, journeys, evidence and oracle paths and the fixed touch argument list (run 20261228T160431539Z-8339-pw1gpk). No browser or product build was run.

The separate print readiness probe `print-image-dom-probe.ts` executes mounted local source in a blank page and has no site-seal input; it is excluded from this candidate-bound index. The print-frame wrapper stubs the native dialog and does not prove actual printing. Its separate scope and capacity gate are in [PRINT-IMAGE-DOM-PROBE.md](PRINT-IMAGE-DOM-PROBE.md). Text-order receipt files live at `🗑️generated/text-order/terminal.json`, `🗑️generated/text-order/seal-before.json`, `🗑️generated/text-order/seal-after.json`, and `🗑️generated/text-order/browser/journey.json` when using the suggested fresh name.
