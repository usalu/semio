# Inspector dropdown target ownership

Raster blend-mode fields bind `patchLayers` to the selected layer IDs. The mounted interpreter select previously stayed open when that binding changed from layer A to B; selecting an already-open option then dispatched `multiply` to B. The red test observed exactly that dispatch (`20261228T155726205Z-42888-9avf0q`).

`🗣️Interpreter/✍️input-views/🟦️.tsx` now scopes an open menu to its document/control lifetime, surface, row, appearance and change binding. Retargeting closes it and returns focus to its trigger; a same-target refresh keeps it open. A fresh keyboard selection after retarget dispatches to B. Returning to a previous document owner does not reopen a stale popup. The language-neutral fixture and React Testing Library mounted witness pass 3/3 (`20261228T155929588Z-46598-4d7491`); the current source with existing interpreted-select laws passes 6/6 relevant cases (`20261228T160014855Z-47877-midc9m`, four unrelated skipped). JSDOM was used, not a browser.

New fixture and tests: `🗣️Interpreter/🧪️tests/🔽️select-target/{🔣️.json,🟦️.tsx,🟦️laws.tsx}`; ticket-local config `select-target.vitest.config.ts`. Frozen B and Pages were untouched.
