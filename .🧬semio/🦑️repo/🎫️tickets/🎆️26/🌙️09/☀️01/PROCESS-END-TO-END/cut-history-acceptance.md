# Desktop cut history acceptance

The Prototype's built-in Generic Saw can place a real cut, undo it and redo it. The desktop gate now runs this after cancelling the placement-preview check. It captures the complete `data-meshes-json` payload before the cut, waits for a changed payload after clicking the canvas, then verifies Undo restores the exact baseline, Redo restores the exact cut payload, and a final Undo restores the baseline for later checks. It uses Playwright's cross-platform `ControlOrMeta+z` and `ControlOrMeta+Shift+z` with the Workpiece canvas focused.

Focused Prototype run `20261228T081103781Z-43641-vrz54l` used `PROCESS_SMOKE_WORKSHOP=1 PROCESS_SMOKE_BOOT_ONLY=1 PROCESS_SMOKE_LOCALE=en-US` with `repo tools exec --light bun -- run` on `🧪️pages-smoke.ts`; it exited 0 after the new history check, the existing 128-pixel ghost check, all four catalogues, and Workshop inspection. The earlier discovery run `20261228T080858680Z-37287-ib6akp` independently observed the cut mesh leave and return. The first combined run exposed an ambiguous Workshop selector caused by the still-open Catalogue section; the gate now scopes that selector to the panel-tab button.

This verifies the old built Prototype, not an unbuilt current Release. No product files were changed.
