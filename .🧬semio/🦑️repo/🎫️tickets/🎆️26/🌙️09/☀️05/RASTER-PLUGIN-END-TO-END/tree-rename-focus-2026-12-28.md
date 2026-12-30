# Layer rename focus restoration

Raster layer rows use the shared Tree rename control. After Enter or Escape, Tree schedules a focus return to the renamed row. The previous condition also allowed focus already moved to another row in the same Tree, so the scheduled frame stole the user’s new focus. The mounted red test observed focus on Layer A after the user had moved to Layer B (`20261228T154601756Z-24590-a5jrzt`).

`🌳️Tree/🟦️.tsx` now restores focus only while the original focus owner or the document body still owns it; a different focused control is left alone. Neutral fixture cases cover Enter and Escape with and without intervening focus, using React Testing Library as independent DOM oracle. Focused, existing rename and tree keyboard tests pass 16/16 (`20261228T154659105Z-26388-5gepat`). JSDOM was used; no browser, B or Pages work was performed.

Production: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🟦️.tsx`; test and fixture `🌳️Tree/🧪️tests/✏️rename/{🟦️focus.tsx,🔣️focus.json}`. Ticket-local config `tree-rename-focus.vitest.config.ts`.
