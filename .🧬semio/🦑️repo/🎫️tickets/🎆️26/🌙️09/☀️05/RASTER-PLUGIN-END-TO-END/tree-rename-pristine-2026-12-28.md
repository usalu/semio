# Pristine layer rename and republished names

Raster layer rows expose the shared Tree inline rename. Opening F2 without changing the field, receiving a newer authoritative layer name, then blurring previously submitted the old name and could undo the new one. The mounted input red run `20261228T153315108Z-82559-xtqt60` observed `Layer A` submitted after `Layer B` was published; a process-local baseline transform separately reproduced the stale display in the mounted Tree (`20261228T153440255Z-84876-x1z9u4`).

`🌳️Tree/✏️rename/🟦️.tsx` now derives the displayed value from the publication while the field is pristine, preserving locally edited drafts and following publication again if the user reverts the draft. Existing Enter/Escape behavior remains. The neutral fixture and independent React Testing Library mounted tests cover input, full Tree/F2/blur and reset; all 6 cases pass (`20261228T153419815Z-84294-4amh4t`). This scoped change does not add conflict resolution for a locally edited draft concurrent with a different published rename. Tests use JSDOM, not a browser.

Production path: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/✏️rename/🟦️.tsx`; test and fixture `🌳️Tree/🧪️tests/✏️rename/{🟦️pristine.tsx,🔣️pristine.json}`. Ticket-local config `tree-rename-pristine.vitest.config.ts`. B and Pages were untouched.

A second mounted red case `20261228T153655260Z-89825-lttibo` found that intentionally re-entering the initial name after a remote rename could be swallowed by React's same-value state bailout. Local draft state now uses a nullable value for pristine and stores an actual edit even when it matches the opening name. All 7 cases pass in live `20261228T153714321Z-91259-zp1p47` and private successor `20261228T153714324Z-91260-zq6ztq`.
