# Menu modified-arrow accessibility

The shared shell menu used by Raster intercepted modified Left/Right arrows when the bar had focus or a desktop menu was open, including Ctrl+Alt+Arrow screen-reader chords. Ten mounted cases failed before the change (`20261228T151034484Z-17008-8cdd14`). `🍔️MenuBar/🟦️.tsx` now leaves modified and composing keys to their owners in both handlers. The language-neutral fixture covers Control, Alt, Meta, Shift, Control+Alt and composing cases; all 12 mounted cases pass. The independent React Testing Library fireEvent cancellation oracle checks that the events are not prevented. Existing unmodified arrow and F10 coverage also passes.

Combined focused run `20261228T151146144Z-20334-83hjex` passed 20 tests and failed one unrelated pre-existing menu shortcut metadata test: `ContextMenuItem.keyshortcuts` is produced but the current `🖱️ContextMenu/🪜️submenu/🟦️.tsx` has no `aria-keyshortcuts` consumer. This fix does not touch that consumer. The mounted tests use JSDOM; no browser, B or Pages work was performed.

New fixture and test: `🧪️tests/🍔️menu-bar/⌨️modified-arrows/{🔣️.json,🟦️.tsx}` under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`. Ticket-local config: `menu-modifiers.vitest.config.ts`.

The frozen mirror revealed that its older context-menu capture listener also consumed modified left/right arrows. The context-menu guard now preserves those chords in addition to the menu bar, while maintaining Shift+Tab behavior. The final combined suites passed 35 cases per tree in `20261228T151700708Z-40450-kma5we` and `20261228T151737507Z-42199-zc9djy`.
